# Development notes

State of 2026-12-23, version 0.1.1. For the use of the app and the list of folders see the [readme](../README.md).

## Where things stand

- Lighting, key colours, key bindings, macros, profiles, reading back and backups work on a GMMK PRO ISO with
  firmware 0007. Each test is listed in [hardware-tests.md](protocol/hardware-tests.md).
- Other devices are only described, not supported. Everything about them comes from static analysis.
- There is no firmware updater yet.

| System | Package | Installed and opened in a container |
|---|---|---|
| Arch Linux | `unglorious-bin` (AUR) | yes, and used with the real keyboard (0.1.0) |
| Debian 13 and testing, Ubuntu 26.04 and 26.10 | `.deb`, built on Debian 13 | yes, demo mode only |
| Fedora 43, 44 and 45 | `.rpm`, built on Fedora 44 | yes, demo mode only |
| Ubuntu 24.04 | none | not possible, its Qt 6.4 is too old |

## Rules for writing to a keyboard

- Every write erases flash, so write only what has changed and only when asked to.
- Keep the waits between frames. A frame that comes too early can damage stored data.
- Never send the frames in [section 10](protocol/gmmk-pro-firmware-behaviour.md#10-never-send). The tests in
  `crates/unglorious-core/tests/safety.rs` watch over that.
- Make a backup before the first try of a new kind of command, and compare a second one afterwards.
- Automatic tests use the simulated keyboard and never open a real one.

## Checks before a commit

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
appstreamcli validate --no-net packaging/de.levelxstudios.Unglorious.metainfo.xml
desktop-file-validate packaging/de.levelxstudios.Unglorious.desktop
```

## Making a release

1. Raise the version in `Cargo.toml` and `Cargo.lock`, and add a `<release>` to the metainfo file. The
   addresses of its pictures name a tag: change that too if the pictures are new. Commit.
2. Build the packages. This needs Docker, runs all tests and opens the `.deb` and the `.rpm` once:

   ```sh
   packaging/release/build.sh arch
   packaging/release/build.sh deb
   packaging/release/build.sh rpm
   ```

3. Try them on the other systems. Look at the pictures in `target/release-files/check` as well.

   ```sh
   packaging/release/check.sh target/release-files/unglorious_*_amd64.deb debian:testing ubuntu:26.04 ubuntu:26.10
   packaging/release/check.sh target/release-files/unglorious-*.x86_64.rpm fedora:43 fedora:45
   ```

4. Make a signed tag `vX.Y.Z` on exactly the commit that was built. Push it to Forgejo, then copy it to GitHub.
5. Create the release on GitHub with the three files, and one on Forgejo that links to it.
6. Download the files again and compare their sums.
7. In the AUR repository of `unglorious-bin`, change version and sum in `PKGBUILD`, run
   `makepkg --printsrcinfo > .SRCINFO`, commit and push. Then install it once in a fresh Arch container.

The version list of the AUR can show the old number for a few minutes.

## Pitfalls

- **Linker:** GNU ld drops the start-up code of CXX-Qt. Use `lld` or `mold`.
- **Qt before 6.11** cannot load two QML types that need each other. That is why `KeyPlace.qml` takes its
  `picture` as `var`.
- **Qt updates:** C++ code that Qt makes from QML files uses internals of exactly one Qt version. The release
  build therefore makes byte code only, and stops if such internals are left. A normal `cargo build` does not do
  this and has to be repeated after an update of Qt.
- **Packages built on your own computer** can contain instructions that only its processor knows. Publish only
  what `build.sh` made.
- **GUI tests** take long when they run together. One at a time: `cargo test -p unglorious-gui --test demo`.

## Open points

Not tested on hardware yet:

- key combinations with more than one modifier, mouse functions on a key, and the press of the knob
- multicolour effects (`-c multi`) and the other repeat modes of macros
- pulling out the cable while writing, and the offer to write again after it
- the GMMK PRO ANSI, the newer revision, and firmware other than 0007
- the `.deb` and `.rpm` packages with a real keyboard

Ideas for later versions:

- write a backup back to the keyboard
- function search: "umsch" also finds functions by the name of their group
- package sources for Debian, Ubuntu and Fedora, so that updates arrive by themselves
- more devices, starting with [GMMK 2 and the Numpad](protocol/gmmk-pro-gmmk2.md), which share the protocol
- firmware updates. Read the [verdict](firmware-gmmk.md#7-verdict-per-path) and the
  [tests that are needed first](firmware-gmmk.md#8-hardware-tests-required-first); a mistake can make a keyboard
  unusable.
