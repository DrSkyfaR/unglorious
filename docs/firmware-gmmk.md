# Firmware: GMMK PRO and GMMK 2

Status 2026-12-22, independently re-checked the same day (section 11). Static analysis only: nothing
was executed, nothing was flashed, no HID or USB node was opened. The PID and version of the connected
board were read from sysfs attributes only. No vendor code or firmware is included here.

Labels: **CONFIRMED** = read directly in the cited file, disassembly or page. **INFERRED** =
conclusion from evidence. **UNKNOWN** = not established. Nothing in this document has been tested on
hardware, including the items marked CONFIRMED.

Source shorthand

| Tag | Source |
|---|---|
| `JS:n` | Glorious CORE 2.1.25, `out/main/index.js`, line n |
| `DB:n` | `out/renderer-process/database/SupportDevice.DB`, line n |
| `UPD@a` | `FWUpdate.exe` from the update package, virtual address a |
| `APP@a` | GMMK PRO ISO application image v0017, address a |
| `BL@a` | bootloader part of the vendor's rev1 ISO recovery image, address a |
| `BLA@a` | bootloader part of the vendor's rev1 **ANSI** recovery image (older build, April 2021), address a |
| `BLW@a` | bootloader part of the vendor's rev2 ANSI recovery image, address a |
| `BL65@a`, `BL96@a` | bootloader part of the vendor's GMMK 2 65 ISO / 96 ISO recovery images, address a |
| `QMK:` | qmk_firmware commit `8994cbebf5784968a835ca128e154bf2ea82a5c5` (2026-12-21) |

## 1. Summary

- The test board, `320F:5046`, is the **rev1 (STM32F303)** type (section 5). Installed firmware is
  `0007`; the vendor's manifest offers `0017`.
- The vendor package holds a **plain, unencrypted, unsigned** `firmware.bin` next to a generic Windows
  updater. The image can be used directly on Linux; no extraction from an EXE is needed.
- The HID bootloader protocol is small and fully recovered: two commands, 2048-byte blocks, one 16-bit
  additive checksum. A native Rust flasher is feasible.
- The bootloader checks **neither product nor signature**. The host must do every safety check.
- Main risk on rev1: an interrupted update can leave a board that boots a half-written application.
  Recovery is by key combination at plug-in. That code sits in the bootloader, which an update never
  writes. Only **Space + B** (STM32 ROM DFU) is present in both rev1 bootloader builds examined. The
  second combination, Esc + F5 + F8, is **missing in the older build** and must not be relied on.
- QMK works on this board but **overwrites the vendor bootloader**. The way back is the vendor's
  full recovery image over ROM DFU, not the normal update package.

## 2. Vendor update flow

1. **Manifest.** The app fetches a public JSON file (`JS:4211`, `JS:38651`). The entry is found by
   `productId` in the Mouse, Keyboard, Mousepad and Headset lists (`JS:38635`).
   URL: `https://gloriouscore.nyc3.digitaloceanspaces.com/CORE2/versions-manifest.prod.json`
2. **Download URL.** It is not constructed for these keyboards. The manifest entry carries a complete
   `downloadPath` (`JS:47118`). `firmwareUrl` (`JS:4213`) only builds the base URL for GMMK 3 HE
   (`JS:39670`-`39678`). CONFIRMED.
3. **`FWUpdateExtension`** (`.exe`, `DB:2`-`DB:9`) occurs only in the legacy device database; the
   main process never reads it. The updater path in the product definition is `null` for the PRO.
4. **Unpack.** The ZIP is unpacked into the downloads folder. The app expects a subdirectory with the
   same name as the archive and `USB/FWUpdate.exe` in it (`JS:38791`, `JS:47118`).
5. **Start.** The updater is spawned without arguments. The app talks to it through a loopback TCP
   socket: `START`, then `GETPROGRESS` every 500 ms until 100 (repeated) or `PASS` (`JS:47193`).
   The updater answers `STARYOK` (sic); the app accepts both spellings.
6. **After.** The device is re-enumerated and the version is read again (`JS:47161`).

No hash or signature is checked in this path, and the manifest has no hash field. The only transport
protection is HTTPS. CONFIRMED.

### Version comparison

