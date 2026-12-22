# Mice: "V2 Pro" family and "Model V3" family - USB HID protocol
Facts derived by static analysis of the Windows app Glorious CORE 2.1.25 (Electron main bundle `index.js`, cited as `L<line>`;
renderer bundle as `R<line>`; `hiddevice.node` disassembly as `native VA`). Nothing here was tested on hardware.

**Conventions**

- Offset 0 is always the **report ID**. Offsets are those of the buffer passed to Linux hidraw `HIDIOCSFEATURE` / received
  from `HIDIOCGFEATURE`. All numbers in packets are hex.
- BE = big-endian. Unlisted bytes are zero.
- INFERRED = deduction, UNKNOWN = not established by the code. Everything else is read directly from code.
- The vendor's native `getFeatureReport` strips the report ID (native VA 0x1800228ff-0x180022f7a), so vendor JS reply index
  *n* is hidraw offset *n + 1*. All reply offsets below are already converted. Writes are not shifted: vendor buffer index =
  hidraw offset (native VA 0x180021f84-0x180021fe9).
- To read on Linux, preset byte 0 of the `HIDIOCGFEATURE` buffer to the report ID (00 part A, 03 part B) and pass the full
  length (65 / 64). For ID 00 the kernel keeps byte 0 as 00 and puts the data at offset 1.

**Dependencies.** Both families are configured with plain HID feature reports only. No koffi, gRPC, vendor DLL or helper
process is involved. Helpers appear only in firmware update: a downloaded `.exe` driven over a local socket for V2 Pro
(L58063-58230), `updateMouse/updateDongle/updateDock.exe` for V3 (L62482-62545, L60912). Both are out of scope.

# Part A - V2 Pro family (`MouseV2ProDeviceHandler`, L57731)
## A1. Devices
VID `258A` unless noted. "2.4G" is what the app calls `Reciever`. Definition line in `index.js` given.

| Product | USB PID | 2.4G PID | Group | Lit | Notes | Def. |
|---|---|---|---|---|---|---|
| Model O Wireless | 2011 | 2022 | old | yes | separate wired/wireless brightness, no motion sync | L14619 |
| Model D Wireless | 2012 | 2023 | old | yes | | L13266 |
| Model O- Wireless | 2013 | 2024 | old | yes | | L14259 |
| Model D- Wireless | 2014 | 2025 | old | yes | the app also defines Model D2 Minus Wired with 258A:2014 (L13409); the DB gives that mouse 320F:832A, so treat 258A:2014 as Model D- Wireless | L13124 |
| Model O Pro Wireless | 2015 | 2027 | old | (1) | | L14402 |
| Model D Pro Wireless | 2017 | 2029 | old | (1) | | L19959 |
| Series One Pro Wireless | 2018 | 2031 | old | (1) | | L15486 |
| Model O 2 Pro | 2019 | 2033 | new | no | advanced debounce | L15107 |
| Model D 2 Pro | 201A | 2034 | new | no | advanced debounce | L13639 |
| Model O 2 Pro 4K/8K | 201B | 2035 | new | no | advanced debounce, separate polling rates | L14995 |
| Model D 2 Pro 4K/8K | 201C | 2036 | new | no | advanced debounce, separate polling rates | L13528 |
| Series 2 Pro | 201D | 2039 | new | no | as above, 8000 Hz wireless, scroll up/down bindings are written too | L15643 |
| Model O (wired) | **320F**:8888 | - | old | yes | no battery | L14544 |
| Model O Wireless Classic | **3794**:A100 | **3794**:A101 | old | yes | separate brightness, no motion sync | L19806 |

(1) The definitions do not carry the `unlit` feature, but the UI hides the lighting page for these three (R19176, R19190,
R19206). Whether they have LEDs that react is UNKNOWN; the vendor still sends lighting packets on profile change.

"old/new group" is this document's name for a product check repeated in the handler (L57546, L57612, L57657, L57674). It
selects different opcodes for polling rate and lift-off distance.

| Device | set usage page/usage | input (get) usage page/usage |
|---|---|---|
| all 258A devices | FFFF / 00 | 0C / 01 |
| Model O wired 320F:8888 | FF01 / 01 | FF00 / FF00 |
| Classic USB 3794:A100 | FFFF / 00 | FFFF / 01 |
| Classic 2.4G 3794:A101 | FFFF / 00 | FFA0 / 01 |

