# Firmware updates: all families except GMMK Pro / GMMK 2

Scope: GMMK 3 (wired, wireless, HE), GMBK, GMMK Eternal, all mice, receivers, dock, mousepad, headsets.
GMMK Pro, GMMK 2 and Numpad are covered separately; they are mentioned only where they share a protocol.

Method: static analysis only, December 2026. No vendor program was run and no device was touched. Every
protocol below is therefore **untested by us**. Third-party test claims are attributed.

Conventions

- `J:n` = line n of `out/main/index.js` in CORE 2.1.25.
- `exe@addr` = virtual address in a vendor updater, read from its disassembly.
- **INFERRED** = follows from evidence but not shown directly. **UNKNOWN** = not established.
- Bytes are hexadecimal, offset 0 is the HID report ID.
- Rating: **easy** = protocol known, image readable. **hard** = substantial reverse engineering left.
  **blocked** = no usable package, or the payload is protected. "Medium" marks cases in between.

## 1. Summary

| Family | How CORE updates it | Protocol in readable JS? | Image | Native Linux updater |
|---|---|---|---|---|
| GMMK 3 / 3 Pro wired; USB part of 3 Pro wireless | downloaded `FWUpdate.exe` | no, decoded from the exe (section 3) | plain | **easy**, needs hardware test |
| GMMK 3 Pro wireless receiver | second `FWUpdate.exe` | no, decoded from the exe (section 4) | plain | **easy to medium** |
| GMMK 3 HE / Pro HE (Magneton) and receiver | downloaded native tool over gRPC | no | plain | **hard**; related protocol is public |
| GMBK 75 | same exe as GMMK 3 | no, decoded | plain | **easy**, needs hardware test |
| GMMK Eternal 96 | host exe plus DLL | no | encoded | **hard** |
| Model O2 / D2 / I2 / O2 Mini wired | same exe as GMMK 3 | no, decoded | plain | **easy**, needs hardware test |
| Model O2 / D2 / I2 / O2 Mini wireless | two PixArt-type exes | no, but publicly documented | plain | **easy** (mouse), **medium** (receiver) |
| Model O/D/O-/D- wireless v1, O Pro, Series One/2 Pro, O2/D2 Pro, O Classic | two self-extracting exes | no | password-protected archive | **blocked** |
| Model I v1 | in-process native add-on | no | encrypted or scrambled | **hard** |
| Model O wired v1, Model O Eternal mouse | no active path found | no | no package | **blocked** |
| Model O3 / D3 (V3) and receiver | `v3-updater` helpers | partly (section 6) | plain, nRF part signed | **easy**, open precedent |
| V3 dock | `updateDock.exe` | partly | plain Intel HEX | **medium** |
| GMP 2 GLED mousepad | downloaded `FWUpdate.exe` | no, mostly decoded (section 7) | plain | **medium** |
| Headset A2 (GHS Eternal RGB) | exe plus Realtek DLL | no | plain | **hard** |
| Headset A5 (GHS Wireless / InfinitePlay) | exe plus Realtek DLL | no | mostly plain; device check UNKNOWN | **hard** |
| 342D:E391 dock, 0BDA:8773 headset, some kits | no package in the manifest | - | - | **blocked** |

## 2. The general update flow in CORE

1. CORE reads `https://gloriouscore.nyc3.digitaloceanspaces.com/CORE2/versions-manifest.prod.json` (J:4211).
   It lists a version and a download URL per device. All 61 URLs answered with HTTP 200 on 2026-12-22.
2. The update service downloads and unpacks the zip (J:38634, J:38746) and calls the family handler.
3. Most handlers start a vendor Windows program and exchange text with it over a local TCP socket:
   `START` and `GETPROGRESS` out, a percentage, `PASS` or `FAIL` back (example J:49720). None of this is
   the flashing protocol, and none of it is needed on Linux.

**Integrity.** Only the A5 headset package is checked: SHA-256 from the manifest plus a detached Ed25519
signature (J:64926, J:65960). We checked the current A5 zip against both and it matches. For every other
family CORE verifies nothing. A Linux tool should pin SHA-256 values itself for each supported package.

**gRPC OTA messages** (J:39153, `upgradeOTAGATT` J:39654) are only definitions. No call was found. CORE uses
`upgradeDev` (J:39668), and only for the HE family.

