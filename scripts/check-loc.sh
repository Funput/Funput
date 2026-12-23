#!/usr/bin/env bash
# Enforce the 150-lines-of-code budget for Rust, Linux C++ and Windows Slint source files.
#
# Counts each file's lines up to its inline `#[cfg(test)]` module (tests
# colocated at the end of a file don't count against the budget). Whole-file
# test modules (`tests.rs`, `src/**/tests/`) and integration tests/benches/
# examples are exempt by construction. The marker never appears in C++, so those
# files are simply counted whole — including their unit tests, which keeps one
# test file to one subject.
#
# Covers the shared crates *and* the platform shells. The platform shells are
# excluded from the cargo workspace (each links a heavy OS-only dependency), so
# nothing else looks at them — which is exactly how they drifted to 550-line
# files while `crates/` stayed inside the budget.
#
# Usage: scripts/check-loc.sh        # from anywhere; exits 1 on violation

set -euo pipefail

LIMIT=150
cd "$(dirname "$0")/.."

violations=0
checked=0
while IFS= read -r file; do
    checked=$((checked + 1))
    lines=$(awk '/^[[:space:]]*#\[cfg\(test\)\]/ { exit } { n++ } END { print n + 0 }' "$file")
    if [ "$lines" -gt "$LIMIT" ]; then
        echo "FAIL $file: $lines code lines (limit $LIMIT)"
        violations=$((violations + 1))
    fi
done < <(
    {
        # `platforms/*/src` would miss platforms/linux/settings-gtk/src, which sits
        # one level deeper; match any `src` dir under platforms instead. `target/`
        # is excluded explicitly — it holds generated .rs files from build scripts.
        find crates/*/src platforms -path '*/src/*' -name '*.rs' \
            -not -name 'tests.rs' -not -path '*/tests/*' -not -path '*/target/*'
        # The Linux shells and the code they share. Not under a `src/` dir in the
        # `common/` case, so this needs its own pass. `build/` and `build-*` are
        # CMake/CPack output, and `_deps/` inside them is the fetched test framework.
        find platforms/linux \( -name '*.h' -o -name '*.cpp' \) \
            -not -path '*/build/*' -not -path '*/build-*/*' -not -path '*/target/*'
        # The Windows UI. The Chuyển mã window is older than this check and over the
        # budget; it comes off the list when it is redrawn.
        find platforms/windows/ui -name '*.slint' -not -path '*/ui/convert/*'
    } | sort -u
)

if [ "$violations" -gt 0 ]; then
    echo "$violations file(s) over the $LIMIT-line budget — split them into submodules."
    exit 1
fi
echo "OK: $checked source files within the $LIMIT-line budget."

# At most this many source files side by side; past that, group them into folders.
# Pictures and fonts do not count.
MAX_FILES=5
check_dirs() { # root, file name pattern
    local dir count
    while IFS= read -r dir; do
        count=$(find "$dir" -maxdepth 1 -type f -name "$2" | wc -l | tr -d ' ')
        if [ "$count" -gt "$MAX_FILES" ]; then
            echo "FAIL $dir: $count $2 files (limit $MAX_FILES)"
            exit 1
        fi
    done < <(find "$1" -type d | sort)
    echo "OK: $1 directories stay within $MAX_FILES files."
}
check_dirs crates/funput-ffi/src/convert '*.rs'
check_dirs platforms/windows/src/ui '*.rs'
check_dirs platforms/windows/ui '*.slint'
