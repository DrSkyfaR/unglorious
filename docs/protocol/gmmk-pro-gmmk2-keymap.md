# GMMK PRO, GMMK 2 and GMMK Numpad: key matrix, remapping and macros

Second part of [gmmk-pro-gmmk2.md](gmmk-pro-gmmk2.md); sections 1-6 and 10-16 are there. The same conventions apply:
offset 0 is the report ID (7), every packet is a 256-byte feature report, "line N" and bare line numbers refer to the vendor's
main-process `index.js`, UNKNOWN and INFERRED mark what the code does not establish. Nothing here has been tested on
hardware. **FW** is [gmmk-pro-firmware-behaviour.md](gmmk-pro-firmware-behaviour.md), read from PRO ISO firmware 0009 and 0017.

## 7. Key matrix

PRO and GMMK 2 use 120 positions: `index = 20 * row + col`. The row/column reading is INFERRED from the table
structure; the index itself is what the commands use.

The complete PRO ANSI and ISO data, with HID usages, factory values and LED indices, is in
[data/gmmk-pro-keymap.json](data/gmmk-pro-keymap.json).

### PRO (index map 41403ff and 41488ff, factory tables 45339ff and 45581ff)

| Row | Columns 0 upward |
|---|---|
| 0 | Esc, F1-F12, PrintScreen (13), encoder (14) |
| 1 | `` ` ``, 1-9, 0, -, =, Backspace (13), Delete (14) |
| 2 | Tab, Q-P, [, ], `\` (13, ANSI only), PageUp (14) |
| 3 | Caps, A-L, ;, ', ISO # (12, ISO only), Enter (13), PageDown (14) |
| 4 ANSI | LShift (0), Z X C V B N M , . / (1-10), RShift (11), Up (13), End (14) |
| 4 ISO | LShift (0), ISO `\` (1), Z X C V B N M , . / (2-11), RShift (12), Up (13), End (14) |
| 5 | LCtrl 0, LMeta 1, LAlt 2, Space 5, RAlt 8, Fn 9, RCtrl 10, Left 12, Down 13, Right 14 |

### GMMK 2 65 (41745ff, 41815ff)

As PRO with these differences:

- Row 0 has no keys.
- Row 1 starts with Esc (index 20).
- Row 4 uses the **ISO column positions on ANSI as well** (Z at 82; index 81 has no key on ANSI).
- Row 5 has no right Ctrl.

### GMMK 2 96 (41884ff, 41986ff)

| Row | Columns |
|---|---|
| 0 | Esc, F1-F12, PrintScreen 13, Delete 14, Insert 15, PageUp 16, PageDown 17 |
| 1 | as PRO up to Backspace 13, then NumLock 14, KP/ 15, KP* 16, KP- 17 |
| 2 | as PRO up to 13 (`\` ANSI only), then KP7 14, KP8 15, KP9 16 |
| 3 | as PRO up to Enter 13, then KP4 14, KP5 15, KP6 16, KP+ 17 |
| 4 | ISO column positions (ANSI too) up to Up 13, then KP1 14, KP2 15, KP3 16 |
| 5 | LCtrl 0, LMeta 1, LAlt 2, Space 5, RAlt 9, Fn 10, RCtrl 11, Left 12, Down 13, Right 14, KP0 15, KP. 16, KPEnter 17 |

### Numpad: two different index spaces

Key map (`0x03`) uses the function index (46365-46385), per-key lighting (`0x06`) the LED index (41382ff).

| Key | Function | LED | Key | Function | LED | Key | Function | LED |
|---|---|---|---|---|---|---|---|---|
| NumLock | 0 | 1 | KP9 | 6 | 9 | KP1 | 12 | 25 |
| KP/ | 1 | 2 | KP+ | 7 | 10 | KP2 | 13 | 26 |
| KP* | 2 | 3 | KP4 | 8 | 19 | KP3 | 14 | 27 |
| KP- | 3 | 4 | KP5 | 9 | 20 | KPEnter | 15 | 28 |
| KP7 | 4 | 7 | KP6 | 10 | 21 | KP0 | 16 | 38 |
| KP8 | 5 | 8 | encoder | 11 | none | KP. | 19 | 39 |

The slider has no index in either space.

## 8. Key map (0x03)

| Offset | Value |
|---|---|
| 1 | `0x03` |
| 2, 3 | profile, layer |
| 8 + i | action type of key `i` |
| 8 + N + i | action value of key `i` |

`N` is 120 for PRO and GMMK 2 (values start at 128) and 20 for the Numpad (values start at 28).

The frame always holds the whole layer. Start from the factory table, then overwrite the changed keys. The app does
not send a partial map.

| Factory table | Line | Notes |
|---|---|---|
| PRO ANSI | 45339 | in the JSON file |
| PRO ISO | 45581 | in the JSON file |
| GMMK 2 65 | 45823 | PRO ISO table with indices 0 and 20 swapped (Esc at 20, `` ` `` at 0) |
| GMMK 2 96 | 46065 | all types are 1, even for modifiers; values follow the HID usages of section 7 |
| Numpad | 46321 | function index order; encoder type 3, value 2 |

