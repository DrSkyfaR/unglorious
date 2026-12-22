# GMMK 3 / GMMK 3 PRO / GMMK 3 HE / GMBK keyboards: HID protocol

Clean-room description derived by static reading of the vendor application (Glorious CORE 2.1.25).
Nothing here was tested on hardware.

This specification has three files:

| File | Content |
|---|---|
| this file | device table, transport rules, dangerous commands, **HE dialect** (report ID 0) |
| [gmmk3-he-wireless-keyboards-report7.md](gmmk3-he-wireless-keyboards-report7.md) | the three **report ID 7 dialects**: GMMK 3 PRO wireless, GMMK 3 / 3 PRO wired, GMBK |
| [gmmk3-he-wireless-keyboards-tables.md](gmmk3-he-wireless-keyboards-tables.md) | key/LED index tables, default key maps, HE key numbers, HE keycodes |

## 0. Conventions

- **Offset 0 is always the report ID**, exactly as the buffer is passed to `HIDIOCSFEATURE`, `HIDIOCGFEATURE` or `write()`. A report without a numbered ID still has a 0 at offset 0.
- All numbers written `0x..` are hexadecimal, others decimal. Unlisted bytes are 0.
- `(J:123)` = line 123 of the vendor main-process bundle `out/main/index.js`. `(R:123)` = line 123 of the vendor renderer bundle `index-33630edc.js`. `(N:0x..)` = address in the vendor native add-on `hiddevice-6b262a24.node`.
- **INFERRED** = a deduction, not directly stated by code. **UNKNOWN** = not established. Everything else was read from code.
- Vendor response indices: the add-on removes the report ID from feature responses (N:0x180022bd8), so vendor response index *n* is offset *n+1* here. This is already converted.

## 1. Dialects

| Dialect | Devices | Report ID | Length (with ID) | Checksum | Vendor handler |
|---|---|---|---|---|---|
| **A, HE** (code name "Magneton") | every `HE` model, wired and wireless | 0 | 65 | yes | J:39680 |
| **B, PRO wireless** | GMMK 3 PRO 65/75/100 Wireless (non-HE) | 7 (receiver: 0) | 264 (receiver: 4 x 65) | no | J:47398 |
| **C, wired** | GMMK 3 and GMMK 3 PRO wired (non-HE) | 7 | 264 | no | J:60452 |
| **D, GMBK** | GMBK 75% ANSI / ISO | 7 | 264 | no | J:49194 |

Handler selection: J:72566-72615. Dialects B and C share most commands but have different offsets for speed, brightness, polling rate and key count. Do not mix them.

All dialects have 3 profiles with 3 layers each. Profile and layer are **0-based in dialect A** and **1-based in B, C, D**.

## 2. Device table

VID is `342D` unless a full `VID:PID` is given. Application code names: Onix = GMMK 3 PRO, Ditto = GMMK 3, Magneton = HE.

### 2.1 HE models (dialect A)

Columns USB2, USB3, Receiver 2 and Bluetooth 2 are all VID `3794`.

| Model | J line | USB | USB2 | USB3 | Receiver | Receiver 2 | Bluetooth | Bluetooth 2 |
|---|---|---|---|---|---|---|---|---|
| GMMK 3 PRO HE 100 Wireless ANSI | 7571 | E3D9 | B317 | B305 | E3E2 | B318 | E3E5 | B31E |
| GMMK 3 PRO HE 65 Wireless ANSI | 7871 | E3D7 | B313 | B303 | E3E0 | B314 | E3E3 | B31C |
| GMMK 3 PRO HE 75 Wireless ANSI | 8017 | E3D8 | B315 | B304 | E3E1 | B316 | E3E4 | B31D |
| GMMK 3 PRO HE 100 Wireless ISO | 8163 | E3EE | B337 | B325 | E3F7 | B338 | E3FA | B33E |
| GMMK 3 PRO HE 75 Wireless ISO | 8309 | E3ED | B335 | B324 | E3F6 | B336 | E3F9 | B33D |
| GMMK 3 PRO HE 65 Wireless ISO | 8454 | E3EC | B333 | B323 | E3F5 | B334 | E3F8 | B33C |
| GMMK 3 PRO HE 65 Wired ANSI / ISO | 8592 / 8682 | E3DA / E3EF | B310 / B330 | B300 / B320 | - | - | - | - |
| GMMK 3 PRO HE 75 Wired ANSI / ISO | 8772 / 8862 | E3DB / E3F0 | B311 / B331 | B301 / B321 | - | - | - | - |
| GMMK 3 PRO HE 100 Wired ANSI / ISO | 20189 / 20279 | E3DC / E3F1 | B312 / B332 | B302 / B322 | - | - | - | - |
| GMMK 3 HE 100 Wired ANSI / ISO | 9982 / 10072 | E3DF / E3F4 | B31B / B33B | B308 / B328 | - | - | - | - |
| GMMK 3 HE 75 Wired ANSI / ISO | 10162 / 10329 | E3DE / E3F3 | B31A / B33A | B307 / B327 | - | - | - | - |
| GMMK 3 HE 65 Wired ANSI / ISO | 10419 / 10509 | E3DD / E3F2 | B319 / B339 | B306 / B326 | - | - | - | - |