- The installed version is the USB `bcdDevice` value, printed as four digits (`JS:47035`): 0.07 becomes
  `0007`. INFERRED from the Windows attribute call and matching device descriptors. The special value
  `2000` is shown as `0001` and forces an update recommendation.
- `HasUpdates` compares the manifest's `version_device` with it (`JS:73664`).
- **Vendor bug:** both versions are turned into numbers and back into *strings* before the comparison
  (`JS:38687`-`38720`), so the order is alphabetical. `0017` becomes "170", `0007` becomes "70", and
  "170" sorts before "70". For this user the main-process check therefore reports **no update**.
  CONFIRMED by re-running the same arithmetic. Our tool must compare numerically.

## 3. Current packages

All URLs start with `https://nyc3.digitaloceanspaces.com/gloriouscore/Glorious_Core/`. Fetched
2026-12-22. All files were last modified on the server on 2025-07-10.

| Product (USB PID / bootloader PID) | Version | File | Size | SHA-256 of ZIP |
|---|---|---|---|---|
| **PRO ISO rev1** (5046 / B009) | 0017 | `1.0.3_v0017_20220525_GMMK_Pro_ISO_Firmware.zip` | 1949697 | `5f9e3832d1f8cc1ca45a120fc2dc3de7e7df3dda5955d2f68982fcfc6d876279` |
| PRO ANSI rev1 (5044 / B007) | 0045 | `1.0.3_v0045_20220525_GMMK_Pro_Firmware.zip` | 1949994 | `9188ab4efad7c6281054bd65ebf865761b5abc220d89863180fa51599f4482ea` |
| PRO ISO rev2 (5093 / B010) | 0009 | `1.0.3_v0009_20220525_GMMK_Pro_ISO_WB_Firmware.zip` | 1940152 | `61514a93cfcaab1fd2a046218fa9467275c866d107477037f54b563fa9c9e02e` |
| PRO ANSI rev2 (5092 / B00F) | 0008 | `1.0.3_v0008_20220525_GMMK_Pro_WB_Firmware.zip` | 1939703 | `0107cf197899f0df48a6c3f76e8fa1feb39bf33a5d2a2acf57564b8e0249a332` |
| GMMK 2 65 ANSI (5045 / B008) | 0019 | `1.0.3_v0019_20220525_GMMK_V2_65US_Firmware.zip` | 1939698 | `731579d48b191b48846f92420a4413bc019efac493bbb85c71da93c34ba6e4a4` |
| GMMK 2 65 ISO (504A / B00A) | 0012 | `1.0.3_v0012_20220525_GMMK_V2_65ISO_Firmware.zip` | 1939797 | `b22d28394bbf69216ea5746369bd18dd902616343872c0650338257feb7716d7` |
| GMMK 2 96 ANSI (504B / B00B) | 0016 | `1.0.3_v0016_20220525_GMMK_V2_96US_Firmware.zip` | 1940152 | `dfd79700068d683a3359a8a05c2a5d3e6c242ed20f84ae22b9513c1ce809cb33` |
| GMMK 2 96 ISO (505A / B00C) | 0013 | `1.0.3_v0013_20220525_GMMK_V2_96ISO_Firmware.zip` | 1939519 | `60c7649432bac24119c99a3b4d18495ddeace4ac94da7ff70fe3bc34dc0ddbe6` |

Contents of the PRO ISO rev1 package (`USB/`):

| File | Size | SHA-256 |
|---|---|---|
| `firmware.bin` | 54156 | `0b7de8bdec20591d7715ce7dbc3b446c14f1c5683ad1a945e9d68b9732f06144` |
| `FWUpdate.exe` | 3500032 | `325e94a2c35fa14c148f81e67d12b113c8a8b4cc1c5ac045e58436ed07cfa8fe` |
| `info.ini` | 473 | `13fb55b0fba105666b5a5d3231a03703075ffe8eeef9fe5f0be1dd5637c0df3e` |

`FWUpdate.exe` is byte-identical in all eight packages, so one protocol covers all of them. It is a
32-bit MFC program built 2022-05-23 and has no Authenticode signature. `info.ini` supplies the USB
IDs, HID report ID (07) and image name. Its `IC_NAME=11U35` and the "NXP" build path are leftovers
from another project: the images are clearly not for an LPC11U35.

