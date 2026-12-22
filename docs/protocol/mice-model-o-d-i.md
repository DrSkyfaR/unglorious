# HID protocol: Model O 2 / D 2 / I 2 mice, Model O Eternal, Model I, GMP 2 GLED mousepad

Derived by static reading of Glorious CORE 2.1.25 (`out/main/index.js`, cited as `Lnnnn`) and of its native
HID add-on (`hiddevice-*.node`, cited as `node:address`). Nothing here has been tested on hardware. Independent check: part 2, section 13.

Part 1 of 2: device table, transport, families A and B. [Part 2](mice-model-o-d-i-2.md): Model O Eternal (5, 6.2), Model I (7),
mousepad (8), firmware version and initialisation (9), **dangerous operations and allow-list (10)**, open points (12).
Section numbers run through both files.

Conventions

- **Offset 0 is always the report ID**, exactly as passed to `HIDIOCSFEATURE` / `HIDIOCGFEATURE`, and as byte 0
  of a buffer returned by `read()` on a hidraw node with numbered reports.
- Bytes inside code spans and in tables of action/packet bytes are hex. Offsets, counts and ranges are decimal unless prefixed `0x`. `P` = profile number 1..3 (profile index + 1).
- **INFERRED** = deduced, not literally stated by code. **UNKNOWN** = not determinable from the shipped files.
- Bytes not listed are sent as 0.

## 1. Families

| Family | Handler | Write report | Devices |
|---|---|---|---|
| A. V2 wireless | `MouseV2DeviceHandler` L51076 | feature 0x03, 64 bytes (USB, dongle); feature 0x05, 21 bytes (Bluetooth) | Model O 2 / O 2 Mini / D 2 Wireless |
| A'. I2 wireless | `MouseI2DeviceHandler` L63062 | as A | Model I 2 Wireless |
| B. V2 wired | `MouseV2WiredDeviceHandler` L60171 | feature 0x07, 64 bytes | Model O 2 / O 2 Mini / D 2 Wired |
| B'. I2 wired | `MouseI2WiredDeviceHandler` L63364 | feature 0x07, **264** bytes | Model I 2 Wired |
| C. Eternal | `MouseOEternalDeviceHandler` L59494 | feature 0x04, 520 bytes, plus feature 0x05, 6 bytes | Model O Eternal |
| D. Model I (v1) | `ModelIDeviceHandler` L58694 | hidden in vendor DLL | Model I |
| E. Mousepad | `GMP2GLEDDeviceHandler` L49878 | feature 0x00 (unnumbered) | GMP 2 GLED |

Handler assignment: L72528-72620. `MouseDeviceHandler` (L50355) is an abstract base without protocol.

### 1.1 Device table

"set" is the collection used for feature reports, "get" the collection whose input reports carry events.

| Device | Conn. | VID:PID | set page/usage | get page/usage | Source |
|---|---|---|---|---|---|
| Model O 2 Wireless | USB | 093A:822A | FF00/01 | FF00/FF00 | L15337 |
| | dongle | 093A:822D | FF00/01 | FF00/FF00 | |
| | Bluetooth | 093A:822B | FF00/01 | FF00/FF00 | |
| Model O 2 Mini Wireless | USB / dongle / BT | 093A:826A / 826D / 826B | FF00/01 | FF00/FF00 | L14846 |
| Model D 2 Wireless | USB / dongle / BT | 093A:824A / 824D / 824B | FF00/01 | FF00/FF00 | L15800 |
| Model I 2 Wireless | USB / dongle / BT | 093A:821A / 821D / 821B | FF00/01 | FF00/FF00 | L14084 |
| Model O 2 Wired | USB | 320F:823A | FF01/01 | FF00/FF00 | L15262 |
| Model O 2 Mini Wired | USB | 320F:827A | FF01/01 | FF00/FF00 | L14771 |
| Model D 2 Wired | USB | 320F:825A | FF01/01 | FF00/FF00 | L15905 |
| Model I 2 Wired | USB | 320F:831A | FF01/01 | FF00/FF00 | L13985 |
| Model O Eternal | USB | 3794:A000 | FF01/01; second set FF00/01 | FF02/01 | L20101 |
| Model I | USB | 22D4:1503 | FF01/02 | FF02/01 | L13815 |
| GMP 2 GLED | USB | 12CF:0491 | 01/02 | 01/02 (copy, no events used) | L12940 |

