# Linux stack and distribution

Status: 2026-12-22. Scope: GUI toolkit, distro baselines, packaging, device access,
background service, HID crates, CI.

Labels: **VERIFIED** = read in a primary source or tested here; **INFERRED** = reasoned
from sources, not tested; **UNKNOWN** = open. Sources are numbered `[n]`, listed at the end.
The Context7 documentation service refused requests (monthly quota used up), so library facts
come from upstream repositories, crates.io and vendor documentation instead.

## 1. Decisions

| Topic | Decision |
|---|---|
| GUI | Qt 6 / QML with an own Qt Quick Controls style, driven from Rust by **cxx-qt 0.10** |
| Qt baseline | **6.8** (Debian 13). Newer features only behind a fallback |
| glibc baseline | 2.40 for native packages (openSUSE Leap 16.x is the lowest supported target) |
| HID | **hidapi 2.6.7**, feature `linux-native-basic-udev`, behind an own `Transport` trait |
| Hotplug | own small watcher: udev netlink events, with directory polling as fallback |
| Device access | udev rule `70-*.rules` with `TAG+="uaccess"`, matched on exact VID:PID |
| Process model | one app process first; core as a library so a D-Bus user service can follow |
| Ship first | AUR, `.deb`, `.rpm` (all carry the udev rule); then Flatpak; then AppImage |
| App licence | GPL-3.0-or-later fits all choices here (chosen) |

## 2. GUI toolkit

### 2.1 Candidates today (VERIFIED)

| | cxx-qt | qtbridge (Qt Company) | Slint | gtk4-rs + libadwaita |
|---|---|---|---|---|
| Version | 0.10.0, 2026-08-24 [1] | 0.4.1, 2026-10-29 [2] | 1.19.1, 2026-11-24 [3] | 0.11.5 / 0.9.2 [4] |
| Maturity | says "early development", API changes often [5] | Technology Preview; plan is to leave it in Q1 2027 [6] | stable 1.x | mature bindings |
| Minimum toolkit | Qt 5.15 or any Qt 6 [5] | **Qt 6.10**, needs private Qt headers [2] | none (own renderer) | distro GTK 4 |
| Minimum Rust | 1.85 | 1.88 | 1.95 | 1.92 (gtk4) |
| Binding licence | MIT or Apache-2.0 | LGPL-3.0-only or commercial | GPL-3.0, royalty-free or paid | MIT |

### 2.2 Comparison

| Criterion | Qt 6 / QML | Slint | GTK 4 / libadwaita |
|---|---|---|---|
| Custom visual design | Best fit: full custom control styles [7], `MultiEffect` blur/shadow since 6.5 [8], shaders, animation | Good and improving: inset shadows, `backdrop-blur` (Skia and FemtoVG only) are new in 1.19 [3] | App CSS works, but the library is built around the Adwaita look [9] |
| Accessibility | AT-SPI bridge; own controls need `Accessible` properties [10] | Present; many accessibility fixes still landing in 1.18 and 1.19 [3] | Strong for stock widgets |
| Wayland fractional scaling | `fractional_scale_v1` since Qt **6.5** [8] | Fixes for first-frame size and blurry icons came in 1.18 [3] | Supported (not checked in detail) |
| Look on KDE and GNOME | Own style looks the same on both; can follow the system light/dark setting | Same on both, does not feel native on either | Native on GNOME, foreign on KDE |
| Bundle size | Small if Qt comes from the distro. Bundled Qt plus ICU is roughly 80 MB unpacked (measured from Arch libraries, no QML plugins) | Smallest: one binary | Small from distro, awkward to bundle |
| Build complexity | Highest: C++ compiler, Qt dev packages, moc and QML tools | Lowest: Cargo only | Medium: Cargo plus dev packages |
| Tray | Built in, uses StatusNotifierItem [11] | `SystemTrayIcon` since 1.17 [3] | None; needs `ksni` or similar |

### 2.3 Evidence from a local test

Two minimal programs (one QML window, one Rust object, one call from QML to Rust) were built in
a temporary folder with Qt 6.12.1 and Rust 1.99.1 and run with the `offscreen` platform. Both worked.

| | cxx-qt 0.10.0 | qtbridge 0.4.1 |
|---|---|---|
| Clean release build | 89 s | above 90 s (split over two runs) |
| Binary size | 2.06 MB | 2.17 MB |
| Symbols tagged `Qt_6_PRIVATE_API` | 1, from ahead-of-time compiled QML | 8, from the runtime |

