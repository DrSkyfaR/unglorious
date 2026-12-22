# GMMK PRO, GMMK 2 and GMMK Numpad: HID protocol

Status: derived by static analysis of the vendor app 2.1.25. What has been tested on a keyboard is in
[hardware-tests.md](hardware-tests.md).

What the **GMMK PRO ISO firmware** does with these frames is in [gmmk-pro-firmware-behaviour.md](gmmk-pro-firmware-behaviour.md),
short **FW** below. It was read from versions 0009 and 0017. Where the two files differ, FW is right for that
board; for the other devices and for firmware 0007 it is only a strong hint.

This file covers devices, transport, lighting, performance and events. Sections 7-9 (key matrix, remapping, macros)
are in [gmmk-pro-gmmk2-keymap.md](gmmk-pro-gmmk2-keymap.md). Section numbers run across both files.

Conventions:

- **Offset 0 is always the report ID**, exactly as the buffer is passed to Linux hidraw
  (`HIDIOCSFEATURE`, `write()`).
- Numbers written `0x..` or in packet dumps are hexadecimal, all others decimal.
- "Line N" is a line of the vendor's main-process `index.js`. "UI line N" is a line of the renderer bundle.
- UNKNOWN = not established from the code. INFERRED = deduced, not stated by the code.
- "App" = the vendor application.

## 1. Devices

All USB devices use vendor ID `0x320F`. The set (write) collection is usage page `0xFF01`, usage `0x01`;
the get (event) collection is usage page `0xFF00`, usage `0xFF00`.

| Device | USB PID | Bootloader PID | Definition (line) | Default key table | Per-key pages |
|---|---|---|---|---|---|
| GMMK PRO ANSI | `0x5044` | `0xB007` | 11170 | PRO ANSI | 3 |
| GMMK PRO ISO | `0x5046` | `0xB009` | 11254 | PRO ISO | 3 |
| GMMK PRO ANSI (alt) | `0x5092` | `0xB00F` | 20369 | PRO ANSI | 3 |
| GMMK PRO ISO (alt) | `0x5093` | `0xB010` | 20445 | PRO ISO | 3 |
| GMMK 2 65 ANSI | `0x5045` | `0xB008` | 11686 | V2 65 | 4 |
| GMMK 2 65 ISO | `0x504A` | `0xB00A` | 11772 | V2 65 | 4 |
| GMMK 2 96 ANSI | `0x504B` | `0xB00B` | 11859 | V2 96 | 4 |
| GMMK 2 96 ISO | `0x505A` | `0xB00C` | 11946 | V2 96 | 4 |
| GMMK Numpad | `0x5088` | `0xB00D` (device DB only) | 7784 | Numpad | 3 |

The Numpad also has a Bluetooth entry, `0x093A:0x2860`, with both set and get on `0xFF01`/`0x01` (7784ff).
The device DB lists the Numpad's USB set usage page as `0xFF02`; the JS definition, which the handlers use,
says `0xFF01`. Which one the hardware exposes is UNKNOWN, so check the report descriptor.

Capabilities common to the family:

- 3 profiles (2213-2214), each with 3 layers.
- 19 lighting effects, per-key lighting and side lights.
- Key remapping and on-board macros.
- Polling rate and input latency.
- No standby timer: no device of this family sets the `hasStandbyMode` feature.
- Battery flag: Numpad only, and no battery query exists for it (section 10).

App defaults: brightness 100, speed 50, 1000 Hz, input latency 16 ms (e.g. 11157-11245).

Handler selection is at 72506 and 72528ff. PRO and GMMK 2 use the class at 60452; the Numpad uses a
subclass at 63705 with different lighting frames. Wired GMMK 3 boards share the class at 60452 but use other
key counts and tables, so do not apply this document's tables to them.

### Interfaces on the GMMK PRO ISO

These descriptor facts were supplied with the task, not read from the app:

| Interface | Usage page / usage | Reports |
|---|---|---|
| 1 | `0xFF00` | input ID 4 (8 data bytes) and output ID 4 (8 data bytes) |
| 2 | `0xFF01` / `0x01` | feature ID 7 (255 data bytes) |

