# Funput configuration interchange format

The versioned JSON document Funput reads/writes for **Export/Import** (and, later,
sync). It is the shared contract every platform implements so a file exported on
one machine imports on another. macOS is the first implementation
(`platforms/macos/Funput/Model/ConfigDocument.swift`); Windows and Linux follow.

## Design rules

- **Portable vs platform-specific.** `preferences` and `shortcuts` use portable wire
  values, although a platform may not expose every input method. Anything tied to
  one OS lives under `platform.<name>` and applies **only** on that platform.
- **Stable enums.** Enum values are lowercase strings (`"telex_advanced"`,
  `"modern"`), not internal numeric rawValues.
- **Non-destructive import (merge).** Import never deletes user data:
  - `shortcuts` merge by `trigger`; an incoming entry overwrites the expansion of a
    matching trigger and new triggers are appended. Nothing is removed.
  - Supported `preferences` overwrite the matching setting. Missing or unsupported
    enum values leave the existing local preference untouched.
  - `platform.<current>` hotkeys apply only when present; `appLanguageMemory`
    (macOS, Windows) is unioned by key — existing entries win.
- **Forward compatible.** Unknown keys are ignored. Missing optional fields are
  skipped. A file whose top-level `schema` differs from `app.funput.config` is
  rejected. A `version` newer than the reader's is accepted on a best-effort basis
  (unrecognised fields ignored) with a note to the user.

## Schema (version 1)

```json
{
  "schema": "app.funput.config",
  "version": 1,
  "exportedAt": "2026-07-03T10:00:00Z",
  "source": { "platform": "macos", "appVersion": "1.2026.42" },

  "preferences": {
    "inputMethod": "telex",          // "telex" | "telex_advanced" | "vni"
    "toneStyle": "modern",           // "traditional" | "modern"
    "smartEnglishRestore": true,
    "eagerRestore": true,
    "spellCheck": false,
    "autoCapitalize": false,
    "shortcutsEnabled": true,
    "shortcutSmartCase": true,
    "shortcutsInEnglish": true,
    "shortcutOnEnter": false,
    "shortcutOnTab": false,
    "ctrlSealsWord": true,
    "bracketVowels": true,           // Advanced Telex: `[` → ơ, `]` → ư; absent = no opinion
    "extraOnsets": "zj"              // letters among z, f, w, j; "" = none
  },

  "shortcuts": [
    { "trigger": "vn", "expansion": "Việt Nam" }
  ],

  "platform": {
    "macos": {
      "toggleShortcut": { "keyCode": 42, "modifiers": 262144, "label": "\\" },
      "flipShortcut": null,
      "appLanguageMemory": { "com.apple.Safari": false }
    }
  }
}
```

### Fields

| Field | Portable | Notes |
|---|---|---|
| `schema` | — | Must equal `app.funput.config`. Required. |
| `version` | — | Format version (currently `1`). Required. |
| `exportedAt` | — | ISO-8601 timestamp. Metadata only. |
| `source` | — | `platform` + `appVersion` that produced the file. Metadata only. |
| `preferences.inputMethod` | ✅ | `telex`, `telex_advanced`, or `vni`. Exposed on macOS, Windows, Linux, iOS, and Android; unsupported consumers keep their current selection. |
| `preferences.toneStyle` | ✅ | `traditional` or `modern`. New installs start on `modern`; a settings file written before this key existed keeps `traditional`, because moving the tone mark under someone already typing reads as a bug rather than a new default. Exposed on all five platforms. |
| `preferences.*` | ✅ | Other typing options; each is optional and applied only if present. |
| `shortcuts[]` | ✅ | `{ trigger, expansion }`. Local UUIDs are dropped; recreated on import. Whether they expand is `preferences.shortcutsEnabled`, which defaults to `true` when absent — an older file carries a working table and must not arrive switched off. Exposed as a switch on macOS, Windows and Linux. |
| `preferences.shortcutSmartCase` | ✅ | Whether a trigger matches regardless of how it was capitalized, with the expansion's case raised to match, never lowered (`vn`/`Vn`/`VN` → `việt nam`/`Việt nam`/`VIỆT NAM`; `tp`/`Tp`/`TP` → `TP. HCM`). Off, only the exact trigger expands and the expansion is verbatim. Defaults to `true` when absent, for the same reason as `shortcutsEnabled`. Exposed as a switch on macOS, Windows and Linux. |
| `preferences.shortcutsInEnglish` | ✅ | Whether the gõ tắt table also expands while the app is in English mode. Only expansion happens there — no diacritics, no English restore, no auto-capitalize. Defaults to `true` when absent, for the same reason as `shortcutsEnabled`. Exposed as a switch on Windows, macOS and Linux. |
| `preferences.shortcutOnEnter`, `preferences.shortcutOnTab` | ✅ | Whether Enter (Shift+Enter included) or Tab (not Shift+Tab) also expands a trigger, before the key itself goes on to the app. No undo is armed for such an expansion. Default to `false` when absent: Enter sends in chat apps and Tab accepts suggestions in IDEs, so neither may start expanding on its own after an update. Exposed as switches on Windows only; macOS already expands on Enter and Tab with no switch. |
| `preferences.ctrlSealsWord` | ✅ | Whether pressing and releasing Ctrl on its own seals the word being composed: it stays exactly as shown, takes no further tone or shape key, and does not expand as a gõ tắt trigger. Backspace still re-opens it. Defaults to `true` when absent: the tap did nothing before the switch existed, so turning it on takes no behaviour away. Exposed as a switch on Windows only; no other platform acts on it yet. |
| `preferences.bracketVowels` | ✅ | Advanced Telex only: `[` → ơ and `]` → ư. Off, those keys are punctuation and end the word; `w` still makes ư. Absent leaves the local choice alone. A device that never set it reads it as on, so installs that predate the switch keep typing ơ and ư. Exposed as a switch on Windows, macOS and Linux. |
| `preferences.extraOnsets` | ✅ | Letters admitted as initial consonants beyond Vietnamese spelling, spelled out in any order and case (`"zj"`; `""` = none; unknown letters are ignored). Absent leaves the local choice alone. Exposed letter by letter on macOS, Windows and Linux. |
| `platform.macos.toggleShortcut` | ❌ | `KeyCombo` (`keyCode` is AppKit-specific). Applied only on macOS, only if present. |
| `platform.macos.flipShortcut` | ❌ | `KeyCombo` or `null`. Applied only on macOS, only if present. |
| `platform.macos.appLanguageMemory` | ❌ | `{ bundleId: rememberedIsVietnamese }`. macOS-only per-app VI/EN memory; merged by key, existing entries win. |
| `platform.macos.excludedApps[]` | ❌ | **Legacy, read-only.** `{ id (bundleId), name }` from the removed "always English" list. Only decoded from older exports (no longer written); each `id` is migrated into `appLanguageMemory` as English. |

