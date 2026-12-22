# GMMK 3 / 3 PRO and GMBK: the report ID 7 dialects

Continuation of [gmmk3-he-wireless-keyboards.md](gmmk3-he-wireless-keyboards.md). Its conventions, device table and list of dangerous commands apply here. Offset 0 = report ID everywhere. `J:` = vendor main bundle line, `N:` = native add-on address.

- **Dialect B:** GMMK 3 PRO 65/75/100 **Wireless** (non-HE)
- **Dialect C:** GMMK 3 and GMMK 3 PRO **Wired** (non-HE)
- **Dialect D:** **GMBK** 75%

None of them uses a checksum. None shows a factory-reset, save or bootloader opcode in the JavaScript. Profile and layer are 1-based (1-3).

---

## B. GMMK 3 PRO wireless

### B.1 Transport over USB (J:47590)

Feature report ID 7, 264 bytes including the ID, zero-padded. Default wait after a write 550 ms.

### B.2 Transport over the 2.4 GHz receiver (J:47626-47694, J:45307-45321)

The 264-byte report is tunnelled in four feature reports with ID 0 and 65 bytes each.

1. Build a 264-byte staging buffer: `E0 E1 E2 E3`, then the original report starting with its `07`. The staging buffer is cut at 264 bytes, so original bytes 260-263 do not fit.
2. Before **every** chunk ask whether the receiver is ready: write feature `00 F7` (65 bytes), wait 10 ms, read feature ID 0 (65 bytes). Ready = **offset 6 equals 1**. Try at most 5 times, 15 ms apart; if never ready, abort.
3. Send the chunk, then wait the command's delay.

| Chunk | Offset 0 | Offset 1 | Payload |
|---|---|---|---|
| 1 | `00` | staging byte 0 (`E0`) | offsets 1-64 = staging 0-63 |
| 2 | `00` | `00` | offsets 2-64 = staging 64-126 |
| 3 | `00` | `00` | offsets 2-64 = staging 127-189 |
| 4 | `00` | `00` | offsets 2-64 = staging 190-252 |

Only 253 staging bytes are sent, i.e. original offsets 0-248. Original offsets 249-263 are lost. No documented dialect B command has meaningful data there except a macro of more than 80 events (offset 8 + 3n).

### B.3 Bluetooth

The vendor sends **nothing** over Bluetooth: the branch is empty and its promise never completes (J:47609). Configuration over Bluetooth is not supported by the vendor app; a protocol for it is UNKNOWN. Input events still arrive.

### B.4 Commands

| Opcode | Purpose | Builder | Wait |
|---|---|---|---|
| `0x01` | select profile and layer | J:44850 | 100 / 550 ms |
| `0x02` | lighting effect | J:44894 | 100 ms |
| `0x03` | key map of one layer | J:45124 | 150 ms |
| `0x04` | macro repeat modes | J:45278 | 150 ms |
| `0x05` | macro data | J:45250 | 150 ms |
| `0x06` | per-key lighting page | J:44910 | 300 + 550 ms |
| `0x07` | properties: brightness, polling rate, latency, sleep | J:44880 | 100 / 550 ms |
| `0x14` | battery query | J:44827 | 50 ms |

**`0x01` select:** offset 2 = profile, 3 = layer.

**`0x07` properties:**

| Offset | Meaning |
|---|---|
| 2, 3 | profile, layer |
| 4 | effect ID (table in the main file, section 5.8) |
| 5 | 0 |
| 6 | 1 |
| 7 | 0 when the model has a side-light switch (all models here), else 1 |
| 8 | brightness step = brightness% x 20 / 100 (fraction cut) |
| 9 | polling rate code: 0 = 1000, 1 = 500, 2 = 250, 3 = 125 Hz |
| 10 | input latency in ms (0, 2, 8, 16) |
| 11 | sleep minutes 1-254; 255 = never |

**Trap:** the vendor fills offset 9 only when it changes the polling rate (J:47695). In every other `0x07` it is 0 = 1000 Hz, which probably resets the rate (INFERRED). Always send the wanted rate code.

