# HID protocol, part 2: Model O Eternal, Model I, GMP 2 GLED mousepad, common topics

Continues [part 1](mice-model-o-d-i.md); section numbers and conventions are shared. In short: offset 0 is the report ID
exactly as passed to `HIDIOCSFEATURE`; `P` = profile 1..3; `Lnnnn` = line in `out/main/index.js` of Glorious CORE 2.1.25;
**INFERRED** = deduced; **UNKNOWN** = not determinable from the shipped files; unlisted bytes are 0;
bytes in code spans and action tables are hex, offsets and counts decimal. Not tested on hardware.

## 5. Family C: Model O Eternal

Two reports: feature **04, 520 bytes** (data) on FF01/01 and feature **05, 6 bytes** (control) on FF00/01.

| Purpose | Packet | Source |
|---|---|---|
| Select profile | `05 02 P 00 00 00` | L59376 |
| Prepare reading of a config | `05 C 00 00 00 00`, then get feature 04 (520) | L59381, L59669 |
| Write config | `04 C 00 7B ...` | L59417, L59447 |
| Write buttons | `04 B 00 50 ...` | L59321-59326 |
| Write macro | `04 30 02 ...` | L59211-59219 |

`C` = 16*P + 1 (0x11, 0x21, 0x31). `B` = C + 1 (0x12, 0x22, 0x32). 0x7B = 123 is INFERRED to be the config payload length; the
meaning of 0x50 is UNKNOWN. After a profile select the app rewrites the lighting of that profile.

### 5.1 Config block (read-modify-write)

Lighting and performance share one block. The reply has the same layout as the write. Procedure: send `05 C`, wait 30 ms,
get report 04, wait 20 ms, change fields, write report 04, wait 100 ms.

| Offset | Field |
|---|---|
| 0..3 | `04 C 00 7B` |
| 8 | constant 0x64 |
| 9 | constant 0x18 (set by the performance write only) |
| 10 | polling: 1=125, 2=250, 3=500, 4=1000 |
| 11 | high nibble: active stage 1-based; low nibble: stage count |
| 12 | disabled-stage mask: `255 - (2^count - 1)`, a 0 bit means enabled |
| 13..18 | DPI code of stage 0..5 |
| 29 + 3*i | DPI stage colour in order **R, G, B** |
| 53 | effect ID |
| 54 | Glorious Mode brightness/rate |
| 55 | Glorious Mode direction (app never writes it) |
| 56 | Normally On brightness/rate |
| 57..59 | Normally On colour |
| 60 | Breathing brightness/rate |
| 61 | Breathing colour count (1 for single colour) |
| 62..82 | Breathing colours, up to 7 |
| 83 | Tail brightness/rate |
| 84 | Seamless Breathing brightness/rate |
| 116 | Rave brightness/rate |
| 117..122 | Rave colours, 2 |
| 124 | Wave brightness/rate |
| 129 | debounce ms |

**Effect colours are stored R, B, G** (green and blue swapped, L59435-59437), unlike DPI colours.

DPI code: for DPI <= 10000, `ceil(DPI/50) - 1`; above, `ceil((DPI - 10100)/100) + 200`. Examples: 400 = 0x07, 1600 = 0x1F,
10000 = 0xC7, 10100 = 0xC8, 12000 = 0xDB. Resolution is therefore 50 up to 10000 and 100 above.

Brightness/rate byte: `(brightness level << 4) | rate level`. Brightness percent <20 = 0, 20..40 = 1, 41..60 = 2, 61..80 = 3,
above = 4. Rate: UI speed 0 = 1, 50 = 2, 100 = 3, **any other value = 4**. The UI slider minimum is 1, so the slowest setting
actually yields 4. Offer the levels 1, 2, 3 directly; the effect of 4 is UNKNOWN.

| Effect ID (offset 53) | Effect |
|---|---|
| 0 | LED off |
| 1 | Glorious Mode |
| 2 | Normally On |
| 3 | Breathing, both multi and single colour (the count selects) |
| 4 | Tail |
| 5 | Seamless Breathing |
| 7 | Rave |
| 9 | Wave |

IDs 6 and 8: UNKNOWN. Table L59028-59092.

Vendor bugs to avoid:

1. The app copies only offsets 8..127 of the reply. A lighting write therefore zeroes 128..130, which includes debounce
   (129). Copy at least 8..130, better the whole reply (INFERRED consequence of L59420-59422 and L59492).
2. A failed read is replaced by an empty buffer and written anyway, wiping the profile. Abort when the read fails, is
   short, or lacks a plausible header. Offset 8 = 0x64 is a candidate check (INFERRED).

