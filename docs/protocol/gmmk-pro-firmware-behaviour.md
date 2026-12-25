# GMMK PRO ISO: what the firmware does with our frames

Result of a static analysis of two vendor application images. What has been tried on a keyboard since then is
in [hardware-tests.md](hardware-tests.md).
Frame layouts are in [gmmk-pro-gmmk2.md](gmmk-pro-gmmk2.md) and
[gmmk-pro-gmmk2-keymap.md](gmmk-pro-gmmk2-keymap.md); this file says what the keyboard does with them.

## Sources and marks

| Short | Image | Load address |
|---|---|---|
| **0017** | application of the vendor package `1.0.3_v0017_20220525_GMMK_Pro_ISO_Firmware` | `0x08007000` |
| **0009** | application inside the vendor's rev1 ISO recovery image (file name says V0009, its USB descriptor says version `0010`) | `0x08007000` |

`17@addr` and `09@addr` are addresses in these images. The test board runs **0007**, which was not
available. Behaviour that is equal in 0009 and 0017 is the best evidence for 0007, but still a guess.

- **both**: seen in both images. **0017 only** / **0009 only**: differs.
- INFERRED: follows from the code, but one step is an assumption. UNKNOWN: not resolved.
- "off N" is the offset in the 256-byte frame, report ID at offset 0.

## 0. Short version

1. 0009 and 0017 **can be read back** (`0x81`-`0x88`), without writing flash. 0007 can too, as tested.
2. Every write command erases a flash sector at once. There is no wear levelling and no "unchanged" check.
3. Every accepted frame is acknowledged by an input report `04 F8 <cmd> AA`.
4. The polling rate setting **does nothing**. Off 9 of that frame turns on a report for every key press.
5. Macro repeat modes "while held" and "toggle" are the reverse of the vendor application's table.
6. Input latency can only be set by the host in 0017. 0009 ignores these bytes.
7. Never send `0x30`, never send `0x01` with off 2 = `0xFF`, never send `0x09`.

## 1. Transport

Report handler 17@08008780, 09@08008598; command processor 17@0800EE68, 09@0800E68C (both).

- Only frames of exactly 256 bytes with byte 0 = `0x07` are accepted.
- The USB handler only stores the frame. The main loop processes it later. There is **one** pending
  command and one shared work buffer, so a frame that arrives too early replaces the one before it. The
  waits between frames are therefore necessary.
- It can also **damage stored data**: the USB handler copies the payload of every command below `0x80`
  except `0x01` into the work buffer (17@080088C0, 09@080086CC), and the main loop still needs that
  buffer *after* the sector erase in `0x02`, `0x03`, `0x04`, `0x05`, `0x06` page 0 and in the effect save
  that follows `0x01` and `0x03` (17@0800E7C8, 09@0800DFEC). A following `0x01` is harmless here.
- An erase is waited for up to about 255 ms. INFERRED: 100 or 150 ms after `0x04`, `0x05` or `0x06` page 0
  is enough for a typical chip but not guaranteed; about 400 ms is. `0x03` does five erases, so give it
  the 550 ms of the commit unless `0x01` follows.
- `SET_REPORT` length is not limited. 257 bytes and more are ignored, and from 265 bytes on they
  overwrite the work buffer. Send exactly 256.
- Each accepted frame, also one with an unknown command, is answered at once with the 9-byte input
  report `04 F8 <cmd> AA 00 00 00 00 00`. It means "received", not "done", and it is dropped
  silently when the endpoint is busy.
- If a flash erase does not finish after about 255 polls of 1 ms, a fault flag is set. The main loop
  then stops processing commands and blinks the lights. INFERRED: only a power cycle helps.

## 2. Reading back (question 1)

Works in both images. Send a normal `SET_REPORT` with the read command, wait, then `GET_REPORT`
(feature, report ID 7).

