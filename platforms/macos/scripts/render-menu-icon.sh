#!/bin/sh
# Redraw Funput/MenuIcon.tiff, the icon macOS shows for Funput in the menu bar and in
# the input-source menu, from assets/svg/funput_logo_mono.svg. See menu-icon.swift.
#
#   render-menu-icon.sh [out.tiff]
#
# Writes Funput/MenuIcon.tiff by default. Commit the result: the build does not run this.
set -eu

DIR="$(cd "$(dirname "$0")/.." && pwd)"
REPO="$(cd "$DIR/../.." && pwd)"
OUT="${1:-$DIR/Funput/MenuIcon.tiff}"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# Compiled rather than run with `swift file.swift`: the script interpreter crashes on
# some toolchains.
xcrun swiftc -O "$DIR/scripts/menu-icon.swift" -o "$WORK/menu-icon"
"$WORK/menu-icon" "$REPO/assets/svg/funput_logo_mono.svg" "$OUT"
echo "Wrote $OUT"