### 2.2 GMMK 3 PRO Wireless, non-HE (dialect B), all VID 342D

| Model | J line | USB | Receiver | Bluetooth | Bootloader |
|---|---|---|---|---|---|
| 100 ANSI | 8957 | E3CB | E3E8 | E3EB | - |
| 100 ISO | 9047 | E3D4 | E3FD | E400 | 2442:B056 |
| 75 ANSI | 9149 | E3CC | E3E7 | E3EA | - |
| 75 ISO | 9239 | E3D5 | E3FC | E3FF | 2442:B055 |
| 65 ANSI | 9341 | E3CD | E3E6 | E3E9 | - |
| 65 ISO | 9431 | E3D6 | E3FB | E3FE | - |

### 2.3 Wired, non-HE (dialect C) and GMBK (dialect D)

| Model | J line (ANSI / ISO) | USB ANSI | USB ISO | Bootloader |
|---|---|---|---|---|
| GMMK 3 PRO 100 Wired | 9521 / 9598 | 342D:E3C5 | 342D:E3CE | 2442:B051 |
| GMMK 3 PRO 75 Wired | 9675 / 9752 | 342D:E3C6 | 342D:E3CF | 2442:B053 |
| GMMK 3 PRO 65 Wired | 9829 / 9905 | 342D:E3C7 | 342D:E3D0 | 2442:B052 |
| GMMK 3 100 Wired | 10599 / 10676 | 342D:E3C8 | 342D:E3D1 | 2442:B051 |
| GMMK 3 75 Wired | 10753 / 10252 | 342D:E3C9 | 342D:E3D2 | 2442:B053 |
| GMMK 3 65 Wired | 10830 / 10907 | 342D:E3CA | 342D:E3D3 | 2442:B052 |
| GMBK 75% | 12734 / 12819 | 3794:B000 | 3794:B001 | ANSI 3794:B002, ISO 3794:B003 |

`320F:E3C5`, `320F:E3C6` and `320F:E3C7` occur only in a mock device list (starts at J:4218). No supported device uses them; the real VID is `342D`.

### 2.4 Usage page / usage per connection

"Set" is the collection used for all writes **and** for feature reads. "Event" is the collection that delivers input events.

| Devices | Connection | Set | Event |
|---|---|---|---|
| HE | USB, USB2, USB3, Receiver, Receiver 2 | FFFF / 0002 | FFFF / 0001 |
| HE | Bluetooth, Bluetooth 2 | FF55 / 0202 | FF55 / 0202 |
| PRO wireless | USB | FF01 / 0001 | FF00 / FF00 |
| PRO wireless | Receiver | FFFF / 0002 | FFFF / 0001 |
| PRO wireless | Bluetooth | FF55 / 0202 | FF55 / 0202 |
| Wired non-HE, GMBK | USB | FF01 / 0001 | FF00 / FF00 |

On Linux select the hidraw node by parsing its report descriptor for these pairs. Both collections may be on one node or on two; which one applies is UNKNOWN.

### 2.5 Capabilities

| Capability | HE | PRO wireless | Wired non-HE | GMBK |
|---|---|---|---|---|
| Polling rates offered in the UI (R:17037-17115) | up to 8000 Hz | 125-1000 | 125-1000 | 125-1000 |
| Input latency / debounce choices, ms (R:17429-17465) | 0, 2, 8, 16 | 0, 2, 8, 16 | 0, 2, 8, 16 | 2, 8, 16 |
| Preset effects | 19 | 19 | 19 | 5 |
| Per-key RGB | yes | yes | yes | no, 10 zones |
| Side lights, idle timer | yes | yes | yes | yes |
| Badge LED | yes | yes | yes | UNKNOWN |
| Battery | wireless models | yes | no | no |
| Separate wired / wireless brightness | no | yes | no | no |
| Rapid trigger, DKS, mod-tap, toggle | yes | no | no | no |
| Encoder sensitivity, Win lock, OS mode | no | no | no | yes |