Consequences:

- Any use of private Qt symbols ties a binary to the Qt minor version it was built with.
  Build one package per distro release. The AUR package needs a rebuild on Qt minor updates.
- qtbridge itself depends on cxx-qt 0.10 (seen in the build), and the Qt Company says both can live
  in one project [6]. Starting with cxx-qt therefore does not block a later move.

### 2.4 Decision and reasons

**Qt 6 / QML with cxx-qt.** The main goal is a polished, custom interface. QML gives the most design
freedom, distro packages of Qt exist everywhere, and the main test desktop is KDE. qtbridge has the
nicer API, but its Qt 6.10 minimum excludes Debian 13 and it is still a preview.

Slint is the fallback if the C++ build chain becomes a burden. GTK 4 / libadwaita is not advised:
the brand-style design would work against the toolkit.

Rules that keep the risk low:

1. Keep all device, profile and protocol code in crates without any Qt dependency.
2. Put cxx-qt in one thin crate: view models only, no logic. Pin the exact version.
3. Base the controls on `QtQuick.Templates` or the `Basic` style, never on Breeze or Kirigami.
   This keeps the look equal across desktops and avoids a KDE Frameworks dependency.
4. Avoid features above Qt 6.8, or load them conditionally:
   `RectangularShadow` needs 6.9 (single corner radii 6.11), the contrast hint 6.10,
   the reduced-motion hint 6.12, StyleKit 6.11 and still a preview [8].
5. Give every custom control an `Accessible` role, name and keyboard handling from the start.
6. Test at 100, 125, 150 and 200 percent. Prefer vector graphics made for this project.

### 2.5 Licence effects

- Qt Base and Qt Declarative can be used under LGPL-3.0. Link dynamically and ship the notices.
  Static linking adds relinking duties [12].
- Some Qt modules are GPL-3.0 only: Qt Graphs, Quick Timeline, Lottie Animation, Quick 3D,
  Virtual Keyboard, Canvas Painter and others [13]. They are fine for a GPL-3.0 app but would
  block a later permissive licence. Avoid them; charts for DPI or battery can be drawn with
  `QtQuick.Shapes`.
- LGPL-3.0 does not combine with GPL-2.0-only code. Check the licence before reusing code from other
  device projects.
- Slint under its royalty-free licence requires visible attribution [14]; under GPL-3.0 it does not.

## 3. Distro baselines (VERIFIED)

Versions from Repology [15], cross-checked for Debian, Ubuntu, Fedora and openSUSE [16][17].
End-of-support dates from endoflife.date [18].

| Distro | Qt 6 | glibc | Rust in distro | Supported until | Native package? |
|---|---|---|---|---|---|
| Debian 13 (stable) | 6.8.2 | 2.41 | 1.85 (newer in backports) | 2028-08 full, 2030-06 LTS | yes, sets the Qt minimum |
| Ubuntu 26.04 LTS | 6.10.2 | 2.43 | 1.93.1 | 2031-05 | yes |
| Ubuntu 24.04 LTS | **6.4.2** | 2.39 | 1.75 default, newer ones available | 2029-05 | no: Flatpak or AppImage |
| Fedora 44 | 6.11.3 | 2.43 | 1.100 | 2027-06 | yes |
| Fedora 45 | 6.12.1 | 2.44 | 1.100 | 2027-12 | yes |
| openSUSE Leap 16.1 | 6.11.0 | **2.40** | 1.98 to 1.100 | 2028-11 | yes |
| openSUSE Leap 16.0 | 6.9.1 | 2.40 | not checked | 2027-10 | optional |
| openSUSE Tumbleweed | 6.12.1 | 2.44 | 1.100.1 | rolling | yes |
| Arch / CachyOS | 6.12.1 | 2.44 | 1.100.1 | rolling | AUR |
| nixpkgs 26.11 | 6.12.1 | 2.44 | 1.99.1 | not checked | later |

Notes:

- Ubuntu 24.04 is excluded natively because Qt 6.4 has neither `MultiEffect` nor Wayland
  fractional scaling (both arrived in 6.5).
- Fedora 43 reached end of support on 2026-12-02 and is not a target.
- The test machine reports Qt 6.12.1 and glibc 2.44, so problems on Qt 6.8 will not show up
  there. The Debian 13 CI job is essential.
