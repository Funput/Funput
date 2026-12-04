"""Validate packaged dictionary, original notice and the engine in every native ABI of an APK/AAB."""
from pathlib import Path
import struct
import sys
import zipfile
import zlib

WORKSPACE = Path(__file__).resolve().parents[4]
NOTICE = WORKSPACE / "crates/funput-suggestions/data/lexicon/NOTICE.md"


def packaged_abis(names, lib):
    return {name[len(lib):].split("/")[0] for name in names if name.startswith(lib) and name.endswith(".so")}


def verify(path):
    prefix = "base/" if path.suffix == ".aab" else ""
    with zipfile.ZipFile(path) as archive:
        lexicon = archive.read(prefix + "assets/lexicon/en.lex")
        magic, version, flags, words, length, heavy, crc = struct.unpack("<4sHHIIII", lexicon[:24])
        assert magic == b"FPLX" and version == 1 and flags == 0
        assert words == 30000 and len(lexicon) <= 524288
        assert len(lexicon) == 24 + ((words + 15) // 16) * 4 + length + heavy * 9
        assert zlib.crc32(lexicon[24:]) == crc
        assert archive.read(prefix + "assets/lexicon/NOTICE.md") == NOTICE.read_bytes()
        # Read the ABIs from the archive: one packaged without the engine installs on
        # its devices and crashes when the keyboard starts (issue #828).
        abis = sorted(packaged_abis(archive.namelist(), prefix + "lib/"))
        assert abis, "no native libraries packaged"
        for abi in abis:
            native = archive.read(prefix + "lib/" + abi + "/libfunput_jni.so")
            assert native[:4] == b"\x7fELF"
            for symbol in ("nativeAttachLexicon", "nativeSetSeedLanguage"):
                assert b"Java_app_funput_funput_ime_nativebridge_PersonalSuggestionNative_" + symbol.encode() in native
    print(f"{path.name}: {words} words, {len(lexicon)} bytes, CRC {crc:08x}; notice + JNI in {", ".join(abis)} verified")


if __name__ == "__main__":
    for argument in sys.argv[1:]:
        verify(Path(argument))