## 3. The common USB bootloader ("report 07")

One identical updater (SHA-256 `c06c9289720a...`) is shipped for GMMK 3 wired, GMMK 3 Pro ISO wireless (USB
part), Model O2/D2/I2/O2 Mini wired, GMBK and Numpad. The builds in the GMMK 3 Pro ANSI wireless (`110fbb7e64c3...`)
and GMMK Pro (`325e94a2c35f...`) packages contain the same three command constants, so the same protocol is
INFERRED for them.

All messages are HID **feature reports with ID 07**. Addresses refer to the `c06c9289` build.

| Step | Report | Evidence |
|---|---|---|
| Enter bootloader | `07 30`, rest zero. Sent to the normal device at its full feature-report length (264 bytes per `info.ini`) | exe@4049a6 |
| Wait | device re-appears with the bootloader VID/PID | exe@405510 ff, leftover vendor log |
| Write block *i* | 2056 bytes: `07 32`, [2] = *i*, [3] = last index, [4..5] = checksum, [6..7] = 0, [8..] = 2048 data bytes | exe@404dc6-404e6b |
| Restart | wait 3 s, then `07 30` again, 2056 bytes, rest zero | exe@404fb0-405003 |

- Last index = file size / 2048, rounded down. Blocks run from 0 to that index inclusive, so an exact multiple
  of 2048 yields one extra block without file data.
- Checksum = sum of all file bytes, low 16 bits, **high byte first**. It is filled in only in the last block and
  is zero before that (exe@404e16-404e2b).
- The file buffer is cleared to zero first, so the tail of the last block is zero-padded.
- Pause 100 ms after each block. A failed write is repeated, with an error reported after about 20 attempts
  (exe@404e71-404f71).
- Nothing is read back: the host detects success only by the device returning. What the bootloader does on a bad
  checksum is UNKNOWN.

**Images** are plain ARM Cortex-M code. Reset vectors are `080071xx` (GMMK 3, mice), which points to an
application start at `08007000` behind a 28 KB bootloader (INFERRED). For GMBK (reset `0800F9C9`) the start
address is UNKNOWN. The bootloader is not in the package. An interrupted update should therefore leave the
bootloader intact (INFERRED).

**Bootloader IDs** from the `info.ini` files. Several are missing from CORE's device table; add all of them to
the deny-list of the configuration tool.

| Device | Normal | Bootloader |
|---|---|---|
| GMMK 3 Pro wired ANSI 100 / 75 / 65 | 342D:E3C5 / E3C6 / E3C7 | 2442:B051 / B053 / B052 |
| GMMK 3 wired ANSI 100 / 75 / 65 | 342D:E3C8 / E3C9 / E3CA | 2442:B051 / B053 / B052 |
| GMMK 3 Pro wired ISO 100 / 75 / 65 | 342D:E3CE / E3CF / E3D0 | 2442:B059 / B058 / B057 |
| GMMK 3 wired ISO 100 / 75 / 65 | 342D:E3D1 / E3D2 / E3D3 | 2442:B065 / B064 / B063 |
| GMMK 3 Pro wireless ANSI 100 / 75 / 65 | 342D:E3CB / E3CC / E3CD | 2442:B056 or B054 / B055 / B056 or B054 |
| GMMK 3 Pro wireless ISO 100 / 75 / 65 | 342D:E3D4 / E3D5 / E3D6 | 2442:B070 / B069 / B068 |
| GMBK 75 ANSI / ISO | 3794:B000 / B001 | 3794:B002 / B003 |
| Model O2 / D2 / I2 / O2 Mini wired | 320F:823A / 825A / 831A / 827A | 320F:B00E / B01A / B011 / B01B |

**Main risk.** ANSI and ISO, and Pro and non-Pro, share bootloader IDs. Once a board is in the bootloader, its ID
does not identify the model. The tool must remember the model it saw *before* entering the bootloader.

### 3.1 GMMK 3 and GMMK 3 Pro

- Handler J:47106-47262. For wireless models the USB part runs first, then the receiver part.
- MCU of the wired boards: WB32FQ95 with the WB32 ROM bootloader, according to Glorious' own QMK branches
  (section 9). MCU of the wireless USB part: UNKNOWN.