Vendor defaults: brightness 100 %, speed 50 %, 1000 Hz, latency 16 ms (GMBK 2 ms), idle 7 min (J:2225, J:12805-12812).

## 3. Transport

### 3.1 Common rules

- USB and receiver writes are HID **feature** reports. HE over Bluetooth uses **output** reports (section 5.2).
- The vendor often passes short buffers. The add-on zero-pads short writes to the descriptor's report length for both feature reports (N:0x1800785c0) and output reports (N:0x180077fa0). On Linux, pad with zeros yourself to the length in section 1.
- No dialect has an acknowledgement check. The vendor waits a fixed time and continues. No write is retried.
- After a write the vendor waits **550 ms**, after a feature read **150 ms**, unless stated otherwise. GMBK uses no delay (J:49586). Shorter delays are UNKNOWN to be safe.
- Serialise commands and keep each query together with its response read. The vendor code has no lock, so its battery timer can fall between two configuration writes (INFERRED).
- Vendor connection priority: USB, then Bluetooth on reconnect, then the first available one.

### 3.2 gRPC helper and external tools

Normal configuration never uses gRPC. The gRPC client (J:38858-39680) is used only by the **firmware updater of the HE family**: the app starts a vendor executable and talks to it on localhost port 3814 (J:41090-41330). Non-HE and GMBK updates start other vendor executables (J:49618-49800, J:60913-61000). A native driver needs none of this.

## 4. Dangerous commands: block these

| What | How to recognise it | Effect |
|---|---|---|
| **HE factory reset** | report ID 0, offset 1 = `0x02` (`00 02 00 00 00 00 00 00 FD`); Bluetooth `06 55 02 ...` | erases all profiles; vendor waits 5000 ms and re-uploads the others (J:5157, J:40507) |
| **HE switch calibration** | report ID 0, offset 1 = `0x1C` or `0x1E` | changes analog calibration; an aborted or wrong sequence can leave keys unusable (INFERRED) (J:5293, J:40480) |
| Bootloader devices | `2442:B051`, `B052`, `B053`, `B055`, `B056`; `3794:B002`, `3794:B003` | firmware loader; never open or write |
| Firmware update | only in vendor executables and gRPC calls such as `upgradeDev` | no HID packet is visible in the JavaScript |
| Unlisted opcodes | anything not documented in these files | meaning UNKNOWN, may include bootloader entry or flash erase |

The bootloader-entry command is **UNKNOWN**. An implementation should therefore use an **allow-list** of opcodes, not a deny-list. Dialects B, C and D show no factory-reset opcode: the vendor "reset" re-sends default settings.

Vendor oddity: in dialect C the init loop runs once per connection entry (bootloader entry included) and repeats the same polling-rate write each time (J:60453-60465). Each write goes to the currently active connection (J:60659), so nothing is sent to a bootloader. Write it once, and never open a bootloader device.

## 5. Dialect A: HE keyboards

### 5.1 Packet format (USB, receiver)

65-byte feature report, ID 0:

| Offset | Meaning |
|---|---|
| 0 | `0x00` |
| 1 | opcode |
| 2-7 | parameters |
| 8 | checksum |
| 9-64 | data (not covered by the checksum) |

**Checksum** (J:5006): `0xFF - ((sum of offsets 1..7) & 0xFF)`. Exceptions:

- Opcodes `0x07` and `0x08` use offset 8 for data and put the checksum over offsets 1..8 at **offset 9**.
- Receiver battery query `0xF7` has no checksum.

Queries: send the query as a feature report, wait 550 ms, then read feature report ID 0 with length 65. The response repeats the opcode at offset 1. Check that; the vendor checks it only for some queries.

### 5.2 Bluetooth framing (J:5332, J:39854-39912)

- Output report, 66 bytes: offset 0 = `0x06`, offset 1 = `0x55`, then the 64 bytes that would be at offsets 1..64 of the USB report. Every USB offset *k* (k >= 1) becomes *k+1*. The checksum value does not change.
- The response is an **input** report read with a 1000 ms timeout, up to 66 bytes; the opcode is at offset 2. Offset 1 of the response is UNKNOWN.
- The value `0x77` at offset 1 exists as a "status" variant but is never sent.
- Vendor bug: only the method named "Bluetooth" is framed like this. For "Bluetooth 2" the app uses USB framing, which very likely fails. Use Bluetooth framing for both (INFERRED).

