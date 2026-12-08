"""Update-feed signing: pure-Python Ed25519 plus the feed writer, no Sparkle."""

from __future__ import annotations

import base64
import hashlib
import io
import json
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from datetime import datetime, timezone
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import ed25519  # noqa: E402
from sign_feed import SignError, feed, load_secret, main, read_public_key, sign_file  # noqa: E402

WINDOWS = SCRIPTS.parents[1]
MOD_RS = WINDOWS / "src" / "shared" / "update" / "mod.rs"

# RFC 8032 section 7.1, TEST 1 to 3: (secret seed, public key, message, signature).
RFC8032 = [
    (
        "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60",
        "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
        "",
        "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155"
        "5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
    ),
    (
        "4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb",
        "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c",
        "72",
        "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da"
        "085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00",
    ),
    (
        "c5aa8df43f9f837bedb7442f31dcb7b166d38535076f094b85ce3a2e0b4458f7",
        "fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025",
        "af82",
        "6291d657deec24024827e69c3abe01a30ce548a284743a445e3680d7db5ac3ac"
        "18ff9b538d16f290ae67f760984dc6594a7c15e9716ed28dc027beceea1ec40a",
    ),
]

SEED = bytes(range(32))


def seed_b64(seed: bytes = SEED) -> str:
    return base64.b64encode(seed).decode()


def legacy_b64(seed: bytes = SEED) -> str:
    """The 96-byte layout: clamped SHA-512 of the seed, then the public key."""
    h = bytearray(hashlib.sha512(seed).digest())
    h[0] &= 248
    h[31] &= 63
    h[31] |= 64
    a, _ = ed25519.expand_seed(seed)
    return base64.b64encode(bytes(h) + ed25519.public_key(a)).decode()


def public_of(seed: bytes = SEED) -> bytes:
    return ed25519.public_key(ed25519.expand_seed(seed)[0])


class Ed25519Tests(unittest.TestCase):
    def test_rfc8032_vectors(self):
        for seed, pub, msg, sig in RFC8032:
            with self.subTest(pub=pub[:8]):
                a, prefix = ed25519.expand_seed(bytes.fromhex(seed))
                self.assertEqual(ed25519.public_key(a).hex(), pub)
                self.assertEqual(ed25519.sign(a, prefix, bytes.fromhex(msg)).hex(), sig)
                self.assertTrue(ed25519.verify(bytes.fromhex(pub), bytes.fromhex(msg), bytes.fromhex(sig)))

    def test_verify_rejects_tampering(self):
        _, pub, msg, sig = RFC8032[2]
        pub, msg, sig = bytes.fromhex(pub), bytes.fromhex(msg), bytearray(bytes.fromhex(sig))
        self.assertFalse(ed25519.verify(pub, msg + b"!", bytes(sig)))
        sig[40] ^= 1
        self.assertFalse(ed25519.verify(pub, msg, bytes(sig)))
        self.assertFalse(ed25519.verify(pub, msg, bytes(sig[:63])))

    def test_verify_rejects_non_canonical_s(self):
        _, pub, msg, sig = RFC8032[0]
        sig = bytes.fromhex(sig)
        s = int.from_bytes(sig[32:], "little") + ed25519.L
        forged = sig[:32] + s.to_bytes(32, "little")
        self.assertFalse(ed25519.verify(bytes.fromhex(pub), bytes.fromhex(msg), forged))


class KeyTests(unittest.TestCase):
    def test_seed_and_legacy_keys_sign_identically(self):
        data = b"funput release bytes"
        expected = public_of()
        self.assertEqual(sign_file(data, seed_b64(), expected), sign_file(data, legacy_b64(), expected))

    def test_whitespace_in_secret_is_ignored(self):
        _, _, pub = load_secret(seed_b64()[:10] + "\n " + seed_b64()[10:] + "\n")
        self.assertEqual(pub, public_of())

    def test_rejects_wrong_length(self):
        with self.assertRaisesRegex(SignError, "64 bytes"):
            load_secret(base64.b64encode(bytes(64)).decode())

    def test_rejects_bad_base64(self):
        with self.assertRaisesRegex(SignError, "base64"):
            load_secret("not*base64")

    def test_rejects_legacy_key_with_foreign_public_half(self):
        raw = bytearray(base64.b64decode(legacy_b64()))
        raw[64:] = public_of(bytes(32))
        with self.assertRaisesRegex(SignError, "public half"):
            load_secret(base64.b64encode(bytes(raw)).decode())

    def test_refuses_key_that_is_not_the_updaters(self):
        with self.assertRaisesRegex(SignError, "PUBLIC_ED_KEY"):
            sign_file(b"x", seed_b64(), public_of(bytes(32)))

    def test_reads_the_real_updater_key(self):
        self.assertEqual(len(read_public_key(MOD_RS)), 32)