- `GET_REPORT` (17@0800F8AE, 09@0800F062) returns the same RAM buffer that `SET_REPORT` filled, for any
  report ID. Its length is the `wLength` of the **last SET_REPORT**, not of the GET, and 0 if there was none
  since power-on. Always send and request 256 bytes.
- A keyboard LED output report (Caps Lock, one byte) between the two sets that length to 1 and
  overwrites byte 0. Repeat the read if the answer is short.
- Answer: byte 0 = `0x00` (not 7), [1] = command, [2] and [3] as sent (`0x82`: [3] = 0), [4]-[7] = 0,
  [8]-[255] = data.
- Before the main loop has run, the buffer still holds the request, but **byte 0 is already 0** because the
  USB handler clears it. Byte 0 therefore says nothing. Put a nonzero marker into off 4 of the request:
  no read command uses it, and it is cleared after the data was copied, so 0 means the answer is complete.
- INFERRED: `0x81` with this marker and the *same* profile and layer is also a way to wait for the end of
  `0x02`, `0x04`, `0x05`, `0x06` or `0x07`, because it is only answered after them and its request does not touch
  the work buffer. It is **not** valid after `0x01` or `0x03`: their effect save runs later, and event `F2` is
  only sent after it. Keep the 550 ms there. Send it only after the normal wait: there is one pending command, so
  a `0x81` that arrives before the main loop has picked up the write **replaces the write** and is still
  answered. Only reading the data back proves that a write was done.
- No flash writes. Side effect: any command `>= 0x80` stores [2] and [3] as the "last slot", which
  `0x02` uses (section 4.2). Always send a valid profile and layer there.

| Command | Request | Answer from off 8 |
|---|---|---|
| `0x81` | - | 8 active profile, 9 active layer, 10 effect, 11 Win lock, 12 per-key overlay, 13 Caps indicator off |
| `0x82` | [2] effect | parameters of the effect as sent with `0x02`; see the bug below |
| `0x83` | [2] profile, [3] layer | key map: 120 types from 8, 120 values from 128 |
| `0x84` | [2] profile, [3] layer | macro modes, 2 bytes per key index |
| `0x85` | [2] macro ID | macro events, 248 bytes |
| `0x86` | [2] profile, [3] layer, [5] page | per-key colours of that page |
| `0x87` | valid slot | settings of all nine slots, see below |
| `0x88` | - | 8 and 9 as sent with `0x08`; 10 always 1 |

`0x89` and above are **not answered** in either version: only the acknowledgement is sent and the buffer
keeps the request. The 0017 command processor has code for `0x89` (the table of `0x09`), but its USB handler
only passes on `0x81`-`0x88` (17@080087D6), so that code is never reached.

**`0x87`**: record of slot n = `(profile-1)*3 + layer` (1-9) starts at `8 + 16*(n-1)`:

| +0 | +1 | +2 | +3 | +4 | +6 | +7 | +8 | +9 |
|---|---|---|---|---|---|---|---|---|
| profile | layer | effect | Win lock | overlay | per-key brightness | brightness | light zones | latency |

Off 158 holds the Caps indicator setting, which is global. This is the best frame for a first read test.

**`0x82` bug** (both): byte 2 is used as the effect *and* as the profile. The page read is
`effect*16 + (byte2-1)*3 + byte3 - 1`, so with byte 2 = effect the wrong slot comes back.
INFERRED and untested: byte 2 = `e`, byte 3 = `16*E + n + 3 - 19*e` (must be 0-255) reads effect `E` of
slot `n`; `e` = 0 works up to effect 15, then E=16 needs e=1, E=17 e=2, E=18 e=3. Afterwards send another
read with a valid slot.

## 3. Flash (question 2)

Profiles, macros and settings are in an **external SPI NOR flash** with 4 KiB sectors (read
17@0800E4AC, erase 17@0800E558, page write 17@0800E440 and 17@0800E70E; identical code in 0009).

