"""Sign the Windows release .exe and write the in-app update feed.

Replaces Sparkle's `sign_update`, which only ships for macOS, so the release's
`windows-feed` job can run on Ubuntu instead of waiting for a macOS runner. The
output matches `sign_update` byte for byte: same key, same file, same signature.

The key comes from the `SPARKLE_ED_PRIVATE_KEY` environment variable in either
format `sign_update` accepts: a 32-byte seed (`generate_keys -x`, Sparkle 2) or
the legacy 96 bytes (64-byte expanded secret, then the 32-byte public key), both
base64. Before writing anything, the derived public key must equal the
`PUBLIC_ED_KEY` the Windows updater embeds, and the new signature must verify
against it, so a wrong key fails the job instead of shipping a feed every
installed copy would reject.

Usage:
  SPARKLE_ED_PRIVATE_KEY=... python3 sign_feed.py --exe win/Funput-1.2.3.exe \
      --version 1.2.3 --public-key-source platforms/windows/src/shared/update/mod.rs \
      --out out/funput-windows.json
"""

from __future__ import annotations

import argparse
import base64
import binascii
import importlib.util
import json
import os
import re
import sys
from datetime import datetime, timezone
from pathlib import Path


def _load_sibling(name: str):
    """Import a module from this script's folder by explicit path.

    Putting the folder on sys.path would let any file in it shadow a standard
    module (hashlib, json...) and undo the `python3 -I` isolation the release
    job runs this script under.
    """
    spec = importlib.util.spec_from_file_location(
        f"funput_{name}", Path(__file__).resolve().with_name(f"{name}.py")
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ed25519 = _load_sibling("ed25519")

KEY_ENV = "SPARKLE_ED_PRIVATE_KEY"
RELEASES = "https://github.com/Funput/Funput/releases"
# Anchored to a top-level item at the start of a line, so a copy in a comment,
# doc example or indented test module never counts.
_PUBLIC_KEY_RE = re.compile(r'^const\s+PUBLIC_ED_KEY\s*:\s*&str\s*=\s*"([^"]+)"\s*;', re.M)


class SignError(Exception):
    pass


def load_secret(encoded: str) -> tuple[int, bytes, bytes]:
    """Return (scalar, prefix, public key) from a base64 Sparkle private key."""
    try:
        raw = base64.b64decode("".join(encoded.split()), validate=True)
    except (binascii.Error, ValueError):
        raise SignError(f"{KEY_ENV} is not valid base64") from None
    if len(raw) == 32:
        a, prefix = ed25519.expand_seed(raw)
        return a, prefix, ed25519.public_key(a)
    if len(raw) == 96:
        a, prefix = ed25519.expand_raw(raw[:64])
        pub = ed25519.public_key(a)
        if pub != raw[64:]:
            raise SignError(f"{KEY_ENV}: legacy key's public half does not match its secret")
        return a, prefix, pub
    raise SignError(f"{KEY_ENV} decodes to {len(raw)} bytes; expected 32 (seed) or 96 (legacy)")


def read_public_key(source: Path) -> bytes:
    """The updater's embedded key: exactly one top-level constant, 32 bytes."""
    matches = _PUBLIC_KEY_RE.findall(source.read_text(encoding="utf-8"))
    if len(matches) != 1:
        raise SignError(f"expected one top-level PUBLIC_ED_KEY in {source}, found {len(matches)}")
    try:
        key = base64.b64decode(matches[0], validate=True)
    except (binascii.Error, ValueError):
        raise SignError(f"PUBLIC_ED_KEY in {source} is not valid base64") from None
    if len(key) != 32:
        raise SignError(f"PUBLIC_ED_KEY in {source} is {len(key)} bytes, not 32")
    return key


def sign_file(data: bytes, secret: str, expected_pub: bytes) -> str:
    """Sign `data`, refusing a key that is not the updater's, and self-verify."""
    a, prefix, pub = load_secret(secret)
    if pub != expected_pub:
        raise SignError(
            f"{KEY_ENV} does not match PUBLIC_ED_KEY: the updater would reject this signature"
        )
    signature = ed25519.sign(a, prefix, data)
    if not ed25519.verify(expected_pub, data, signature):
        raise SignError("the new signature does not verify against PUBLIC_ED_KEY")
    return base64.b64encode(signature).decode("ascii")


def feed(version: str, ed_signature: str, length: int, now: datetime) -> dict:
    return {
        "version": version,
        "url": f"{RELEASES}/download/v{version}/Funput-{version}.exe",
        "ed_signature": ed_signature,
        "length": length,
        "pub_date": now.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "notes_url": f"{RELEASES}/tag/v{version}",
    }


def main(argv: list[str] | None = None, env: dict | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--exe", type=Path, required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--public-key-source", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    env = os.environ if env is None else env

    try:
        secret = env.get(KEY_ENV, "")
        if not secret.strip():
            raise SignError(f"{KEY_ENV} is not set")
        data = args.exe.read_bytes()
        signature = sign_file(data, secret, read_public_key(args.public_key_source))
    except (SignError, OSError) as error:
        print(f"sign_feed: {error}", file=sys.stderr)
        return 1

    document = feed(args.version, signature, len(data), datetime.now(timezone.utc))
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
    print(args.out.read_text(encoding="utf-8"), end="")
    return 0


if __name__ == "__main__":
    sys.exit(main())
