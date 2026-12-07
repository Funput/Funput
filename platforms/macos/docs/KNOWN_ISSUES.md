# Known Issues

## Direct composition (typing without an underline)

Since direct composition (Settings → Cách gõ → **Gõ không gạch chân**, on by default), the
word being typed is written into the document and rewritten in place, instead of being
underlined marked text. Design: [`docs/features/macos-direct-composition.md`](../../../docs/features/macos-direct-composition.md).

- **Some apps still underline.** Apps that do not speak TSM document access, or never show
  Funput the text before their caret, fall back to marked text automatically. Warp is one:
  its text view answers every caret question with `(0, 0)`, hands over no text and ignores
  replacement ranges. That is the intended behaviour, not a bug.
- **Google Docs underlines, and a freshly loaded Docs page can lose one tone mark.** Docs
  takes input through a hidden field and moves typed text out of it at once, so a word
  written there could never be rewritten. Chrome reports that field as one placeholder
  character, selected (`{0, 1}`) or before the caret (`{1, 0}`), so Funput recognises it and
  uses marked text there ([#710](https://github.com/Funput/Funput/issues/710)). Right after
  the page loads, the field is empty and looks exactly like any empty field, so the first
  word typed there can lose its tone mark before Funput switches. A real field with that
  caret when typing starts (Google Sheets reports `{0, 1}`) has only its first word
  underlined.
- **Warp ignores Tab and the arrows in the middle of a Vietnamese word.** Warp turns its
  own shortcuts off while any input method has marked text open (its `IMEOpen` keymap
  context), and in Warp a Vietnamese word has to be marked text. Finish the word (Space)
  first, or switch Warp to English: in English mode Funput holds no word in such apps, so
  every key reaches Warp, at the cost of English gõ tắt not expanding there.
- **The first letter in an empty field can flash an underline.** An app has to prove it
  reports its text before Funput writes into it. In an empty field nothing is there yet, so
  the first letter starts as marked text and turns plain on the next key. A proof is kept
  for the app until Funput's process restarts.
- **A word can lose its tone mark.** Before a rewrite, Funput checks that the text right
  before the caret is still the word it wrote. When an app edited it (autocomplete,
  autocorrect) or reports a stale caret (Chromium answers from an asynchronous cache), the
  word is dropped instead of being written over, and the key starts a new word.
- **Fake selections.** Cursor has reported a selection of `(0, 17)` where the user only saw
  a caret. A rewrite covers the selection after the word (that is how inline suggestions
  are replaced), so such a report at the moment of a rewrite could delete text after the
  caret. Not observed in testing so far.
- **Undo** may step back one rewrite at a time rather than one word.

If an app misbehaves, turning the switch off restores the previous underlined behaviour
everywhere.

## Password fields

macOS keeps Funput selected in password fields. AppKit's password field, used by native
apps and system password prompts, cannot hold marked text, so Funput hands it every key
untouched, the way a keyboard layout would ([#720](https://github.com/Funput/Funput/issues/720)).
A password field that does hold marked text, as a browser's may, is still composed as
Vietnamese, gõ tắt included. Switch to English before typing a password there.

Funput tells the two apart by marking the first key typed while secure input is on and
asking the field for its marked text. Safari's password fields, and every other WebKit one,
type that mark as plain text and report no marked text at all; their caret moving past the
key is their answer, and they too get every key untouched ([#826](https://github.com/Funput/Funput/issues/826)).
A field that reports neither (Warp, whose caret is believed to read 0) cannot answer, so it
keeps composing as it did before; if such a field is a password field that cannot hold
marked text, letters can still be typed twice there. A field that shows the marked key
without reporting it, yet reports its caret after it, is read as having typed the key: the
key stays marked and the next one replaces it, so that letter is lost. No such app is known.

The system's own password prompts are never probed: the lock screen (`loginwindow`), the
authorization dialogs (System Settings' `LocalAuthenticationRemoteService` and the older
`SecurityAgent`) and Touch ID's password fallback always get every key untouched. The probe
misread both of the first two: the lock screen hides its password field until the first key
arrives, and System Settings' dialog answers as if it held the marked probe. Either way the
first letter of the password was typed twice.

## Backspace does not retone in Cursor

**Symptom:** `chào` + Space + ⌫ + `s` gives `cháo` in TextEdit, Notes, Mail, Safari,
Pages, Chrome, VS Code and Slack, but stays `chàos` in Cursor. Nothing else changes:
Backspace still deletes normally and no text is mangled.

Retoning needs to know where the caret is and what word sits in front of it, which it
asks the focused app for through `IMKTextInput` (see `Funput/IME/RetoneDocument.swift`).
Cursor's Chromium does not expose a real document to input methods. Measured with
`chào ` on screen and the caret at the end (temporary `os_log` in `IMKRetoneDocument`,
read back with `log show --predicate 'category == "retone"'`):

| | Cursor reports | Reality |
|---|---|---|
| `selectedRange()` | `(1, 0)`, and `(0, 1)` before that | `(5, 0)` |
| `length()` | `0` | `5` |

A caret at 1 in a document of length 0 is already self-contradictory, so nothing built on
those indices can be trusted. The scan therefore refuses and the key passes through
untouched, which is the intended failure direction.

**Not fixable from Funput's side**, and not worth an app-specific workaround either: the
committed-text shadow that the Windows shell uses (`funput_desktop::CommittedTail`) would
still need a truthful caret index to place its replacement, so it fails here for the same
reason. Cursor 3.15.6 ships Electron 40; VS Code 1.132 ships Electron 42 and works, so
this should resolve itself when Cursor moves up. `defaults write
app.funput.inputmethod.Funput retoneAfterBackspace -bool false` turns the feature off
globally if some other app misbehaves worse than this.

## Typing silently stops working in Chromium/Electron apps on macOS 26/27 beta

**Symptom:** after switching the input source to Funput (or back to it) while a
text field in a Chromium-based app already has focus, character keys stop
producing any text. Non-text shortcuts that don't need the input method
(⌘C, Delete, arrow keys, …) keep working normally. In the worst case the whole
app freezes for 15–30 seconds instead.

Affected apps: any Chromium/Electron app — Chrome, Cursor, VS Code, Slack,
Discord, Notion desktop, Figma desktop, etc. Not observed in native AppKit
apps (TextEdit, Notes, Mail, Safari, Pages).

### Root cause

This is **not a Funput bug**. Unified-log capture during a live repro shows
`FunputInputController` calling `setMarkedText`/`insertText` normally and on
schedule — the input method itself is healthy. The breakage is downstream, in
how the affected app's Chromium/Electron renderer talks back to macOS's IME
bridge.

Any third-party input method (Funput included, same as OpenKey, EVKey,
GoTiengViet, …) has no choice but to run as its own process and exchange every
keystroke with the focused app over `IMKServer`'s XPC/Mach IPC — there is no
other public API for a custom IME on macOS. A plain keyboard layout (e.g. bare
ABC) never goes through this path at all, since there's no composing step, so
it structurally can't hit this class of bug.

On macOS 26/27 beta, Apple changed internals of `TextInputUIMacHelper`, and
Chromium's `NSTextInputContext` bridge doesn't yet handle the new timing: the
input method's `activate` call (awaiting an XPC reply) can race with
Chromium's own concurrent `firstRectForCharacterRange` cursor-position query,
and the two block on each other — a classic IPC deadlock. Apple's own bundled
composing input methods use the same generic mechanism and have also been
reported to hit related issues, just less often (Apple ships fixes for its own
regression faster, and gets far more test coverage against its own IMEs).

Upstream reports of the same class of bug:

- [electron/electron#51557](https://github.com/electron/electron/issues/51557) — IME candidate window not displaying on macOS 26 (Tahoe) in Electron.
- [electron/electron#52260](https://github.com/electron/electron/issues/52260) — every keystroke during IME composition stalls the browser process on macOS 26.
- [electron/electron#47472](https://github.com/electron/electron/issues/47472) — dropped/duplicated characters with Chromium IME on macOS, reproduces even with Apple's own bundled "2-Set Korean" keyboard, confirmed upstream Chromium issue (not fixable from the Electron app side).
- [runjuu/InputSourcePro#92](https://github.com/runjuu/InputSourcePro/issues/92) — root-caused deadlock: `IMKInputSession activate` vs. Chromium's `firstRectForCharacterRange`, both blocked waiting on the other's XPC reply, in `TextInputUIMacHelper` on macOS 26 Tahoe beta.

### Workaround

No code change in Funput fixes this — the deadlock/race lives in Chromium's
text-input bridge. Until upstream ships a fix:

1. Switch the input source **before** clicking into the text field, not while
   it already has focus (this is the exact sequence that triggers the race).
2. If typing already stopped: switch away and back (⌘Tab), or blur/refocus the
   field. If that doesn't help, close and reopen the tab/document.
3. If the app is fully frozen, it usually recovers on its own within
   15–30 seconds; otherwise quit and reopen the affected app (not Funput —
   restarting Funput does not help since Funput's process isn't the one stuck).

Restarting Funput itself is not expected to help, since the input method's own
process is confirmed healthy during the failure (see unified log evidence
above); the stuck state lives in the other app's renderer process.