Additional records:

- **"Model D 2 Minus Wired"** (L13409): index.js lists 258A:2014 with FF01/01 and family A. That PID is also the
  Model D- Wireless USB PID (L13137, set FFFF/00). `SupportDevice.DB` instead lists "Model D- 2 Wired" as
  **320F:832A**, set FF01/01, get FF00/FF00, and gives it the same routerID (`ModelOV2WiredSeries`) as the family B mice. INFERRED: the index.js record is wrong, and 320F:832A speaks family B.
  Do not bind 258A:2014 to any protocol in this file.
- `SupportDevice.DB` has "Dongle V2 Kit" 093A:829D (dongle, FF00/01, FF00/FF00). index.js has no record for it;
  family A dongle framing is INFERRED from its routerID `ModelOV2Series`, shared with all family A mice.
- `SupportDevice.DB` gives the mousepad a second set collection 08/4B that index.js does not use.
- No bootloader VID/PID is recorded for any device here (Model I has an empty placeholder, L13842).

### 1.2 Capabilities

| Device | DPI range | Battery | Standby | Separate wireless brightness | Layer 2 | DPI shift offered by UI |
|---|---|---|---|---|---|---|
| O 2, O 2 Mini, D 2 Wireless | 100-26000 | yes | 1-15 min | yes | no | no |
| I 2 Wireless | 100-26000 | yes | 1-15 min | yes | yes | yes |
| O 2, O 2 Mini Wired | 100-26000 | no | no | no | no | no |
| D 2 Wired | 100-19000 | no | no | no | no | no |
| I 2 Wired | 100-26000 | no | no | no | yes | yes |
| O Eternal | 100-12000 | no | no | no | no | no |
| Model I | 100-19000 | no | no | no | yes | yes |

DPI sections L13097-13123. Three onboard profiles for all (L2213-2214). Up to 6 DPI stages (renderer).
Polling 125/250/500/1000 Hz, LOD 1 or 2 mm, debounce 0-16 ms in steps of 2 (renderer option lists).
Lift-off distance is fixed on the Eternal. The UI hides Motion Sync for every device here (it is absent or false in
the feature records); the packets still carry the flag. Whether the firmware honours it is UNKNOWN.

Buttons: O/D/Eternal have Left, Right, Middle, Back, Forward, DPI-cycle. Model I and I 2 have Left, Right, Middle,
Back, Forward, Home, DPI-shift, DPI-up, DPI-down.

## 2. Transport

- Every host-to-device command is a **feature report** (SET_REPORT). No output report is used by these handlers.
- Native set (node:180021e69-1800221a2): copies `length` bytes from the caller's buffer, **overwrites byte 0 with the
  report ID**, then calls HidD_SetFeature. If the buffer is shorter than the collection's feature report length it is
  zero-padded to that length (node:1800785c0); a longer buffer is passed on as is, and only Windows ignores the excess. Linux
  hidraw sends exactly the length you pass, so take it from the report descriptor: zero-pad **or cut** the packets below to fit.
- Native get (node:180022703-180022fdc): requests the report ID, then **drops byte 0** before returning. Therefore
  every index the vendor JS uses on a reply is one lower than the offset in this document. Offsets below are corrected.
- Input event buffers keep their report ID in byte 0. INFERRED from the JS, which labels byte 0 "report ID" (L51058-51059)
  and tests it for 3, 4, 6 and 7.
- **No checksum** in any packet. **No acknowledgement** is read after a write; the only reads are battery, Eternal configuration and
  mousepad version. Success means only that the SET_REPORT itself succeeded.
- The app does not retry failed writes. The native layer refuses writes to a handle that has accumulated more than 3
  errors (node:18002200b).
- Pacing is a fixed wait **after** each report:

| Command | A USB | A dongle | A Bluetooth | B, B' | C |
|---|---|---|---|---|---|
| Profile select | 550 ms | 550 | 550 | 50 | 30 |
| Lighting | 100 | 50 per frame | 30 per frame | 30 | poke 30, read 20, write 100 |
| Performance | 150 | 150 per frame | 30 per frame | 150 | as lighting |
| Standby | 150 | 150 | 30 | - | - |
| Buttons | 100 (I2: 100) | 150 (I2: 100) | 30 | 100 | 100 |
| Macro page | 30 | 30 | 30 | 100 | 30 |
| Battery request | 50 | 50 | 50 | - | - |

  Sources: L51255-51530, L60206-60447, L63110-63148, L63400-63417, L59583-59720.