**`0x02` lighting effect:**

| Offset | Meaning |
|---|---|
| 2 | effect ID |
| 8 | speed step = `20 - speed% x 20 / 100` (fraction cut); 0 = fastest |
| 9 | brightness step for wireless use (0-20); equals the wired one unless separate brightness is on |
| 10, 12 | both 1 for multicolour, else 0 |
| 15, 16, 17 | R, G, B |
| 18 | brightness step for wired use (0-20) |

There is no profile field: it applies to the profile last selected with `0x01`.

**Order for lighting, sleep and polling:** `0x01`, `0x07`, `0x02`, 100 ms each (J:47563). A vendor comment states that `0x07` acts on the last selected profile and that `0x02` must follow every `0x07`, because a lone `0x07` disturbs the lighting (J:47535-47562). The vendor breaks this rule itself in input latency (three `0x07`, one per layer, no `0x02`; J:47714). Always finish with `0x02`.

### B.5 Per-key lighting `0x06`

Offset 2, 3 = profile, layer; 4 = page 0-2; 5 = 20; offsets 8-227 = 220 bytes of the LED stream.

The stream has 5 bytes per LED index: `visibility, index, R, G, B`. Visibility `0xFF` = static, `0xFE` = breathing; an all-zero record = LED not set. One page holds 44 LEDs. Indexes: tables file, section 3; side lights 110-129, badge 109. RGB is already scaled by alpha. The encoder is skipped.

### B.6 Key map `0x03`

Offset 2, 3 = profile, layer. Offsets **8-117** = action type for key index 0-109, offsets **118-227** = action value for the same index. The whole map is replaced; start from default map C (tables file, section 4).

Action types, shared by dialects B and C:

| Type | Value | Action |
|---|---|---|
| `0x01` | HID keyboard usage | normal key; value 0 = **disabled** |
| `0x02` | usage 0xE0-0xE7 | modifier key (seen only in the default maps) |
| `0x03` | see below | multimedia, browser |
| `0x05` | macro ID | macro |
| `0x07` | 0 | launch: board sends an event, host acts |
| `0x08` | 1 profile down, 2 profile up, 3 layer down, 4 layer up | keyboard function |
| `0x09` | 1 left, 2 right, 3 middle, 4 back, 5 forward, 6 scroll up, 7 scroll down | mouse |
| `0x0B` | see encoder table | mouse movement |
| `0xE0 + mask` | HID keyboard usage | key with modifiers; mask 1 Ctrl, 2 Shift, 4 Alt, 8 Meta (combinable) |
| `0xFF` | - | unused position or the Fn key |

Type 3 values (J:44616): 0 media player, 1 play/pause, 2 mute, 3 volume up, 4 volume down, 5 stop, 6 previous, 7 next, 8 browser home, 9 refresh, 11 back, 12 forward, 14 search, 15 my computer, 16 calculator, 17 mail. "Explorer" is `E8 08` (Meta+E).

**Vendor bug, dialects B and C:** some bindings are looked up with names that are missing in the value table, so value 0 is sent. In B this hits multimedia, mouse and shortcuts except Explorer (J:45160-45203); in C it hits **mouse** only (J:46549-46640, J:44616). Use the values above.

### B.7 Rotary encoder

Three positions of the key map belong to the encoder. The vendor calls two of them "clockwise" and "counterclockwise":

| | Vendor "clockwise" | Vendor "counterclockwise" | Press |
|---|---|---|---|
| Dialect B (J:44560-44615) | index 109 | index 104 | index 108 |
| Dialect C | index 17 | index 18 | index 20 |

