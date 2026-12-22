# GMMK 3 / HE / GMBK keyboards: tables

Companion to [gmmk3-he-wireless-keyboards.md](gmmk3-he-wireless-keyboards.md) and [gmmk3-he-wireless-keyboards-report7.md](gmmk3-he-wireless-keyboards-report7.md). `J:` = vendor main bundle line. Letters and digits stand for their keys; `Num..` = numpad; `Up`, `Down`, `Left`, `Right` = arrows; `BackslashLeft` = extra ISO key beside left Shift; `Hashtag` = ISO key beside Enter.

## 1. HE physical key numbers (dialect A)

Used in opcodes `0x13`, `0x1A`, event `0xD0`, and as LED slot in `0x0C` / `0x51`. Source J:5845-5984; selection by model J:6041-6050.

### 1.1 75 % ANSI (base table)

| Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | Escape | 14 | W | 25 | 4 | 37 | 6 | 49 | 8 | 60 | F9 | 72 | F11 | 84 | EncoderClick |
| 1 | Backquote | 15 | S | 26 | R | 38 | Y | 50 | I | 61 | 0 | 73 | Equal | 85 | Delete |
| 2 | Tab | 16 | Z | 27 | F | 39 | H | 51 | K | 62 | P | 74 | BracketRight | 86 | PageUp |
| 3 | CapsLock | 17 | MetaLeft | 28 | C | 40 | B | 52 | M | 63 | Semicolon | 76 | ShiftRight | 87 | PageDown |
| 4 | ShiftLeft | 18 | F2 | 30 | F4 | 42 | F6 | 53 | Fn | 64 | Period | 77 | Left | 88 | End |
| 5 | ControlLeft | 19 | 3 | 31 | 5 | 43 | 7 | 54 | F8 | 65 | EncoderDown | 78 | F12 | 89 | Right |
| 7 | 1 | 20 | E | 32 | T | 44 | U | 55 | 9 | 66 | F10 | 79 | Backspace |  |  |
| 8 | Q | 21 | D | 33 | G | 45 | J | 56 | O | 67 | Minus | 80 | Backslash |  |  |
| 9 | A | 22 | X | 34 | V | 46 | N | 57 | L | 68 | BracketLeft | 81 | Enter |  |  |
| 12 | F1 | 23 | AltLeft | 35 | Space | 47 | AltRight | 58 | Comma | 69 | Quote | 82 | Up |  |  |
| 13 | 2 | 24 | F3 | 36 | F5 | 48 | F7 | 59 | EncoderUp | 70 | Slash | 83 | Down |  |  |

### 1.2 65 % overrides

Base table, but Escape = 1, PageUp = 87, PageDown = 88. Keys that the board lacks are unused.

### 1.3 100 % overrides

Base table for all keys not listed here:

| Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 59 | Menu | 83 | Right | 88 | Num4 | 93 | Num8 | 98 | PageDown | 105 | NumMultiply | 110 | NumDivide |  |  |
| 65 | ControlRight | 84 | PrintScreen | 89 | Num1 | 94 | Num5 | 99 | Num9 | 106 | NumDecimal | 111 | NumSubtract |  |  |
| 71 | Left | 85 | Insert | 90 | ScrollLock | 95 | Num2 | 100 | Num6 | 107 | Num0 | 112 | NumAdd |  |  |
| 77 | Down | 86 | Delete | 91 | Home | 96 | Pause | 101 | Num3 | 108 | EncoderUp | 113 | NumEnter |  |  |
| 82 | Up | 87 | Num7 | 92 | End | 97 | PageUp | 104 | NumLock | 109 | EncoderDown | 255 | EncoderClick |  |  |

`EncoderClick` = 255 on the 100 % model is probably a placeholder for "not remappable" (INFERRED).

### 1.4 ISO overrides (all sizes)

BackslashLeft = 10, Hashtag = 81, Enter = 80 (J:5979).

Vendor quirk: the Backslash entry stays at 80 on ISO, the same number as Enter. An implementation must drop Backslash on ISO boards.

### 1.5 Other LED slots

128-157 = side lights (10 physical lights, 3 consecutive slots each), 158 = badge, total 168 slots.

## 2. HE 4-byte keycodes (offsets 9-12 of opcode `0x13`)

