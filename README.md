<p align="center"><img src="packaging/icons/unglorious.svg" width="112" alt=""></p>
<h1 align="center">Unglorious</h1>
<p align="center">Native Linux settings for the GMMK PRO keyboard.<br><a href="README.de.md">Deutsch</a></p>

![The lighting page of Unglorious](docs/design/screenshots/app/lighting-dark-en.png)

Unglorious sets up the GMMK PRO with its original firmware. Everything is stored on the keyboard, so it
also works on other computers, without Unglorious running.

- **Lighting:** all effects of the keyboard, with colour, brightness and speed. Colour single keys and the
  side lights by clicking or dragging.
- **Keys:** new functions, shortcuts and media controls for every key and for pressing the knob.
- **Macros:** record what you type, edit it and put it on a key.
- **Profiles:** three profiles with three layers each. Save them as files and load them again.
- **Command line:** `unglorious` does most of this in a terminal and in scripts.

Changes are written only when you press *Write to keyboard*, and are read back and compared afterwards.
The program does not use the network. It is available in English and German.

| Keys | Macros |
|---|---|
| ![Assigning keys](docs/design/screenshots/app/keys-dark-en.png) | ![Macros](docs/design/screenshots/app/macros-dark-en.png) |

The pictures show the simulated keyboard of the demo mode.

## Supported keyboards

| Keyboard | USB id | State |
|---|---|---|
| GMMK PRO ISO | `320F:5046` | tested with firmware 0007 |
| GMMK PRO ANSI | `320F:5044` | should work, not tested |
| GMMK PRO ISO / ANSI, newer revision | `320F:5093`, `320F:5092` | should work, not tested |

Unglorious never writes to other devices. Keyboards with QMK or VIA firmware are not supported.
What was tried on real hardware is listed in [hardware-tests.md](docs/protocol/hardware-tests.md).

## Install

### Arch Linux and derivatives

The finished program is in the AUR as [unglorious-bin](https://aur.archlinux.org/packages/unglorious-bin):

```sh
paru -S unglorious-bin    # or: yay -S unglorious-bin
```

To build the newest state yourself instead:

```sh
git clone https://forgejo.skyfar.de/LevelXStudios/unglorious.git
cd unglorious/packaging/arch
makepkg -si
```

Then unplug the keyboard and plug it in again, so that the access rule takes effect.

### Debian and Ubuntu

For Debian 13, Ubuntu 26.04 and newer, on 64-bit computers with an Intel or AMD processor. Download the `.deb`
file from the [releases](https://github.com/DrSkyfaR/unglorious/releases) and install it from the folder it is in:

```sh
sudo apt install ./unglorious_*_amd64.deb
```

### Fedora

For Fedora 44 and newer, on the same computers. Download the `.rpm` file from the
[releases](https://github.com/DrSkyfaR/unglorious/releases) and install it from the folder it is in:

```sh
sudo dnf install ./unglorious-*.x86_64.rpm
```

These packages do not update themselves. For a new version, delete the old file and install the new one the same way.

If you built Unglorious yourself before, remove that copy first, or it would still be started:

```sh
sudo rm /usr/local/bin/unglorious /usr/local/bin/unglorious-gui \
    /usr/local/share/applications/de.levelxstudios.Unglorious.desktop \
    /usr/local/lib/udev/rules.d/70-unglorious.rules
```

### Other distributions

To build it you need Rust 1.89 or newer, a C++ compiler, the linker `lld` or `mold`, and Qt 6.8 or newer with
the development files of Qt Base and Qt Declarative, Qt Shader Tools (`qsb`) and Qt Tools (`lrelease`). Qt SVG
is needed to run it.

```sh
git clone https://forgejo.skyfar.de/LevelXStudios/unglorious.git
cd unglorious
cargo build --release -p unglorious-cli -p unglorious-gui
sudo PREFIX=/usr/local packaging/install.sh
sudo udevadm control --reload
```

Then unplug the keyboard and plug it in again. The command line tool alone builds without Qt: `cargo build --release`.

### Why an access rule?

Linux lets only root talk to the settings interface of a keyboard. The
[udev rule](packaging/udev/70-unglorious.rules) opens this one interface to the person who is logged in.
The interfaces that carry your key presses stay closed.

## Use

Start **Unglorious** from the application menu, or try it without a keyboard:

```sh
unglorious-gui --demo
```

In a terminal:

```sh
unglorious list                       # is the keyboard found, is access allowed?
unglorious read --all --remember      # start with what the keyboard has stored
unglorious backup keyboard.json       # save everything it tells about itself
unglorious restore keyboard.json      # write back what is different, after a question
unglorious light wave-1 -c FF8000 -b 80
unglorious paint 0000FF w a s d
unglorious bind capslock ctrl
unglorious unbind capslock
```

`--dry-run` shows what would be sent without sending it. All commands: `unglorious help`.

## Good to know

- **Do not unplug the keyboard while it is being written to.** If it happens, start the app again: it offers
  to write the unfinished changes again.
- **Do not put passwords in macros.** They are stored unencrypted on the keyboard, in the settings file and in
  backups.
- The keyboard does not tell the colour and speed of its effects. Unglorious remembers what it has written.
- On firmware before 0017 the input latency can only be changed on the keyboard, with Fn + D.
- A restored backup leaves the colour and speed of the effects as they are. `restore` has only been tested with
  a simulated keyboard so far.
- Unglorious does not update firmware.

## Your keyboard does not work?

Open **Device → Create a report** in the app, or run `unglorious report`. This writes a text file about the
device and your system. Nothing is sent. Read it, then add it to a new
[issue on GitHub](https://github.com/DrSkyfaR/unglorious/issues).

## Development

Unglorious is developed on [Forgejo](https://forgejo.skyfar.de/LevelXStudios/unglorious). The repository on
[GitHub](https://github.com/DrSkyfaR/unglorious) is a copy of it and the place for reports and questions.

| Folder | Content |
|---|---|
| `crates/gmmk-proto` | the protocol: frames, keys, effects, answers |
| `crates/hidraw-io` | finding devices and talking to them |
| `crates/unglorious-core` | settings, write sequences, reading, backup, report |
| `crates/unglorious-app` | behaviour of the app without a window |
| `crates/unglorious-gui` | the window, Qt 6 and QML |
| `crates/unglorious-cli` | the command line tool |
| `docs/protocol` | what is known about the protocol, also of other devices |

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
```

The tests use a simulated keyboard and never open a real one. The [development notes](docs/development.md) describe
the state of the project, how to make a release, and open points.

## Licence

[GPL-3.0-or-later](LICENSE). The fonts have their own licences:
[IBM Plex Sans](crates/unglorious-gui/fonts/IBMPlexSans-OFL.txt) (OFL 1.1) and
[Open Gorton](crates/unglorious-gui/fonts/OpenGorton-LICENSE.txt) (MIT).

This is an unofficial project. It is not made, supported or approved by Glorious, LLC. Product names belong to
their owners and are used only to say which devices are supported. The program contains no code and no images of
the manufacturer. Use it at your own risk.