- Second route for wired boards: WB32 DFU with the open `wb32-dfu-updater_cli`. A third party reports bootloader
  ID `342D:DFA0` and successful flashing on a GMMK 3 Pro 75% ISO wired (gmmk3linux, section 9).
- **Returning to stock.** The vendor package holds only the application. If a QMK image is written from the start
  of flash it presumably overwrites the vendor bootloader (INFERRED), and this package alone would then not
  restore the board. A complete stock image for GMMK 3 was not found. Dump the flash before any QMK experiment
  if the chip allows it (UNKNOWN).

### 3.2 GMBK 75

- Handler J:49618-49866, packages `pickaxe-ansi-1.8.0` and `pickaxe-iso-1.8.0`.
- A QMK port in the public fork of `GloriousThrall` names WB32FQ95 and `wb32-dfu` (section 9), so the WB32 DFU
  route should work here as well (INFERRED).

### 3.3 Model O2 / D2 / I2 / O2 Mini wired

- Handler J:60171, update J:60298. MCU UNKNOWN. No open firmware and no recovery method found.
- Model D- 2 wired (320F:832A) has no package: **blocked**.

## 4. GMMK 3 Pro wireless receiver

- Normal IDs 342D:E3E6-E3E8 (ANSI) and E3FB-E3FD (ISO), older units also 3151:4038. Bootloader **3151:4039**,
  usage page FF01, usage 01. Normal collection: usage page FFFF, usage 02. Reports: 65 bytes, ID 00.
- `firmware.bin`: 41,260 bytes, plain, Nordic SDK paths inside. The chip is a Nordic nRF52 type (INFERRED).
- Protocol read from updater `ac7eb033ef3f...` (feature reports, ID 00 at offset 0):

| Step | Bytes from offset 1 | Evidence |
|---|---|---|
| Enter bootloader | `7F 55 EE 55 EE` | exe@40a0aa |
| Start | `BA C0`, chunk count (16 bit LE), size (16 bit LE) | exe@40a2dd-40a320 |
| Reply | feature read; [1] must be `AB`, up to 5 attempts | exe@40a340-40a37c |
| Data | chunks of 64 bytes | exe@40ae0e, 40b010 |
| Finish | `BA C2`, chunk count (16 LE), checksum (32 LE), size (16 LE) | exe@40a604-40a674 |
| Reply | [1] = `AB` and [5] = `55` mean success | exe@40a6a5-40a6b5 |

This matches the publicly documented RongYuan ("RY") bootloader used by MonsGeek and Akko boards:
<https://github.com/echtzeit-solutions/monsgeek-akko-linux/blob/HEAD/docs/PROTOCOL.md> (section 8; GPL-3.0, use as
a fact source only). There the checksum is the byte sum including `FF` padding of the last chunk. Padding and
checksum range for the Glorious receiver were not verified by us. That document uses the magic `55 AA 55 AA`;
the Glorious receiver exe uses `55 EE 55 EE`. **Do not mix them.**

Open points: write timing, recovery after an aborted transfer. The bootloader ID 3151:4039 may be shared with
other brands (INFERRED), so again the model must be known before entry.

## 5. GMMK 3 HE and Pro HE (Magneton)

- Handler J:39680, update J:41089-41330. CORE downloads `Glorious_upgrade_tool.zip` (native Windows program written
  in Rust), starts it, connects to `localhost:3814` and calls `upgradeDev`. The tool itself fetches
  `GMMK3_HE/<device id>.zip` and flashes it.
- Order: wired boards KEYBOARD8K, KEYBOARD8KRF, MLED. Wireless boards add NORDICKEYBOARD before MLED. The receiver
  uses NORDICDANGLE.
- So one keyboard update writes three to four chips. A failure half-way can leave mismatched versions.
- The packages we opened (1609, 1630, 1641, 1648, receiver 1732) are unencrypted: `usb.bin` about 14 KB, `rf.bin`
  129,120 bytes, `mled.bin` about 34 KB, `nordic.bin` 54,392 bytes (1609 only). The receiver image has the same
  size class and start vectors as the one in section 4.
- The tool contains four command constants that start with `7F`, `F8`, `40` and `43`, each followed by
  `55 AA 55 AA`, and a checksum error text. The gRPC service name and port also match the RongYuan software. The
  same bootloader family is therefore likely (INFERRED), probably with one entry command per chip (INFERRED).