Order: type, modifier, code, extra. Values in hex. Sources: J:5660-5844, J:41339-41380.

| Action | Bytes |
|---|---|
| Key | `00 00 <HID usage> 00` |
| Key with one modifier | `00 <modifier> <HID usage> 00`; modifier `E0` Ctrl, `E1` Shift, `E2` Alt, `E3` Meta |
| Left Meta alone | `00 E3 00 00` |
| Two modifiers plus key | `00 <mod 1> <mod 2> <HID usage>` (built by code, used for the application switcher) |
| No action (unused slot) | `00 00 00 00` |
| Mouse left / right / middle | `01 00 F0 02` / `01 00 F1 00` / `01 00 F2 00` |
| Mouse back / forward | see note below: `01 00 F3 00`, `01 00 F4 00` |
| Vertical wheel, "down" / "up" | `01 00 F8 01` / `01 00 F8 FF` |
| Horizontal wheel, "left" / "right" | `01 00 F5 01` / `01 00 F5 FF` |
| Pointer X, "left" / "right" | `01 00 F6 10` / `01 00 F6 F5` |
| Pointer Y, "up" / "down" | `01 00 F7 10` / `01 00 F7 F5` |
| Media (HID consumer usage) | `03 00 <usage low> <usage high>` |
| Profile up / down | `08 00 02 00` / `08 00 01 00` |
| Layer up / down | `08 00 04 00` / `08 00 03 00` |
| Macro | `09 <repeat> <macro id> 00`; repeat 0 once, 1 toggle, 2 while held |
| Fn key | `0A 01 01 00` |
| Lighting brightness up / down | `0D 02 01 00` / `0D 02 02 00` |
| Zoom in / out | `00 E0 2E 00` / `00 E0 2D 00` (Ctrl + `=` / `-`) |
| Video forward / back | `00 E0 4F 00` / `00 E0 50 00` (Ctrl + arrow) |
| Next / previous application | `00 E2 29 00` / `00 E2 E1 29` (Alt+Esc, Alt+Shift+Esc) |

Consumer usages: media player 0183, play/pause 00CD, stop 00B7, mute 00E2, volume up 00E9, volume down 00EA, next 00B5, previous 00B6, mail 018A, calculator 0192, my computer and Explorer 0194, browser home 0223, back 0224, forward 0225, stop 0226, refresh 0227, search 0221, screen brightness up 006F, down 0070.

Notes:

- **Mouse back/forward conflict:** the key-binding path uses `F4` for "forward" and `F3` for "back"; the macro path uses the opposite. One of them is a vendor bug; UNKNOWN which.
- The direction words for wheel and pointer are the vendor's names. The last byte is a signed step (source comments: `80`-`FF` for the other direction). The step size is adjustable (INFERRED).
- The names for media and browser usages follow the HID consumer page; `0226` belongs to a vendor action with a number instead of a name (`Shortcuts_Fun_31`).

## 3. Key and LED index, dialects B and C

The same index is used for per-key LED records, key map positions and macro repeat modes. Smaller models use the same index for the same key and leave the rest empty. Both tables are **corrected**: vendor errors are listed below and were found by comparing each entry with the default key map.
"Encoder A" is the vendor's "clockwise" position, "Encoder B" its "counterclockwise" position.

### 3.1 Dialect C, wired (J:41381-43659)

| Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | Escape | 15 | ScrollLock | 30 | 9 | 44 | W | 58 | PageDown | 72 | L | 90 | B | 107 | AltLeft |
| 2 | F1 | 16 | Pause | 31 | 0 | 45 | E | 59 | Num7 | 73 | Semicolon | 91 | N | 110 | Space |
| 3 | F2 | 17 | Encoder A | 32 | Minus | 46 | R | 60 | Num8 | 74 | Quote | 92 | M | 115 | AltRight |
| 4 | F3 | 18 | Encoder B | 33 | Equal | 47 | T | 61 | Num9 | 75 | Hashtag | 93 | Comma | 116 | Fn |
| 5 | F4 | 20 | Encoder press | 34 | Backspace | 48 | Y | 62 | NumAdd | 76 | Enter | 94 | Period | 117 | Menu |
| 6 | F5 | 21 | Backquote | 35 | Insert | 49 | U | 63 | CapsLock | 80 | Num4 | 95 | Slash | 118 | ControlRight |
| 7 | F6 | 22 | 1 | 36 | Home | 50 | I | 64 | A | 81 | Num5 | 97 | ShiftRight | 119 | Left |
| 8 | F7 | 23 | 2 | 37 | PageUp | 51 | O | 65 | S | 82 | Num6 | 99 | Up | 120 | Down |
| 9 | F8 | 24 | 3 | 38 | NumLock | 52 | P | 66 | D | 84 | ShiftLeft | 101 | Num1 | 121 | Right |
| 10 | F9 | 25 | 4 | 39 | NumDivide | 53 | BracketLeft | 67 | F | 85 | BackslashLeft | 102 | Num2 | 122 | Num0 |
| 11 | F10 | 26 | 5 | 40 | NumMultiply | 54 | BracketRight | 68 | G | 86 | Z | 103 | Num3 | 124 | NumDecimal |
| 12 | F11 | 27 | 6 | 41 | NumSubtract | 55 | Backslash | 69 | H | 87 | X | 104 | NumEnter |  |  |
| 13 | F12 | 28 | 7 | 42 | Tab | 56 | Delete | 70 | J | 88 | C | 105 | ControlLeft |  |  |
| 14 | PrintScreen | 29 | 8 | 43 | Q | 57 | End | 71 | K | 89 | V | 106 | MetaLeft |  |  |

Side lights 126-145, badge 17-19 (LED use only; the same numbers are encoder positions in the key map).
Index 85 is the extra ISO key, 75 the ISO `#` key.

Vendor errors, do not copy:

| Model | Vendor entry | Correct (INFERRED) |
|---|---|---|
| 3 PRO 75 and 65 Wired ANSI | Backslash = 72, the index of L | 55 |
| 3 PRO 100 Wired ISO | MetaLeft = 117, the index of Menu | 106 |
| 3 PRO 65 / GMMK 3 65 Wired ISO | extra ISO key and `#` missing | 85, 75 |
| 3 PRO 100 / GMMK 3 100 Wired ISO | `#` missing; GMMK 3 100 also lacks the extra ISO key | 75, 85 |
| 3 PRO wired ANSI models | encoder LED/press index 17 | 20 (press) |

### 3.2 Dialect B, wireless (J:41381-43659)

On the 65 % model Escape is index **1** and index 0 is unused; on 75 % and 100 % Escape is 0 and Backquote is 1.

| Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key | Index | Key |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | Escape | 14 | MetaLeft | 28 | F | 42 | U | 56 | P | 70 | F12 | 84 | Right | 98 | Num3 |
| 1 | Backquote | 15 | F3 | 29 | C | 43 | J | 57 | Semicolon | 71 | Backspace | 85 | PageUp | 99 | NumEnter |
| 2 | Tab | 16 | 3 | 30 | F6 | 44 | N | 58 | Period | 72 | Backslash | 86 | PageDown | 100 | NumMultiply |
| 3 | CapsLock | 17 | E | 31 | 6 | 45 | F9 | 59 | Fn | 73 | Enter | 87 | Num4 | 101 | Num9 |
| 4 | ShiftLeft | 18 | Z | 32 | Y | 46 | 9 | 60 | Minus | 74 | Left | 88 | Num1 | 102 | NumSubtract |
| 5 | F1 | 19 | AltLeft | 33 | G | 47 | I | 61 | BracketLeft | 75 | PrintScreen | 89 | Num0 | 103 | NumAdd |
| 6 | 1 | 20 | F4 | 34 | V | 48 | K | 62 | Quote | 76 | Insert | 90 | NumLock | 104 | Encoder B |
| 7 | Q | 21 | 4 | 35 | F7 | 49 | M | 63 | Slash | 77 | Delete | 91 | Num7 | 107 | BackslashLeft |
| 8 | A | 22 | R | 36 | 7 | 50 | 0 | 64 | Menu | 78 | Up | 92 | Num5 | 108 | Encoder press |
| 9 | ControlLeft | 23 | D | 37 | H | 51 | O | 65 | F11 | 79 | Down | 93 | Num2 | 109 | Encoder A |
| 10 | F2 | 24 | X | 38 | B | 52 | L | 66 | Equal | 80 | Pause | 94 | NumDecimal |  |  |
| 11 | 2 | 25 | F5 | 39 | Space | 53 | Comma | 67 | BracketRight | 81 | ScrollLock | 95 | NumDivide |  |  |
| 12 | W | 26 | 5 | 40 | F8 | 54 | AltRight | 68 | ShiftRight | 82 | Home | 96 | Num8 |  |  |
| 13 | S | 27 | T | 41 | 8 | 55 | F10 | 69 | ControlRight | 83 | End | 97 | Num6 |  |  |