- Writes happen immediately for each command, not only at `0x01`.
- Sectors have fixed addresses. There is **no wear levelling** and **no compare before write**.
- About 100,000 erase cycles per sector is typical for such parts (general knowledge, the chip type is
  UNKNOWN). Normal use is harmless. Loops, live previews and sliders that send frames are not.

| Sector | Content |
|---|---|
| 0 | active profile and layer |
| 5 | settings of all slots (`0x07`) |
| 10 | data of `0x08` |
| `k-3`, `k-2`, `k-1` with `k = 16*(profile-1) + 5*layer` | per-key colours, key map, macro modes |
| `0x32`-`0x41` | macros, 16 IDs per sector |
| `0x64` + effect | parameters of the effect, one 256-byte page per slot |

| Command | Sector erases |
|---|---|
| `0x01` | sector 0 once, then a refresh: effect sector once, sector 5 twice (17@0801247C-080124A6, 09@08011B5C-08011B88) |
| `0x02` | effect sector once |
| `0x03` | own sector once, plus the complete `0x01` chain for the active slot |
| `0x04`, `0x05` | once each; one `0x05` rewrites the sector shared by 16 macros |
| `0x06` | page 0 once, page 1 none, page 2 sector 5 once |
| `0x07` | sector 5 once |
| `0x08` | sector 10 once |
| `0x81`-`0x88` | none |

Changes made with Fn keys also write. Power loss while sector 0 is erased has a bad result: at start a
profile byte other than 1-3 is taken as "empty" and factory key maps, settings and effect parameters are
written for all slots (17@08008300, 09@08008168). Per-key colours and macros stay, except that 0017 also
erases the colours of layer 1 of profiles 2 and 3 and macros 0-15 (17@080083EA). Sector 5 is erased most
often, and nothing repairs it at start: a loss there leaves all nine slots with settings of `0xFF` until
`0x07` is sent for each. Tell the user not to unplug the keyboard while something is being saved.

## 4. Bytes read by each command (question 3)

Profile and layer are 1-3. Only `0x01` checks them. In `0x03`, `0x04` and `0x06` a wrong value is used to
compute a sector number, so it erases somebody else's data. In `0x07` it writes outside the slot record in
RAM and then saves sector 5, which can change the Caps indicator byte but erases no foreign sector.

### 4.1 `0x01` select / commit

- [2] profile, [3] layer. 0 or a value from 4 up becomes 1 (both).
- **[2] = `0xFF` is a factory reset** (chip erase and restart, both).
- Reloads the slot from flash, then sends events `F1` and `F2`.

### 4.2 `0x02` effect parameters

| Off | Meaning |
|---|---|
| 2 | effect 0-18. **Not checked.** From 19 up it overwrites the RAM key map or other RAM and erases sector `(0x64 + effect) mod 256`: unused ones up to 155, **profile and macro data from 156 up** |
| 8 | speed value: 0 is fastest, larger is slower. No clamp, but the firmware's own keys use **1-20** |
| 9, 12 | stored, never used. Brightness comes from `0x07` off 8 |
| 10 | colour index: 0 = the RGB value, 1 = multicolour. 0017 also: 2-9 = red, orange, yellow, green, azure, blue, violet, white |
| 11 | **0017 only: run direction** 0 or 1, toggled by Fn + minus. It mirrors the animation phase (17@0800C35C, 17@0800BB44). Loaded for effects 1-4 and 13. 0009 stores it but always runs one direction (09@08010F38) |
| 15-17 | red, green, blue |

- **Slot**: the frame has no slot. The firmware uses profile and layer of the last frame that carried
  them: `0x03`, `0x04`, `0x06`, `0x07` or any `>= 0x80`. **`0x01` does not set it**, and it is not the active
  slot. After power-on it is 0/0; then the parameters land in a RAM buffer and are lost, and the flash
  sector is rewritten unchanged. So always send `0x07` for the same slot directly before `0x02`.