### 5.3 Opcode overview

| Opcode | Purpose | Builder |
|---|---|---|
| `0x02` | factory reset, **DANGEROUS** | J:5157 |
| `0x04` | set polling rate | J:5162 |
| `0x05` / `0x85` | set / get active profile and layer | J:5236 / J:5243 |
| `0x07` / `0x08` | set main / side lighting effect | J:5179 |
| `0x0C` / `0x51` | per-key colours / per-key modes | J:5321 / J:5312 |
| `0x11` | debounce | J:5342 |
| `0x12` / `0x92` | set / get sleep timers | J:5387-5433 |
| `0x13` | assign a key | J:5062 |
| `0x16` | macro data | J:5284 |
| `0x1A` | key magnetism: actuation, rapid trigger, DKS, mod-tap, toggle | J:5076-5148 |
| `0x1B` | live travel events on/off | J:5149 |
| `0x1C`, `0x1E` | calibration, **DANGEROUS** | J:5293 |
| `0x1D` | actuation mode | J:5126 |
| `0x80`, `0xAE`, `0xF0` | firmware versions | J:5191 |
| `0x83`, `0xF7` | battery | J:5434 |

No save or commit opcode exists. Settings apply live; a vendor comment (J:40339-40366) states that this family has no flash-commit command.

### 5.4 Profile and layer

`0x05` set: offset 2 = profile 0-2, offset 3 = layer 0-2.
`0x85` get: response offset 1 = `0x85`, offset 2 = profile, offset 3 = layer (J:5250).

Opcode `0x05` does not fully restore a profile. The vendor sends after it (J:40367-40385): `0x1D` custom mode, `0x1A` global, one `0x1A` per individually tuned key, then lighting `0x07` + `0x08`. For a pure layer change it omits the lighting (J:40440).

### 5.5 Polling rate `0x04`

Offset 2 = profile, offset 3 = code (J:39925):

| Hz | 8000 | 4000 | 2000 | 1000 | 500 | 250 | 125 |
|---|---|---|---|---|---|---|---|
| code | 0 | 1 | 2 | 3 | 4 | 5 | 6 |

Unsupported values fall back to code 3. The UI offers rates per product; whether the 8000 Hz code works over the receiver is UNKNOWN.

### 5.6 Debounce `0x11`

Offset 3 = `round(ms / 5)`. UI values 0, 2, 8, 16 ms therefore give 0, 0, 2, 3: 0 ms and 2 ms are identical on the wire. Not profile-specific.

### 5.7 Sleep timers `0x12` / `0x92`

All values are unsigned 16-bit little-endian **seconds**. Offsets (J:5352, J:5369):

| Timer | Set `0x12` | Get `0x92` response |
|---|---|---|
| Bluetooth sleep | 9 | 2 |
| 2.4 GHz sleep | 11 | 4 |
| Bluetooth deep sleep | 13 | 6 |
| 2.4 GHz deep sleep | 15 | 8 |
| USB sleep | 17 | 10 |
| USB deep sleep | 19 | 12 |

- Sleep value = minutes x 60; 0 = never. In responses both 0 and 65535 mean "disabled".
- The vendor always writes deep sleep = `0xFFFF`.
- Only timers of links that the model has are written, the rest stay 0. A wired board gets only the USB pair.
- Response offset 1 must be `0x92`.

### 5.8 Lighting presets `0x07` and `0x08`

Both reports have the same layout and are sent one after the other with the same values, 550 ms each (J:40024). `0x07` is the key LEDs, `0x08` the side LEDs.

| Offset | Meaning |
|---|---|
| 1 | `0x07` or `0x08` |
| 2 | effect ID |
| 3 | speed step = `20 - ceil(speed% x 20 / 100)`; 0 = fastest, 20 = slowest |
| 4 | brightness step = `ceil(brightness% x 20 / 100)`, 0-20 |
| 5 | bits 4-7: type, always 0; bits 0-3: colour mode |
| 6, 7, 8 | R, G, B |
| 9 | checksum over offsets 1..8 |

Brightness % is first multiplied by the colour's alpha (0-100 %). Colour modes (J:5517): 0 red, 1 orange, 2 yellow, 3 green, 4 cyan, 5 blue, 6 purple, 7 white, 8 multicolour, 9 custom RGB. The vendor uses only 8 and 9.