Side lights 110-129, badge 109 (LED use only). Index 72 is Backslash on ANSI and `#` on ISO. Index 107 is the extra ISO key.

Vendor errors, do not copy:

| Model | Vendor entry | Correct (INFERRED) |
|---|---|---|
| 100 Wireless ANSI and ISO | MetaLeft = 64; Menu missing | MetaLeft 14, Menu 64 |
| 75 Wireless ISO | CapsLock = 107, Num7 = 72, Home = 82, Delete missing | CapsLock 3, `#` 72, extra ISO key 107, Delete 77 |
| 100 Wireless ISO | `#` missing | 72 |

## 4. Default key maps, dialects B and C

Row label = first index of the row, 16 entries per row, hex. The first block is the type array, the second the value array.

### 4.1 Map A (dialect C; J:43770)

For all wired GMMK 3 and GMMK 3 PRO models except GMMK 3 PRO 100 Wired ANSI.

Types:

```text
  0: 01 FF 01 01 01 01 01 01 01 01 01 01 01 01 01 01
 16: 01 03 03 FF 03 01 01 01 01 01 01 01 01 01 01 01
 32: 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01
 48: 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01
 64: 01 01 01 01 01 01 01 01 01 01 01 01 01 FF FF FF
 80: 01 01 01 FF 02 01 01 01 01 01 01 01 01 01 01 01
 96: FF 02 FF 01 FF 01 01 01 01 02 02 02 FF FF 01 FF
112: FF FF FF 02 01 01 02 01 01 01 01 FF 01 FF
```

Values:

```text
  0: 29 FF 3A 3B 3C 3D 3E 3F 40 41 42 43 44 45 46 47
 16: 48 04 03 FF 02 35 1E 1F 20 21 22 23 24 25 26 27
 32: 2D 2E 2A 49 4A 4B 53 54 55 56 2B 14 1A 08 15 17
 48: 1C 18 0C 12 13 2F 30 31 4C 4D 4E 5F 60 61 57 39
 64: 04 16 07 09 0A 0B 0D 0E 0F 33 34 32 28 FF FF FF
 80: 5C 5D 5E FF E1 64 1D 1B 06 19 05 11 10 36 37 38
 96: FF E5 FF 52 5B 59 5A 5B 58 E0 E3 E2 FF FF 2C FF
112: FF FF FF E6 A0 65 E4 50 51 4F 62 FF 63 FF
```

### 4.2 Map B (J:44028)

For GMMK 3 PRO 100 Wired ANSI. Same as map A, but index 17 and 18 are `FF` / `FF`. The rotary code then overwrites both, so the difference has no effect.

### 4.3 Map C (dialect B; J:44286)

For all six wireless models.

Types:

```text
  0: 01 01 01 01 02 01 01 01 01 02 01 01 01 01 02 01
 16: 01 01 01 02 01 01 01 01 01 01 01 01 01 01 01 01
 32: 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01
 48: 01 01 01 01 01 01 02 01 01 01 01 FF 01 01 01 01
 64: 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01
 80: 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01
 96: 01 01 01 01 01 01 01 01 01 01 01 01 03 01
```

Values:

```text
  0: 29 29 2B 39 E1 3A 1E 14 04 E0 3B 1F 1A 16 E3 3C
 16: 20 08 1D E2 3D 21 15 07 1B 3E 22 17 09 06 3F 23
 32: 1C 0A 19 40 24 0B 05 2C 41 25 18 0D 11 42 26 0C
 48: 0E 10 27 12 0F 36 E6 43 13 33 37 FE 2D 2F 34 38
 64: 65 44 2E 30 E5 E4 45 2A 31 28 50 46 49 4C 52 51
 80: 48 47 4A 4D 4F 4B 4E 5C 59 62 53 5F 5D 5A 63 54
 96: 60 5E 5B 58 55 61 56 57 04 00 00 00 A2 03
```