- If several transports are present, the app uses USB, then Bluetooth, then dongle (L71998).
- On Linux one hidraw node covers a whole USB interface. Choose the node whose report descriptor contains the "set"
  collection and the expected feature report ID. For the Eternal, a vendor comment (L20113-20114) shows both set
  collections on USB interface 1, so one node should serve both (INFERRED).

## 3. Family A: V2 wireless (and I 2 Wireless)

### 3.1 Framing

| Offset | USB cable | Dongle | Bluetooth |
|---|---|---|---|
| 0 | 03 | 03 | 05 |
| 1 | command | command | command |
| 2 | FA (target: mouse on cable) | FB (target: mouse through dongle) | - (fields start here) |

The meaning of FA/FB is INFERRED from their use. Bluetooth has no target byte, so its fields sit one byte earlier.
Report size: 64 bytes for ID 03, **21 bytes for ID 05** (L51264).

| Command | Function |
|---|---|
| 01 | select profile |
| 02 | lighting |
| 03 | button map |
| 04 | performance / DPI |
| 05 | macro page |
| 06 | standby timer |
| 08 | battery query (selector 14) |

07 and everything else: UNKNOWN, do not send.

### 3.2 Command 01, select profile (L50556, L51275)

| Offset | Value |
|---|---|
| 0 | 03 |
| 1 | 01 |
| 2 | FB if dongle, else FA |
| 3 | P, here taken from the profile's `order` field + 1; all other commands use its list position + 1. Normally equal |

Vendor bug: this command has no Bluetooth form. On Bluetooth the app builds the USB layout and the native layer only
changes byte 0, so `05 01 FA P` is sent. By analogy with 3.1 the right form would be `05 01 P` (INFERRED, untested).

### 3.3 Command 02, lighting (L50405-50485)

The logical block `D`:

| D index | Meaning |
|---|---|
| 0 | rate 1..20 |
| 1 | wired brightness 0..20 |
| 2 | number of colours supplied |
| 3 | rate again (INFERRED: rate for wireless operation) |
| 4 | wireless brightness 0..20 (copy of D1 unless the separate-brightness option is on) |
| 5.. | colours R,G,B for dongle and Bluetooth |
| 11.. | colours R,G,B for USB cable (D5..D10 stay 0) |

Scaling from UI percent `v`: if v > 4, `trunc(v * 20 / 100)`; brightness 0 gives 0, 1..4 gives 1; rate 0..4 gives 1.

| Transport | Header | Payload |
|---|---|---|
| USB, 1 frame | `03 02 FA P E` | D0..D28 at offsets 5..33 (colours from offset 16) |
| Dongle, 3 frames | `03 02 FB page P E` | page 0: D0..D7; page 1: D8..D16; page 2: D17..D25; each from offset 6 |
| Bluetooth, 2 frames | `05 02 page P E` | page 0: D0..D10; page 1: D11..D22; each from offset 5 |

`E` is the effect ID, `page` counts from 0. All frames are always sent.

| E | App effect | Colours |
|---|---|---|
| 0 | LED off | ignored |
| 1 | Glorious Mode | ignored |
| 2 | Seamless Breathing | ignored |
| 3 | Breathing (multi-colour) | up to 6 |
| 4 | Normally On (static) | 1 |
| 5 | Breathing, single colour | 1 |
| 6 | Tail | ignored |
| 7 | Rave | 2 |
| 8 | Wave | ignored |

IDs L50384. "Ignored" is INFERRED from the effect table, which gives these effects no palette position (index 255); the app still sends its
stored colours and their count. The UI also hides the colour picker for Breathing and Rave and uses fixed colours. Rave: FF0000, 0000FF.

Colour limit: the app's Breathing default has 7 colours (FF0000, FFA500, FFFF00, 00FF00, 007FFF, 0000FF, 8B00FF), but
USB and Bluetooth frames hold only 6, so the seventh is cut while the count still says 7. The older database default
has 6. Send at most 6 and set the count to match (INFERRED firmware maximum).

There is no per-LED mode and no per-LED index map for any mouse in this file.

### 3.4 Command 04, performance (L50905-50996)