- After `0x02` the live effect is set to 0, so the lights stay dark until the next `0x01`.
- Some effects always run with speed value 20: 0, 1, **6** (breathing) and 17 in 0009 (09@08011A12,
  09@08011D62), but 0, 1, **7** (static) and 17 in 0017 (17@0801232C, 17@080126D2). So the breathing speed
  can only be set in 0017.
- The step time grows with `1 + value/20` (09@08011D76): 0 is twice as fast as 20, and 100 is three times slower
  than 20.

### 4.3 `0x03`, `0x04`, `0x05`

- `0x03`: [2] profile, [3] layer, [8]-[247]. No checks. Then it reloads the active slot like `0x01`.
- `0x04`: [2] profile, [3] layer, [8]-[247].
- `0x05`: [2] macro ID, [8]-[255].

### 4.4 `0x06` per-key colours

- [2] profile, [3] layer, [5] page 0-2, [8]-[207] forty records. **Off 4 (`0x53`) is not read.**
- **Off 6 is the brightness of the per-key colours, 0-20**, not a matrix width. It is saved with page 2.
- Page 0 erases the sector and pages 1 and 2 only add to it. Always send 0, 1, 2, in this order.
- Page 3 and up is not checked and writes past the RAM table.

### 4.5 `0x07` settings of a slot

| Off | Meaning | Versions |
|---|---|---|
| 2, 3 | profile, layer | both |
| 4 | effect; no check, 19 and up must not be sent | both |
| 5 | **Win lock**: 1 removes left and right Meta from the keyboard reports (17@0800F9FC, 17@0800FAC0; 09@0800F1B0, 09@0800F274). Same switch as Fn + Meta | both |
| 6 | **1 = draw the per-key colours** over the effect, 0 = do not | both |
| 7 | **Caps Lock indicator on the side lights: 0 = on, other = off.** One value for all slots | both |
| 8 | brightness 0-20, PWM value `b*b*255/400`. No clamp, above 20 wraps | both |
| 9 | light zones: 0 all, 1 side lights off, 2 only side lights | **0017 only** |
| 10 | latency: matrix scan interval in ms, limited to 2-16 when used | **0017 only** |

- Live at once: only the Caps indicator, in 0017 also zones and latency. Effect, **brightness**, Win lock and
  overlay are stored at once but show only after the next `0x01`.
- 0009 ignores off 9 and 10 and stores its current values instead. There the latency can only be
  changed on the keyboard (Fn + D). 0007 ignores the latency too, as tested.
- The live values change also when the frame names a slot that is not active.
- Win lock is applied to normal keys and combinations. Macros use another path without it.

### 4.6 `0x08` polling rate

- Off 8 (rate code) is stored but **never used**. The endpoint interval is fixed at 1 ms. The setting
  has no effect in either version.
- **Off 9 = 1 turns on a report for every key press** (`F8`, section 8). RAM only, 0 after power-on.
- Off 10 nonzero stops the LED refresh, **in both versions** (17@0801271A, 09@08011DA6). RAM only, 0 after
  power-on. Keep it 0.

### 4.7 `0x09` (0017 only, dangerous)

Stores a table of right-hand modifiers for combinations. Its sector is the key map sector of the next
layer (layer 3: per-key colours of the next profile; profile 3, layer 3: macros 0-15), so it destroys
data. 0009 only acknowledges it. **Do not send it.**

## 5. Encoder (question 4)

- **Press** is a normal matrix key with key index 14 (equal table in both). Any action can be assigned.
- **Rotation is hard-coded** to volume up and down (consumer `0xE9`, `0xEA`; 17@0800E1BC, 09@0800D9DC). It is
  not in the key map and sends no event on report 4.
- Fn + press is mute, also with a changed key map, because the Fn layer is a fixed table.

## 6. Key actions (question 5)

Dispatch 17@08011CD8, 09@080113DC. The type is the byte in the first table, the value the one in the second.