### `platform.windows`

Windows supports both hotkey presets and user-recorded virtual-key combinations,
and identifies apps by exe name, so its block differs from macOS:

```json
"platform": {
  "windows": {
    "toggleHotkey": "ctrl_backtick",
    "toggleCombo": {
      "vk": 86,
      "ctrl": true,
      "alt": false,
      "shift": true,
      "win": false,
      "label": "V"
    },
    "flipHotkey": "off",
    "flipCombo": null,
    "appLanguageMemory": { "code.exe": false },
    "appLanguageMemoryEnabled": true
  }
}
```

| Field | Notes |
|---|---|
| `toggleHotkey` | Preset id: `ctrl_backtick` \| `ctrl_space` \| `alt_shift`. |
| `toggleCombo` | Optional recorded combo `{ vk, ctrl, alt, shift, win, label }`; when present, overrides `toggleHotkey`. |
| `flipHotkey` | Preset id: `off` \| `ctrl_shift_z` \| `ctrl_shift_x`. |
| `flipCombo` | Optional recorded combo; when present, overrides `flipHotkey`. |
| `appLanguageMemory` | `{ lowercased exe name: rememberedIsVietnamese }`. Windows-only per-app VI/EN memory; merged by key, existing entries win. |
| `appLanguageMemoryEnabled` | Whether that memory is consulted at all. Rides along with the map it governs, because a file carrying the pins but not the switch would arrive with them silently in force. Unlike the map this is a plain preference and **overwrites** when present; absent leaves the local switch alone. Defaults to `true`, for the same reason as `shortcutsEnabled`. |
| `excludedApps[]` | **Legacy, read-only.** `{ id (lowercased exe name), name }` from the removed "always English" list. Only decoded from older exports (no longer written); each `id` is migrated into `appLanguageMemory` as English. |

`vk` is the Win32 virtual-key captured using the user's active keyboard layout;
`label` is persisted for display. These fields are Windows-only and are applied
only when running on Windows. Older readers ignore the unknown combo fields, and
Linux continues to read only `platform.linux`.

### `platform.linux`

Same shape as Windows (shared hotkey presets). Apps are not identified: on
GNOME/Wayland Fcitx5's `program()` is always `gnome-shell`, so a per-app list
cannot work and is not exported.

```json
"platform": {
  "linux": {
    "toggleHotkey": "ctrl_backtick",
    "flipHotkey": "off"
  }
}
```

| Field | Notes |
|---|---|
| `toggleHotkey` | Preset id: `ctrl_backtick` \| `ctrl_space` \| `alt_shift`. |
| `flipHotkey` | Preset id: `off` \| `ctrl_shift_z` \| `ctrl_shift_x`. |
| `excludedApps[]` | **Removed.** Older exports may still carry `{ id, name }`; ignored on import and never written. |
| `nonPreedit` | **Removed.** Typing straight into the document is how Linux types now, with an automatic fallback to the preedit, so it is no longer a setting. Older exports may still carry a boolean; ignored on import and never written. |

Linux-only, applied only when running on Linux. Note: Windows and Linux hotkey
presets are identical, but each still reads only its own block, so hotkeys do not
cross between them.

### Not exported

Runtime/local-only state is never written. macOS: `vietnameseEnabled`,
`hasCompletedOnboarding`, `showMenuBarIcon`, `launchAtLogin`. Windows/Linux:
`enabled`, `hasCompletedOnboarding`, `launchAtLogin`.

## Adding a platform

Add a `platform.<name>` block (e.g. `platform.windows`, `platform.linux`) with that
OS's non-portable data, and map it to/from the native config store. Do not put
portable settings under `platform`.