| Field | USB offset | Encoding |
|---|---|---|
| Header | 0..3 | `03 04 FA P` |
| Active DPI stage | 4 | **0-based** index |
| Stage count | 5 | 1..6 |
| Lift-off | 6 | 1 = 1 mm, 2 = 2 mm |
| Debounce | 7 | ms, 0..16 |
| Polling | 8 | 1=125, 2=250, 3=500, 4=1000 Hz (0 if the rate is unknown to the app) |
| Motion sync | 9 | 0/1 |
| Stage i (0..5) | 16 + 8*i | DPI/50 as **little-endian** u16, then R, G, B; the remaining 3 bytes are 0 |

Dongle and Bluetooth use a packed logical block `D`: D0..D5 as offsets 4..9 above; stage i at D(6+5*i) =
DPI/50 LE16, R, G, B. Always 4 frames:

| Page | Data | Dongle | Bluetooth |
|---|---|---|---|
| 0 | D0..D10 (11 bytes) | `03 04 FB 00 P`, data from offset 5 | `05 04 00 P`, data from offset 4 |
| 1 | D11..D20 (10 bytes) | page 01 | page 01 |
| 2 | D21..D30 | page 02 | page 02 |
| 3 | D31..D40 | page 03 | page 03 |

DPI is rounded to the nearest 50. The app then sends command 06 (3.5) on devices with a standby timer.
Defaults: stages 400 FFA40D, 800 26B4FF, 1600 FF2626 (active), 3200 18B30A; 1000 Hz; LOD 1; debounce 2; standby 7.

### 3.5 Command 06, standby (L50997-51012)

| Offset | USB / dongle | Bluetooth |
|---|---|---|
| 0..2 | `03 06 FA` or `03 06 FB` | `05 06 value` |
| 3 | value | 0 |

Value: minutes 1..15, or **0xFF** = never sleep. Not per profile (no profile field).

### 3.6 Command 08, battery (L51014-51050, L51107-51139)

Request: `03 08 FA 14` (USB), `03 08 FB 14` (dongle), `05 08 14` (Bluetooth). Wait 50 ms, then get feature report 03
(64 bytes) or 05 (21 bytes). Reply:

| Offset | Meaning |
|---|---|
| 0 | report ID |
| 1 | not checked by the app; UNKNOWN (possibly the command echo) |
| 2 | 0x14, otherwise the reply is not a battery reply |
| 3 | percent 0..100; **0xFF = not ready**, repeat the request (3 attempts in total); other values >100 invalid |
| 4 | 0 = discharging, non-zero = charging |

The app shows 0 % as 1 %. It polls first after 2 s, then every 30 s, skips a poll when the interface is absent, and
stops after 2 consecutive write failures (L51051-51055, L51176-51210).

### 3.7 Command 03, button map, O 2 / O 2 Mini / D 2 (L50688-50904)

Each button is a 4-byte record (section 6.1). Logical block `K`, record at 4 * button ID:

| ID | Button | Default record |
|---|---|---|
| 0 | Left | 01 01 00 00 |
| 1 | Right | 01 02 00 00 |
| 2 | Middle | 01 03 00 00 |
| 3 | Back | 01 04 00 00 |
| 4 | Forward | 01 05 00 00 |
| 5 | DPI cycle | 66 03 00 00 |
| 6 | Scroll up | 01 A0 00 00 |
| 7 | Scroll down | 01 A1 00 00 |
| 8 | unused | 00 00 00 00 |

| Transport | Frames |
|---|---|
| USB | `03 03 FA P`, K0..K35 at offset 8 |
| Dongle | page 0: `03 03 FB 00 P` + K0..K11 at offset 5; page 1: `03 03 FB 01 P` + K12..K23 |
| Bluetooth | page 0: `05 03 00 P` + K0..K11 at offset 4; page 1: `05 03 01 P` + K12..K23 |

Scroll records reach the device only over USB.

### 3.8 Command 03, button map, I 2 Wireless (L62806-63061)

IDs differ: 0 Left, 1 Right, 2 Middle, 3 Back, 4 Forward, **5 Home, 6 DPI shift, 7 DPI down, 8 DPI up**.
The block has two layers: base layer K0..K35, shift layer K36..K71 (record at 36 + 4 * ID).

| Transport | Frames |
|---|---|
| USB | 2: `03 03 FA P page`, page 0 = K0..K35, page 1 = K36..K71, data at offset **8** |
| Dongle | 6: `03 03 FB page P`, 12 bytes each at offset 5, pages 0..5 |
| Bluetooth | 6: `05 03 page P`, 12 bytes each at offset 4, pages 0..5 |

