#!/bin/sh
# Packs /tree for Fedora.
set -eu
install -m644 /build/LICENSE /tree/usr/share/licenses/unglorious/LICENSE
rpmbuild -bb --quiet --define "version_ $VERSION" --define "_rpmdir /out" \
    --define "_rpmfilename %%{NAME}-%%{VERSION}-%%{RELEASE}.%%{ARCH}.rpm" \
    /build/packaging/release/unglorious.spec
