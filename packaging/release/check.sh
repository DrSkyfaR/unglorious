#!/bin/sh
# Installs a package in fresh systems and opens every page of the app there.
# Usage: packaging/release/check.sh FILE IMAGE...
# For example: packaging/release/check.sh target/release-files/unglorious_0.1.0_amd64.deb debian:13
# Needs Docker. The pictures are in target/release-files/check.
set -eu
file=$(realpath "$1")
shift
pictures=$(cd "$(dirname "$0")/../.." && pwd)/target/release-files/check
failed=0
for image; do
    name=$(echo "$image" | tr ':/' '--')
    mkdir -p "$pictures/$name"
    echo "== $image"
    docker run --rm -i -e OWNER="$(id -u):$(id -g)" -v "$file:/pkg/$(basename "$file"):ro" \
        -v "$pictures/$name:/out" "$image" sh -s <<'EOF' || { echo "$image FAILED"; failed=1; }
set -eu
main() {
case $(echo /pkg/*) in
    *.deb)
        export DEBIAN_FRONTEND=noninteractive
        apt-get -qq update
        # Without recommended packages, so that a missing dependency is noticed.
        apt-get -qq install --no-install-recommends /pkg/*.deb >/tmp/log 2>&1 || { tail /tmp/log; exit 1; }
        dpkg --verify unglorious
        dpkg-query -W libqt6core6t64
        ;;
    *.rpm)
        dnf -q -y install --setopt=install_weak_deps=False /pkg/*.rpm >/tmp/log 2>&1 || { tail /tmp/log; exit 1; }
        rpm -V unglorious
        # For su below.
        dnf -q -y install util-linux >/dev/null 2>&1
        rpm -q qt6-qtbase
        ;;
    *.pkg.tar.zst)
        pacman -Syu --noconfirm >/dev/null 2>&1
        pacman -U --noconfirm /pkg/*.pkg.tar.zst >/tmp/log 2>&1 || { tail /tmp/log; exit 1; }
        pacman -Qkk unglorious-bin
        pacman -Q qt6-base
        ;;
esac
useradd -m tester
su tester -c 'unglorious --version && unglorious effects >/dev/null'
for page in lighting keys macros device; do
    su tester -c "XDG_RUNTIME_DIR=/tmp QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen LC_ALL=C.UTF-8 timeout 60 \
        unglorious-gui --demo --page $page --screenshot /tmp/$page.png" >/tmp/log 2>&1 ||
        { cat /tmp/log; exit 1; }
    # A missing part of Qt is only a message. There is no desktop to talk to here.
    if grep -v org.freedesktop.portal /tmp/log; then exit 1; fi
    cp /tmp/$page.png /out/
done
rm -rf /tmp/log
chown "$OWNER" /out/*
echo ok
}
# Read completely before a program can take the rest as its input.
main </dev/null
EOF
done
exit $failed