Positions without a key hold type `0xFF`, value `0xFF`. The 96 table instead uses type 1, value `0xFF`, and the
Numpad table type 0, value 0.

### Action types

| Type | Meaning | Value |
|---|---|---|
| 1 | Key | HID keyboard usage; **0 disables the key**; `0xA0` is the Fn key |
| 2 | Modifier key (factory tables only) | `0xE0`-`0xE6` as used by the tables |
| 3 | Media or shortcut | table below |
| 5 | Macro | macro ID (section 9) |
| 7 | Launch on host | 0; the device sends event `0xF7` and the host starts the program |
| 8 | Keyboard function | app: 1 profile down, 2 profile up, 3 layer down, 4 layer up. **PRO ISO firmware: 1 profile +1, 2 profile -1, 3 layer +1, 4 layer -1** |
| 9 | Mouse function | table below |
| `0xE0` + mask | Key with modifiers | HID usage; mask 1 Ctrl, 2 Shift, 4 Alt, 8 Meta |

The app sets one modifier at a time. The PRO ISO firmware accepts added masks. Limits (FW section 6): in a
combination 0009 sends only usages up to `0x57` and 0017 up to `0x67`, so the ISO key `0x64` fails in 0009; in 0017
combinations on layer 3 also press right-hand modifiers.

| Type 3 value | Action | Value | Action |
|---|---|---|---|
| 0 | open media player | 8 | browser home |
| 1 | play/pause | 9 | browser refresh |
| 2 | mute | 11 | browser back |
| 3 | volume up | 12 | browser forward |
| 4 | volume down | 14 | browser search |
| 5 | stop | 15 | My Computer |
| 6 | previous track | 16 | calculator |
| 7 | next track | 17 | email |

Firmware: 10 is browser stop, 13 is bookmarks, 18 and up must not be sent (FW section 6). "Open Explorer" is sent as type `0xE8`, value `0x08` (Meta+E), not as type 3.

| Type 9 value | Action (value table 44619ff) |
|---|---|
| 1, 2, 3 | left, right, middle click |
| 4, 5 | back, forward |
| 6, 7 | scroll up, scroll down |

The PRO and GMMK 2 app UI does not offer mouse functions for ordinary keys (7512ff). The PRO ISO firmware supports
all seven on any key (FW section 6).

### Vendor bugs to avoid

- **Mouse functions send value 0.** The app looks up the function name directly instead of its value-table key, finds
  nothing and falls back to 0 (46605 area). Use the values above.
- **Missing usages become "disabled".** ISO `#`, ISO `\` and Fn are absent from the app's usage table, so choosing them
  as a target sends 0. Use `0x32`, `0x64` and `0xA0`.
- **Encoder changes are dropped.** Encoder bindings are filtered out for this family, so index 14 (Numpad 11) always
  keeps its factory value. The PRO ISO firmware accepts any action on index 14; rotation is fixed to volume up
  and down and cannot be remapped (FW section 5).
- **Key names do not match legends.** On PRO, index 13 is named Insert but emits PrintScreen, and index 34 is named Home but
  emits Delete. The UI component PrintScreen (ANSI and ISO) has no index, so editing it has no effect (INFERRED). On
  ANSI the UI also labels the key right of Backspace "End", which edits index 94 (the key beside Up) instead of 34, and
  the key beside Up "Delete", which has no index. The ISO UI uses Home and End, which map to 34 and 94 correctly.
- **Slash and Backslash names are misassigned**, so the app edits the wrong key (INFERRED). Use the factory tables as
  reference. PRO ANSI alt (41660ff), GMMK 2 65 ANSI and GMMK 2 96 ANSI: the two are swapped. GMMK 2 65 ISO: Backslash
  edits `/` (91), Slash edits ISO `#` (72), and `#` itself has no index. GMMK 2 96 ISO: Backslash edits `/` (91) and Slash
  has no index. On both ISO boards index 81 is unreachable from the UI.
- Both naming bugs also affect per-key lighting, which uses the same names.
- **"None" is not neutral.** Media or shortcut targets set to None are sent as type 3, value 0, which is the
  "open media player" code. Restore the factory entry instead.
- **Modifiers as targets** are sent as type 1, while the PRO factory table uses type 2. GMMK 2 96 uses type 1 throughout.
  The PRO ISO firmware treats types 1 and 2 the same (FW section 6).

## 9. Macros

### 0x05 Macro data (46828-46877)

| Offset | Value |
|---|---|
| 1 | `0x05` |
| 2 | macro ID |
| 8-255 | events, 3 bytes each |

| Event byte | Value |
|---|---|
| +0 | bit 7: 1 = press, 0 = release; bits 0-6: delay high byte |
| +1 | delay low byte |
| +2 | HID keyboard usage |

- The delay is the time in ms **until the next event**, at least 1. The last event uses 1.
- Maximum delay is `0x7FFF`. The app does not clamp, so longer delays corrupt the press bit; clamp or reject them.
- At most 82 whole events fit, but **81 is the safe maximum**: with 82 the end check reads a leftover byte (FW section 7).
  The app cuts longer macros off silently, even in mid-event; reject them instead.