| Function | "clockwise" type, value | "counterclockwise" type, value |
|---|---|---|
| volume (default, no binding) | 03, 04 (down) | 03, 03 (up) |
| lighting brightness | F0, 51 | F0, 52 |
| zoom | E1, 2D | E1, 2E |
| scrub video | E1, 50 | E1, 4F |
| scroll X | 09, 09 | 09, 08 |
| scroll Y | 09, 06 | 09, 07 |
| switch application | E4, 29 | E4, 29 |
| audio device, microphone volume | 07, 0F | 07, 10 |
| mouse X | 0B, 03 | 0B, 04 |
| mouse Y | 0B, 01 | 0B, 02 |
| disabled, dialect B (J:45112) | 00, 00 | 00, 00 |
| disabled, dialect C (J:46799) | 01, 00 | 01, 00 |

Values in hex; J:44951-45123 (B), J:46641-46810 (C). Most "clockwise" entries are the *decreasing* action, so that position is probably the physically **counterclockwise** direction (INFERRED; GMBK, which has the same default entries in the same relative positions, names them the other way round, see D.2). Test on hardware. Zoom and scrub use mask 1, which is Ctrl only.

Always write the volume pair yourself. The vendor code writes it only when the encoder has no binding at all. With a "sound control" binding it leaves the raw default map in place, which in dialect B holds ordinary key types at 104 and 109 (J:45073-45123). There the raw entry at 104 is the letter A (type 1, value `04`), so the knob would type it (INFERRED).

The press action cannot be remapped in the vendor app for these dialects.

### B.8 Macros `0x04`, `0x05`

Order: one `0x04`, one `0x05` per macro, then `0x03`, 150 ms each (J:47769). A layer change also re-sends the key map `0x03` after `0x01` (J:46999); a profile change sends only `0x01` (J:47799, J:46983).

`0x04` repeat modes: offset 2, 3 = profile, layer; offset `8 + 2 x key index` = unsigned 16-bit **big-endian**: 1 = once, 0 = toggle, `0xFFFF` = while held.
Vendor bug: "while held" is written with a signed 16-bit call and value 65535, which throws an exception, so it never worked in the vendor app (J:45278).

`0x05` macro data: offset 2 = macro ID (no profile), offsets 8-255 = events of 3 bytes, at most 82:

| Byte | Meaning |
|---|---|
| 0 | bit 7 = press; bits 0-6 = high bits of the delay |
| 1 | low 8 bits of the delay |
| 2 | HID keyboard usage |

The delay is in ms, runs until the next event, minimum 1; the last event has 1. The vendor does not limit it to 15 bits: from 32768 ms on it corrupts bit 7. Over the receiver only 80 complete events arrive. Unused bytes are 0; no terminator.

### B.9 Battery and version

- `07 14` (padded), wait 50 ms. USB: read feature ID 7, 65 bytes; **offset 3** = level (J:47512, J:44831). Receiver: the answer arrives as an input event `0x80`.
- Level 255 means "on USB power" (vendor log text). Charge state is not transmitted; the vendor assumes charging while USB is connected.
- Polling: every 10 s six times, then every 30 s.
- Firmware version: no command. The vendor uses the USB `bcdDevice` field, shown as four hex digits (native code, INFERRED). On Linux read `bcdDevice` from sysfs. In B and C the app treats version `2000` as broken, shows `0001` and forces an update (J:47035-47052).

### B.10 Input events (J:47440-47504)

Type at offset 1. For Bluetooth the report starts with `06 66` and the type is at offset 2. The report ID on USB and receiver is not checked by the vendor: UNKNOWN.

| Type | Payload | Meaning |
|---|---|---|
| `0xF7` (USB), `0x02` (wireless) | offset 2 >= 0x80: column = offset 2 & 0x7F, row = offset 3 | launch key pressed |
| `0xF3` | 2 = profile, 3 = layer (1-based) | profile or layer changed on the board |
| `0x80` | 2 = battery level (Bluetooth: 3) | battery |
| `0xF8` | - | key or feature event, only logged |

The vendor applies the Bluetooth shift only to type and battery, not to the other payloads (vendor bug; add 1 yourself, INFERRED). Row/column layout: tables file, section 5.

### B.11 Init (J:47399)

Open event collections; send saved sleep time (`0x01`, `0x07`, `0x02`); start battery polling. There is **no command to read** profile, lighting or key map, so the driver must keep its own state.