Select the hidraw node by report descriptor, not by interface number.

## 2. Transport

- Every command is a **feature report with ID 7**, 256 bytes in total: ID plus 255 data bytes, zero-padded.
- The family never uses output reports.
- There is no checksum and no sequence number, and the vendor app uses neither acknowledgement nor read-back.
  The PRO ISO firmware has both: input report `04 F8 cmd AA` after each frame, and read commands `0x81`-`0x88`
  (FW sections 1 and 2).
- The app's send function is at 60607-60627. It forces offset 0 to 7, sends, then waits. A failed send is only
  logged; there is no retry.

| Frame | Wait after sending |
|---|---|
| properties `0x07`, effect `0x02`, per-key page `0x06`, when setting lighting | 100 ms |
| key map `0x03`, macro modes `0x04`, macro data `0x05` | 150 ms |
| commit `0x01`, polling `0x08`, properties `0x07` when setting latency | 550 ms (default) |

Shorter waits are not safe: a frame that arrives during a flash erase can replace the previous one or damage
what is being stored (FW section 1). Use the vendor's values or longer ones.

### Native layer (`hiddevice-6b262a24.node`)

Function addresses are from decompilation of the shipped add-on. It wraps a statically linked hidapi.

| JS call | Address | Behaviour |
|---|---|---|
| `SetFeatureReport(dev, id, len, buf)` | `0x180021b80` | Copies `len` bytes, then **overwrites byte 0 with the ID**. The ID is not prepended. Short buffers are zero-padded to the device's feature report length. Returns `len` on success and -1 on failure. |
| `GetFeatureReport(dev, id, len)` | `0x180022620` | Reads with `len` including the ID, then **drops the ID**: JS index n is offset n+1. |
| `SetHidWrite(dev, id, len, buf)` | `0x1800207f0` | Same overwrite of byte 0, sent as an output report, padded, 1000 ms timeout. Not used here. |
| `ExecuteHIDRead(dev, len, timeout)` | `0x180023010` | Blocking input read with timeout; the data keeps its report ID. Not used here. |
| `GetFWVersion(dev)` | `0x180023fd0` | **Sends nothing.** Returns the USB `bcdDevice` value cached when the device was opened. |
| device data callback | `0x18001e070` | Background input reader; the data keeps its report ID. |

`SetFeatureReport` counts failures per opened device and refuses to send once **4 failures in total** have occurred.
A successful send does not reset the counter; only the add-on's `ClearErrorCount` export (`0x180020fc0`) does, and the
app never calls it. Vendor oddity: do not copy it.

The app passes 264-byte buffers (64 for the commit), although the device report is 256 bytes. No meaningful
field lies beyond offset 255. On Linux always send exactly 256 bytes: the PRO ISO firmware ignores every
other length (FW section 1).

## 3. Command overview

| Offset 1 | Command | Profile/layer in frame | Builder (line) |
|---|---|---|---|
| `0x01` | Select and commit profile + layer | yes | 46448 |
| `0x02` | LED effect parameters | PRO/GMMK 2 no, Numpad yes | 46492, Numpad 63519 |
| `0x03` | Key map | yes | 46549, Numpad 63580 |
| `0x04` | Macro repeat modes | yes | 46878 |
| `0x05` | Macro data | no (macro ID) | 46852 |
| `0x06` | Per-key lighting page | yes | 46507, Numpad 63538 |
| `0x07` | Properties: effect, brightness, latency | yes | 46477, Numpad 63505 |
| `0x08` | Polling rate | no | 46427 |

Common fields: profile is 1-3 and layer is 1-3 on the wire (the app uses 0-2 internally).
Offsets not listed in a layout are zero.

### 0x01 Select / commit

| Offset | Value |
|---|---|
| 0 | `0x07` |
| 1 | `0x01` |
| 2 | profile 1-3 |
| 3 | layer 1-3 |

The app sends it to switch profile or layer and as the last frame after lighting changes. It stores the active
slot and saves the effect again, about four sector erases. The other frames store their data themselves (FW
section 3). **Offset 2 = `0xFF` is a factory reset. Never send it.**