| Type | Values | Notes |
|---|---|---|
| `1`, `2` | HID usage | identical in the firmware. `0xE0`-`0xE7` are modifiers. Value 0 = key does nothing |
| `3` | 0-17 | media, table equal in both. 10 = browser stop, 13 = bookmarks, 0 = consumer `0x183`. **18 and up read past the table** |
| `5` | macro ID 0-255 | section 7. Never assign an ID that was not written |
| `6` | 0009: 1-13, 0017: 1-20 | keyboard functions, see below |
| `7` | - | launch: event `F7` only |
| `8` | 1-4 | 1 profile +1, 2 profile -1, 3 layer +1, 4 layer -1, wrapping 1-3 |
| `9` | 1-7 | mouse: 1 left, 2 right, 3 middle, 4 back, 5 forward, 6 wheel up, 7 wheel down |
| `0xE0` + mask | HID usage | key with left modifiers: 1 Ctrl, 2 Shift, 4 Alt, 8 Meta. **Masks can be added** (both) |
| `0`, `4`, `11` and up | - | ignored (10 is an internal media type in 0017) |

Note type 8: 1 counts **up**.

Type 6: 1/2 brightness down/up, 3/4 slower/faster, 5 arms the reset sequence, 6 colour, 7 zones,
8/9 effect next/previous, 10/11 internal Ctrl/Alt flags, 12 Win lock, 13 latency; 0017 also 14/15 latency
8/16, 16/17 profile +/-, 18/19 layer +/-, 20 the flag of `0x02` off 11.

**Which usages work** depends on the path:

| Path | 0009 | 0017 |
|---|---|---|
| Types 1 and 2, up to 6 keys held (raw boot-format report, usages 0-255) | all, **F13-F24 too** | same |
| Types 1 and 2, 7th key and up (bit field) | up to `0x57` | up to `0x67` |
| Combination `0xE0` + mask (bit field) | up to `0x57`; above that only the modifier is sent | up to `0x67` |
| Macro events (bit field) | up to `0x67` | up to `0x67` |

- The ISO key next to left Shift is `0x64`. As a normal key it works in both. **In a combination it does
  not work in 0009**, and there it is also lost as the 7th held key.
- In bit fields `0x68`-`0x6F` come out as other usages (`0x87` and up), and 0009 treats `0x58`-`0x5F` as
  `0x60`-`0x67` (7th key only). Higher values hit bytes behind the table. Do not send them.
- **Fn is a fixed position** (matrix row 9, column 2; key index 109). Value `0xA0` on another key does not
  make it Fn, and another value on index 109 does not remove Fn.
- 0017 only: combination values `0xF0`, `0xF1`, `0xF5` as *type* act like Fn, Fn+Ctrl, Fn+Ctrl+Alt plus a key.
  Type or value `0xFF` can press all left modifiers. Do not use either.
- 0017 only: a combination also **adds right-hand modifiers** (17@08011C80) from a table that is loaded from
  the key map sector of the next layer (17@08011A66). A table byte of `0xE0` and up adds its low four bits.
  On layers 1 and 2 this happens only if the same key is a combination on the next layer. On **layer 3** the
  table is per-key colour data of the next profile, or macro 0 for profile 3. After a factory reset it
  is `0xFF`, so **every combination on layer 3 also presses right Ctrl, Shift, Alt and Meta**.
  0009 has no such table.

## 7. Macros (question 6)

Step function 17@0800D57C, 09@0800CEE8 (area); start and stop 17@08012030, 09@08011724.

- IDs 0-255 are stored once for all profiles. The repeat mode belongs to key index, profile and layer.
- Event: 15-bit delay in ms, bit 15 = press, then the usage. `0xE0`-`0xE7` are modifiers, **`0xB0` + n is
  mouse button bit n** (0 left, 1 right, 2 middle). Other keys: up to `0x67`.
- The list ends where the **usage of the next event is 0**. Only 248 data bytes reach the flash page of
  256, and the last 8 are left over from older data. So **81 events is the safe maximum**. With 82 the end
  check reads a leftover byte.