### B.12 Examples

Profile 1, layer 1. Trailing zeros omitted; pad to 264 bytes.

| Action | Bytes |
|---|---|
| Select | `07 01 01 01` |
| Properties: static, 100 %, 1000 Hz, 16 ms, 7 min | `07 07 01 01 07 00 01 00 14 00 10 07` |
| Effect: static red, speed 50 %, 100 % | `07 02 07 00 00 00 00 00 0A 14 00 00 00 00 00 FF 00 00 14` |
| Per-key page 0, LED 0 static red | `07 06 01 01 00 14 00 00 FF 00 FF 00 00` |
| Macro 1: press A, 50 ms, release | `07 05 01 00 00 00 00 00 80 32 04 00 01 04` |
| Select via receiver, chunk 1 | `00 E0 E1 E2 E3 07 01 01 01` (pad to 65), then three zero chunks |
| Caps Lock (index 3) = Ctrl+C | in the `0x03` report: offset 11 = `E1`, offset 121 = `06` |

---

## C. GMMK 3 / GMMK 3 PRO wired

Handler J:60452-60808, builders J:46414-46911. The older GMMK family shares this handler with other key counts; only the GMMK 3 variant is described here.

Transport: feature report ID 7, 264 bytes. The commit report is allocated with 64 bytes and padded.

Same as dialect B except:

| Topic | Dialect C |
|---|---|
| Speed in `0x02` offset 8 | `100 - speed%` (0-100), not 20 steps |
| Brightness in `0x02` | offset 9 only; offset 18 unused |
| Order for lighting (J:60584) | `0x07` (100 ms), `0x02` (100 ms), then `0x01` as a **commit** (550 ms) |
| Polling rate | own command `0x08` |
| `0x07` offset 9 | not used, always 0 |
| Per-key `0x06` | other header, 4 pages |
| Key map `0x03` | 126 keys |
| Battery | none |

**`0x08` polling rate** (J:46427, J:60659): offset 8 = rate code (0 = 1000, 1 = 500, 2 = 250, 3 = 125 Hz), 9 = 1, 10 = 0, 11 = sleep minutes (as in `0x07`). No profile. Wait 550 ms.

**`0x07`:** same table as B.4, without offset 9. Latency is sent three times, once per layer (J:60677).

**`0x06` per-key** (J:46507, J:60708): offset 2, 3 = profile, layer; 4 = 83 (`0x53`); 5 = page 0-3; 6 = 20; offsets 8-207 = 200 bytes (40 LEDs) of the same 5-byte records. 100 ms per page, then `0x01` commit. Side lights 126-145, badge 17-19. Exception: the vendor table gives GMMK 3 65 Wired ISO side lights 68-87, which overlaps key indexes and is probably an error (J:43666).

**`0x03` key map** (J:46549): offsets **8-133** = types of index 0-125, offsets **134-259** = values. Default maps A and B in the tables file. 150 ms, no commit on GMMK 3 models (J:60730). Type and value meanings: B.6; the vendor lookup works here for multimedia, shortcuts and keyboard functions, but not for mouse bindings (see the bug note in B.6).

**Macros:** as in B.8, same vendor bug for "while held".

**Input events** (J:60470-60554): report ID **4**, type at offset 1.

| Type | Payload | Meaning |
|---|---|---|
| `0xF7` | offset 2 >= 0x80: **row** = offset 2 & 0x7F, **column** = offset 3 | launch key pressed |
| `0xF1` | 2 = profile, 3 = layer (1-based) | changed on the board |
| `0xF2`, `0xF9` | - | lighting / multicolour changed on the board |
| `0xF8` | 2 = `0x82` encoder press, `0x32` slider; 3 = value | feature event |
| `0xFA` | 2 = 1 clockwise, else counterclockwise | encoder rotation |

Row and column are swapped compared with dialect B.

**Init** (J:60453): polling rate (repeated needlessly, see section 4 of the main file), then sleep time.