- Rust: building inside CI with a pinned toolchain avoids the old distro compilers. To be
  accepted into Debian's own archive the code would need to build with Debian's Rust. Of the
  crates considered, `zbus` 6.8 already needs Rust 1.89, and so does not build with Debian's 1.85.

## 4. Packaging

### 4.1 Flatpak and hidraw

**Which permission works today: only `--device=all`** (VERIFIED). Flatpak's source binds the
whole host `/dev` for `all`; for `input` it binds only `/dev/input` and logs that raw input still
needs `all`; for `usb` it binds only `/dev/bus/usb` [19]. There is no `hidraw` device type in the
documentation [20]. OpenRGB and Solaar on Flathub both use `--device=all` [21].

**The USB portal does not cover HID nodes** (VERIFIED). Its implementation accepts only devices of
subsystem `usb` and type `usb_device`, and hands out the `/dev/bus/usb` node [22]. The request for
hidraw access has been open since 2021 [23]. In December 2026 a related request was closed as not
planned, with the note that host udev rules would be needed anyway [24].

Using the portal's USB node through libusb instead is a bad idea (INFERRED): the kernel HID driver
must be detached from the interface, which can stop the mouse or keyboard while it is being
configured, and Bluetooth devices are not reachable that way.

**udev rules cannot be installed by the Flatpak.** `--device=all` makes the node visible but does
not change its permissions. Plan:

1. On start, the app checks whether the node exists and whether it may be opened.
2. If access is denied, a setup page explains why and offers the rule file to save, plus the
   commands to copy (install to `/etc/udev/rules.d/`, reload, trigger, replug).
3. Do not request `--talk-name=org.freedesktop.Flatpak` to run host commands. It removes the
   sandbox in practice.
4. A small separate package with only the udev rule helps Flatpak and AppImage users.

**Hotplug in the sandbox** (INFERRED from kernel source): kernel uevents reach only network
namespaces owned by the initial user namespace [25]. Without `--share=network` the app will
probably see no plug events. Use polling of `/sys/class/hidraw` (about once per second, only while
the window is open or a feature needs it) rather than asking for network access.

**Runtime**: `org.kde.Platform` 6.10 and 6.11 are in use on Flathub; no 6.12 user was listed [26].
Target 6.11.

**Flathub policy risk** (VERIFIED [27]) — this matters for this project:

- Flathub has rules on how the manifest, the code and the submission text are written. Read the current
  policy [27] before submitting.
- Apps depending on host components or complicated setup after installation can be rejected, though
  exceptions exist. Solaar and OpenRGB show that comparable tools are accepted.
- Name and icon must not violate trademarks or suggest an official affiliation. A project name
  containing "Glorious", or a near spelling of the product name, is a risk. Decide on the public
  name before the first release, because the app ID, D-Bus name and file paths depend on it.

If Flathub is a goal, the maintainer writes the manifest and handles the submission personally.
Otherwise a self-hosted Flatpak bundle is possible. This document does not contain a manifest.

### 4.2 Other formats

| Format | udev rule | Assessment |
|---|---|---|
| AUR | installed by the package | Quickest for the main test system. Offer a release and a `-git` variant |
| `.deb` / `.rpm` | installed by the package | Best experience on the target distros. Build per release |
| Open Build Service | same | Builds for many base distributions from one place [28]. Good second step after CI artefacts |
| AppImage | cannot install it | Useful for Ubuntu 24.04. The current static runtime no longer needs libfuse2 [29]. Bundle Qt with `linuxdeploy-plugin-qt`, which handles QML imports [30]. Build on the oldest target glibc |
| Nix | through `services.udev.packages` | Later, community friendly. The rule file must sort before 73 there too [31] |
| Snap | separate `hidraw` interface, restricted | Not planned |

QML modules are loaded at run time, so automatic dependency scanners miss them. List them by hand
in deb and rpm metadata. On Debian 13 the packages `qml6-module-qtquick-controls`,
`qml6-module-qtquick-effects` and `qml6-module-qt-labs-platform` exist [16].

### 4.3 Order

1. **AUR and a local package** for the first usable version.
2. **`.deb` (Debian 13, Ubuntu 26.04) and `.rpm` (Fedora, openSUSE)** as release artefacts. This
   already covers the "not only Arch" goal, with working device access after installation.
3. **Flatpak** once the setup page for the udev rule exists.
4. **AppImage** for older systems, then Nix.

Ship the CLI as its own package without Qt, and the udev rule as a third one used by both.

## 5. Device access

### 5.1 How it works (VERIFIED)