### 5.2 Buttons

`04 B 00 50`, 4-byte records at offset 8 + 4 * ID, 200 bytes reserved. IDs: 0 Left, 1 Right, 2 Middle, 3 Back,
4 Forward, 5 DPI cycle (L59137). Record encoding: section 6.2.

### 5.3 Macros

| Offset | Value |
|---|---|
| 0..2 | `04 30 02` |
| 8 | macro number (1-based, **not** minus 1) |
| 10 | event count, minimum 1 |
| 11.. | events, 3 bytes each, at most 160 |

Event: byte 0 = delay bits 11..8, plus 0x10 for a mouse button or 0x50 for a key, plus 0x80 for **release** (inverse of families
A and B); byte 1 = delay low; byte 2 = HID usage or mouse bit (Left 1, Right 2, Middle 4, Back 8, Forward 0x10). Delay is the
time to the next event, 1..4095; the app does not clamp and larger values corrupt the type bits (L59164-59200).

Vendor bugs: all macros are built in one buffer, so only the **last** one is uploaded; and with no macro bound the app still
sends a 520-byte report `04 00 00 ...`. Send one report per macro and nothing otherwise.

### 5.4 Events (report 07)

`07 53 id`: host action button pressed. `07 83 ...`: profile switched on the device, payload not parsed by the app (UNKNOWN).
Source L59506-59516.

## 6. Button record encoding (continued)

### 6.2 Family C (Eternal)

| Action | Byte 0 | Byte 1 | Byte 2 | Byte 3 |
|---|---|---|---|---|
| Disabled | 00 | 00 | 00 | 00 |
| Mouse button | 11 | bit: L 01, R 02, M 04, Back 08, Forward 10 | 00 | 00 |
| Scroll up / down | 12 | 01 / FF | 00 | 00 |
| Keystroke | 21 | modifier mask | HID usage | 00 |
| Media | 22 | bits below | bits below | 00 |
| DPI cycle / stage up / stage down | 41 | 00 / 01 / 02 | 00 | 00 |
| DPI shift | 42 | DPI / 100 | 00 | 00 |
| Profile cycle up / down | 50 | 06 | 01 / 00 | 00 |
| Host action | 53 | button ID | 00 | 00 |
| Macro | 70 | macro number | 01 once, 04 while held, 02 toggle | 01, 01, 02 respectively |

Media bits, byte 1: next 01, previous 02, stop 04, play/pause 08, mute 10, volume up 40, volume down 80. Media player:
byte 1 = 00, byte 2 = 01. Shortcuts use byte 0 = 22, byte 1 = 00, and byte 2: my computer 02, mail 10, calculator 20; or
byte 3: search 01, home 02, back 04, forward 08, refresh 20. Explorer is `21 08 08 00`. Sources L59093-59136, L59230-59346.
"DPI cycle down" is encoded the same as cycle up. DPI shift truncates to units of 100. The app has no encoding for battery
indication and layer shift here (it would raise an exception).

## 7. Family D: Model I (v1)

The wire protocol is **not visible in JavaScript**. It is in `DllSDK/model_i_dll.dll`, reached through the add-on
`GloriousMOISDK-*.node`. The handler calls only (L58694-59025):

| Add-on call | Arguments |
|---|---|
| `Initialization()` | none; once at start and again before a firmware update |
| `ChangeCurProfileID` | profile 1..3 |
| `SetLEDEffect` | profile, effect, brightness 0..100, speed 0..100, sleep 0, colour count (Rave and Breathing only), 39-byte buffer (count, then R,G,B) |
| `SetPerformance` | profile, rate in Hz, debounce, LOD - 1, stage count, active stage 1-based, stage buffer (count, then X and Y as BE16 per stage), colour buffer (byte length, then R,G,B) |
| `SetAllButton` | profile, array of 18 button records (9 base, 9 layer-shift) |
| `UpdateFirmware`, `GetUpdateStats` | **dangerous**, firmware flash |

Effect numbers for the DLL: off 0, Glorious 1, Seamless 2, Breathing 4, single-colour Breathing 5, static 6, Tail 7, Wave 9,
Rave 19 decimal (L58670). DLL button IDs: Left 1, Right 2, Middle 3, Home 4, Forward 5, Back 6, DPI up 7, DPI down 8, DPI shift 9,
layer shift +9 (L58299). After `SetAllButton` the app waits 120 ms + 160 ms per macro. For Rave and Breathing the app passes no
colours at all, only their number. These are DLL arguments; do not assume they equal wire bytes.