Effect IDs (J:6597-6712 combined with J:5473). The same IDs apply to dialects B and C (J:44860, J:46457):

| ID | Effect | Own colour | Multicolour | ID | Effect | Own colour | Multicolour |
|---|---|---|---|---|---|---|---|
| 0 | off | - | - | 10 | Fast Run Without Trace | yes | yes |
| 1 | Glorious Mode | no | yes | 11 | Matrix 2 | yes | yes |
| 2 | Wave 1 | yes | yes | 12 | Matrix 3 | yes | yes |
| 3 | Wave 2 | yes | yes | 13 | Rainbow | no | yes |
| 4 | Spiraling Wave | yes | yes | 14 | Heartbeat Sensor | no | yes |
| 5 | Acid Mode | no | yes | 15 | Digital Times | yes | yes |
| 6 | Breathing | yes | yes | 16 | Kamehemeha | yes | yes |
| 7 | Single colour (static) | yes | yes | 17 | Pingpong | yes | yes |
| 8 | Ripple Graff | yes | yes | 18 | Surmount | yes | yes |
| 9 | Pass Without Trace | yes | yes | | | | |

The reports carry no profile; they act on the active profile (INFERRED).

### 5.9 Per-key lighting `0x0C` + `0x51`

The board has 168 LED slots. Slot number = physical key number (tables file, section 1), side lights = 128-157 (10 lights x 3 slots), badge = 158 (J:5572-5658).

1. Wait 750 ms (USB) or 2000 ms (wireless).
2. Nine colour pages: offset 1 = `0x0C`, 3 = `0x80`, 4 = `0x01`, 5 = page 0-8, 8 = checksum of the header only, 9-64 = 56 bytes of the stream `R,G,B` x 168 (504 bytes). A triplet can cross a page border. Delay 150 ms USB, 350 ms wireless.
3. Three mode pages: offset 1 = `0x51`, 2 = page 0-2, 8 = checksum, 9-64 = 56 slot modes: 0 off, 1 static, 2 breathing. Delay 100 ms USB, 350 ms wireless.

RGB is already scaled by alpha on the host. Per-key data replaces the whole map each time. How per-key mode and the preset effect exclude each other is UNKNOWN: the vendor sends no switch command.

### 5.10 Key assignment `0x13`

| Offset | Meaning |
|---|---|
| 1 | `0x13` |
| 2 | profile 0-2 |
| 3 | physical key number (tables file, section 1) |
| 4 | layer 0-2 |
| 5 | slot 0-3 (0 for a normal binding; others only for DKS, mod-tap, toggle) |
| 8 | checksum of offsets 1..7 |
| 9-12 | 4-byte keycode (tables file, section 2) |

One report per key, 550 ms each (J:40123-40302). The encoder is two pseudo keys, "encoder up" and "encoder down", plus "encoder click".

To restore a key, or to clear any HE function on it (J:40733-40754): send four `0x13` reports (slot 0 = default keycode, slots 1-3 = zero, 650 ms each), then `0x1A` with mode 0 and only the key number set at offset 7.

Vendor bug: the default keycode comes from a map with gaps (J:5660-5769), so restoring left Meta, right Meta, Fn, BackslashLeft, Hashtag, Menu, numpad 0, numpad decimal or encoder click writes zero. Use your own defaults: left Meta `00 E3 00 00`, Fn `0A 01 01 00`, encoder up / down `03 00 E9 00` / `03 00 EA 00`; INFERRED: right Meta `00 E7 00 00`, and `00 00 <usage> 00` with usage `64` BackslashLeft, `32` Hashtag, `65` Menu, `62` numpad 0, `63` numpad decimal. Encoder click default: UNKNOWN.

Vendor gaps, all in J:40123-40302 (do not copy):

- "Disabled" sends nothing, so the old binding stays. A zero keycode `00 00 00 00` probably disables a key (INFERRED).
- "Launch program" and "launch website" send nothing. The board can report such keys (event `0xD0`), but which keycode enables this is UNKNOWN.
- Horizontal-scroll and vertical-scroll encoder bindings are swapped.
- Encoder actions "audio device", "microphone volume" and "disabled" silently become volume control.
- Numpad 0, numpad decimal, context menu and right Meta are missing from the HE keycode map, so binding to them is skipped or becomes 0.
- Mouse scroll up / down as a key binding and the mouse profile / battery functions have no HE keycode and are skipped (J:5770). For scrolling use the wheel keycodes of the tables file.

### 5.11 Macros `0x16`

