#!/bin/sh
# Puts the built programs and their files where a desktop looks for them.
# Usage: [DESTDIR=folder] [PREFIX=/usr] packaging/install.sh
# Build first: cargo build --release -p unglorious-cli -p unglorious-gui
set -eu
id=de.levelxstudios.Unglorious
here=$(cd "$(dirname "$0")" && pwd)
built=${CARGO_TARGET_DIR:-$here/../target}/release
to=${DESTDIR:-}${PREFIX:-/usr}

install -Dm755 "$built/unglorious" "$to/bin/unglorious"
install -Dm755 "$built/unglorious-gui" "$to/bin/unglorious-gui"
install -Dm644 "$here/$id.desktop" "$to/share/applications/$id.desktop"
install -Dm644 "$here/$id.metainfo.xml" "$to/share/metainfo/$id.metainfo.xml"
install -Dm644 "$here/udev/70-unglorious.rules" "$to/lib/udev/rules.d/70-unglorious.rules"

icons=$to/share/icons/hicolor
install -Dm644 "$here/icons/unglorious.svg" "$icons/scalable/apps/$id.svg"
install -Dm644 "$here/icons/unglorious-symbolic.svg" "$icons/symbolic/apps/$id-symbolic.svg"
# Own drawing for small sizes.
for size in 16 22 24 32; do
    install -Dm644 "$here/icons/unglorious-small.svg" "$icons/${size}x$size/apps/$id.svg"
done

# The fonts are part of the program.
fonts=$here/../crates/unglorious-gui/fonts
for text in IBMPlexSans-OFL.txt OpenGorton-LICENSE.txt; do
    install -Dm644 "$fonts/$text" "$to/share/licenses/unglorious/$text"
done
