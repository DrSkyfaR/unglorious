#!/bin/sh
# The archive for the package unglorious-bin in the AUR.
set -eu
install -Dm644 /build/LICENSE /tree/usr/share/licenses/unglorious/LICENSE
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$SOURCE_DATE_EPOCH" -C /tree -c usr |
    zstd -19 -q -f -o "/out/unglorious-$VERSION-x86_64.tar.zst"