## 4. Firmware image and bootloader

### 4.1 Image format

- Raw Cortex-M binary, no header, no encryption, no signature or trailer. CONFIRMED (valid vector
  table at offset 0, readable strings and USB descriptors).
- Link address `0x08007000` on both hardware revisions. The first 28 KiB hold the vendor bootloader,
  which is not part of the package.
- Every image contains its own USB device descriptor. VID, PID and `bcdDevice` in it match the file
  name in all eight packages. In the v0017 image it is at offset `0xC554`: `320F:5046`, `0x0017`.
  **This is the only product identification available, so our tool must check it.**

### 4.2 MCU evidence

| | rev1 (5044, 5046) | rev2 (5092, 5093) and GMMK 2 |
|---|---|---|
| MCU | STM32F303, xC flash size | WB32F3G71 |
| Vector table | 98 entries, as on STM32F303 | 54 entries |
| Other evidence | ST flash controller `0x40022000` with ST unlock keys, USB FS `0x40005C00`, ST unique ID `0x1FFFF7AC`, jump to ST ROM `0x1FFFD800` | jump to ROM `0x1FFFE000`, the WB32 ROM address in QMK; "WB" in PRO file names |
| Cross-check | QMK `gmmk/pro/rev1` | QMK `gmmk/pro/rev2`, `gmmk/gmmk2` |

### 4.3 Flash layout, rev1

| Address | Use |
|---|---|
| `0x08000000`-`0x08006FFF` | vendor bootloader |
| `0x08007000` onward | application (v0017 uses 27 blocks, to `0x080147FF`) |
| `0x08020000` | "application valid" marker, `0x12345678` (`BL@0800051A`, `BL@08003846`) |
| `0x08020800` | "stay in bootloader" request, same value (`APP@0800886C`, `BL@0800382E`) |

On rev2 and GMMK 2 one page at `0x08006800` is an "update in progress" marker (`BLW@08002C3E`,
`BL65@08002B62`, `BL96@08002968`), and there is no "valid" marker. Their application passes the "stay in
bootloader" request in a peripheral register (`0x40010018`), not in flash, followed by a soft reset.

### 4.4 USB protocol

HID **feature** reports, report ID 07. The Windows updater never reads a reply.