Events do bypass the DLL (input report 03, L58710-58743): `03 03 n` profile n (0-based); `03 02 n` DPI stage; `03 23 .. .. id` and
`03 24 .. .. id` launch program/website with button ID at offset 4 (IDs above 9 mean shift layer, subtract 9).

## 8. Family E: GMP 2 GLED mousepad

Unnumbered feature report: byte 0 is 00. The app passes 264 bytes for settings and 9 for the version query and reads 9. Since the
Windows get call needs a buffer of at least the full report length, the real report is INFERRED to be no longer than 9 bytes
including the ID byte. **Take the length from the report descriptor** and truncate; only offsets 0..4 are used.

Register write (L50062-50173): `00 DE addr 00 value`.

| Address (hex) | Zone 1 | Zone 2 | Value |
|---|---|---|---|
| Effect | 52 | 84 | 0 off, 1 static, 3 single-colour breathing, 0x0B seamless breathing |
| Effect, both zones | 00 | 00 | same |
| Brightness | 53 | 85 | 0..100, unscaled |
| Static R, G, B | 54, 55, 56 | 86, 87, 88 | 0..255, one write per component |
| Breathing R, G, B | 58, 59, 5A | 8A, 8B, 8C | 0..255 |
| Seamless rate | 82 | B4 | 1..100 |
| Breathing rate | 17 | 1E | 1..100 |

The breathing rate addresses 17/1E break the otherwise constant +0x32 zone distance and look like an app mistake (INFERRED);
verify on hardware. The app has an unreachable branch that writes a colour count to 57/89. A code comment flags effect 0x0B as
possibly faulty in firmware (L49874-49875). Effects 2 (breathing) and 8 (Glorious) are commented out as unused or unsupported.

Sequence: effect (20 ms), colours (10 ms each), brightness (10 ms), rate (10 ms). For "both zones" write effect at address 00, then
colours, brightness and rate for each zone. In that mode the app fires all writes without waiting, so its real order is not
deterministic; send them serially. There are no hardware profiles: a profile change simply rewrites the lighting. No keys, battery
or events. Defaults: seamless breathing, brightness 100 (L12991-12996); zone defaults red and green, rate 50, brightness 100 (L2845).

Version query (L49898-49910): `00 C4 08 00 00 00 00 00 00`, wait 20 ms, get 9 bytes. Valid if offset 2 = 0x55 and offset 3 = 0xAA; offset 4 is
the version, shown in decimal.

## 9. Firmware version, initialisation, profile handling

- Families A, B, C, D: the version is **not** queried by a vendor command. The native call returns HIDD_ATTRIBUTES.VersionNumber
  (node:180024464), which is USB `bcdDevice`. Its hex digits are shown as a decimal string padded to 4 (L38402). On Linux read
  `bcdDevice` in sysfs. With a dongle this is the version of the **dongle**, not of the mouse. How to query the mouse version
  through the dongle is UNKNOWN.
- Eternal and mousepad: a version string "2000" is shown as "0001" with a recommendation to update (L59622-59637, L49891). Model I shows
  "first digit.rest" (L58755-58765).
- Init (L72257-72300): open the event interface, read the version. **No configuration is written or read at start.** Families A and A'
  then start the battery poll. There is no unlock or handshake packet.
- Settings are write-only for A, B, D and E; the app keeps its own database. No read-back command is known (UNKNOWN).
- Writes always target the profile in the packet; the app only writes the active one. The app has no save/commit command, so
  persistence is INFERRED to be immediate.
- Lighting defaults (L2774-2783): Glorious Mode, FF0000, speed 50, brightness 60 wired and wireless. I 2 Wired: brightness 100. I 2 Wireless:
  100 wired, separate wireless brightness 5. Eternal: 100, speed 50 (performance defaults as in 3.4).
- "Reset" in the app sends no reset command. It rewrites default lighting, performance and buttons of the current profile
  (Model I: lighting, buttons, performance)
  (L51500-51539 and the same method in the other classes).

## 10. Dangerous operations

| What | How to recognise | Handling |
|---|---|---|
| Firmware update, families A, B, E | the app starts a downloaded vendor updater EXE for the mouse and another for the dongle, and only exchanges START / GETPROGRESS text with it over a local socket: L51550-51675 (A), L60298-60430 (B), L50236-50340 (E) | not visible in JS; never implement |
| Firmware update, Eternal | the updater methods of this class are commented out (L59758-59914); no packet in JS | never implement |
| Firmware update, Model I | add-on `UpdateFirmware` / `GetUpdateStats`, L58978-59025 | never call |
| Bootloader entry | **UNKNOWN for every device**: no such packet and no bootloader PID appears in the code | use an allow-list, see below |
| Factory reset, flash erase | no packet in the code: UNKNOWN. `04 F1 A0` is an event that a reset *happened* | do not probe |
| Config wipe, Eternal | report 04 with C = 11/21/31 and a mostly zero body | abort if the prior read failed |
| Losing the primary button | a button map without a Left click record | require confirmation |