`/dev/hidraw*` belongs to root by default. A rule adds the `uaccess` tag; `73-seat-late.rules`
later turns the tag into an access list entry for the user of the active local session [32]. The
own file must therefore sort before 73. A file named `99-*.rules` sets the tag too late [31].
`70-` also runs after `60-persistent-hidraw.rules`, which already fills in the USB properties.

### 5.2 Rule layout

A sketch, own work. `udevadm verify` accepted its structure; it was **not** loaded or tested with
a device. `320F:5044` stands for one supported product.

```udev
ACTION=="remove", GOTO="glcl_end"
SUBSYSTEM!="hidraw", GOTO="glcl_end"

# One line per supported product. Works for USB and Bluetooth parents.
KERNELS=="*:320F:5044.*", ENV{GLCL_DEVICE}="1"

ENV{GLCL_DEVICE}!="1", GOTO="glcl_end"
TAG+="uaccess"
LABEL="glcl_end"
```

- **Match VID and PID, never the VID alone.** The vendor database uses 0x342D, 0x258A, 0x320F,
  0x093A, 0x2442 and 0x3794, plus single entries for others such as 0x0BDA
  (`SupportDevice.DB`, field `vid`). Several look like chip vendor IDs shared with unrelated
  products (INFERRED).
- Generate the file from the project's device table so that rule and code cannot drift apart.
- Bootloader mode uses other product IDs (0xB002, 0xB003 and several from 0xB007 to 0xB056 in the
  same file, marked `Bootloader` in `StateType`). Leave them out until firmware updates are really
  supported. Do not exclude the whole 0xB0xx range: 0xB000 and 0xB001 are normal USB modes.
- **Security:** read access to a keyboard's hidraw node lets every program in the user's session
  read key presses from it. Grant only the vendor interface where it is separate from the typing
  interface. `ENV{ID_USB_INTERFACE_NUM}` can filter this for USB. Which interface each device uses
  is UNKNOWN here and has to come from the protocol documents.
- Do not use `MODE="0666"`.

### 5.3 Without systemd

| System | Behaviour |
|---|---|
| elogind (Gentoo, Alpine, Void, Devuan) | elogind's source has its own 70-uaccess, 71-seat and 73-seat-late rules [33]. The Alpine 3.24 package contains them [34]. The same rule should work (INFERRED, not tested) |
| No logind at all (for example only `seatd`) | The tag has no effect. A group rule is needed |
| Remote login (SSH) | No active local seat, so no access. Expected |

For systems without logind, document an optional rule with a dedicated group and `MODE="0660"`.
Do not reuse the `input` group: it also grants access to all keyboards. Do not install this
variant by default.

### 5.4 Edge cases

- After installing the package, existing nodes need `udevadm control --reload` and
  `udevadm trigger --subsystem-match=hidraw`, or a replug.
- A user service may start before the access entry is set [35]. Retry with a short delay after
  "permission denied" instead of giving up.
- Immutable systems allow local rules in `/etc/udev/rules.d` (INFERRED); the setup page covers them.

## 6. Background service

### 6.1 What needs one

| Feature | Process needed? |
|---|---|
| DPI, lighting, key maps, macros, on-board profiles | No, once stored on the device |
| Keys that start a program or open a website | **Yes.** The device sends an event and the vendor's host software performs the action (`out/main/index.js:39755-39759`, `47440-47464`) |
| Low battery notice, live battery level | Yes, while wanted |
| Automatic profile change per application | Yes, and Wayland has no general way to read the active window (INFERRED); would need desktop-specific code |

### 6.2 Decision

**Start with the app process only. Add an optional user service later**, when program-launch keys or
battery notices are implemented.

Prepare for it now:

- Core crate with a command and event interface; GUI and CLI are both clients of it.
- One owner per device. hidraw nodes are shared, so GUI and CLI could mix request and response
  packets. Take an advisory lock per device in `$XDG_RUNTIME_DIR` from the first version on.
- Later: a session-bus service with a D-Bus activation file. Its `Exec=` line works without systemd;
  a systemd user unit is an extra. The CLI uses the service if it runs, else opens the device itself.
- Never run anything as root. The udev rule makes that unnecessary.
- In Flatpak, request background running and autostart through the Background portal [36].

### 6.3 Tray

- **KDE Plasma**: works through StatusNotifierItem, supported by Qt [11].
- **GNOME**: no built-in support was found. Fedora discussed shipping the AppIndicator extension by
  default but never approved it; the ticket moved elsewhere in February 2026 [37].
  Ubuntu preinstalled its own extension as of 2024 [38]; for 26.04 this is INFERRED.