**Reset** in B and C has no opcode: the vendor re-sends latency 16 ms, 1000 Hz, preset, per-key data and key map (J:47072).

Examples (profile 1, layer 1):

| Action | Bytes |
|---|---|
| 1000 Hz, sleep 7 min | `07 08 00 00 00 00 00 00 00 01 00 07` |
| Static red, speed 50 % | `07 02 07 00 00 00 00 00 32 14 00 00 00 00 00 FF 00 00` |
| Commit | `07 01 01 01` |
| Caps Lock (index 63) = Ctrl+C | in the `0x03` report: offset 71 = `E1`, offset 197 = `06` |

---

## D. GMBK 75%

Builders J:48637-49192, handler J:49194-49616. Feature report ID 7. The vendor sends 264 bytes for most commands, 9 for settings and 256 for keys; all are padded to the report length. No delays are used.

Queries: write the query, read feature ID 7 with 264 bytes at once. Set opcodes have a matching get opcode = set + `0x80`. Of the responses the vendor parses only `0x81` (J:46414; offsets 2, 3 = profile, layer) and `0x93`; that the others mirror the set layout is INFERRED.

| Opcode | Purpose | Builder |
|---|---|---|
| `0x01` / `0x81` | set / get profile and layer | offsets 2, 3 (1-based) |
| `0x02` / `0x82` | set / get lighting | see below |
| `0x03` / `0x83` | set / get key map | see below |
| `0x11` / `0x91` | set / get settings | see below |
| `0x12` / `0x92` | set / get macro | offset 2 = macro ID |
| `0x93` | get firmware version | response offsets 2, 3, 4 = major, minor, patch (J:49256) |

For `0x82` and `0x83` offsets 2, 3 = profile, layer; for `0x91` offset 2 = profile.

### D.1 Lighting `0x02`

Offset 2 = profile, 3 = layer; **layer 0 = global layer**. Then 11 blocks of 8 bytes, block 0 (offset 4) = whole board, blocks 1-10 (offset 4 + 8 x zone) = zones 1-10:

| Byte in block | Meaning |
|---|---|
| 0 | effect: 0 off, 1 single colour, 2 breathing, 3 acid, 4 wave |
| 1 | brightness 0-100 (scaled by alpha, fraction cut) |
| 2 | speed 0-100 |
| 3 | direction, always 0; other values UNKNOWN |
| 4 | colour mode: 0 multicolour, 1 single colour |
| 5-7 | R, G, B; in multicolour mode byte 5 = 8, others 0 |

- Wave (4) is not allowed in a zone; the vendor replaces it by 0. An unused zone has effect 0.
- Default block: `<effect> 64 32 00 00 08 00 00`.
- To apply a preset the vendor sends two reports (J:49291): first the global layer 0 with wave and default zones, then the current layer with the wanted effect in block 0. For "off" both carry effect 0. If zones are active with breathing or single colour, a third `0x02` report with the zone blocks follows (J:49291-49345).
- Zones are offered only together with breathing and single colour. Which physical area belongs to a zone is UNKNOWN.

### D.2 Key map `0x03`

256 bytes. Offset 2, 3 = profile, layer. Offsets 4-255 = pairs `type, value`. The tables file (section 6) gives the **byte position** *p* of each key: type at offset `4 + p`, value at `5 + p`. Start from the default map; layer 2 differs only in the pair at position 230.

Types as in B.6, with these differences:

- Modifiers are an enumeration, not a mask: `E0` Ctrl, `E1` Shift, `E2` Alt, `E3` Meta. Only one modifier per key.
- Macro: type 5, value = **macro ID - 1**, although `0x12` uses the ID itself (J:48843-48855).
- Explorer: `E3 08`.
- Type `0x0D` with values 1 and 2 occurs in the default map at positions 230 (layer 2 only) and 232 (Fn); it is probably a Fn or layer key (INFERRED).

Encoder positions: clockwise 36, counterclockwise 34, press 38. Defaults: `03 03`, `03 04`, `03 02`. Here the direction names fit the functions.