### 0x07 Properties (PRO, GMMK 2)

| Offset | Value |
|---|---|
| 1 | `0x07` |
| 2, 3 | profile, layer |
| 4 | effect ID (section 5) |
| 5 | 0. Firmware: Win lock, 1 = Meta keys off |
| 6 | 1. Firmware: 1 = draw the per-key colours over the effect |
| 7 | side-light switch in the app: 0 for every device in this family; the code writes 1 for devices without the feature. Firmware: Caps Lock indicator on the side lights, 0 = on |
| 8 | brightness, 0-20 |
| 9 | 0. Firmware 0017 only: light zones, 0 all, 1 side lights off, 2 only side lights |
| 10 | input latency in ms; the UI offers 2, 8 and 16 (UI 17429ff). Firmware 0009 ignores it, 0017 uses it |
| 11 | sleep timer, only on devices with standby support; leave 0 here |

Brightness is `trunc(percent * 20 / 100)`: the app stores the fraction into a byte, which truncates it.

### 0x02 LED effect (PRO, GMMK 2)

| Offset | Value |
|---|---|
| 1 | `0x02` |
| 2 | effect ID |
| 8 | `100 - speed`, speed 0-100 (UI slider 1-100, UI 66192), so **0 is fastest** |
| 9 | brightness 0-20, as above |
| 10 | 1 if multicolour, else 0 |
| 12 | 1 if multicolour, else 0 |
| 15, 16, 17 | R, G, B of the first colour, always written |

There is no profile or layer field. The firmware uses the slot of the last frame that had one, but not of
`0x01`. Offsets 9 and 12 have no effect, and offset 11 is the run direction in 0017. The firmware's own keys use
only 1-20 at offset 8 (FW section 4.2).

### 0x08 Polling rate

| Offset | Value |
|---|---|
| 1 | `0x08` |
| 8 | 0 = 1000 Hz, 1 = 500 Hz, 2 = 250 Hz, 3 = 125 Hz (47264-47283) |
| 9 | 1. Firmware: 1 = **report every key press** as event `0xF8`; send 0 |
| 10 | 0. Firmware: any other value stops the lights |
| 11 | sleep timer on standby-capable devices only; leave 0 here (60659-60676) |

There is no profile or layer field. The app maps any other rate to code 0. **The PRO ISO firmware stores the
rate but never uses it**; the interval is always 1 ms (FW section 4.6).

## 4. Sequences

| Operation | Frames | Source |
|---|---|---|
| Set effect, colour, speed or brightness (PRO, GMMK 2) | `0x07`, `0x02`, `0x01` | 60584-60606 |
| Set effect (Numpad) | `0x02`, `0x07`, `0x01` | 63807-63844 |
| Per-key lighting | all `0x06` pages, then `0x01` | 60708-60729 |
| Key map without macros (PRO) | `0x03`, `0x01`, `0x01` | 60730-60775 |
| Key map without macros (GMMK 2) | `0x03` only | same |
| Key map without macros (Numpad) | `0x03`, `0x01` | 63867-63901 |
| Key map with macros | `0x04`, one `0x05` per macro used, then as above | same |
| Input latency | `0x07` for layers 1, 2, 3 of the current profile; no commit | 60677-60692 |
| Performance page | polling rate, then input latency | 46963 |
| Switch profile | `0x01` | 46983-46998 |
| Switch layer | `0x01`, then the new layer's full key map sequence | 46999-47010 |

**Latency side effect:** the latency frame also carries effect ID and brightness, so the app repeats the
current ones. An implementation must keep that state or read it with `0x87` (FW section 2).

**Initialisation** (60453-60469): start the event reader on the get collection, then send one polling-rate
frame per configured connection entry (two for a PRO, since the bootloader entry counts). The init loop does not await
these sends, so they go out back to back without the 550 ms wait. The app does not query
the active profile and does not push lighting. An implementation can skip the polling frame (INFERRED).

**Reset to defaults** (47072-47105) is software-only: it re-sends latency 16, 1000 Hz, the default effect,
per-key lighting and key map for the current profile and layer. No factory-reset command is used.

## 5. Lighting effects