- UNKNOWN: which constant belongs to which chip, bootloader IDs, framing for `rf.bin` and `mled.bin`, and any
  signature check in the tool or device.

Rating **hard**: the images are open and a sister protocol is public, but the mapping has to be recovered from a
7.8 MB Rust binary. No open project that flashes Glorious HE boards was found; glorious-linux states that HE
updates still need CORE.

## 6. Mice

### 6.1 Model O3 / D3 (V3), receiver and dock

Code: J:60912-61137 (helpers), J:61687 (package set), J:62366-62560 (flow).

**The helpers.** `updateMouse.exe`, `updateDongle.exe` and `updateDock.exe` are Node programs packed with
`vercel/pkg`. Their virtual file systems were extracted without running them:

- `utils.js` is readable source.
- The three main scripts exist **only as V8 bytecode**. String tables and constants show the flow, not the full
  source.
- Embedded tools: `nrfutil`, `dfu-util`, STM32CubeProgrammer CLI, a WinUSB driver installer. The transfers thus
  use standard protocols.

**Entering DFU** is one 64-byte feature report with ID 03 on the normal vendor collection:

| Target | Report |
|---|---|
| Mouse | `03 BB 72 len 59 4F 4C 4F 01` |
| Receiver | `03 AA 70 len 59 4F 4C 4F sel 01`, sel `00` = GD32, `01` = nRF52; last byte `00` leaves DFU |
| Dock | command `71`, sent through the receiver; exact target byte and payload not confirmed |

Command bytes 72, 70 and 71 appear in the bytecode. Target bytes and selector come from glorious-linux.

| Part | IDs | Transfer | Image |
|---|---|---|---|
| Mouse (nRF52) | O3: 3794:A312, boot A313. D3: A322, boot A323 | Nordic Secure DFU over USB serial, 115200 | zip with plain `.bin` and signed `.dat` |
| Receiver radio (nRF52) | 3794:A300, boot A301 | same, then "leave DFU" | same |
| Receiver USB chip (GD32) | ROM DFU 28E9:0189 | USB DFU (`dfu-util`) | plain, 512-byte header |
| Dock (STM32) | serial port of VID 0483 | STM32 UART bootloader, write at 08000000, sets option nBOOT0 = 1 | Intel HEX, plain |

- The Nordic init packets carry an ECDSA P-256 signature, and the hash inside matched the image in all six packages
  inspected. Original images can be flashed. Custom firmware would be rejected if the bootloader enforces the
  signature (INFERRED, standard behaviour).
- The GD32 header holds a length and a 32-byte hash-like field (INFERRED). No signature was identified.
- **Black and white mice use different images.** A native tool must detect or ask for the colour.

**Open precedent.** <https://github.com/Virel0/glorious-linux> (Rust, GPL-3.0) has its own Nordic DFU client and
uses `dfu-util` for the GD32. Its README reports tested updates for D3 and O3 wireless. It is GPL-3.0: reuse its
code only if this project adopts a compatible licence. We found no dock flashing there.

Ratings: mouse and receiver **easy**. Dock **medium**: a standard protocol, but no precedent, and it changes option
bytes.

### 6.2 Model O2 / D2 / I2 / O2 Mini wireless

- Handler J:51076, update J:51550. Separate programs for mouse and receiver (PixArt type, INFERRED from build
  paths). IDs 093A:82xx.
- Images are plain, based at `10000000` (mouse) and `10020000` range (receiver). No signature seen.
- The protocol is documented and implemented in <https://github.com/danexpo/o2ctl> (MIT, `docs/FIRMWARE.md`):
  64-byte feature report 03 with an 8-bit sum, commands for prepare, init, object creation, data, checksum and
  upgrade. The author reports a successful re-flash of a mouse over cable. The receiver path is untested there and
  no recovery bootloader is known.
- "Dongle V2 Kit" (093A:829D) has no package: **blocked**.

Ratings: mouse **easy**, receiver **medium** until tested on hardware.

### 6.3 VID 258A mice: v1 wireless, Pro, Series One/2 Pro, O2/D2 Pro, Classic

