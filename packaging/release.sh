#!/bin/sh
# Builds the programs for a release in a fresh Arch Linux container, so that
# they run on every x86_64 processor and hold nothing of this computer.
# Usage: packaging/release.sh [commit or tag]
# Needs Docker. The result is target/release-files/unglorious-VERSION-x86_64.tar.zst
set -eu
cd "$(dirname "$0")/.."
commit=$(git rev-parse --verify "${1:-HEAD}^{commit}")
version=$(git show "$commit:Cargo.toml" | sed -n 's/^version = "\(.*\)"/\1/p' | head -n1)
name=unglorious-$version-x86_64
out=$PWD/target/release-files
mkdir -p "$out"

git archive --format=tar "$commit" | docker run --rm -i \
    -e JOBS="${JOBS:-$(nproc)}" -e OWNER="$(id -u):$(id -g)" -e NAME="$name" \
    -e SOURCE_DATE_EPOCH="$(git log -1 --format=%ct "$commit")" \
    -v "$out:/out" archlinux:base-devel bash -euo pipefail -c '
        mkdir /build && tar -x -C /build
        pacman -Syu --noconfirm --needed rust git qt6-base qt6-declarative qt6-shadertools \
            qt6-svg qt6-tools >/dev/null
        useradd builder && install -d -o builder /cargo /tree && chown -R builder /build
        cd /build
        su builder -c "
            set -eu
            export CARGO_HOME=/cargo CARGO_BUILD_JOBS=$JOBS
            cargo build --locked --release -p unglorious-cli -p unglorious-gui
            cargo test --locked --release
            DESTDIR=/tree PREFIX=/usr packaging/install.sh
            strip /tree/usr/bin/*
        "
        tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$SOURCE_DATE_EPOCH" \
            -C /tree -c usr | zstd -19 -q -f -o "/out/$NAME.tar.zst"
        chown "$OWNER" "/out/$NAME.tar.zst"
        pacman -Q qt6-base rust glibc
    '
cd "$out" && sha256sum "$name.tar.zst"