Feature writes **and** feature reads both use the *set* collection (L57800, L57822). A Linux hidraw node covers a whole
interface: choose the node whose report descriptor contains the *set* collection.

- The wired Model O and the Classic are only *mapped* to this handler; a vendor comment for the Classic says it merely "seems"
  to work (L72562). Whether their firmware takes every command is UNKNOWN.
- The Classic's `Bootloader` entry repeats the normal PID A100 (L19842). Do not use it as a denylist entry.
- 258A devices have a `Bootloader` entry with empty IDs: bootloader PIDs are UNKNOWN.

DPI 100-19000 (old) / 100-26000 (new) (L13106-13123). The app prefers USB when both connections exist (L72057).

## A2. Transport
- Feature report, **report ID 00**, buffer **65 bytes** (ID + 64). The vendor hands over 7, 8, 9, 13 or 65 bytes; native code
  zero-pads to the device's feature report length (native VA 0x1800785c0). The real descriptor length is not in the code; 65
  is INFERRED from the 65-byte reads (L57830) and writes. Read the descriptor to confirm.
- No checksum, no sequence number.

| Offset | Meaning |
|---|---|
| 0 | 00 report ID |
| 1 | 00 in requests; **status** in replies |
| 2 | 00 |
| 3 | target: 02 = mouse. 00 is used only for the firmware query when not on USB (INFERRED: addresses the receiver) |
| 4 | payload length (bytes from offset 7) |
| 5 | command class |
| 6 | command |
| 7.. | payload |

**Reply status, offset 1** (L57414-57437, L57861): A1 ok; A2 command failed; A0 busy; A4 receiver did not find the mouse; A3
meaning UNKNOWN.

**Acknowledge.** The vendor intends to read the status back after key binding, macro, profile, debounce and motion-sync
writes, up to 10 polls: A2 -> wait 40 ms, resend; A0 -> wait 40 ms, poll again; A4 -> poll again. This never works in the
vendor app: it inspects an unresolved Promise (L57861-57912), so its real behaviour is write, wait the delay below, one read,
ignore the result. Do the intended loop instead.

**Delays after write**: battery 50 ms, firmware 20 ms, DPI/colour/LOD/polling/lighting 30 ms, active DPI stage 120 ms. Before
the status read: profile/debounce/motion sync 50 ms, key binding 100 ms, macro 70 ms. The status read adds 150 ms (L57822), so
the vendor's real spacing is 250 ms per binding and 220 ms per macro packet. Shorter spacing was never exercised by the app
unless the status is honoured. Three writes are **not awaited**: motion sync follows debounce at once (L57999, L58002) and the
lighting packet follows the profile switch at once (L57929). An implementation should serialise them.

