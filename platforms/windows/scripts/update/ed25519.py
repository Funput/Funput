"""Ed25519 (RFC 8032, section 5.1) in pure Python, standard library only.

Used by sign_feed.py to sign the Windows update feed on a Linux runner. Sparkle's
`sign_update` (macOS-only) produces plain Ed25519 signatures, and Ed25519 is
deterministic, so this module yields the exact same bytes for the same key and
file. Not constant-time: it runs once per release on a throwaway CI runner, never
anywhere an attacker can time it.
"""

from __future__ import annotations

import hashlib

P = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = -121665 * pow(121666, P - 2, P) % P
SQRT_M1 = pow(2, (P - 1) // 4, P)

# Points are extended homogeneous coordinates (X, Y, Z, T) with x=X/Z, y=Y/Z, xy=T/Z.
_BY = 4 * pow(5, P - 2, P) % P


def _recover_x(y: int, sign: int) -> int | None:
    if y >= P:
        return None
    x2 = (y * y - 1) * pow(D * y * y + 1, P - 2, P) % P
    if x2 == 0:
        return None if sign else 0
    x = pow(x2, (P + 3) // 8, P)
    if (x * x - x2) % P != 0:
        x = x * SQRT_M1 % P
    if (x * x - x2) % P != 0:
        return None
    if (x & 1) != sign:
        x = P - x
    return x


_BX = _recover_x(_BY, 0)
BASE = (_BX, _BY, 1, _BX * _BY % P)
IDENTITY = (0, 1, 1, 0)


def _add(p, q):
    a = (p[1] - p[0]) * (q[1] - q[0]) % P
    b = (p[1] + p[0]) * (q[1] + q[0]) % P
    c = 2 * p[3] * q[3] * D % P
    d = 2 * p[2] * q[2] % P
    e, f, g, h = b - a, d - c, d + c, b + a
    return (e * f % P, g * h % P, f * g % P, e * h % P)


def _mul(s: int, p):
    q = IDENTITY
    while s > 0:
        if s & 1:
            q = _add(q, p)
        p = _add(p, p)
        s >>= 1
    return q


def _equal(p, q) -> bool:
    return (p[0] * q[2] - q[0] * p[2]) % P == 0 and (p[1] * q[2] - q[1] * p[2]) % P == 0


def _encode(p) -> bytes:
    zinv = pow(p[2], P - 2, P)
    x, y = p[0] * zinv % P, p[1] * zinv % P
    return int.to_bytes(y | ((x & 1) << 255), 32, "little")


def _decode(data: bytes):
    if len(data) != 32:
        return None
    y = int.from_bytes(data, "little")
    sign = y >> 255
    y &= (1 << 255) - 1
    x = _recover_x(y, sign)
    if x is None:
        return None
    return (x, y, 1, x * y % P)


def _sha512_int(*parts: bytes) -> int:
    return int.from_bytes(hashlib.sha512(b"".join(parts)).digest(), "little")


def _clamp(scalar: bytes) -> int:
    a = int.from_bytes(scalar[:32], "little")
    a &= (1 << 254) - 8
    a |= 1 << 254
    return a


def expand_seed(seed: bytes) -> tuple[int, bytes]:
    """RFC 8032 5.1.5: a 32-byte seed becomes the secret scalar `a` and `prefix`."""
    if len(seed) != 32:
        raise ValueError("Ed25519 seed must be 32 bytes")
    h = hashlib.sha512(seed).digest()
    return _clamp(h[:32]), h[32:]


def expand_raw(expanded: bytes) -> tuple[int, bytes]:
    """A 64-byte expanded secret (scalar || prefix), as the legacy Sparkle key holds."""
    if len(expanded) != 64:
        raise ValueError("expanded Ed25519 secret must be 64 bytes")
    return _clamp(expanded[:32]), expanded[32:]


def public_key(a: int) -> bytes:
    return _encode(_mul(a, BASE))


def sign(a: int, prefix: bytes, message: bytes) -> bytes:
    """RFC 8032 5.1.6."""
    pub = public_key(a)
    r = _sha512_int(prefix, message) % L
    big_r = _encode(_mul(r, BASE))
    k = _sha512_int(big_r, pub, message) % L
    s = (r + k * a) % L
    return big_r + int.to_bytes(s, 32, "little")


def verify(pub: bytes, message: bytes, signature: bytes) -> bool:
    """RFC 8032 5.1.7, cofactorless, the same check `ed25519-dalek`'s `verify` does."""
    if len(signature) != 64:
        return False
    a_point = _decode(pub)
    r_point = _decode(signature[:32])
    if a_point is None or r_point is None:
        return False
    s = int.from_bytes(signature[32:], "little")
    if s >= L:
        return False
    k = _sha512_int(signature[:32], pub, message) % L
    return _equal(_mul(s, BASE), _add(r_point, _mul(k, a_point)))