Upload every used macro, wait 300 ms, then bind the keys with `0x13` and keycode `09 <repeat> <macro id> 00` (J:40926-40982). Repeat: 0 = once, 1 = toggle, 2 = while held.

| Offset | Meaning |
|---|---|
| 1 | `0x16` |
| 2 | macro ID (assigned by the host, from 1; range UNKNOWN) |
| 3 | page 0-4 |
| 4 | always 56, on the last page too |
| 5 | 1 on the last page, else 0 |
| 8 | checksum of offsets 1..7 |
| 9-64 | 56 bytes of the macro stream |

Stream (J:6052-6158), at most 5 x 56 = 280 bytes:

1. Header `01 00` (repeat count 1, then 0).
2. Per event: `usage`, `attribute`. Attribute bit 7 = press (0 = release), bits 0-6 = delay in ms after this event, for delays 1-127.
3. For a delay above 127: `usage`, attribute with zero delay bits, `delay & 0xFF`, and a high byte.
4. The last event has delay 1. End: `00 00`.

**Suspected vendor bug:** the high byte is computed as `(delay >> 4) & 0xFF`, not `>> 8` (J:6082-6090). What the firmware expects is UNKNOWN. Safe workaround: keep each delay at 127 ms or less until tested.

Vendor bug: a saved or edited macro gets the ID "number of stored macros + 1" (J:3966-3969), so two macros can end up with the same ID, in every dialect. Allocate unique IDs.

Mouse buttons use usages 0xF0-0xF4 in the stream. Whether the firmware accepts them there is UNKNOWN.

### 5.12 Hall-effect settings `0x1D` and `0x1A`

**`0x1D` actuation mode:** offset 2 = 3 selects "Custom". It carries no profile and applies to the active one. It must be sent before `0x1A` writes, or the board keeps a built-in preset (J:40339-40366). The values for the presets Comfort, Sensitive and Game are UNKNOWN.

**`0x1A` magnetism, common layout:**

| Offset | Meaning |
|---|---|
| 1 | `0x1A` |
| 2 | `(layer << 4) \| profile` |
| 3 | 0 |
| 4 | mode: `0x00` normal, `0x80` rapid trigger, `0x02` DKS, `0x03` mod-tap, `0x04` toggle while held, `0x05` toggle re-trigger |
| 5 | travel (modes 0x00 / 0x80), else 0 |
| 6 | 1 = global, 0 = one key |
| 7 | physical key number (0 when global) |
| 8 | checksum of offsets 1..7 |
| 9 | actuation travel, same value as offset 5 |
| 10, 11 | rapid trigger press / release sensitivity (mode 0x80 only) |
| 12 | DKS stage-one travel |
| 13-16 | DKS actions |
| 17 | mod-tap hold time |
| 26 | bottom dead zone (modes 0x00 / 0x80) |

**Travel encoding** (J:5010-5029): `clamp(round(mm x 10) - 1, 1, 40)`. Example: 2.0 mm = 19. UI range 0.1-4.0 mm in 0.1 steps (R:74660-74715), but because of the lower clamp 0.1, 0.2 and 0.3 mm: `0.1 -> 1`, `0.2 -> 1`, `0.3 -> 2`. Rapid trigger and dead zone use the same encoding.

Vendor defaults (J:328-331): actuation 2.0 mm, rapid trigger press 0.2 mm, release 0.3 mm, dead zone 3.7 mm. The UI also limits actuation to at most the dead-zone value.

Write order (J:40324): `0x1D` custom, `0x1A` global, then one `0x1A` per tuned key, 550 ms each. Per-key writes leave the dead zone undefined in the vendor code, so offset 26 becomes 40 rather than the configured value (J:40656). A better implementation sends the configured dead zone (INFERRED).

The app keeps an "actuation release" value of 2 but never transmits it.

**DKS, dynamic keystroke** (J:40682-40720, J:5101-5125). Four trigger points:

| Slot | Trigger point | Offset 13-16 position | Value |
|---|---|---|---|
| 0 | stage one press | 13 | mode |
| 1 | stage two press (bottom) | 14 | mode << 2 |
| 2 | stage two release | 15 | mode << 4 |
| 3 | stage one release | 16 | mode << 6 |

Mode: 0 = none, 1 = single, 2 = continuous. Sequence: one `0x13` per used trigger point (slot from the table, 750 ms each), then `0x1A` mode 0x02, 550 ms.