## A3. Command summary
`P` = profile number 1..3 (index in the device's profile list + 1).

| Function | [4] len | [5] | [6] | Payload from [7] | Source |
|---|---|---|---|---|---|
| Read firmware | 03 | 00 | 81 | - ([3] = 02 on USB, else 00) | L57394 |
| Read battery | 02 | 00 | 83 | - | L57414 |
| Set active profile | 01 | 00 | 05 | P | L57439 |
| Sleep time | 02 | 00 | 07 | seconds BE; FF FF = never | L57500, unused, see A8 |
| Debounce | 07 | 00 | 08 | P, 6 values | L57588, L57691 |
| Polling rate, old group | 01 | 01 | 00 | rate code | L57546, L57674 |
| DPI stages | 4n+2 | 01 | 01 | P, n, n x (X BE, Y BE) | L57517, L57631 |
| Active DPI stage | 02 | 01 | 02 | P, stage 1..n | L57620 |
| Lift-off, old group | 01 | 01 | 08 | value | L57536, L57657 |
| Motion sync | 02 | 01 | 09 | P, 0/1 | L57612, L57704 |
| Polling rate, new group | 03 | 01 | 0A | P, wired code, wireless code | L57546, L57674 |
| Lift-off, new group | 02 | 01 | 0B | P, value | L57536, L57657 |
| Lighting effect | 3c+5 | 02 | 00 | P, FF, effect, 00, rate, c x RGB | L57449 |
| DPI stage colours | 13 | 02 | 01 | P, up to 6 x RGB | L57527, L57644 |
| Brightness | 02 | 02 | 02 | 1 wired / 0 wireless, level 0-FF | L57478, L57489 |
| Key binding | 0A | 03 | 00 | P, button, 00, type, len, data | L57091 |
| Define macro | 06 | 04 | 01 | id BE, 00 00, stream length BE | L57258 |
| Delete macro | 02 | 04 | 02 | id BE | L57255 |
| Macro data | 3A | 04 | 03 | id BE, 00 00, offset BE, 33, 51 bytes | L57325 |

## A4. Queries
**Firmware.** Write, wait 20 ms, read 65 bytes. If [1] = A1 the version is `[7].[8].[9].[10]` (L57403). The app's "2000"
forced-update test (L57847) can never match a dotted string.

**Battery.** Write, wait 50 ms, read. [6] must echo 83, otherwise discard. [7] = 1 when charging, [8] = percent; the app shows
0 as 1 (L57423). The app marks a wrong echo as an error but then uses the values anyway, and ignores the status: accept a
reply only if [1] = A1 and [6] = 83. It polls every 10 s for the first 6 polls, then every 30 s (L57742-57764).

No command reading back settings (DPI, bindings, lighting, active profile) exists in the app; whether the firmware offers one
is UNKNOWN. The host is the source of truth.

## A5. Performance settings
**DPI stages.** n at most 6. X and Y always get the same value. Values are plain DPI. The active index is a separate command
(host index + 1). Default: 400, 800, 1600, 3200 with stage 3 active (L1618). Stage colours always declare length 13 (hex) =
profile + 6 RGB triples; unused triples are zero.

**Polling codes** (L57548-57561): 125 = 08, 250 = 04, 500 = 02, 1000 = 01, 2000 = 20, 4000 = 40, 8000 = 80.
- Old group: one byte, UI offers up to 1000 Hz (R17123-17139).
- New group: always two codes. Non-4K/8K models: up to 1000 Hz. Wireless maximum is 4000 for the O2/D2 Pro 4K/8K, 8000 for
  Series 2 Pro (R17144). With separate rates on, the vendor replaces wireless 8000 by 40 on models that cannot do it.
- Vendor bug: with separate rates off and a two-element rate list, both bytes get the wired code with no clamp (L57572-57577),
  so 80 may be sent as wireless rate to a 4000 Hz model. Clamp it yourself.

**Lift-off distance.** The UI offers 1 mm (value 1) and 2 mm (value 2) (R17494), but the encoder sends `min(value, 1)`
(L57536-57545). Both choices therefore send 01 and 00 is never sent. INFERRED: 00 = 1 mm and 01 = 2 mm, i.e. vendor
off-by-one. Actual meaning is UNKNOWN; verify on hardware.

**Debounce.** Payload P + six bytes. UI range 0-16 ms in steps of 2 for every value (R79700-79790).

| Offset | Simple mode | Advanced mode (new group), default |
|---|---|---|
| 8 | debounce ms | before press, 0 |
| 9 | 0 | before release, 0 |
| 10 | 0 | after press, 0A |
| 11 | 0 | after release, 0A |
| 12 | 0 | lift-off press, 08 |
| 13 | 0 | 0 |

The vendor also has a short form, length 02 (P, ms), for a missing advanced switch; state loading always fills the switch
(L1810, L1841), so it is unreachable (INFERRED): use length 07 for all models. No mode flag is on the wire; how firmware tells
simple from advanced is UNKNOWN. Default ms: 0 new group; 10 Model D-, O Pro and D Pro; 2 other old-group models.

**Motion sync.** New group: P, 0/1 (default 1). For the old group, or if the flag is unset, the app sends `[7]=FF, [8]=00` on
every save (L57612). Effect UNKNOWN; skip it for the old group.

**Vendor save order** (L57976-58005): DPI stages, stage colours, lift-off, active stage (120 ms), polling rate, debounce,
motion sync.

## A6. Lighting
Preset effects only; there is no per-LED command in this handler.

| Effect | ID [9] | Colours sent |
|---|---|---|
| Off | 0 | as stored |
| Glorious mode (rainbow) | 1 | as stored |
| Seamless breathing | 2 | forced FF 00 00 |
| Breathing (multi colour) | 3 | list |
| Steady colour | 4 | 1 |
| Breathing, single colour | 5 | 1 |
| Tail | 6 | as stored |
| Rave | 7 | as stored |
| Wave | 8 | as stored |

(L57383, L57449.) `rate` [11], from UI speed 0-100, truncated to integer: `(105 - speed) / 5` = 21..1; for Rave and Wave
`(105 - speed) * 2` = 210..10. Smaller is faster (INFERRED from the formula). [8] is always FF, [10] always 00, meanings UNKNOWN.
Maximum colour count accepted by the firmware is UNKNOWN; the frame has room for 17.

Brightness: `trunc(percent * 255 / 100)`, one packet for wired (01) then one for wireless (00). It carries no profile number,
so it is device-global (INFERRED). Without separate brightness both get the same value. Order: effect, wired, wireless
(L57958-57970).

## A7. Buttons, bindings, profiles
Button ids [8] (L57081): left 01, right 02, middle 03, back 04, forward 05, scroll up 10, scroll down 11, DPI button 14.

Binding frame: `[7]=P [8]=button [9]=00 [10]=type [11]=data length [12..]=data`; [4] is always 0A.

| Action | [10] | [11] | [12..] |
|---|---|---|---|
| Disabled | 00 | 00 | - |
| Mouse button / wheel | 01 | 01 | 01 left, 02 right, 03 middle, 04 back, 05 forward, 10 scroll up, 11 scroll down, 00 none |
| Keystroke | 04 | 02 | modifier mask, HID keyboard usage |
| Consumer control | 05 | 02 | usage high, usage low |
| Host event (launch program / web site) | 05 | 02 | button id, 0F |
| DPI | 07 | 01 | 01 stage up, 02 stage down, 06 cycle up, 07 cycle down |
| DPI shift while held | 07 | 05 | 05, X BE, Y BE (default 100 DPI) |
| Profile | 08 | 01 | 04 next, 03 previous |
| Battery check | 0C | 01 | 01 |
| Macro, play once | 10 | 03 | id BE, 01 |
| Macro, repeat while held | 11 | 02 | id BE |
| Macro, toggle | 12 | 02 | id BE |

- Keystroke modifier: one of Ctrl 01, Shift 02, Alt 04, Meta 08. Keys are standard HID page 07 usages (table L44619-44790),
  e.g. A = 04; modifiers alone are E0-E7. Vendor deviation: the extra ISO key (`IntlBackslash`) is sent as 31, not 64. Keys
  missing in the table are sent as usage 00.
- Consumer usages used: media player 0183, play/pause 00CD, stop 00B7, mute 00E2, volume up 00E9 / down 00EA, next 00B5,
  previous 00B6, mail 018A, calculator 0192, my computer 0194, browser search 0221, home 0223, back 0224, forward 0225,
  refresh 0227. File explorer is sent as keystroke `04 02 08 08` (Meta+E) (L57218).
- A `KeyboardFunction` variant `05 02 18|19 0F` exists (L57169) but is not offered for mice.

**Profiles.** Three on-board slots addressed by P. `Set active profile` switches; the app then re-sends the lighting unless
the model is unlit (L57924). At connect only the firmware is read (L72288); nothing is pushed. P is a list lookup + 1, so an
unknown profile would be sent as 0: validate 1..3. All bindings are re-sent on every binding save, one packet per button
(L58226). Reading or noticing a profile switched on the mouse itself is not implemented: UNKNOWN.

**Reset** (L58015) rewrites defaults with the normal commands; there is no reset opcode.

## A8. Macros
Per macro used in the current bindings, in this order, after all bindings (timing in A2; L57253-57360): delete, define, data
pages. The data page always declares 33 (51 bytes) at [13], even for a partly filled last page; [11..12] is the byte offset of
the page in the stream; 51 bytes go to [14..64].

The host picks the macro id. The vendor uses "number of saved macros + 1" on **every** save (L3969), so editing or deleting
macros produces duplicate ids: allocate unique ones instead. Limits (id, count, length) UNKNOWN.

Event stream (byte pairs, or three bytes for long delays):

| Bytes | Meaning |
|---|---|
| 20 d | delay d ms (1-255) |
| 21 hi lo | longer delay |
| 01 mask | mouse buttons now down: left 01, right 02, middle 04, back 08, forward 10; release = `01 00` |
| 02 usage / 03 usage | key press / release |
| 09 mask / 0A mask | modifier press / release: L-Ctrl 01, L-Shift 02, L-Alt 04, L-Meta 08, R-Ctrl 10, R-Shift 20, R-Alt 40, R-Meta 80 |

A delay goes before every event but the first and is the time since the previous event started (minimum 1). Any mouse release
sends `01 00`, i.e. releases all buttons.

**Vendor bug.** High bytes of long delays, macro ids and stream length, and of the unused sleep command, are computed as value
/ 255 instead of value >> 8, while the low byte is value & FF. E.g. 510 ms is sent as `21 02 FE` (= 766). The key binding
packet uses the correct shift. Use >> 8 everywhere; that the firmware reads a normal BE16 is INFERRED from the page offset and
the DPI fields. `setSleepTime` (L57971) has no caller, so the sleep command was never exercised by the app: treat as
unverified.

## A9. Events from the mouse
Input reports on the *get* collection (L57768); first byte is the report ID.

| Report | Meaning |
|---|---|
| 01 0F bb | a button bound to a host event was pressed, bb = button id. Host launches the program / site |
| 01 00 00 | released, ignore |
| 04 02 .. | recognised, not implemented by the app; meaning UNKNOWN |
| 04 06 .. | ignored by the app; meaning UNKNOWN |

INFERRED: `01 0F bb` is an ordinary consumer-control report with LE usage `bb0F`, which is exactly what the binding `05 02 bb
0F` programs. On Linux the kernel input driver also sees it; hidraw reads run in parallel.

## A10. Worked examples (zero-pad to 65 bytes)
```
Firmware (USB)                      00 00 00 02 03 00 81
Battery                             00 00 00 02 02 00 83
Activate profile 2                  00 00 00 02 01 00 05 02
P1, DPI 400/800/1600/3200           00 00 00 02 12 01 01 01 04 01 90 01 90 03 20 03 20 06 40 06 40 0C 80 0C 80
P1, active stage 3                  00 00 00 02 02 01 02 01 03
P1, 4 stage colours (Y,B,R,G)       00 00 00 02 13 02 01 01 FF FF 00 00 00 FF FF 00 00 00 FF 00
Old group 1000 Hz                   00 00 00 02 01 01 00 01
New group P1, 1000 wired/4000 wl    00 00 00 02 03 01 0A 01 01 40
P1, debounce 10 ms                  00 00 00 02 07 00 08 01 0A
P1, motion sync on (new group)      00 00 00 02 02 01 09 01 01
P1, steady green, speed 50          00 00 00 02 08 02 00 01 FF 04 00 0B 00 FF 00
Wired brightness 100 %              00 00 00 02 02 02 02 01 FF
Wireless brightness 50 %            00 00 00 02 02 02 02 00 7F
P1, back button = Ctrl+C            00 00 00 02 0A 03 00 01 04 00 04 02 01 06
P1, DPI button = shift to 800       00 00 00 02 0A 03 00 01 14 00 07 05 05 03 20 03 20
P1, forward = macro 1, once         00 00 00 02 0A 03 00 01 05 00 10 03 00 01 01
Macro 1 "A" held 50 ms: delete      00 00 00 02 02 04 02 00 01
                        define      00 00 00 02 06 04 01 00 01 00 00 00 06
                        data        00 00 00 02 3A 04 03 00 01 00 00 00 00 33 02 04 20 32 03 04
```

# Part B - Model V3 family (`ModelV3DeviceHandler`, L61701)
## B1. Devices
VID `3794`. None of these is in `SupportDevice.DB`.

| Product | USB | 2.4G | Bluetooth | Bootloader | Def. |
|---|---|---|---|---|---|
| Model O3 Wireless | A312 | A300 | A316 | A313 | L19530 |
| Model O3 Wired | A310 | - | - | A311 | L19660 |
| Model D3 Wireless | A322 | A300 | A326 | A323 | L20623 |
| Model D3 Wired | A320 | - | - | A321 | L20521 |

Receiver bootloader: A301. All commands use the collection usage page **FF00 / usage 01**. The listed *get* collection
(FF00/FF00, receiver FF00/01) is opened but this handler has no input-report handling: device events are UNKNOWN. O3 and D3
Wireless share receiver A300; see `Identify` in B4.

Capabilities: battery, separate wired/wireless brightness, optional dock (wireless models); standby timer up to 60 min (all).
DPI: 50-30000 in steps of 50 (R81058-81070); the encoder clamps to the same range.

## B2. Transport
Feature report, **report ID 03**, **64 bytes including the ID**, zero padded, no checksum (L61130).

| Offset | Meaning |
|---|---|
| 0 | 03 |
| 1 | address: BB = mouse, AA = receiver / dock |
| 2 | command (get commands have bit 7 set) |
| 3 | payload length |
| 4.. | payload |

Replies are read with a 64-byte feature GET; payload starts at offset 4. That [1..3] echo the request header is INFERRED. The
offsets are the same over USB and receiver: the vendor's receiver wrapper (L61379) copies the frame unchanged and the
unwrapper (L61412) takes its pass-through branch, because native code already removed the ID. A vendor comment (L62012) claims
a one-byte shift between the two paths; the code contradicts it. Verify with the firmware query on both paths.

There is no status byte: a rejected write looks like an accepted one (vendor comment, L62003).

**Timing.** USB: write, 50 ms, read; 30 ms after settings; 200 ms after a polling rate change (L61873, L61991, L62325).
Receiver (L61500-61630): strictly one request at a time; query = write, 100 ms, read; at least 100 ms pause between requests;
request abandoned after its timeout (200 ms for queries) + 500 ms. Failures are not retried. Bluetooth takes the same path as
USB; whether feature reports work there is UNKNOWN.

## B3. Set commands (address BB)
| Cmd | Len | Payload from [4] | Range / default | Source |
|---|---|---|---|---|
| 04 | 08 | sleep ms BE32, low-power ms BE32 | sleep 0 = off or minutes x 60000; low-power fixed 60000 (0000EA60); default 7 min | L61259 |
| 06 | 01 | debounce ms, middle/side/other buttons | clamp 0-255, UI 0-16, default 2 | L61245 |
| 07 | 03 | debounce ms, left/right buttons, 0A, 14 | clamp 0-255, UI 0-16, default 0; last two fixed, meaning UNKNOWN | L61250 |
| 09 | 01 | lift-off: 0 = 0.7 mm, 1 = 1 mm, 2 = 2 mm | default 0 | L61179, R17498 |
| 0D | 02 | wired polling Hz BE16 | up to 1000 in UI | L61184 |
| 0E | 02 | wireless polling Hz BE16 | up to 8000 in UI | L61190 |
| 0F | 09 | stage 0-5, DPI BE16, RGB, same RGB again | see below | L61196 |
| 10 | 01 | active stage 0-5 | default 2 | L61210 |
| 14 | 0A | lighting, see B5 | | L61150 |
| 15 | 01 | motion sync 0/1 | default 1 | L61215 |
| 18 | 06 | key binding, see B6 | | L61269 |

- 04: the vendor states that firmware rejects the **whole** command when sleep is 1-9999 ms or low-power is 1-99 ms; use 84 to
  verify.
- 0F: send one packet per stage. A disabled stage is sent as index followed by zeros. The purpose of the second RGB copy is
  UNKNOWN (INFERRED: separate wired/wireless or second LED). Defaults 400, 800, 1600, 3200 plus disabled 6400 and 12800
  (L1624).
- Polling: wireless models present one rate; wired gets `min(rate, 1000)`, wireless the full rate (R79143-79180). Rates are
  plain Hz here, unlike Part A. UI warns that a rate change may briefly disconnect the mouse.

Vendor save order (L62325): 10, 0F for each stage, 09, 15, 06, 07, 04 (then 84), 0E if changed (wireless models), 0D if
changed.

## B4. Queries
| Addr | Cmd | Len | Reply | Source |
|---|---|---|---|---|
| BB | 80 | 00 | firmware `[4].[5].[6]`; `0.0.0` over 2.4G = mouse not reached, retry over cable | L61138, L61791 |
| BB | 81 | 00 | serial; [4] = 42 'B' black, 57 'W' white; remaining format UNKNOWN | L61141, L62735 |
| BB | 82 | 00 | [4] backup battery status, [5] backup %, [8] main status, [9] main %; [6], [7] UNKNOWN | L61144, L62043 |
| BB | 84 | 00 | sleep ms BE32 at [4], low-power ms BE32 at [8] | L61266, L62019 |
| BB | 94 | 00 | current lighting; layout UNKNOWN, see below | L61147, L61170 |
| BB | 99 | 01 ([4]=01) | Identify: ASCII at [4..33], zero-terminated: `MOUSE_O3_WIRELESS`, `MOUSE_D3_WIRELESS` | L61448, L62766 |
| AA | 80 | 00 | receiver firmware `[4].[5].[6]` | L61477 |
| AA | EE | 00 | firmware of the receiver's second MCU, `[4].[5].[6]` | L61485 |
| AA | E0 | 00 | dock firmware `[4].[5].[6]` | L61469 |
| AA | E1 | 00 | [4] = 1 when a dock is attached | L61453 |
| AA | E2 | 00 | [4]: 0 no mouse, 1 charging, 2 charged, 3 fault; [5] = percent | L61461 |

Battery status: 0 missing, 1 charging, 2 discharging, 3 charged (L61648). AA commands need the 2.4G receiver. 94: never called
by the app (L62075); its parser is offset by one compared with every other reply. The obvious layout (mirroring command 14
from [4]) is INFERRED; do not rely on it.

## B5. Lighting (command 14)
| Offset | Meaning |
|---|---|
| 4 | effect id |
| 5 | wired brightness 0-100 (percent, not scaled) |
| 6 | wireless brightness 0-100; same as [5] if not separate |
| 7..8 | speed BE16, UI 0-100, at least 0A |
| 9 | 08, meaning UNKNOWN |
| 10 | 0 multicolour, 1 single colour |
| 11..13 | RGB; zero when multicolour |

Effect ids (L61112): 0 off, 1 Glorious (rainbow), 2 breathing single colour, 3 breathing, 4 seamless breathing, 5 steady, 6
Fairies, 7 Ghost, 8 Cascade, 9 Prismatic, 0A Wave, 0B Ripple. Unknown effects fall back to 0A. Default: effect 1, multicolour,
speed 50, brightness wired/wireless 100/50 (O3 Wireless, D3 Wired) or 60/60 (O3 Wired, D3 Wireless). No per-LED command exists
in the app. One write covers effect and brightness.

## B6. Key bindings (command 18)
`[4]=button [5]=type [6..7]=arg1 BE [8..9]=arg2 BE`

Buttons (L60828): left 00, right 01, middle 02, forward 07, back 08, DPI 13, dock button 15.

| Action | [5] | arg1 | arg2 |
|---|---|---|---|
| Disabled | 00 | 0 | 0 |
| Mouse button | 01 | 0 left, 1 right, 2 middle, 3 back, 4 forward | 0 |
| Wheel | 02 | 0 up, 1 down | 0 |
| Wheel tilt | 03 | defined, never sent; UNKNOWN | |
| Key without modifier | 04 | HID usage | same usage |
| Modifier key alone | 05 | mask | 0 |
| Modifier + key | 06 | mask | HID usage (0 if the key is itself a modifier; masks are OR-ed) |
| Consumer control | 07 | usage | 0 |
| Firmware function | 08 | 02 profile cycle, 06 battery check, 09 DPI up, 0A DPI down, 0E DPI shift | 0 |
| Macro | 09 | defined, never sent; UNKNOWN | |

Masks: L-Ctrl 01, L-Shift 02, L-Alt 04, L-Meta 08, R-Ctrl 10, R-Shift 20, R-Alt 40. Right Meta is missing in the vendor table
and goes out as type 04 usage E7. Consumer usages are those of A7, except that file explorer is 0194 (L60900).

Vendor gaps (L60870, L61269): profile up and down send the same code; stage up/down equal cycle up/down; DPI shift carries no
DPI value (target UNKNOWN); "launch program / site" sends consumer usage 0000, so it does nothing; macros are not available on
V3. The dock button is written with the same command to address BB; default is DPI up (L62145, L62224). **Hazard:** for an
unknown button name, or a target type without encoder, the vendor still sends the partly filled frame (L61269-61275).
`[4]=00 [5]=00` means *left button disabled*: return an error instead of sending.

## B7. Profiles, init, reset
- No on-board profile command is used. Profiles (3) live on the host. On a profile change the app sends **only** the lighting
  packet (L62105); DPI and bindings of the new profile do not reach the mouse until saved. An implementation should send
  performance settings and bindings as well. What the firmware's own profile function (type 08, arg 02) switches between is
  UNKNOWN.
- Start-up (L61707): wireless models only: if on the receiver, wait 1 s, query dock (E1, then E0) and poll E2 every 10 s if
  present; after 1 s query battery, then every 15 s (L61685). All models: read serial for the colour, wait 200 ms, read
  firmware (L61791, L72288). With receiver A300, send Identify (after 1 s) to tell O3 from D3 (L71863-71905, L62766). No
  settings are pushed.
- Reset (L62170) rewrites defaults with normal commands. No reset opcode.

## B8. Worked examples (zero-pad to 64 bytes)
```
Firmware                          03 BB 80 00
Battery                           03 BB 82 00
Identify                          03 BB 99 01 01
Dock charge state                 03 AA E2 00
Standby 7 min                     03 BB 04 08 00 06 68 A0 00 00 EA 60
Side/middle debounce 2 ms         03 BB 06 01 02
Left/right debounce 0 ms          03 BB 07 03 00 0A 14
Lift-off 1 mm                     03 BB 09 01 01
Wired 1000 Hz                     03 BB 0D 02 03 E8
Wireless 4000 Hz                  03 BB 0E 02 0F A0
Stage index 1 = 800 DPI, blue     03 BB 0F 09 01 03 20 00 00 FF 00 00 FF
Activate stage index 2            03 BB 10 01 02
Rainbow, 100/50 %, speed 50       03 BB 14 0A 01 64 32 00 32 08 00 00 00 00
Steady green, 100/100 %           03 BB 14 0A 05 64 64 00 32 08 01 00 FF 00
Motion sync on                    03 BB 15 01 01
Back = mouse back                 03 BB 18 06 08 01 00 03 00 00
Back = Ctrl+C                     03 BB 18 06 08 06 00 01 00 06
Forward = play/pause              03 BB 18 06 07 07 00 CD 00 00
```

Battery reply example (constructed): `03 BB 82 xx 03 64 .. .. 02 4B` = backup charged 100 %, main discharging 75 %.

# Part C - DANGEROUS: block these
1. **V3 bootloader entry is an ordinary report-03 frame on the same collection**, for mouse, receiver and dock. The bundled V3
   updaters show its shape: normal 4-byte header, then a payload that starts with the marker `59 4F 4C 4F` at [4..7]. The
   command byte is UNKNOWN. Refuse any outgoing report 03 that has this marker.
2. **Allow-list, not deny-list.** Permit only the commands in A3, B3 and B4. No erase, bootloader or factory-reset opcode for
   either family is visible in `index.js`, so an unlisted opcode must be assumed destructive. Never scan or fuzz command bytes
   on a real device.
   - Part A: allow only class/command pairs of A3 with [3] = 02 (or 00 for `00 81`).
   - Part B: allow only address BB or AA with the listed commands; AA is read-only (80, E0, E1, E2, EE).
3. **Never open bootloader devices**: 3794:A301, A311, A313, A315, A321, A323. A315 is not in `index.js`; the mouse and dock
   updaters name it as the "Dongle DFU" device (role INFERRED: receiver's second MCU). Bootloader IDs of the 258A family and
   of 320F:8888 are UNKNOWN: match on the exact known PIDs only.
4. **Vendor updaters** (`updateMouse.exe`, `updateDongle.exe`, `updateDock.exe`, downloaded per-model `.exe`) flash firmware.
   Not needed for configuration.
5. Not destructive, but keep at least one left-click binding: the left button (A: 01, B: 00) can be disabled.

# Verification
Second, independent pass over `index.js`, the renderer bundle and the native add-on; static only. **Nothing was tested on
hardware.**

- Re-derived from code before comparison: every layout in A3, B3, B4, B5, B6, action tables, macro stream, ids, delays. All 37
  examples were recomputed by script and match. Device tables were compared by a second parser.
- Report ID: read shift (+1) and unshifted write both confirmed in the disassembly; consistent with the status byte test (part
  A) and the receiver unwrapper (part B).
- Corrected: write spacing, un-awaited writes, V3 default brightness, V3 start-up, debounce short form, bootloader PID A315;
  hazards added.

Still unverified, part A: descriptor length; lift-off value meaning; debounce mode detection; status A3 and status while the
mouse sleeps; sleep command `00 07`; macro limits; events `04 02` / `04 06`; whether 320F:8888 and 3794:A100/A101 accept all
commands. Part B: reply header echo; 94 layout; [9] of the lighting frame; second RGB of 0F; Bluetooth; macros; DPI shift
target; input events.