- Flatpak needs `--talk-name=org.kde.StatusNotifierWatcher`, and its documentation advises against
  relying on a tray icon as the only way to reach a function [39].

Therefore: the tray is optional, off if no tray host is present, and closing the window must
never hide the app without a visible way back. Starting the app again raises the existing window.

## 7. HID crates

### 7.1 Requirements

The vendor app uses feature reports of 264 bytes in many places (for example
`out/main/index.js:45129`, `49611`), one 256-byte buffer (`48720`) and 65-byte reports for the
receiver (`45308`). So "256 bytes" in the task is not exact; buffers must be sized per device.
Linux allows up to 16384 bytes per report [40], so size is not a limit.

### 7.2 Comparison (VERIFIED in crate sources)

| | hidapi 2.6.7 | async-hid 0.5.3 | own code with `nix` |
|---|---|---|---|
| Downloads in 90 days | 3.1 million | 35 thousand | - |
| Backends on Linux | C library, or pure Rust hidraw (`linux-native*`) | pure Rust hidraw | hidraw |
| Feature reports | yes, checks the sent length | yes | about 100 lines |
| Input reports | blocking or with timeout | async | poll loop |
| Hotplug | none in the Rust API | `watch()` stream | netlink or polling |
| File descriptor access | yes (native backend) | not checked | yes |
| Notes | well-known behaviour | API still being redesigned for feature reports; feature calls block despite `async` | full control, more to maintain |

A probe with `linux-native-basic-udev` and a 265-byte feature buffer compiled and linked only
against libc and libgcc: no libudev and no C HID library. No device was opened.

### 7.3 Recommendation

**hidapi with `default-features = false` and `linux-native-basic-udev`**, wrapped in an own trait:

- One worker thread per open device. Requests go through a queue, so a response always belongs to
  the last request. Input events are read with a timeout in the same thread, or in a second one if
  the event interface is a separate node. The kernel queue holds 64 reports per reader [40].
- Buffer length is the report length plus one byte for the report number; use 0 as the first byte
  for devices without numbered reports [41].
- Select the node by usage page and usage from the report descriptor, never by `hidraw` number.
- A mock implementation of the trait replays recorded exchanges for tests.

**Hotplug:** listen to udev events (netlink group 2), because kernel events arrive before the access
entry is set. async-hid switches to kernel events when `/run/udev/control` is missing, which would
likely be the case inside a Flatpak (INFERRED). Its watcher is a useful reference (MIT). Fall back
to polling. After a plug event, wait and retry until the node can be opened.

The crate boundary keeps async-hid possible as a later replacement.

## 8. Continuous integration

GitHub's hosted runners offer Ubuntu 22.04, 24.04 and 26.04, on x86-64 and Arm64 [42]. All other
distros run as containers on them.

| Job | Image | Purpose |
|---|---|---|
| lint | `ubuntu-26.04` | `cargo fmt`, `clippy`, `cargo deny` (licences), `qmllint`, `udevadm verify` |
| core tests | same | Qt-free crates with the mock transport; also with the minimum Rust version |
| build matrix | `debian:13`, `ubuntu:26.04`, `fedora:44`, `fedora:45`, `opensuse/leap:16.1`, `opensuse/tumbleweed`, `archlinux` | full build, tests, package, install into a clean container, start test |
| GUI start test | inside the matrix | `QT_QPA_PLATFORM=offscreen` plus Qt Quick Test; must cover Qt 6.8 and 6.12 |
| visual check | one job | screenshots at 100, 150 and 200 percent under a headless Wayland compositor |
| Flatpak | official Flatpak action [43] | bundle for testing |
| release | tag only | packages, checksums, build provenance |

Details:

- Set `QT_FORCE_STDERR_LOGGING=1`. In the local test the QML log output was missing without it.
- Rolling distros run nightly as well, but only as a warning, so that upstream changes do not block
  a pull request.
- cxx-qt's own examples do not link with the classic GNU linker [5]. Install `lld` or `mold` in
  every image.
- Virtual HID devices through `/dev/uhid` would test hidraw and the udev rule for real. This needs
  root and a kernel module, so run it only in a throwaway virtual machine. Whether hosted runners
  allow it is UNKNOWN.
- No CI job or test may contain vendor firmware, images or texts.

## 9. Open points