- Offset 12 uses the travel encoding with clamp 4-24, i.e. 0.5-2.5 mm. The vendor takes the point of stage one, else stage two, else 4 mm, which encodes to **24** (J:5112-5124). The encoder's own fallback of 4 for a missing value is never reached.
- Only one depth is transmitted. The depth of stage two is not configurable.
- Vendor bug (INFERRED): the DKS slider works in percent (defaults 22 and 95, R:77467-77481) but the encoder expects millimetres, so nearly every setting is clamped to 24. Use millimetres.
- Unused slots are not cleared by the vendor. Clear them with zero keycodes.

**Mod-tap** (J:40983, J:5085): four `0x13` reports, slot 0 = hold key, slot 1 = tap key, 2 and 3 = zero, 650 ms each. Then `0x1A` mode 3, offset 17 = `ceil(ms / 10)` with ms clamped to 10-1000. Default 200 ms.

**Toggle** (J:41014, J:5076): four `0x13` reports, slot 0 = toggled key, slot 1 = the key's normal code, 2 and 3 = zero. Then `0x1A` mode `4 + type`: type 0 = hold ("active while held"), type 1 = re-trigger (R:77100). Default 1.

When key bindings are replaced as a set, the vendor first clears removed HE keys, then writes DKS, mod-tap and toggle in that order (J:40386-40415).

**Live travel** `0x1B`: offset 2 = 1 on, 0 off (J:5149). The board then sends event `0x1B`. Switch it off when the view closes.

**Calibration** (recognise only): `1C 01` start, `1C 00`, `1E 01`, `1E 00` (offsets 1-2). Keep blocked by default.

### 5.13 Battery

| Link | Query offset 1 | Response |
|---|---|---|
| USB, Bluetooth | `0x83`, checksum `0x7C` | offset 1 = `0x83`, 2 = level %, 3 = state: 0 discharging, 1 charging, 2 full, 3 error |
| Receiver | `0xF7`, no checksum | offset 2 = level %; no charge state |

Bluetooth responses are shifted by one offset (section 5.2). The vendor polls every 10 s for the first six times, then every 30 s (J:39711-39733). Vendor bug: with USB2, USB3, Receiver 2 and Bluetooth 2 the response parser returns nothing (J:5450). For Receiver 2 it also sends the USB query `0x83` instead of `0xF7` (J:5434). Treat them like their first counterpart (INFERRED).

### 5.14 Firmware version (J:5191-5235, J:39817)

| Component | Opcode | Checksum | Response |
|---|---|---|---|
| keyboard MCU | `0xF0` | `0x0F` | offset 1 = opcode, offsets 2-3 = version, u16 little-endian, shown in hex |
| RF chip | `0x80` | `0x7F` | same |
| LED chip | `0xAE` | `0x51` | same |
| receiver | `0xF0` sent to the receiver's node | `0x0F` | offsets 1-2 = version, u16 **big-endian**, no opcode echo |

Vendor bug: the LED component version is filled from the keyboard MCU response.

### 5.15 Init sequence (J:39681-39734)

1. Open the event collection of every present connection.
2. `0x85`: read active profile and layer.
3. `0x12`: write saved sleep timers.
4. Wireless models: start battery polling.

A read-only client needs only steps 1, 2, `0x92`, `0x83` and the version queries.

### 5.16 Input events (J:39735-39777)

USB/receiver: report ID 5, type at offset 1. Bluetooth: report ID 6 with one extra byte, so all offsets below are +1.

| Type (offset 1) | Payload | Meaning |
|---|---|---|
| `0x01` | 2 = profile, 3 = layer (0-based) | profile or layer changed on the board |
| `0xD0` | 2 = physical key number | a "launch" key was pressed; the host starts the program |
| `0x1B` | 2 = travel 0-40 | live travel; percent = value x 100 / 40 |
| `0x83` | as in 5.13 | battery, Bluetooth only |
| `0x0F` | - | ignored by the vendor |

The travel event contains no key number that the vendor reads. On Bluetooth the vendor logs an inconsistent index for travel, but the displayed value uses the offset above.

### 5.17 Worked examples (checksums recomputed)