**Traps in map C:**

- Index 1 defaults to usage `29` (Escape). That fits only the 65 % model. On 75 % and 100 % index 1 is Backquote, so sending the map unchanged turns that key into Escape (INFERRED). Use `35` there.
- Index 107 (extra ISO key) defaults to type 1, value 0, which means disabled. Use `64` on ISO boards. Index 72 holds `31`; for ISO `#` usage `32` is the regular HID code.
- Index 104 and 109 have type 1 in the raw map; the rotary code replaces them with type 3.
- Index 108 (encoder press) is `03 A2`. The meaning of `A2` is UNKNOWN; keep it unchanged.

## 5. Row and column of "launch" key events, dialects B and C

The vendor turns (row, column) into a key with the lists below; both count from 0 (J:7563, J:7864, J:8009, J:8155, J:8301, J:8447).

100 % ANSI:

| Row | Columns 0, 1, 2, ... |
|---|---|
| 0 | Esc F1-F12 PrintScreen ScrollLock Pause Badge Encoder |
| 1 | Backquote 1-9 0 Minus Equal Backspace Insert Home PageUp NumLock Num/ Num* Num- |
| 2 | Tab Q W E R T Y U I O P [ ] Backslash Delete End PageDown Num7 Num8 Num9 Num+ |
| 3 | CapsLock A S D F G H J K L Semicolon Quote Enter Num4 Num5 Num6 |
| 4 | LShift Z X C V B N M Comma Slash RShift Up Num1 Num2 Num3 NumEnter |
| 5 | LCtrl LMeta LAlt Space RAlt Fn RCtrl Menu Left Down Right Num0 Num. |

75 % ANSI:

| Row | Columns 0, 1, 2, ... |
|---|---|
| 0 | Esc F1-F12 Badge Encoder |
| 1 | Backquote 1-9 0 Minus Equal Backspace Delete |
| 2 | Tab Q W E R T Y U I O P [ ] Backslash PageUp |
| 3 | CapsLock A S D F G H J K L Semicolon Quote Enter PageDown |
| 4 | LShift Z X C V B N M Comma Slash RShift Up End |
| 5 | LCtrl LMeta LAlt Space RAlt Fn Left Down Right |

65 % ANSI: rows 1-5 of the 75 % list moved up by one (row 0 starts with Esc instead of Backquote and ends with Encoder instead of Delete); row 1 ends with Badge, row 2 with PageUp, row 3 with PageDown.

ISO variants: Enter takes the place of Backslash, `#` takes the place of Enter, and Backslash (the extra ISO key) is inserted after LShift.

**The Period key is missing in every list.** If the firmware counts real keys, all columns right of Comma are off by one in the vendor app (INFERRED). Verify the numbering on hardware before using this table.

## 6. GMBK byte positions (dialect D)

Position *p* = **2 x the dialect C index** of the same key (section 3.1); in the `0x03` report the type is at offset `4 + p`, the value at `5 + p`. Exceptions:

| Key | *p* |
|---|---|
| Escape | 2 |
| Encoder clockwise / counterclockwise / press | 36 / 34 / 38 |

Default map (J:47854): every key has type 1 and its normal HID usage. Exceptions in hex:

| Position | Type, value | Note |
|---|---|---|
| 34, 36, 38 | 03 04, 03 03, 03 02 | encoder: volume down, volume up, mute |
| 168, 194, 210, 212, 214, 236 | 02 + E1, E5, E0, E3, E2, E4 | modifiers |
| 200 | FF 5B | unused |
| 230 (right Alt) | layers 1 and 3: 02 C3; layer 2: 0D 02 | meaning of C3 UNKNOWN |
| 232 (Fn) | 0D 01 | |
| all other gaps | FF FF | unused |

Layer 2 uses its own default map (J:48116), which differs from the first only at position 230.

## 7. Verification

Sections 1, 3, 4 and 6 were recomputed from the vendor tables by script; the vendor errors listed in section 3 were reproduced that way. Section 2 and the lists in section 5 were compared entry by entry. The values marked "correct (INFERRED)" follow from the default key maps, not from hardware. Nothing was tested on a keyboard.
