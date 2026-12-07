// What a keystroke means for composition: the rules that read a [KeyEvent].

#ifndef FUNPUT_COMPOSE_KEY_CLASSIFY_H
#define FUNPUT_COMPOSE_KEY_CLASSIFY_H

#include "compose/key/event.h"
#include "ffi/handle.h"
#include "settings/settings.h"

namespace funput {

// The order the composer tests these in is the order `classify` returns them —
// see the comment there.
enum class KeyKind {
    Modifier,    // Shift, Ctrl, Alt... on its own: it is a prefix, not a key, so it ends nothing
    Toggle,      // the VI/EN hotkey
    Flip,        // the flip-composing (VN <-> raw keys) hotkey
    Shortcut,    // Ctrl/Alt/Super held: flush and let the app have the key
    Backspace,   // shorten the composition
    Trigger,     // Enter or Tab: ends the word, yet the app must still receive it
    NonText,     // produces no character: flush and pass through
    NumpadDigit, // a literal number, never a VNI tone/shape modifier
    Boundary,    // ends the word: commit it along with this character
    Compose,     // an ordinary character to feed the engine
};

// Classify one key against the user's settings. Pure: the engine is only asked whether
// it takes a `[` or `]` as a Telex nâng cao vowel (`Handle::composesBracket`), never
// changed, so the VI/EN gate lives in the composer, between `Toggle` and everything
// else — exactly where both shells put it today.
//
// A modifier key is matched before anything else. Both shells deliver its press, and
// Ctrl+Shift+Z is three of them: the two modifiers arrive before the Z, so treating
// either as a key that produces nothing flushed the word and left the flip hotkey
// with nothing to flip.
//
// Toggle and Flip come next because their combos hold a non-Shift modifier,
// which would otherwise be swallowed by the `Shortcut` test. `Backspace` is
// matched on its keysym before `ch` is looked at, so Ctrl+BackSpace stays a
// `Shortcut`; `Trigger` likewise, so Ctrl+Enter stays one (an app's own shortcut).
KeyKind classify(const KeyEvent &ev, const Settings &settings, const Handle &engine);

// Whether `ev` is the configured VI/EN toggle on key-down. Hotkey::AltShift never
// matches here — both shells resolve it on release via ToggleChord.
bool matchesToggle(const KeyEvent &ev, Hotkey preset);

// Whether `ev` is the configured flip-composing hotkey (a Ctrl+Shift+<letter>
// preset, or FlipHotkey::Off which never matches).
bool matchesFlip(const KeyEvent &ev, FlipHotkey preset);

// Whether `ev` is the Enter of a `Trigger`: Return or the keypad's Enter.
bool isEnter(const KeyEvent &ev);

} // namespace funput

#endif // FUNPUT_COMPOSE_KEY_CLASSIFY_H