- Handler J:57731, update J:58051. The package holds two self-extracting programs, each with an obfuscated .NET
  updater and an archive `XVI.zip`.
- `XVI.zip` is password-protected. Only file names are visible: Intel HEX images and a Sonix HID library.
  Class and file names point to Nordic nRF52 and Sonix chips (INFERRED).
- We did not try to obtain the password or bypass the protection. Image format, signature and protocol are
  **UNKNOWN**.
- Model D Pro wireless (258A:2017) and the "Pro2 4K/8K Dongle Kit" (258A:2038) have no package at all.

Rating **blocked**. Realistic options: ask Glorious for images or documentation, or let an owner record the USB
traffic of a normal update on Windows. Whether to go further is a legal question for the project owner.

### 6.4 Model I v1, Model O wired v1, Model O Eternal

- **Model I** (22D4:1503): handler J:58694, update J:58900. CORE calls `UpdateFirmware` in the add-on
  `GloriousMOISDK`. Its strings name the stages bootloader open, start, request, block and data. The image (v01.24, 72,704
  bytes) has an entropy of 7.95 bits per byte, no readable text, and a pattern that repeats every 1024 bytes. That
  suggests a cipher restarted for each 1 KB block (INFERRED). If the device decrypts, the file could be passed
  through unchanged; that is UNKNOWN. **Hard**.
- **Model O wired v1** (320F:8888): in the device table, no package. **Blocked**.
- **Model O Eternal mouse**: update code is commented out (J:59758). **Blocked**.

## 7. GMP 2 GLED mousepad

- 12CF:0491, same ID in update mode, but usage page 0008 and usage 004B (`info.ini`). Handler J:49867-50354.
- Image 32,084 bytes, plain Cortex-M code based at address 0. Build path names NXP; exact MCU UNKNOWN.
- Protocol read from the mousepad updater `4e44dc7bd07a...`. It is **not** the protocol of section 3:

| Step | Feature report | Evidence |
|---|---|---|
| Enter update mode | 9 bytes: `00 C4 05`, rest zero | exe@4050bb-4050d9 |
| Query | 9 bytes: `00 C4 08 .. BC 00`, then read | exe@405ad0-405b11 |
| Write block | 2053 bytes: `0A 08`, block number, checksum, 2048 data bytes | exe@4056a0-405725 |
| Restart | 9 bytes: `00 C4 01` | exe@4057ae-4057cd |

- Always 32 blocks (64 KB), unused space `FF`. The loop has a special order for the first blocks: 0, 4, 1, 5, 2, 6,
  3, then 7 to 31. About 1 s pause per block.
- Block checksum = two's complement of the 8-bit sum of the data.
- The host builds part of block 31 itself: a table with the last byte or bytes of each block plus an 8-bit sum. Its
  exact layout is only partly decoded.

Rating **medium**: small and plain, but block 31 must be exact, and recovery is UNKNOWN.

## 8. Remaining keyboards and headsets

### 8.1 GMMK Eternal 96 (3794:B010 ANSI, B011 ISO)

- Not in `SupportDevice.DB`, but supported by CORE (J:68593-68800, J:71093-71250). A host program loads
  `UpdateFirmware.dll` and reports JSON lines. According to a code comment the update mode uses 0603:1020.
- The `.upf` file has a plain header (`5A A5`, `BLESINO`, VID/PID). The payload has no readable text, and one
  8-byte pattern repeats thousands of times. That points to an 8-byte block cipher or scrambling without chaining (INFERRED).
  Whether PC or keyboard undoes it is UNKNOWN.
- Rating **hard**. The DLL uses normal HID feature reports, so it can be analysed.

### 8.2 Headset A2 (GHS Eternal RGB)

- J:63907-64040, J:64597. `GHSEternalRGBUpdater.exe` calls `UpdateFW_USB` in Realtek's `RvcLib64.dll`. The image
  `update.rfw` is exactly 65,536 bytes and plain.
- Rating **hard**: the protocol is inside a large generic Realtek library that also erases codec flash. No recovery
  is known.

### 8.3 Headset A5 (GHS Wireless / InfinitePlay)

- J:64808-64926, J:65960. Realtek's `RTKHIDKit.dll` performs a CFU update: a 16-byte offer plus payload, for two
  banks, separately for headset and receiver.