IDs are from the table at 46456-46476 (Numpad: identical table at 63484).

| ID | Effect | ID | Effect | ID | Effect |
|---|---|---|---|---|---|
| 0 | LED off | 7 | Normally On (static) | 13 | Rainbow (*) |
| 1 | Glorious Mode (*) | 8 | Ripple Graff | 14 | Heartbeat Sensor (*) |
| 2 | Wave 1 | 9 | Pass Without Trace | 15 | Digital Times |
| 3 | Wave 2 | 10 | Fast Run Without Trace | 16 | Kamehemeha |
| 4 | Spiraling Wave | 11 | Matrix 2 | 17 | Pingpong |
| 5 | Acid Mode (*) | 12 | Matrix 3 | 18 | Surmount |
| 6 | Breathing | | | | |

(*) The app disables colour selection for these and for LED off (6594ff).

The preset list also has a `valueToSendToDevice` field with different numbers (6545ff). This family does not
send it; ignore it.

## 6. Per-key lighting (0x06)

| Offset | PRO, GMMK 2 | Numpad |
|---|---|---|
| 1 | `0x06` | same |
| 2, 3 | profile, layer | same |
| 4 | `0x53` (83) for all PRO and GMMK 2 models | `0x2A` (42) |
| 5 | page index, from 0 | same |
| 6 | `0x14` (20) | same |
| 7 | 0 | same |
| 8-207 | 40 records of 5 bytes | same |

Firmware: offset 4 is not read. **Offset 6 is the brightness of the per-key colours, 0-20**, saved with page 2.
Send the pages in the order 0, 1, 2, because only page 0 erases the old data (FW section 4.4).

Record for LED index `i`: page = `i div 40`, offset = `8 + 5 * (i mod 40)`.

| Byte | Meaning |
|---|---|
| +0 | `0xFF` steady, `0xFE` breathing, `0x00` not set |
| +1 | LED index `i` |
| +2, +3, +4 | R, G, B |

- Unset LEDs are all-zero records; the app sends every page every time.
- A record has no brightness field. The app scales the colour first: `round(component * alpha / 100)` with alpha
  0-100 (2562-2571).
- The UI presents per-key colours as an overlay on a base effect. Every effect shows them, also LED off, if
  offset 6 of `0x07` is 1 (FW section 9).

### LED indices

For PRO and GMMK 2, a key's LED index equals its key-map index (section 7). Side lights (43660-43663):

| Device | Side-light LED indices |
|---|---|
| PRO | 15-18, 35-38, 55-58, 75-78 |
| GMMK 2 65 | 15-19, 35-39, 55-59, 75-79 |
| GMMK 2 96 | 120-139 |
| Numpad | 0, 5, 6, 11, 12, 17, 18, 23, 24, 29, 30, 35, 36, 41 |

The app always colours all side lights together. Which index is left or right is UNKNOWN.
The PRO encoder (index 14) is marked as having no light.

## 7-9. Key matrix, key map, macros

See [gmmk-pro-gmmk2-keymap.md](gmmk-pro-gmmk2-keymap.md) for the key indices, commands `0x03`, `0x04` and `0x05`, and
their worked packets.

## 10. Firmware version and battery

- **Firmware version** (47035-47052): no HID command. It is the USB `bcdDevice` value, shown as four hex digits
  (`0x0107` becomes `0107`). On Linux read `bcdDevice` from sysfs. The app parses the digits as decimal, so a version with
  a digit A-F would be shown wrongly.
- Version `2000` is treated as "update required" and displayed as `0001`.
- **Battery**: no query exists in the PRO, GMMK 2 or Numpad handlers. A Numpad battery protocol is UNKNOWN.
- **Reading settings back**: not implemented by the app for this family, but possible on the PRO ISO with
  firmware 0009 and 0017 (FW section 2).

## 11. Device events

Input report ID 4 on the `0xFF00` collection (60470-60554).