Note that USB puts the page after the profile and the dongle before it. Defaults (L14187-14205): mouse buttons as in
3.7, Home = keyboard Home `02 00 4A 00`, DPI shift 1000 = `66 05 14 00`, DPI down `66 02`, DPI up `66 01`. Vendor bug (I 2 Wireless and Wired): the default
path drops the stored 1000 (L62928, L63348) and falls back to 100 (L62874, L63261), so the app really sends `66 05 02 00`. Send 14 00.
Unassigned shift-layer buttons are sent as Disabled (00 00 00 00).

### 3.9 Command 05, macros (L50566-50638)

| Field | USB | Dongle | Bluetooth |
|---|---|---|---|
| Header | `03 05 FA` | `03 05 FB` | `05 05` |
| Slot (macro number - 1) | 3 | 3 | 2 |
| Page, from 0 | 4 | 4 | 3 |
| Page count | 5 | 5 | 4 |
| Total event count | 6 | 6 | 5 |
| Events | from **8** | from 7 | from 6 |
| Events per page | 18 | 3 | 3 |

Event (3 bytes): byte 0 = bit 7 set for press, clear for release, bits 6..0 = delay high; byte 1 = delay low;
byte 2 = HID keyboard usage (section 6.3). The delay is the time to the **next** event, minimum 1 (ms INFERRED); the last
event has delay 1. Practical limits: delay <= 32767 (the app does not clamp; larger values corrupt bit 7), and 82
events (the app's 248-byte buffer; further events are lost while the count stays high). The device maximum is UNKNOWN.

Macros are not per profile (no profile field). The app sends the button map first, then the macros of the current layer. Repeat mode is in the button
record. The app renumbers a macro to list length + 1 on every save (L3965-3969), so two macros can share a slot; allocate unique slots yourself.

Vendor omission: `MouseI2DeviceHandler` never uploads macros (L63110-63148), it only writes the button records. That
I 2 Wireless accepts the pages above is INFERRED.

### 3.10 Input events, family A

| Bytes from offset 0 | Meaning | Handled by |
|---|---|---|
| `06 F6 n` | profile changed on device, n = **0-based** index | O/D (L51228) |
| `06 F9 s id` | s >= 0x80: "host action" button pressed, id = button ID (3.7 / 3.8) | O/D, I 2 |
| `06 FB pct chg` | battery percent 0..100, charging if chg != 0 | O/D, I 2 |
| `04 F1 A0` | device was reset to defaults | I 2 (L63092) |
| `04 F1 n` | profile changed, n = **1-based** 1..3 | I 2 |
| `04 F7 s id` | s >= 0x80: host action button | I 2 |

s < 0x80 is presumably release (INFERRED). DPI stage change events: none handled, UNKNOWN. After a profile event the app
sends the profile select command back to the device, which is unnecessary; a new implementation should only update state.

## 4. Family B: V2 wired (and I 2 Wired)

Report ID 07. Size 64 (L60215), or **264 for every command on I 2 Wired** (L63470-63473). No target byte, no pages.

| Command | Layout | Source |
|---|---|---|
| Profile | `07 01 P` | L59916 |
| Lighting | `07 02 P E ...` | L60144 |
| Buttons | `07 03 P`, records from offset 8 | L59960-60079, L63333 |
| Performance | `07 04 P ...` | L60103 |
| Macro | `07 05 slot ...` | L60080, L63300 |

### 4.1 Lighting

| Offset | Value |
|---|---|
| 0..2 | `07 02 P` |
| 3 | effect E (same IDs as 3.3) |
| 4 | rate 1..20 |
| 5 | brightness 0..20 |
| 6 | Breathing only: colour count **minus 1**; otherwise 0 |
| 16.. | palette, 3 bytes R,G,B per slot |

Palette slots: 0..5 Breathing (offset 16), 6 Normally On (offset 34), 7 single-colour Breathing (offset 37), 8..9 Rave
(offset 40). Other effects have no palette entry. Slots of other effects are sent as 0. A seventh Breathing colour would
land in slot 6; limit to 6.

### 4.2 Performance

| Offset | Value |
|---|---|
| 0..2 | `07 04 P` |
| 3 | active stage, **1-based** (differs from family A) |
| 4 | stage count |
| 5 | LOD 1/2 |
| 6 | debounce ms |
| 7 | polling 1..4 as in 3.4 (unknown rate gives 4) |
| 8 | motion sync 0/1 |
| 16 + 8*i | stage i: DPI/50 as **big-endian** u16 (differs from family A), then R, G, B |

### 4.3 Buttons

O 2 / O 2 Mini / D 2 Wired: button IDs and defaults of 3.7, 36 bytes at offsets 8..43.

I 2 Wired: 0 Left, 1 Right, 2 Middle, 3 Back, 4 Forward, **5 DPI up, 6 DPI down, 7 Home, 8 DPI shift** (L63195; different
from I 2 Wireless). Base layer at offsets 8..43, shift layer at 44..79, rest 0.

### 4.4 Macros

One report per macro: `07 05 slot`, offset 8 = event count, events from offset 9 in the format of 3.9.
I 2 Wired holds up to 85 events in 264 bytes. On the 64-byte devices the app builds 256 bytes but transmits only the
first 64 (L60215), so at most **18 events** arrive while the count keeps the full value. Limit to 18 unless the descriptor shows a longer report 07;
whether the firmware offers paging is UNKNOWN. I 2 Wired uploads only macros used by the currently active layer (L63410).

### 4.5 Input events (report 04)

`04 F1 A0` device reset; `04 F1 n` profile n = 1..3 (ignore 0; the app would index position -1); `04 F7 s id` with s >= 0x80 host action button. I 2 Wired also accepts
`06 F9 s id` (L63367). Sources L60172-60193, L63365-63399.

## 6. Button record encoding

### 6.1 Families A, A', B, B'

| Action | Byte 0 | Byte 1 | Byte 2 | Byte 3 |
|---|---|---|---|---|
| Disabled | 00 | 00 | 00 | 00 |
| Mouse Left/Right/Middle/Back/Forward | 01 | 01/02/03/04/05 | 00 | 00 |
| Scroll up / down | 01 | A0 / A1 | 00 | 00 |
| Profile cycle up / down | 01 | B0 / B1 | 00 | 00 |
| Keystroke | 02 | modifier mask | HID usage | 00 |
| Consumer usage | 03 | usage low | usage high | 00 |
| Host action (launch program, website, "keyboard function") | 04 | 01 | 00 | 00 |
| Macro n (n = 1..) | 1F + n | mode: 01 once, E0 while held, E1 toggle | 00 | 00 |
| DPI stage up / down | 66 | 01 / 02 | 00 | 00 |
| DPI cycle up / down | 66 | 03 / 04 | 00 | 00 |
| DPI shift (held) | 66 | 05 | (DPI/50) low | (DPI/50) high |
| Battery level indication | 77 | 00 | 00 | 00 |
| Layer shift | 88 | 00 | 00 | 00 |

Sources L50486-50529, L50701-50801, L59988-60072, L62819-62912, L63208-63299.

- The macro byte (slot + 0x20) must not reach the next used code; the slot limit is UNKNOWN. By collision with 0x66 the
  numeric maximum is n = 70 (INFERRED).
- Modifier mask: Ctrl 1, Shift 2, Alt 4, Win/Meta 8. The app allows one modifier; the field is a bit mask.
- Consumer usages used by the app: media player 0183, play/pause 00CD, stop 00B7, mute 00E2, volume up 00E9, volume down
  00EA, next 00B5, previous 00B6, mail 018A, calculator 0192, my computer 0194, browser home 0223, refresh 0227, back 0224,
  forward 0225, search 0221. Example: play/pause = `03 CD 00 00`.
- "Explorer" is the keystroke Meta+E: `02 08 08 00`.
- Battery indication is encoded only in families A and A'; layer shift only in A, A' and B'. The other encoders fall through
  to `01 00 00 00`. Offer them only where listed.
- The mouse function "None" is encoded as `01 01`, that is **Left click** (L50498). Use Disabled instead.
- Vendor bug, family B (O/D wired): choosing any Windows shortcut looks up a table keyed by name with a numeric field that is
  not present, which raises an exception before anything is sent (L60054-60063; renderer creates `{windowsShortcutType, value}`).
  The records above are INFERRED to work there, as the same table is used elsewhere.

Section 6.2 (Eternal records) is in part 2.

### 6.3 Key codes

Standard USB HID keyboard page usages (L44616-44786): A..Z 04..1D, 1..9 1E..26, 0 27, Enter 28, Esc 29, Backspace 2A, Tab 2B,
Space 2C, F1..F12 3A..45, arrows Right/Left/Down/Up 4F/50/51/52, keypad 53..63, Application 65, modifiers E0..E7.
Exceptions: `IntlBackslash` is sent as 31 rather than 64, and unknown names become 0. In families A and B a mouse click in a macro has no marker: names
such as `LeftButton` become key code 0, and the names `mouse_left/right/middle/back/forward` recorded by a second editor in the renderer become 01/02/03/04/05,
which collide with keyboard usages (04 = A). How the devices encode mouse events is UNKNOWN; do not offer them in macros.

## 11. Worked examples

Computed from the layouts above. Trailing zeros are omitted; pad to the report length. Profile 1.

Static red, UI brightness 60, speed 60 (scaled 0C):

```
A USB    03 02 FA 01 04 0C 0C 01 0C 0C 00 00 00 00 00 00 FF 00 00
A dongle 03 02 FB 00 01 04 0C 0C 01 0C 0C FF 00 00
         03 02 FB 01 01 04
         03 02 FB 02 01 04
A BT     05 02 00 01 04 0C 0C 01 0C 0C FF 00 00
         05 02 01 01 04
B        07 02 01 04 0C 0C 00 00 00 00 00 00 00 00 00 00
         00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
         00 00 FF 00 00
```

Default performance (400/800/1600*/3200 DPI, LOD 1, debounce 2, 1000 Hz):
```
A USB    03 04 FA 01 02 04 01 02 04 00 00 00 00 00 00 00
         08 00 FF A4 0D 00 00 00 10 00 26 B4 FF 00 00 00
         20 00 FF 26 26 00 00 00 40 00 18 B3 0A
A dongle 03 04 FB 00 01 02 04 01 02 04 00 08 00 FF A4 0D
         03 04 FB 01 01 10 00 26 B4 FF 20 00 FF 26 26
         03 04 FB 02 01 40 00 18 B3 0A
         03 04 FB 03 01
A BT     05 04 00 01 02 04 01 02 04 00 08 00 FF A4 0D
         05 04 01 01 10 00 26 B4 FF 20 00 FF 26 26
         05 04 02 01 40 00 18 B3 0A
         05 04 03 01
B        07 04 01 03 04 01 02 04 00 00 00 00 00 00 00 00
         00 08 FF A4 0D 00 00 00 00 10 26 B4 FF 00 00 00
         00 20 FF 26 26 00 00 00 00 40 18 B3 0A
```

Default buttons, but Back = Ctrl+C:
```
A USB    03 03 FA 01 00 00 00 00 01 01 00 00 01 02 00 00
         01 03 00 00 02 01 06 00 01 05 00 00 66 03 00 00
         01 A0 00 00 01 A1
A dongle 03 03 FB 00 01 01 01 00 00 01 02 00 00 01 03 00 00
         03 03 FB 01 01 02 01 06 00 01 05 00 00 66 03
B        07 03 01 00 00 00 00 00 01 01 00 00 01 02 00 00
         01 03 00 00 02 01 06 00 01 05 00 00 66 03 00 00
         01 A0 00 00 01 A1
```

Macro 1 (slot 0): A down, 50 ms, A up, 50 ms, B down, 50 ms, B up. Bind once: record `20 01 00 00`.

```
A USB    03 05 FA 00 00 01 04 00 80 32 04 00 32 04 80 32 05 00 01 05
A dongle 03 05 FB 00 00 02 04 80 32 04 00 32 04 80 32 05
         03 05 FB 00 01 02 04 00 01 05
B        07 05 00 00 00 00 00 00 04 80 32 04 00 32 04 80 32 05 00 01 05
```

Other:

```
Profile 2             A USB 03 01 FA 02     dongle 03 01 FB 02     B 07 01 02     C 05 02 02 00 00 00
Standby 7 min / off   A USB 03 06 FA 07 / 03 06 FA FF     BT 05 06 07 / 05 06 FF
Battery, dongle       03 08 FB 14    example reply 03 ?? 14 55 00 = 85 %, discharging
I2 wireless USB keys  03 03 FA 01 00 00 00 00 01 01 00 00 01 02 00 00 01 03 00 00 01 04 00 00
 (DPI shift 1000)     01 05 00 00 02 00 4A 00 66 05 14 00 66 02 00 00 66 01
                      03 03 FA 01 01
```