- The offer/payload scheme resembles Microsoft's public Component Firmware Update
  (<https://github.com/microsoft/CFU>). Compatibility with it is INFERRED, not checked.
- Payloads mention secure boot, so the device may verify a signature (UNKNOWN). Original images would still be
  usable.
- Rating **hard**, but the best headset candidate because two banks and a known scheme lower the risk (INFERRED).

### 8.4 Entries without any package

342D:E391 "Wireless Dock" and 0BDA:8773 "Glorious Wireless Headset" are in the database but no manifest entry was
found. Whether 0BDA:8773 is the A5 is UNKNOWN. **Blocked**.

## 9. Known open firmware

| Device | Source | State |
|---|---|---|
| GMMK 3 wired 65 / 75 / 100, ANSI and ISO | <https://gitlab.com/glorious-public/qmk_firmware>, branches `gmmk3_p65_ansi_iso_wired`, `gmmk3_p75_ansi_iso_wired`, `gmmk3_p100_ansi_iso_wired` | official QMK, WB32FQ95, `wb32-dfu`; no wireless, no HE |
| GMMK 3 Pro 75 ISO wired | <https://github.com/abbguslof/gmmk3linux> | author reports use on Linux |
| GMMK 3 100 ISO wired | <https://github.com/matthili/my_GMMK3_ISO-DE_custom_firmware> | custom layout, based on <https://github.com/Lud00/gmmk> |
| GMMK 3 | <https://github.com/ZX98104/Glorious-GMMK3-QMK> | contents not reviewed |
| GMMK 3 wired LED map | <https://github.com/DimitriosStratos/GMMK3-Wired-QMK-LED-Map> | not reviewed |
| GMBK 75 ANSI / ISO | <https://github.com/GloriousThrall/qmk_firmware>, branches `glorious_gmbk`, `glorious_gmbk_via` | QMK port, February 2025, WB32FQ95; not in the upstream folder below |

- Upstream QMK has only GMMK 2, Numpad and Pro: <https://github.com/qmk/qmk_firmware/tree/master/keyboards/gmmk>.
- The Glorious branches use USB ID 504B:320F, not the stock ID. The configuration tool should recognise it as
  "QMK, use VIA".
- WB32 flashing tool: <https://github.com/WestberryTech/wb32-dfu-updater>. Notes: <https://docs.qmk.fm/flashing>.
- No open firmware was found for any mouse, receiver, HE board, wireless GMMK 3, GMMK Eternal, mousepad or headset.
  Part of the GitHub search was cut short by rate limits, so this is not proof of absence.

## 10. Recommendation

1. Ship configuration first and keep flashing in a separate, explicitly started tool.
2. Implement in this order:
   1. V3 mouse and receiver: standard protocols, signed images, public test reports.
   2. Report-07 bootloader: one small implementation covers GMMK 3 USB, GMBK and the V2 wired mice. It probably
      also serves the GMMK Pro.
   3. V2 wireless mouse over cable.
   4. GMMK 3 Pro receiver. This is also the entry point to the HE family.
3. For GMMK 3 wired and GMBK also offer the QMK / WB32 DFU route, with a clear warning about returning to stock.
4. Do not redistribute vendor images. Download them from the vendor URL and check a pinned SHA-256.
5. Do not start 258A mice, headsets or GMMK Eternal without new information.

Safety rules for every updater

- Fix the exact model and layout before entering the bootloader and store them until the update has finished.
- Refuse unknown package hashes, wrong image sizes and implausible vector tables.
- Require a cable connection and, for wireless devices, sufficient battery.
- Provide a dry run that prints every report. Test first on a device whose loss is acceptable.
- Keep all bootloader IDs above out of the configuration tool.

## 11. Open questions

- Behaviour of the report-07 bootloader on a bad checksum, and whether it validates the image at start.
- MCU of the V2 wired mice and of the GMMK 3 Pro wireless USB part.
- Whether a full stock image or flash dump of GMMK 3 / GMBK can be obtained for recovery.
- HE: chip mapping, bootloader IDs, framing per chip.
- Mousepad: exact content of block 31.
- V3 dock: complete DFU command, and the effect of the option-byte change on recovery.
- Model I and GMMK Eternal: which side decodes the image.
- A5: signature check in the device.