1. Public project name and app ID (trademark question, section 4.1).
2. Flathub: is it wanted, and who writes the manifest?
3. App licence: GPL-3.0-or-later is the proposal.
4. Which USB interface carries the vendor protocol per device, for a narrower udev rule.
5. cxx-qt 0.10 on Qt 6.8: supported on paper, not built here. First CI job to set up.
6. Behaviour of hotplug and `--device=all` inside a real Flatpak: untested.
7. Rule behaviour on elogind systems: untested.
8. Tray default on Ubuntu 26.04 and plans in GNOME 51: not confirmed.

## Sources

Retrieved 2026-12-22. Crate metadata comes from the crates.io API.

1. https://crates.io/crates/cxx-qt
2. https://crates.io/crates/qtbridge
3. https://github.com/slint-ui/slint/blob/master/CHANGELOG.md
4. https://crates.io/crates/gtk4 and https://crates.io/crates/libadwaita
5. https://github.com/KDAB/cxx-qt/blob/main/README.md
6. https://www.qt.io/blog/qt-bridges-technology-preview-rust-csharp
7. https://doc.qt.io/qt-6/qtquickcontrols-customize.html
8. https://doc.qt.io/qt-6/whatsnew65.html, and the same page for 69, 610, 611, 612
9. https://developer.gnome.org/hig/guidelines/ui-styling.html (search summary only)
10. https://doc.qt.io/qt-6/accessible-qtquick.html ; AT-SPI strings seen in local `libQt6Gui.so.6`
11. https://doc.qt.io/qt-6/qml-qt-labs-platform-systemtrayicon.html
12. https://doc.qt.io/qt-6/lgpl.html
13. https://doc.qt.io/qt-6/licensing.html
14. https://github.com/slint-ui/slint/blob/master/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md
15. https://repology.org/project/qt/versions (also `glibc`, `rust`)
16. https://packages.debian.org/trixie/qt6-base-dev ; https://packages.ubuntu.com/resolute/qt6-base-dev
17. https://bodhi.fedoraproject.org ; https://download.opensuse.org/distribution/leap/16.1/repo/oss/x86_64/
18. https://endoflife.date (debian, ubuntu, fedora, opensuse, qt)
19. https://github.com/flatpak/flatpak/blob/main/common/flatpak-run.c (lines 415, 501-560)
20. https://docs.flatpak.org/en/latest/sandbox-permissions.html
21. https://flathub.org/apps/org.openrgb.OpenRGB ; https://flathub.org/apps/io.github.pwr_solaar.solaar
22. https://github.com/flatpak/xdg-desktop-portal/blob/main/desktop-portal/usb.c (lines 125-133, 1333-1347)
23. https://github.com/flatpak/xdg-desktop-portal/issues/611
24. https://github.com/flatpak/xdg-desktop-portal/issues/2250
25. https://github.com/torvalds/linux/blob/master/lib/kobject_uevent.c (lines 795-809)
26. https://flathub.org/api/v2/runtimes
27. https://docs.flathub.org/docs/for-app-authors/requirements
28. https://openbuildservice.org/
29. https://github.com/AppImage/type2-runtime
30. https://github.com/linuxdeploy/linuxdeploy-plugin-qt
31. https://discourse.nixos.org/t/adding-rules-to-udev-easy-or-a-consenus-best-practice/78323/12
32. https://github.com/systemd/systemd/blob/main/rules.d/73-seat-late.rules.in
33. https://github.com/elogind/elogind/tree/main/rules.d
34. https://pkgs.alpinelinux.org/contents?name=elogind&branch=v3.24&repo=community&arch=x86_64
35. https://lists.freedesktop.org/archives/systemd-devel/2024-November/050941.html (search result only)
36. https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Background.html
37. https://pagure.io/fedora-workstation/issue/246
38. https://www.omgubuntu.co.uk/2024/08/gnome-official-status-icons-extension (search summary only)
39. https://docs.flatpak.org/en/latest/desktop-integration.html
40. https://github.com/torvalds/linux/blob/master/include/linux/hid.h (line 590) ; `drivers/hid/hidraw.c` ; local `/usr/include/linux/hidraw.h:56`
41. https://docs.kernel.org/hid/hidraw.html
42. https://github.com/actions/runner-images
43. https://github.com/flatpak/flatpak-github-actions

Vendor facts: `SupportDevice.DB` and `out/main/index.js` of the extracted 2.1.25 application, read as
data only. No vendor program was run and no device was touched.