class PublicKeySourceTests(unittest.TestCase):
    KEY = base64.b64encode(public_of()).decode()
    OTHER = base64.b64encode(public_of(bytes(32))).decode()

    def read(self, text: str) -> bytes:
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "mod.rs"
            source.write_text(text)
            return read_public_key(source)

    def test_ignores_copies_in_comments_and_indented_items(self):
        text = (
            f'// const PUBLIC_ED_KEY: &str = "{self.OTHER}";\n'
            f'/// e.g. `const PUBLIC_ED_KEY: &str = "{self.OTHER}";`\n'
            "#[cfg(test)]\nmod tests {\n"
            f'    const PUBLIC_ED_KEY: &str = "{self.OTHER}";\n}}\n'
            f'const PUBLIC_ED_KEY: &str = "{self.KEY}";\n'
        )
        self.assertEqual(self.read(text), public_of())

    def test_rejects_two_top_level_constants(self):
        text = f'const PUBLIC_ED_KEY: &str = "{self.KEY}";\nconst PUBLIC_ED_KEY: &str = "{self.OTHER}";\n'
        with self.assertRaisesRegex(SignError, "found 2"):
            self.read(text)

    def test_rejects_missing_or_malformed_key(self):
        with self.assertRaisesRegex(SignError, "found 0"):
            self.read("const OTHER: &str = \"x\";\n")
        with self.assertRaisesRegex(SignError, "not 32"):
            self.read(f'const PUBLIC_ED_KEY: &str = "{base64.b64encode(bytes(31)).decode()}";\n')
        with self.assertRaisesRegex(SignError, "base64"):
            self.read('const PUBLIC_ED_KEY: &str = "not*base64";\n')


class IsolationTests(unittest.TestCase):
    def test_importing_the_signer_leaves_sys_path_alone(self):
        # Run in a fresh interpreter: this test file itself puts SCRIPTS on sys.path.
        code = (
            "import sys, runpy; before = list(sys.path); "
            f"sys.argv = ['x']; ns = runpy.run_path({str(SCRIPTS / 'sign_feed.py')!r}, run_name='lib'); "
            "assert sys.path == before, sys.path; assert 'ed25519' not in sys.modules; "
            "assert ns['ed25519'].__file__.endswith('ed25519.py')"
        )
        result = subprocess.run([sys.executable, "-I", "-c", code], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)


class FeedTests(unittest.TestCase):
    def test_feed_shape(self):
        now = datetime(2026, 12, 7, 16, 35, tzinfo=timezone.utc)
        self.assertEqual(
            feed("1.2026.97", "SIG", 42, now),
            {
                "version": "1.2026.97",
                "url": "https://github.com/Funput/Funput/releases/download/v1.2026.97/Funput-1.2026.97.exe",
                "ed_signature": "SIG",
                "length": 42,
                "pub_date": "2026-12-07T16:35:00Z",
                "notes_url": "https://github.com/Funput/Funput/releases/tag/v1.2026.97",
            },
        )

    def run_main(self, tmp: Path, env: dict) -> tuple[int, str]:
        exe = tmp / "Funput-1.0.0.exe"
        exe.write_bytes(b"MZ" + bytes(1000))
        source = tmp / "mod.rs"
        key = base64.b64encode(public_of()).decode()
        source.write_text(f'const PUBLIC_ED_KEY: &str = "{key}";\n')
        argv = ["--exe", str(exe), "--version", "1.0.0", "--public-key-source", str(source),
                "--out", str(tmp / "out" / "funput-windows.json")]
        err = io.StringIO()
        with redirect_stdout(io.StringIO()), redirect_stderr(err):
            code = main(argv, env)
        return code, err.getvalue()

    def test_main_writes_a_verifiable_feed(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            code, _ = self.run_main(tmp, {"SPARKLE_ED_PRIVATE_KEY": seed_b64()})
            self.assertEqual(code, 0)
            doc = json.loads((tmp / "out" / "funput-windows.json").read_text())
            data = (tmp / "Funput-1.0.0.exe").read_bytes()
            self.assertEqual(doc["length"], len(data))
            self.assertTrue(ed25519.verify(public_of(), data, base64.b64decode(doc["ed_signature"])))

    def test_main_fails_without_key_and_writes_nothing(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            code, err = self.run_main(tmp, {})
            self.assertEqual(code, 1)
            self.assertIn("is not set", err)
            self.assertFalse((tmp / "out").exists())


if __name__ == "__main__":
    unittest.main()