| Step | Target | Bytes | Length incl. ID |
|---|---|---|---|
| Enter bootloader | application | `07 30`, rest zero | 256 (the device's feature report size) |
| Write block | bootloader | `07 32 idx last ck_hi ck_lo 00 00` + 2048 data bytes | 2056 |
| Finish and restart | bootloader | `07 30`, rest zero | 2056 |

CONFIRMED at `UPD@004049A1`, `UPD@00404DF1`-`00404E5B`, `UPD@00404FDE`; receiving side at
`APP@080087BE`, `BL@08000580`-`0800068C`, `BLW@08002C30`. Details:

- `idx` starts at 0. Target address = `0x08007000 + idx * 2048`. The bootloader erases the 2 KiB page
  and then programs it. There is no separate erase command.
- `last` = `file size / 2048` (integer division); the final block is padded with **zero** bytes. For
  v0017: `last` = 26, 27 blocks. For an exact multiple of 2048 this formula adds one all-zero block.
- Checksum = 16-bit sum of all data bytes sent, padding included. The host sends it only in the last
  block, high byte first; the bootloader compares only when `idx == last`. For v0017 it is `0x9130`.
- The application accepts `07 30` only as a 256-byte report. The rev1 bootloader accepts it with a
  length of 255 or 2056 bytes. The updater takes the length from the device's HID capabilities.
- The bootloader answers with a 9-byte **input report**: `04 F8 cmd status`, `AA` = accepted, `EE` =
  checksum mismatch (`BL@0800067A`-`080006A6`, `BLW@08003D06`-`08003D3A`). It is sent after the block
  has been programmed. rev1 answers every command; the rev2 code answers **only `32`**, so do not wait
  for an answer to `07 30` there. The vendor updater ignores the answers and simply waits 100 ms per
  block. A native tool should wait for them.
- `AA` does **not** mean "written correctly". The rev1 code ignores the results of the flash erase and
  program calls (`BL@08000608`, `BL@08000632`).
- The checksum is a running sum in RAM. On rev1 it returns to zero only when a block with `idx == last`
  arrives (match or mismatch, `BL@08000664`) or on a restart; on rev2 only on a restart. A pass that
  was aborted in the middle therefore spoils the next pass.
- Vendor timing: about 5 s after the enter command, then a 1 s poll until the bootloader is present;
  1 s before the first block; 3 s after the last block; then restart. The device waits about 2 s
  before it resets.
- If a write call fails, the vendor updater reports failure after 20 attempts but keeps retrying
  without limit (`UPD@00404E80`-`00404F61`).

### 4.5 Checks that do not exist

- No signature, no CRC, no product or version check, no downgrade protection.
- No read or verify command was found. The checksum covers **received bytes**, not flash contents, so
  a failed flash write would not be noticed. INFERRED for rev2, CONFIRMED for the rev1 code path.
- **No upper bound on `idx`**, on rev1, rev2 and GMMK 2 alike (`BL@080005FA`, `BLW@08002C54`). On rev1
  index 50 is the marker page `0x08020000`; the host must refuse any `last` above 49, which means
  images must be **smaller than** 100 KiB (102400 bytes). There is no *lower* escape: `idx` is an
  unsigned byte, so the bootloader itself cannot be addressed.

### 4.6 Interrupted update and recovery

**rev1 (this user).** Boot decision in the July 2021 build, `BL@0800373A`-`0800386A`, in this order:

1. **Space + B** held: jump to the STM32 ROM bootloader (USB DFU, `0483:DF11`).
2. **Esc + F5 + F8** held: stay in the vendor HID bootloader (`320F:B009`). **Not in every build.**
3. Request marker at `0x08020800` set: erase it and stay in the bootloader. It works only once.
4. Valid marker set and the initial stack pointer plausible: start the application.
5. Otherwise stay in the bootloader.

The keys come from the GPIO pins read by the code, mapped with the QMK ISO matrix. Space + B is also
documented by the vendor [1][2]. Esc + F5 + F8 is derived from code only and is INFERRED.

**Step 2 does not exist in the April 2021 build** (`BLA@080036DA`-`08003770`): it checks Space + B, then
goes directly to the request marker. The rest of the boot decision and the flash protocol are the same.
The application on the test board (`0007`) is older than the one shipped with the July 2021 bootloader (`0010`), and
updates never replace the bootloader, so the board may well carry a build **without** step 2 (INFERRED).
Plan with Space + B as the only key combination until test 4 in section 8 has shown otherwise.

The weak point: an update does **not** clear the valid marker, and the request marker is already gone.
Power loss after block 0 can therefore start an incomplete application, and a wrong checksum does not
prevent that either. The board then needs a key combination at plug-in. These are evaluated before the
application starts, and an update cannot overwrite the bootloader. INFERRED: a failed vendor-format
update is recoverable without opening the case, **provided Space + B works on this board**.

From ROM DFU there are two ways to repair the application (both untested):

- **Application only (INFERRED, preferred):** write the package's `firmware.bin` to `0x08007000`. The
  bootloader is not touched, and the valid marker from before is still set, so the board should boot.
- **Full recovery image** at `0x08000000` (section 4.7). This also erases and rewrites the bootloader.
  If it is interrupted and the board loses power, Space + B is gone too, and only the PCB switch is left.

**rev2 / GMMK 2.** Safer: block 0 sets the in-progress marker, and only a correct final checksum
clears it. An interrupted update returns to the bootloader by itself. The rev2 ANSI bootloader tests the
same two matrix combinations as rev1 (`BLW@080007FA`, `BLW@08000892`), and no other key may be held.
The check for a usable application is weaker than on rev1: the first two words only have to be non-zero
(`BLW@08000920`), so an erased (all `FF`) application without the marker would be started.

GMMK 2 combinations, derived from the bootloaders in the vendor's recovery images and the QMK matrices
(INFERRED, untested; no other key held):

| | ROM DFU | vendor HID bootloader | Source |
|---|---|---|---|
| GMMK 2 65 | Space + B | Esc + 5 + 8 (number row) | `BL65@0800093A`, `BL65@080008CA` |
| GMMK 2 96 | Space + B | Esc + F5 + F8 | `BL96@0800077E`, `BL96@0800073E` |

Boards may carry other bootloader builds, as seen on rev1. rev2 ISO was not available for analysis.

**Last resort, all models:** the reset switch on the PCB held while plugging in. On the PRO this
requires opening the case; on the GMMK 2 it is under the space bar (QMK readmes).

### 4.7 Vendor recovery images (complete, bootloader included)

The vendor publishes full flash images for use over DFU [1][3]:

| Board | URL | Size | SHA-256 |
|---|---|---|---|
| **PRO ISO rev1** | `https://gloriouscore.nyc3.digitaloceanspaces.com/Glorious_Core/GMMK%20_PRO_UK_2021_07_22_V0009_BT_FW.bin` | 133120 | `d8b3b9d6f6628146c8fdfd0e9a1d9e0c1c7619f6a40f42211dfb72ae03e727be` |
| PRO ANSI rev1 | `https://gloriouscore.nyc3.digitaloceanspaces.com/Glorious_Core/%28QMK%29GMMK%20_PRO_US_2021_04_07_V0035_DFU_FW.bin` | 133120 | `40c0114269e62891aba8ee959b708498b9fb176573b8d88980218ebf2fb0c33f` |
| PRO ANSI rev2 | `https://glorious-qmk.nyc3.digitaloceanspaces.com/GMMK_PRO_ANSI_REV2.hex` | 184564 | `c21ba2619c7be63c25d6af382707d963e68d5b817f08c1125645893baa78e0e2` |

- The PRO ISO rev1 image identifies as bootloader `320F:B009` and application `320F:5046`, and it
  includes the valid marker. Its descriptor says version `0010` although the file name says V0009.
- GMMK 2 images exist as `GMMK_2_{65,96}_{ANSI,ISO}.hex` on the same `glorious-qmk` host [3].
- **PRO ISO rev2: no recovery image was found.** The support page offers one ISO file only, and that
  file is for rev1. UNKNOWN whether another exists.
- The bootloaders in the two rev1 images differ: the older one (ANSI, file dated 2021-04-07) lacks
  Esc + F5 + F8 (section 4.6). The bootloader version on the test board is UNKNOWN.
- Never use the ANSI image on an ISO board: the vendor page lists them separately, and nothing in ROM
  DFU would stop it.

## 5. rev1 or rev2 without opening the case

**With vendor firmware: use the USB product ID.**

| `idProduct` | Board |
|---|---|
| `5044` | PRO ANSI rev1, STM32F303 |
| `5046` | PRO **ISO rev1**, STM32F303 |
| `5092` | PRO ANSI rev2, WB32F3G71 |
| `5093` | PRO ISO rev2, WB32F3G71 |

This follows from the images: each PID has its own package, and the code in it fits only one MCU
(section 4.2). For ANSI boards the vendor instead names versions v0045 = rev1 and v0008 = rev2 [1];
that agrees with the table for boards on current firmware, but the PID does not depend on updates.
INFERRED for this specific board: PID `5046` means rev1. No teardown confirmed it.

**In ROM DFU mode (definitive, nothing is written):** `0483:DF11` = STM32 = rev1; `342D:DFA0` = WB32
= rev2 (IDs from QMK, `lib/python/qmk/constants.py`).

**With QMK installed the PID is misleading.** QMK uses `320F:5044` for rev1, rev2, ANSI *and* ISO.
The device version separates the revisions: 0.0.1 = rev1, 0.0.2 = rev2 (`keyboard.json` files). Our
application must not treat a QMK board as a vendor ANSI board, and must never offer it vendor updates.

## 6. QMK as the open alternative

| | rev1 ISO | rev2 ISO | GMMK 2 65/96 |
|---|---|---|---|
| QMK target | `gmmk/pro/rev1/iso` | `gmmk/pro/rev2/iso` | `gmmk/gmmk2/p65/iso`, `p96/iso` (and `ansi`) |
| MCU | STM32F303 | WB32F3G71 | WB32F3G71 |
| Bootloader type | `stm32-dfu` (ROM) | `wb32-dfu` (ROM) | `wb32-dfu` (ROM) |
| Flash tool on Linux | `dfu-util` | `wb32-dfu-updater_cli` | `wb32-dfu-updater_cli` |
| Settings storage | MCU flash (INFERRED, QMK default) | external SPI flash | p96: external SPI flash; p65: QMK default |

Both ISO targets are in the current upstream tree. VIA keymaps for all of these are in
`the-via/qmk_userspace_via`; the upstream default keymap does not enable VIA.

**Entering the bootloader**

- From vendor firmware: Space + B while plugging in [1][2], or the PCB switch. Space + B is a function of
  the vendor bootloader and is **gone** once QMK is installed.
- From QMK: Esc while plugging in (also clears the saved settings), Fn + Backspace with the default
  ISO keymap, or the PCB switch (`QMK: rev1/iso/readme.md`).
- The ROM bootloader cannot be erased, so a bad QMK build is always recoverable by the PCB switch.
  If a build also breaks the Esc shortcut, the case must be opened.

**What it does to the board.** QMK is linked at `0x08000000` and overwrites the vendor bootloader.
Afterwards `320F:B009` no longer exists, and the vendor update package cannot be installed.

**Going back to stock (rev1 ISO).** Possible according to the vendor [1]:

1. enter ROM DFU;
2. write the complete recovery image from section 4.7 to `0x08000000`;
3. replug; then update to 0017 with the normal package if wanted.

Do not unplug if step 2 fails; ROM DFU stays active, so write again. The vendor page gives one file for
"ISO" without naming a revision. The file contains STM32 code for PID 5046, so it is for **rev1 only**.

Do **not** write the package's `firmware.bin` to `0x08000000`; it is linked for `0x08007000`. For rev2
ISO a way back is UNKNOWN because no recovery image was found (a URL guessed after the ANSI file name
returns 403). A flash dump made before the first QMK flash would be the better backup, if the chip permits reading (UNKNOWN).

**What vendor firmware offers that QMK does not** (INFERRED from the CORE code and the QMK board files;
not compared on hardware)

- Live configuration by Glorious CORE and by our planned HID backend. QMK uses a different protocol,
  so per-key colours, profiles, macros and other settings of our application would not work unless we
  add a second backend (VIA/raw HID) or our own QMK module.
- Three onboard profiles with layers and the vendor's lighting presets, editable without a build.
- The input-latency and polling-rate settings exposed by CORE. QMK normally fixes debounce and polling
  at build time; whether CORE's latency value is a debounce time is UNKNOWN.
- A HID updater that does not need ROM DFU.

**What QMK offers instead:** open source, own key logic (layers, tap-hold, combos), encoder mapping,
over 40 lighting effects, on-device behaviour that is independent of any desktop software.

## 7. Verdict per path

### 7.1 Native flashing of vendor firmware on Linux: feasible, not ready to ship

Technically the best fit: small known protocol, plain image, existing recovery path. Keep it disabled
until the hardware tests in section 8 pass.

It is safe only if all of these hold:

- Package and image SHA-256 match a list shipped with our tool. The manifest alone is not trusted.
- VID/PID in the image descriptor equals the connected device, and the PID is in our table. Unknown
  PIDs, QMK devices and cross-flashing are refused.
- Image checks: vector table plausible for `0x08007000`, size below 100 KiB (`last` at most 49).
- Exactly one matching keyboard is connected, and the bootloader that appears has the paired PID on
  the same USB port.
- Each block is acknowledged with `AA` before the next one is sent. A block is **never resent on its
  own**: the device adds every received block to its running sum, so a repeat breaks the checksum.
- After `EE`: on rev1 the sum is reset, so run the whole pass again **without** sending the restart
  command, because restarting could boot the bad application. On rev2 the sum is not reset; restart the
  bootloader first, which then stays active because the in-progress marker is still set.
- After an abort in the middle (lost answer, error): rev1 still holds the partial sum. Run a full pass,
  expect `EE` at its end, then run a second full pass. Do not restart in between.
- Start is refused unless Space + B has been confirmed on this very board (section 8, test 2).
- System sleep is inhibited, and a second keyboard or mouse is available for the UI.
- The user sees the recovery key combination *before* the start, and the recovery image is already
  downloaded and verified.

Optional hardening for rev1 (INFERRED, untested): first write block 0 as all `FF`, so an interrupted
update fails the stack-pointer check and stays in the bootloader; then write blocks 1 to n-1, the
real block 0, and the last block at the end. The checksum must include the extra dummy block. A short
window remains between the real block 0 and the last block.

Stronger variant (INFERRED, untested): first send one all-`FF` block with `idx` = 50 and the normal
`last`. By the address formula this erases the "valid" marker page `0x08020000`. The bootloader sets the
marker again only after a correct final checksum, so every interruption or `EE` would end in the
bootloader. This is the one deliberate exception to the index limit of section 4.5. It relies on the
exact flash layout, so try it on the emulator and a spare board first, and never on rev2 or GMMK 2.

Legal: the firmware is the vendor's. Download it from the vendor at run time; do not redistribute it.

### 7.2 QMK flashing: works today, optional expert path

Upstream support is current and `dfu-util` is packaged on Linux distributions. The danger is less a
dead board than losing the vendor bootloader and all features of our application. It should not be
the default. Offer it, if at all, as a documented manual procedure or a separate expert dialog.

Safe only if: the revision is confirmed by the DFU ID, the build target matches it, ISO/ANSI is chosen
by the user, the recovery image is present and verified, and no "read unprotect" or option-byte
operation is ever sent (on STM32 this erases the flash).

### 7.3 fwupd: not suitable now, possible later

- LVFS has no result for "glorious" (search on 2026-12-22), and the plugin list in the fwupd
  repository has none for this protocol.
- fwupd's `dfu` plugin knows `0483:DF11`, but that ID is shared by countless STM32 products. In this
  mode the keyboard model cannot be identified, so automatic updates would be unsafe.
- The vendor HID protocol would need a new upstream plugin with the checks of section 7.1.
- Distribution through LVFS needs the vendor's permission. Without it, only local archives created on
  the test machine are realistic.
- Recommendation: put the protocol into our own Rust crate first, and consider a fwupd plugin after
  the hardware tests.

## 8. Hardware tests required first

Do these in order, preferably on a spare rev1 board. Stop at the first deviation. Steps 1 to 5 write
no firmware, but step 4 lets the board write its own marker page.

1. Record descriptors, interfaces and report descriptors in normal mode. Expect `320F:5046`,
   `bcdDevice` 0.07, 256-byte feature report 07.
2. Hold Space + B at plug-in; expect `0483:DF11`. Replug; the keyboard must work normally.
   **If this fails, do not flash**, because the easy recovery path is missing.
3. In ROM DFU, try to *read* the 256 KiB flash as a backup. If it is read-protected, stop; never
   accept an offer to remove the protection. Compare the first 28 KiB with the recovery image to learn
   whether section 4.6 applies to this bootloader.
4. Hold Esc + F5 + F8 at plug-in. If `320F:B009` appears, record its descriptors (feature report 2056
   bytes, input report 04). **If the keyboard just starts normally, it has the older bootloader**;
   Space + B is then the only key-based recovery. Replug and check that the application starts. Then send
   only `07 30` from normal mode, expect `320F:B009`, and replug.
5. Check that Linux `hidraw` delivers a 2056-byte feature report correctly, on a test device or USB
   gadget emulating the bootloader. Run the complete flasher against that emulator, including lost
   acknowledgements, wrong checksum and disconnect at every block.
6. Spare board only: restore the vendor recovery image over DFU once, to prove the way back. This
   rewrites the bootloader and is therefore *riskier* than test 7, not a harmless rehearsal. On a single
   board, prefer writing only the application at `0x08007000` (section 4.6).
7. Flash v0017 natively. Verify `bcdDevice` 0.17, all keys, encoder, lighting, saved settings.
8. Interrupt an update on purpose at block 1, in the middle and before the last block. Confirm both
   recovery paths.
9. Repeat for each further model before enabling it. rev2 and GMMK 2 are separate cases.

## 9. Open points

- Bootloader version and read-protection state of the test board: UNKNOWN. The analysed bootloader
  and v0017 code do not change option bytes, but the factory may have.
- Whether version 0007 handles `07 30` exactly like 0017: INFERRED only, but well supported. The older
  applications in the recovery images (ISO `0010`, ANSI `0035`) use the same command and flash marker.
- Whether the test board's bootloader has Esc + F5 + F8: UNKNOWN (section 4.6).
- Whether an update keeps or resets stored profiles: UNKNOWN.
- What changed between 0007 and 0017: UNKNOWN; no changelog is in the package.
- Recovery image for PRO ISO rev2: UNKNOWN. Key combinations of the GMMK 2: derived, untested.

## 10. Web sources

1. Glorious support, reverting the GMMK PRO to CORE firmware (updated 2024-06-10):
   <https://glorious.ladesk.com/385785-GMMK-PRO---Reverting-to-default-Glorious-CORE-Firmware>
2. Glorious, configuring the GMMK PRO with QMK:
   <https://www.gloriousgaming.com/blogs/guides-resources/step-by-step-guide-to-configuring-your-gmmk-pro-using-qmk>
3. Glorious, GMMK 2 QMK installation guide:
   <https://www.gloriousgaming.com/blogs/guides-resources/gmmk-2-qmk-installation-guide>
4. QMK keyboards: <https://github.com/qmk/qmk_firmware/tree/master/keyboards/gmmk>; flashing guide:
   <https://docs.qmk.fm/flashing>
5. WB32 flash tool: <https://github.com/WestberryTech/wb32-dfu-updater>
6. VIA keymaps: <https://github.com/the-via/qmk_userspace_via/tree/main/keyboards/gmmk>
7. fwupd plugins: <https://github.com/fwupd/fwupd/tree/main/plugins>; DFU device list:
   <https://github.com/fwupd/fwupd/blob/main/plugins/dfu/dfu.quirk>; LVFS: <https://fwupd.org/lvfs/>

## 11. Verification

Second, adversarial pass on 2026-12-22 against the primary files. Again static only; nothing was
executed or flashed. The older ANSI bootloader, the GMMK 2 96 bootloader and
the applications in the recovery images were disassembled for the first time.

**Corrected**

| Claim before | Finding |
|---|---|
| Esc + F5 + F8 is a recovery path on rev1 | Only in the July 2021 build. The April 2021 rev1 bootloader does not have it. The test board may be affected. |
| Only rev1 lacks an upper bound on the block index | rev2 and GMMK 2 lack it too. |
| The bootloader answers each command | rev2 answers only the write command. |
| Restoring the full image is a safe rehearsal | It rewrites the bootloader; moved to "spare board only". |
| GMMK 2 key combinations unknown | Derived from the vendor recovery images. |
| (missing) | An aborted pass leaves a partial checksum in the device. |
| (missing) | Application-only repair over ROM DFU; marker-erase variant for rev1. |

**Confirmed by re-checking**

- Live manifest identical to the analysed copy; PRO ISO `5046` = 0017, `5093` = 0009.
- Size and SHA-256 of the downloaded ZIP files, the PRO ISO package contents and the three PRO recovery
  images (hashed again from the first pass's downloads, not downloaded a second time).
- `FWUpdate.exe` identical in all packages; PID and version in every image match the package.
- Version bug: `0017` against `0007` yields "170" < "70" as text, so no update is reported.
- Updater: commands, lengths, block count, checksum position, timing, unlimited retry.
- v0017: 27 blocks, `last` = 26, checksum `0x9130`, end address `0x080147FF`.
- rev1 bootloader: write, checksum, markers, boot order, ROM jump `0x1FFFD800`, Space + B in both builds.
- rev2 bootloader: in-progress marker set by block 0 and cleared only after a correct checksum.
- MCU split: 98 vector entries (5044, 5046) against 54 (all others).
- QMK at the cited commit: targets, MCUs, bootloader types, PID `5044` for all PRO variants, device
  versions 0.0.1 and 0.0.2, DFU IDs. The commit was still the head of `master`.
- fwupd: no matching plugin name; `0483:DF11` is a generic `dfu` entry; LVFS has no result.

**Not verifiable statically:** everything in section 9, the behaviour of the bootloader on the test board, and
all recovery steps on real hardware.