| Offset 1 | Event | Data |
|---|---|---|
| `0xF1` | profile/layer selected | [2] = profile 1-3, [3] = layer 1-3, [4]-[7] settings, [8] = 1 by the host, 2 on the keyboard |
| `0xF2` | lighting changed | not evaluated by the app. [2] profile, [3] layer, [4] effect, [5] speed value, [6] brightness 0-20 |
| `0xF7` | launch key (action type 7) | [2] bit 7 = pressed, bits 0-6 = row; [3] = column |
| `0xF8` | app: control changed, [2] = 50 slider or 130 encoder press; [3] = value | **PRO ISO: [3] = `0xAA` acknowledges command [2]**; otherwise a key press (`0x80`+row, column) |
| `0xF9` | app: multicolour toggled | not evaluated. PRO ISO: colour changed, [2] effect, [3] colour index, [4]-[6] RGB |
| `0xFA` | app: encoder rotated, [2] = 1 clockwise, anything else counter-clockwise | **PRO ISO: direction changed, [2] effect, [3] direction, 0017 only.** The encoder sends no event |

The PRO ISO meanings are from FW section 8. The app shares its handler with other keyboards, so its
reading of `0xF8` and `0xFA` may still be right for the GMMK 2 and the Numpad (INFERRED).

- The app ignores `0xF1` while it is itself switching profiles or resetting. Do the same to avoid loops.
- `0xF2` means stored lighting state is stale. It carries effect, speed and brightness; the rest needs `0x87`.
- **Vendor bug:** for `0xF7` the app indexes a visual key list that omits the full stop key and has no gaps, so many keys
  resolve wrongly. The GMMK 2 65 list also has no function row, so there every row is off by one (INFERRED). Use `20 * row + col` with section 7 instead (INFERRED; an older, disabled Numpad routine at
  63705ff computes exactly that).

## 12. Numpad differences

Frame order is in section 4, index spaces in section 7.

**0x02** (63519-63537): profile at 2, layer at 3, effect at 4, `trunc(20 - speed * 19 / 100)` at 8 (range 1-20), 0 at 9,
multicolour flag at 10, 1 at 12 only for Rainbow, RGB at 15-17.

**0x07** (63505-63518): as PRO, except that offset 10 is always 8 and offset 13 repeats the brightness. The
input-latency sequence still uses the PRO layout (46435).

**Bluetooth:** the app shifts all fields of `0x02` and `0x07` by one, so offset 0 is 7, offset 1 is 0 and the
command is at offset 2. The commit, per-key and key-map frames are **not** shifted. Whether that works is UNKNOWN; treat Bluetooth
as unsupported until it is tested.

## 13. Comparison with Open-Glorious-Core

Reference: the MIT-licensed `backend.py`, which supports only `320F:5044` and only preset lighting.

**Agreements:** feature report 7 with 256 bytes; collection `0xFF01`/`0x01`; sequence `0x07`, `0x02`, `0x01`; all
offsets of those frames; inverted speed; brightness 0-20; effect IDs 0-18; latency 16 at offset 10.

| Topic | Vendor app | Reference |
|---|---|---|
| Brightness | truncates | rounds |
| Delay between frames | 100 / 100 / 550 ms | none |
| Multicolour flag | user setting | on for all effects except 0, 6 and 7 |
| Active profile | tracked by the app and event `0xF1` | asks with command `0x81` |

**Command `0x81`** ("get profile and layer"): the vendor uses it only for the unrelated GMBK family (48684ff), where the
answer holds profile at offset 2 and layer at offset 3 (46414-46426). The reference sends it to the PRO and tries
offsets (1,2), then (2,3), then (8,9). A match proves little: the request already carries the assumed profile and
layer at offsets 2 and 3, so a device that merely returns the last written buffer would "confirm" them; and if offset 1
of an answer were 1-3, the first guess would misread it. A hardware test must change the profile on the keyboard first
and compare offsets 8 and 9.

**Settled for the PRO ISO, firmware 0009 and 0017:** `0x81` returns the active profile and layer at offsets 8 and 9;
offsets 2 and 3 only repeat the request. Always send a valid slot there, not zero, because `0x02` uses it
afterwards (FW section 2). Whether 0007 answers is UNKNOWN.

## 14. Dangerous operations

