// Shared settings bridge. The Settings app and this addon are separate processes,
// so they sync through ~/.config/Funput/settings.json (the same file the Windows
// shell writes via `dirs::config_dir()`). The addon reads it on startup, reloads
// live when a file watcher (SettingsWatcher) fires, and also re-checks the mtime on
// focus-in as a fallback.

#ifndef FUNPUT_SETTINGS_H
#define FUNPUT_SETTINGS_H

#include <cstdint>
#include <string>
#include <utility>
#include <vector>

#include "settings/onsets/letters.h"

namespace funput {

// Values are the stable C FFI wire IDs, independent from Settings display order.
enum class Method : uint8_t { Telex = 0, Vni = 1, TelexAdvanced = 2 };
enum class ToneStyle : uint8_t { Traditional = 0, Modern = 1 };
enum class Hotkey { CtrlBacktick, CtrlSpace, AltShift, SuperSpace, CtrlShiftSpace };
// Hotkey to flip the word being composed VN↔raw. Presets use Ctrl+Shift+<letter>;
// Off disables it.
enum class FlipHotkey { Off, CtrlShiftZ, CtrlShiftX };

struct Settings {
    Method method = Method::Vni;
    ToneStyle toneStyle = ToneStyle::Modern;
    bool enabled = true;
    bool smartRestore = true;
    bool eagerRestore = true;
    // Spell-check ("Kiểm tra chính tả"): only place a diacritic that forms a valid
    // Vietnamese syllable. Off by default.
    bool spellCheck = false;
    // Auto-capitalize ("Tự động viết hoa"): uppercase the first letter at the start of
    // a sentence. Off by default.
    bool autoCapitalize = false;
    // Phụ âm đầu mở rộng: letters admitted as initial consonants beyond Vietnamese
    // spelling (`zô`, `fải`, `wá`, `jờ`). None by default, including for a file
    // written before the key existed — admitting one also lets English with a
    // Vietnamese rhyme compose (Telex `fast` → `fát`). Owned by the Settings UI:
    // read here, never written back by `save()`.
    ExtraOnsetLetters extraOnsets;
    // Telex nâng cao types `[` as ơ and `]` as ư ("Gõ [ ra ơ, ] ra ư"); off, both are
    // punctuation that ends the word, and `w` still makes ư. On by default, including
    // for a file written before the key existed: that is how Telex nâng cao has always
    // typed. Owned by the Settings UI like `extraOnsets`: never written by `save()`.
    bool bracketVowels = true;
    // There is no setting for typing straight into the document ("Gõ thẳng"): it is
    // how Funput types, and a client that cannot take it is detected and put back on
    // the preedit by itself (compose/composer/nonpreedit.h). A `nonPreedit` key left
    // in an older file is ignored, and `save()` removes it.
    Hotkey toggleHotkey = Hotkey::CtrlBacktick;
    FlipHotkey flipHotkey = FlipHotkey::Off;
    // Text-expansion shortcuts (gõ tắt): (trigger, expansion) pairs. Owned by the
    // Settings UI; the addon only reads them and pushes them into the engine.
    std::vector<std::pair<std::string, std::string>> shortcuts;
    // Whether the table above expands at all ("Bật gõ tắt"). The rows stay loaded
    // either way, so the switch is instant in both directions.
    bool shortcutsEnabled = true;
    // Whether a trigger matches however it was capitalized, with the expansion
    // re-cased to match ("Tự nhận diện hoa/thường"). Off, only the exact trigger
    // expands and the expansion is verbatim.
    //
    // Both default to **on**, including for a file written before they existed:
    // that is how gõ tắt has always behaved, and an update must not silently change
    // what an existing table expands to.
    bool shortcutSmartCase = true;
    // Whether the table also expands while Vietnamese is off ("Gõ tắt cả khi ở
    // chế độ tiếng Anh"). Same default-on rule as the two switches above.
    bool shortcutsInEnglish = true;
    // Whether Enter, then Tab, also expand a trigger, the key then going on to the app
    // ("Bung gõ tắt khi bấm Enter" / "… Tab"). Off when absent: Enter sends in a chat
    // and Tab accepts a completion, so an expansion there must be asked for. Owned by
    // the Settings UI, read here and never written back by `save()`.
    bool shortcutOnEnter = false;
    bool shortcutOnTab = false;
    // The diagnostic trace (common/trace/). Hidden keys — the Settings app has no
    // page for them and drops them when it saves — read live like everything else,
    // because the engines are daemon-spawned and an environment variable would not
    // reach them. `trace` writes lengths and salted hashes; `traceRaw` adds the text
    // itself. Absent means off: a switch nobody can see must not stay on by itself.
    // Neither shapes a word (`sameTyping`) nor is written back by `save()`.
    bool trace = false;
    bool traceRaw = false;

    // Absolute path to ~/.config/Funput/settings.json (XDG-aware).
    static std::string path();

    // Re-read from disk only if the mtime changed since last load. Returns true if
    // values changed. On missing/corrupt file, keeps current (default) values.
    bool reloadIfChanged();

    // Force a re-read regardless of mtime (used by the file watcher: inotify already
    // told us the file changed, and st_mtime's 1-second resolution would otherwise
    // miss two writes within the same second). Returns true if values changed.
    bool reload();

    // Whether `other` composes a word the same way as this. The gõ tắt table, its
    // switches and the hotkeys are left out on purpose: they never touch a word that
    // is half-typed, so a change confined to them must not interrupt it.
    bool sameTyping(const Settings &other) const;

    // Persist the current values (used when the VI/EN hotkey toggles `enabled`).
    void save() const;

private:
    int64_t lastMtime_ = -1;
};

} // namespace funput

#endif // FUNPUT_SETTINGS_H