- Mode, 16 bit, high byte first (both):

| Value | Behaviour |
|---|---|
| `N` = 1-65534 | play N times |
| **`0x0000`** | **repeat while the key is held** |
| **`0xFFFF`** | **repeat until a macro key is pressed again** |

  The vendor application sends `0xFFFF` for "while holding" and `0` for "toggle", which is the reverse.
  A keyboard with 0007 behaves like the table above ([test](hardware-tests.md)).
- Release with mode `0x0000`: 0009 stops at once, 0017 finishes the running pass.
- 10 ms between passes. Pressing any macro key while one runs stops it and starts nothing. Exception: in
  mode `0x0000` (0009: while it runs, 0017: after the release) a second press restarts the *old* macro.
- INFERRED: a key with a macro ID that was never written runs through erased flash. Each `0xFF` event waits
  32.8 s and presses no key, but the macro counts as running, so the next macro key only stops it.
  Write the macro before the key map.

## 8. Input events, report ID 4 (question 7)

All are 9 bytes.

| Code | Content | Versions |
|---|---|---|
| `F1` | [2] profile, [3] layer, [4] effect, [5] Win lock, [6] overlay, [7] Caps indicator, [8] **1 = caused by the host, 2 = by the keyboard** | both |
| `F2` | [2] profile, [3] layer, [4] effect, [5] speed value, [6] brightness 0-20 | both |
| `F7` | launch key: [2] `0x80`+row on press, row on release, [3] column | both |
| `F8` | [3] = `0xAA`: command [2] was received. Otherwise key press, [2] `0x80`+row, [3] column (only after `0x08` off 9 = 1; no release) | both |
| `F9` | colour changed: [2] effect, [3] colour index, [4]-[6] RGB if the index is 0. Not for effects 0, 1, 5, 13, 18 | both |
| `FA` | direction changed: [2] effect, [3] value of `0x02` off 11. Not for effect 3 | 0017 only |

- `F1` and `F2` also follow a host `0x01` or `0x03`. Use [8] of `F1` to ignore your own changes.
- **`FA` is not the encoder** and `F9` is not a multicolour on/off event, unlike the vendor application's
  handler suggests. The encoder sends no event.
- Key index = row*20 + column. The column is 0-14 in practice.

Combinations on the keyboard (fixed table):

| Keys | Action |
|---|---|
| Fn + Up / Down | effect forward / back |
| Fn + Ctrl + Down / Up | profile +1 / -1 |
| Fn + Ctrl + Alt + Down / Up | layer +1 / -1 |
| Fn + W / S | brightness |
| Fn + Left / Right | slower / faster |
| Fn + X | colour (0009: switches index 0 and 1, effect 18: 0-3; 0017: 1-9, so it never returns to the RGB value) |
| Fn + 1 | light zones |
| Fn + D | 0009: latency 16, 8, 2 in turn. 0017: hold and press 1, 2, 3 for 2, 8, 16 ms |
| Fn + minus | direction, `0x02` off 11 (0017) |
| Fn + Meta | Win lock |
| Fn + F1-F11 | computer, browser, calculator, player, previous, next, play, stop, mute, volume down, up |
| **hold Fn, then Esc, F1, F3, F5** | **factory reset** (both) |

## 9. Per-key colours and side lights (question 8)

- With `0x07` off 6 = 1 the per-key colours are drawn after the effect, on every effect and also with
  "LED off" (17@08008162, 09@08007FC4). A key whose record has mode 0 keeps the colour of the effect. A page
  that was never written (all `0xFF`) draws nothing.
- Record mode: 0 = not set, `0xFF` = steady, other values = breathing.
- The side lights are LED indices 15-18, 35-38, 55-58, 75-78 (equal table in both). They take part in
  effects and in the per-key colours. Which half is left or right is UNKNOWN.
- While Caps Lock is on and `0x07` off 7 = 0, the side lights blink, red when the effect is off. This
  hides their own colours.