- There is no event count. The list ends where the usage of the next event is 0.
- Usages: up to `0x67`, `0xE0`-`0xE7`, and `0xB0` + n for mouse button n (FW section 7).
- Events are the presses and releases of all actions, sorted by start time (44791-44816).
- Inputs missing from the app's usage table (44619ff) are sent as usage 0; reject them instead.

### 0x04 Macro repeat modes (46878-46910)

| Offset | Value |
|---|---|
| 1 | `0x04` |
| 2, 3 | profile, layer |
| 8 + 2i | 16-bit **big-endian** mode for key index `i` |

| Mode | Value |
|---|---|
| Play once | `0x0001` |
| Repeat while held | app: `0xFFFF`, **PRO ISO firmware: `0x0000`** |
| Toggle | app: `0x0000`, **PRO ISO firmware: `0xFFFF`** |

The app has the last two the wrong way round for the PRO ISO. Other values N play the macro N times (FW section 7).

### Oddities

- "Repeat while held" probably fails in the app: it writes 65535 with a signed 16-bit call, which Node rejects
  with a range error. The intended bytes are `FF FF` (INFERRED), which the firmware would treat as toggle.
- Macro IDs are assigned as "number of macros + 1" on each save (3966-3969), so IDs can collide after deletions.
  Allocate unique IDs. The PRO ISO firmware accepts 0-255, shared by all profiles and layers (FW section 7).
- `0x04` takes the profile number from the profile's stored order, all other frames from its position in the profile list. Use
  one numbering for both.
- On the Numpad the app fills the mode table by **LED index**, although key assignment uses the function index. Which one the
  firmware expects is UNKNOWN.

## Worked packets

Profile 1, layer 1. Bytes not shown are zero.

PRO ISO factory key map with Caps Lock sent as left Ctrl the way the app does it (type 1). Changed value: offset 188.
With type 2, offset 68 would be `02`.

```
  0: 07 03 01 01 00 00 00 00 01 01 01 01 01 01 01 01
 16: 01 01 01 01 01 01 03 FF FF FF FF FF 01 01 01 01
 32: 01 01 01 01 01 01 01 01 01 01 01 FF FF FF FF FF
 48: 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 FF
 64: FF FF FF FF 01 01 01 01 01 01 01 01 01 01 01 01
 80: 01 01 01 FF FF FF FF FF 02 01 01 01 01 01 01 01
 96: 01 01 01 01 02 01 01 FF FF FF FF FF 02 02 02 FF
112: FF 01 FF FF 02 01 02 FF 01 01 01 FF FF FF FF FF
128: 29 3A 3B 3C 3D 3E 3F 40 41 42 43 44 45 46 02 FF
144: FF FF FF FF 35 1E 1F 20 21 22 23 24 25 26 27 2D
160: 2E 2A 4C FF FF FF FF FF 2B 14 1A 08 15 17 1C 18
176: 0C 12 13 2F 30 31 4B FF FF FF FF FF E0 04 16 07
192: 09 0A 0B 0D 0E 0F 33 34 32 28 4E FF FF FF FF FF
208: E1 64 1D 1B 06 19 05 11 10 36 37 38 E5 52 4D FF
224: FF FF FF FF E0 E3 E2 FF FF 2C FF FF E6 A0 E4 FF
240: 50 51 4F FF FF FF FF FF 00 00 00 00 00 00 00 00
```

Macro 1 types "hi" (each key held 50 ms, 100 ms gap) and plays once on F12 (index 12). Mode table, then data; the key map
then carries type 5 at offset 20 and value 1 at offset 140:

```
  0: 07 04 01 01
 32: 00 01

  0: 07 05 01 00 00 00 00 00 80 32 0B 00 64 0B 80 32
 16: 0C 00 01 0C
```

## Verification

Second, independent pass against `index.js` 2.1.25 (static analysis only; **nothing was tested on hardware**).

- `gmmk-pro-keymap.json` was compared by script with the index maps and factory tables: all 83 ANSI and 84 ISO entries
  match in index, row/column, type, value, usage and both vendor names; the listed positions without a key, the filler value and
  the side-light indices match too. No correction was needed. LED index = key index follows from the lighting builder
  (46524-46545), which uses the same map.
- The factory tables (240 bytes each), the GMMK 2 65 table's two differences from PRO ISO, the 96 and Numpad tables and the Numpad's
  two index spaces were checked the same way.
- Layouts, action types, value tables and all worked packets were re-derived; the 256-byte key-map example matches a
  scripted reconstruction byte for byte.
- Corrected or added in this pass: the PRO and GMMK 2 naming bugs per layout, the "None" code, unknown macro
  inputs, and the profile numbering in `0x04`.

Settled later from the PRO ISO firmware 0009 and 0017, see FW: row and column reading, mouse actions, combined modifiers,
types 1 and 2, encoder press, macro end detection, macro IDs and repeat modes.

Not verified: everything still marked UNKNOWN or INFERRED, and all of this on the GMMK 2 and the Numpad.