| Action | Bytes from offset 0, trailing zeros omitted |
|---|---|
| Read active profile | `00 85 00 00 00 00 00 00 7A` |
| Same over Bluetooth | `06 55 85 00 00 00 00 00 00 7A` |
| Activate profile 1, layer 0 (0-based) | `00 05 01 00 00 00 00 00 F9` |
| 1000 Hz on profile 1 | `00 04 01 03 00 00 00 00 F7` |
| 8000 Hz on profile 0 | `00 04 00 00 00 00 00 00 FB` |
| Debounce 16 ms | `00 11 00 03 00 00 00 00 EB` |
| USB sleep 7 min | `00 12 00 00 00 00 00 00 ED 00 00 00 00 00 00 00 00 A4 01 FF FF` |
| All three links 7 min | `00 12 00 00 00 00 00 00 ED A4 01 A4 01 FF FF FF FF A4 01 FF FF` |
| Static orange FF8000, 100 %, speed 50 % (keys) | `00 07 07 0A 14 09 FF 80 00 4B` |
| Same for side LEDs | `00 08 07 0A 14 09 FF 80 00 4A` |
| Wave 1 multicolour | `00 07 02 0A 14 08 00 00 00 D0` |
| Colour page 0, slot 0 red | `00 0C 00 80 01 00 00 00 72 FF` |
| Colour page 8 header | `00 0C 00 80 01 08 00 00 6A` |
| Mode page 0, slot 0 static | `00 51 00 00 00 00 00 00 AE 01` |
| Caps Lock (3) = Ctrl+C, profile 0, layer 0 | `00 13 00 03 00 00 00 00 E9 00 E0 06` |
| Caps Lock = mute on layer 1 | `00 13 00 03 01 00 00 00 E8 03 00 E2` |
| Macro 1: press A, 50 ms, release | `00 16 01 00 38 01 00 00 AF 01 00 04 B2 04 01` |
| Caps Lock = macro 1, toggle | `00 13 00 03 00 00 00 00 E9 09 01 01` |
| Custom actuation mode | `00 1D 03 00 00 00 00 00 DF` |
| Global actuation 2.0 mm, dead zone 3.7 | `00 1A 00 00 00 13 01 00 D1 13`, offset 26 = `24` |
| Profile 1: 1.5 mm, rapid trigger 0.2 / 0.3 | `00 1A 01 00 80 0E 01 00 55 0E 01 02`, offset 26 = `24` |
| Key W (14) alone 1.0 mm | `00 1A 00 00 00 09 00 0E CE 09`, offset 26 = `28` |
| DKS on W, 1.5 mm, all four points single | `00 1A 00 00 02 00 00 0E D5 00 00 00 0E 01 04 10 40` |
| Mod-tap on Caps Lock, 200 ms | `00 1A 00 00 03 00 00 03 DF`, offset 17 = `14` |
| Toggle re-trigger on Caps Lock | `00 1A 00 00 05 00 00 03 DD` |
| Live travel on / off | `00 1B 01 00 00 00 00 00 E3` / `00 1B 00 00 00 00 00 00 E4` |
| Battery | `00 83 00 00 00 00 00 00 7C` |

## 6. Open points

- UNKNOWN: safe minimum delays; behaviour on a wrong checksum; meaning of response offset 1 on Bluetooth.
- UNKNOWN: preset values of `0x1D`; long macro delays; keycode for "launch" keys; macro ID range.
- UNKNOWN: read-back of key bindings, lighting and magnetism on HE. The vendor never reads them, so no opcode is visible.
- UNKNOWN: bootloader-entry command (located in vendor executables only).
- UNKNOWN: Linux interface layout of each model; take it from the report descriptors.

## 7. Verification

A second, independent pass re-read the vendor code and tried to refute these three files. **Nothing was tested on hardware.**

- By script: all 36 GMMK 3 device entries (name, line, VID, PID, connection), every packet in section 5.17, HE key numbers, index tables 3.1 / 3.2, default maps A-C, GMBK map and positions.
- By reading: GMBK device entries, handler selection, usage pages, every opcode builder and its offsets, checksum rules, Bluetooth and receiver framing, event parsers, init and profile-switch order, effect IDs, the examples in the report-7 file, and native padding and ID stripping (disassembly).
- Corrected: polling-rate init note (section 4), DKS fallback depth (5.12), the scope of the binding-lookup bug and the encoder "disabled" values (report-7 file). Added: missing HE default keycodes, macro ID collisions, Receiver 2 battery query, layer-change and encoder details.
- No further opcode was found in the handlers. Anything that exists only in vendor executables was not analysed.
- Still unverified: everything marked INFERRED or UNKNOWN, all timing, the `bcdDevice` source of the firmware version, and the real report descriptors. Start hardware tests with read-only queries (HE `0x85`, `0x92`, `0x83`, `0xF0`; GMBK `0x81`, `0x93`).