- Per-key brightness (`0x06` off 6) is separate from the effect brightness.

## 10. Never send

| Frame | Effect | Versions |
|---|---|---|
| **`0x30`** | writes the update request into the MCU flash (`0x08020800`), **erases the complete external flash** (all profiles, macros, settings) and restarts into the bootloader | both |
| **`0x01` with [2] = `0xFF`** | chip erase and restart: factory reset | both |
| **`0x09`** | overwrites key map, colours or macros of another slot | 0017 |
| `0x02` with effect 19 or more | RAM corruption, wrong sector erased (user data from 156 up) | both |
| `0x07` with effect 19 or more | stored without a check; the next `0x01` writes outside the RAM table | both |
| `0x06` with page 3 or more | writes past the RAM table | both |
| `0x03`, `0x04`, `0x06` with profile or layer outside 1-3 | foreign sector erased | both |
| `0x07` with profile or layer outside 1-3 | writes outside the slot record | both |
| `0x08` with [10] nonzero | lights stop refreshing until power-off | both |

Other command values were seen to be acknowledged and then ignored. Do not scan for commands anyway:
0007 may have others.

## 11. Suggested first hardware tests

Reads only, in this order, with the raw answer saved to a file:

1. `0x81` with a valid slot in [2], [3]. Expect profile and layer of the active slot at off 8 and 9.
2. `0x87`. Expect nine records that start with 1/1, 1/2, 1/3, 2/1 and so on.
3. `0x83`, `0x84`, `0x86` for each slot: a complete backup before the first write.
4. Only if 1 to 3 match: write `0x07` with unchanged values, then read `0x87` again.

Set off 4 of each request to a marker such as `0x5A`. If 0007 does not know a command, `GET_REPORT` returns
the request with the marker still in place. Byte 0 is 0 in both cases.

## 12. Open points

- 0007 beyond what [hardware-tests.md](hardware-tests.md) shows.
- Left and right half of the side light indices.
- Real erase time of the chip, and with it the shortest safe wait between frames.
- Type of the external flash chip and its rated cycles.

## Verification

Second, independent pass over both images (static analysis only). Each answer was derived from the USB
handler, the command processor and the main loop of 0009 and 0017 before it was compared with this file.

Confirmed in both images:

- Read-back: dispatch, offsets, flash addresses and copy length of `0x81`-`0x88`, the `GET_REPORT` length
  rule, the `0x82` bug and the arithmetic of its workaround. No read command reaches an erase or a
  program routine.
- Flash: the complete list of callers of the erase and program routines, the sector map, one erase per call,
  no compare, no wear levelling.
- `0x30` and `0x01` with `0xFF`: both end in the chip erase (17@0800E310, 09@0800DB34) and a restart; only `0x30`
  sets the update request.
- Macro modes, end check and the 81-event limit; type 8 value 1 counts up; the `0x57` and `0x67` limits, by
  decoding the tables together with the HID report descriptor; media, key index and side light tables.
- Encoder, event layouts, Fn table and the reset sequence.

Corrected or added in this pass:

- `0x89` is not readable; it was listed as a 0017 command.
- Byte 0 of the answer cannot show whether it is ready; use the marker in off 4.
- A frame sent too early can damage stored data, not only get lost.
- `0x01` erases sector 5 twice in 0009 too.
- `0x08` off 10 stops the lights in 0009 too.
- `0x02` off 11 is the run direction and works only in 0017.
- Fixed-speed effects differ between the versions (6 or 7).
- Effect and slot values out of range: which sectors are really hit.
- Which `0x07` values are live at once, and that sector 5 is not repaired after a power loss.
- 0017 adds right-hand modifiers to combinations on layer 3.

Not verified in this pass: everything about 0007, all timing on the real chip, and everything marked INFERRED or
UNKNOWN. Later tests with 0007 are in [hardware-tests.md](hardware-tests.md): `0x01` to `0x07` and
reading with `0x81` to `0x88` work there, which fits this file.