| Function (J:48954) | clockwise | counterclockwise |
|---|---|---|
| switch application | 0B, D9 | 0B, D9 |
| lighting brightness | 06, 02 | 06, 03 |
| zoom | E0, 57 | E0, 56 |
| scrub video | 03, 07 | 03, 06 |
| scroll X | 09, 0D | 09, 0C |
| scroll Y | 09, 07 | 09, 06 |
| mouse X | 09, 0B | 09, 0A |
| mouse Y | 09, 09 | 09, 08 |
| audio device | 07, 0F | 07, 10 |
| microphone volume | 00, 00 | 00, 00 (not implemented) |
| disabled (J:49105) | 01, 00 | 01, 00 |

**Vendor bugs in the position table** (J:48378-48486): all positions equal 2 x the dialect C index of the same key, except Escape (2). Three entries break this:

- Extra ISO key: 111, should be **170**. The default map holds HID usage `64` at 170.
- ISO `#` key: 43, should be **150**. The default map holds usage `32` at 150.
- Backquote is missing (position **42**, usage `35`), so the vendor app cannot remap it.

The odd values make the vendor app overwrite halves of neighbouring entries. The corrected numbers are INFERRED from the default map and the pattern.

### D.3 Settings `0x11` (J:49438)

| Offset | Meaning |
|---|---|
| 2 | profile |
| 3 | Win lock 0 / 1 |
| 4 | OS mode: 0 Windows, 1 macOS |
| 5 | polling period in ms minus 1: 0 = 1000 Hz, 1 = 500, 3 = 250, 7 = 125 |
| 6 | input latency in ms (2, 8, 16) |
| 7 | standby minutes: 0 = never, else 1-60 |
| 8 | encoder sensitivity 0-9 = `round(percent x 9 / 100)`; vendor default 0 (J:12805-12812) |

### D.4 Macro `0x12`

Offset 2 = macro ID; offsets 3-4 = repeat, unsigned 16-bit big-endian (1 once, 0 toggle, `0xFFFF` while held); from offset 5 up to 80 events of 3 bytes:

- bytes 0-1: unsigned 16-bit big-endian. Bit 15 = **release** (opposite of dialects B and C). Bits 0-14 = delay until the next event in **20 ms units**, rounded up.
- byte 2: HID keyboard usage.

The last event has delay 1. More than 80 events are cut silently, which may leave a key pressed.

### D.5 Events, init, examples

Input events are only logged by the vendor. A value at offset 3 of `0xAA` means OK, `0xEE` error (J:49190); whether this is a real acknowledgement of each write is UNKNOWN.
Init (J:49195) reads the active profile and layer with `0x81` and writes the same pair back with `0x01`. After a layer change the vendor also re-sends the key map (J:49241). If `0x93` fails, it falls back to the USB `bcdDevice` value and labels it "legacy".

| Action | Bytes (profile 1, layer 1, trailing zeros omitted) |
|---|---|
| Get version | `07 93` |
| Get profile | `07 81` |
| Static red | `07 02 01 01 01 64 32 00 01 FF 00 00` |
| 1000 Hz, 2 ms, 7 min | `07 11 01 00 00 00 02 07 00` |
| Macro 1: press A, 50 ms, release, once | `07 12 01 00 01 00 03 04 80 01 04` |
| Caps Lock (position 126) = Ctrl+C | in the `0x03` report: offset 130 = `E0`, offset 131 = `06` |

---

## Open points

- UNKNOWN: any read-back command for dialects B and C; configuration over Bluetooth for B.
- UNKNOWN: event report ID for B on USB and receiver; meaning of `0x07` offsets 5 and 6 and of default value `A2` at encoder press index 108.
- UNKNOWN: macro ID range and firmware limits for all three dialects.
- INFERRED items (encoder direction, polling-rate reset, ISO positions) need a hardware test first.

## Verification

Checked against the vendor code in a second pass: offsets, orders, waits, events and every example above. What was checked, corrected and left open is listed in section 7 of the main file. Nothing was tested on hardware.