No bootloader, erase, flash or factory-reset HID command appears in this family's handler of the app. The PRO ISO
firmware has them (FW section 10): **`0x30`** erases all stored data and enters the bootloader, **`0x01` with offset 2 =
`0xFF`** is a factory reset, and **`0x09`** destroys data of another slot in 0017. An implementation should:

1. **Allow only** commands `0x01`-`0x08` at offset 1, and `0x81`-`0x88` for reading. Reject everything else.
2. **Never open** a device `0x320F` with a PID in `0xB007`-`0xB010`: it is in bootloader mode. This family uses all of
   these except `0xB00E`, whose owner is UNKNOWN here.
3. Treat `bcdDevice` `0x2000` as a recovery state and send no settings (INFERRED from the forced update).
4. Range-check profile, layer, page, effect and rate codes. The firmware does not check them, except in `0x01`, and
   wrong values erase or overwrite other data (FW section 4).
5. Limit write frequency. **Every write command except `0x06` page 1 erases a fixed flash sector at once**, without
   wear levelling (FW section 3). Do not use these commands for animations or live previews.

## 15. Worked packets

Computed from the layouts above. Every packet is 256 bytes; bytes not shown are zero. All use profile 1, layer 1.

Static orange (`FF8000`), brightness 100 %, speed 50, latency 16 ms. Send in this order:

```
07 07 01 01 07 00 01 00 14 00 10                          (wait 100 ms)
07 02 07 00 00 00 00 00 32 14 00 00 00 00 00 FF 80 00     (wait 100 ms)
07 01 01 01                                               (wait 550 ms)
```

Effect frame for Wave 1, multicolour, speed 80, brightness 50 %, stored colour red:

```
07 02 02 00 00 00 00 00 14 0A 01 00 01 00 00 FF
```

Polling rate 1000 Hz and 125 Hz, as the vendor app sends them. On the PRO ISO the rate has no effect and the `01` at
offset 9 turns on a report for every key press, so an own implementation should send 0 there:

```
07 08 00 00 00 00 00 00 00 01
07 08 00 00 00 00 00 00 03 01
```

Per-key lighting, Caps Lock (index 60) steady blue. Page 1, record offset 8 + 5 * 20 = 108. Pages 0 and 2 are
sent too, with only their header set, then the commit:

```
  0: 07 06 01 01 53 01 14 00
108: FF 3C 00 00 FF
```

## 16. Open questions for hardware tests

1. Does firmware **0007** answer `0x81`-`0x88` like 0009 and 0017? Test plan: FW section 11.
2. Minimum safe delay between frames (depends on the flash chip).
3. Physical position of each side-light index.

Settled for the PRO ISO by reading firmware 0009 and 0017, see FW: which frames write flash (section 3), macro IDs and
scope (section 7), encoder press on index 14 (section 5), mouse actions and combined masks (section 6).

## Verification

Second, independent pass against `index.js` 2.1.25 and the native add-on (static analysis only; **nothing was tested on
hardware**).

Re-derived from the code and confirmed:

- Offsets, constants and ranges of all frames `0x01`-`0x08`, PRO and Numpad variants, and the Bluetooth shift. A search of the
  builders and handlers of this family found no other value written to offset 1.
- Report ID handling, by decompiling the add-on: byte 0 is overwritten, not prepended. JS buffer index n is therefore
  offset n when sending, and offset n+1 when reading with `GetFeatureReport`.
- Frame order, waits and page counts; handler selection; VID/PID and usages of all nine devices in the JS definitions, and
  their VID/PID in the device DB.
- Effect IDs, side-light indices, event codes, firmware version path, and all worked packets (recomputed).
- The comparison with `backend.py`.

Corrected in this pass: the native error limit (total, not consecutive), the reasoning about `0x81`, the
init timing, and the `0xF7` note for the GMMK 2 65.

Not verified in that pass: everything marked UNKNOWN or INFERRED, the descriptor facts in section 1, and firmware
behaviour.

Added later: the parts marked "firmware" or "FW" come from
[gmmk-pro-firmware-behaviour.md](gmmk-pro-firmware-behaviour.md), read from PRO ISO firmware 0009 and 0017. The report
descriptors in both images agree with section 1.