Allow-list for a transport layer (all values hex), everything else must be refused:

- A: ID 03, offset 1 in {01, 02, 03, 04, 05, 06, 08}, offset 2 in {FA, FB}, and for 08 offset 3 = 14. ID 05: offset 1 in the same set.
- B: ID 07, offset 1 in {01..05}, offset 2 in 1..3 (slot number for 05).
- C: ID 05, offset 1 = 02 with offset 2 in 1..3, or offset 1 in {11, 21, 31} with the rest 0. ID 04, offset 1 in {11, 21, 31, 12, 22, 32, 30}.
- E: `00 DE addr 00 value` with an address from section 8, and `00 C4 08`.

This matters most for ID 05 on the Eternal: short 6-byte control reports share that channel with unknown functions. Never fuzz it.

## 11. Worked examples for families C and E

Trailing zeros omitted; pad to the report length. The other examples are in part 1.

```
Eternal prepare read  05 11 00 00 00 00
Eternal static red    offset 53 = 02, 56 = 42 (100 %, speed 50), 57..59 = FF 00 00, 61 = 01
Eternal static green  57..59 = 00 00 FF   (R, B, G order)
Eternal performance   from offset 8: 64 18 04 34 F0 07 0F 1F 3F ; 29: FF A4 0D 26 B4 FF FF 26 26 18 B3 0A ; 129: 02
Eternal default keys  04 12 00 50 00 00 00 00 11 01 00 00 11 02 00 00 11 04 00 00 11 08 00 00 11 10 00 00 41
Mousepad static, both 00 DE 00 00 01
Mousepad zone 1 blue  00 DE 52 00 01, 00 DE 54 00 00, 00 DE 55 00 00, 00 DE 56 00 FF, 00 DE 53 00 64
```

## 12. Open points for hardware verification

1. Real feature report lengths (section 2) and hidraw node selection.
2. Profile select over Bluetooth (3.2); macros on I 2 Wireless (3.9); Windows shortcuts on family B (6.1).
3. Offset 1 of the battery reply; meaning of a battery value of 0.
4. Limits: macro slots, events per macro, Breathing colours (6 assumed for A and B, 7 for C).
5. Mousepad breathing rate addresses 17/1E and firmware behaviour of effect 0x0B.
6. 320F:832A (Model D- 2 Wired in the database) and 093A:829D (dongle kit): only their database routerID links them to families B and A.
7. Payload of the Eternal profile event `07 83`; Eternal rate level 4.
8. Model I: the whole wire protocol, by analysing the DLL separately or by capturing USB traffic on Windows.

## 13. Verification

Second, independent static pass over the same sources (index.js, SupportDevice.DB, HID add-on disassembly). **Nothing was tested on hardware.**

Checked by re-deriving from code before comparing:

- Report-ID offset rule: the add-on's get call returns the buffer from its second byte on (node:180022bf8-180022c25), its set call stores the
  report ID in byte 0 of a copy (node:180021fe9). Both agree with the JS index use (battery reply, Eternal 7+i to 8+i copy, mousepad 55/AA).
- Every layout in sections 3, 4, 5 and 8: report type, ID, length, offsets, frame split, endianness, stage base, waits. No off-by-one found.
- All 25 lighting, performance, button and macro frames in section 11 of part 1 were recomputed by a separate script and match byte for byte;
  the remaining examples there and in part 2 were checked by hand.
- Device table (VID, PID, usages, features, DPI ranges, defaults) compared by script output with index.js and the database.
- Action, effect, consumer-usage and key-code tables; events; battery poll; allow-list.

Corrected in this pass: packet sizing on hidraw (cut as well as pad); I 2 default DPI shift (app sends 100, not 1000); reason given for effects that
ignore colours; mouse names in macros can also become 01..05; macro slots can collide in the app; routerID evidence for 320F:832A and 093A:829D.
Added: lighting defaults.

Code paths without a packet, listed for completeness: product colour and size selection (app state only), `resetKeybindingProperties` (not
implemented for these classes), and a commented-out 264-byte macro writer for report 07 in the family A class (L51538-51549).

Still unverified: everything in section 12, all items marked INFERRED, and that input reports arrive with their ID in byte 0 (JS evidence only; the
add-on's read thread was not traced). The arguments of Model I calls were checked, its button record encoding (L58300-58668) is not documented here.
