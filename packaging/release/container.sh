#!/bin/sh
# Runs inside the container that build.sh starts, with the source in /build.
set -eu
cd /build
here=/build/packaging/release

# lld: the usual linker loses parts of CXX-Qt.
case $KIND in
    arch)
        pacman -Syu --noconfirm --needed lld rust qt6-base qt6-declarative qt6-shadertools qt6-svg \
            qt6-tools >/dev/null
        ;;
    deb)
        export DEBIAN_FRONTEND=noninteractive
        apt-get -qq update
        # The Rust of Debian 13 is too old.
        apt-get -qq install --no-install-recommends build-essential ca-certificates lld rustup \
            qt6-base-dev qt6-declarative-dev qt6-declarative-dev-tools qt6-l10n-tools \
            qt6-shader-baker qt6-tools-dev-tools >/dev/null
        ;;
    rpm)
        dnf -q -y install cargo gcc-c++ lld qt6-linguist qt6-qtbase-devel qt6-qtdeclarative-devel \
            qt6-qtshadertools-devel rpm-build rust >/dev/null
        ;;
esac

# Ready-made C++ code for the QML files calls internals of Qt that can be gone in
# the next version. Byte code is only skipped there, so the programs keep running.
compiler=$(qmake6 -query QT_HOST_LIBEXECS)/qmlcachegen
options=--only-bytecode
# Since Qt 6.12 there is also a check of code that is not made here.
if "$compiler" --help 2>/dev/null | grep -q no-aot-validation; then
    options="$options --no-aot-validation"
fi
mv "$compiler" "$compiler-qt"
printf '#!/bin/sh\nexec "%s" %s "$@"\n' "$compiler-qt" "$options" > "$compiler"
chmod +x "$compiler"

useradd packager
mkdir -p /cargo /rustup /tree
chown -R packager /build /cargo /rustup /tree
cat > /make.sh <<'EOF'
set -eu
export HOME=/cargo CARGO_HOME=/cargo RUSTUP_HOME=/rustup CARGO_BUILD_JOBS=$JOBS
if [ "$KIND" = deb ]; then
    rustup -q toolchain install stable --profile minimal
fi
cargo build --locked --release -p unglorious-cli -p unglorious-gui
cargo test --locked --release
DESTDIR=/tree PREFIX=/usr packaging/install.sh
sh packaging/release/licences.sh > /tree/usr/share/licenses/unglorious/third-party.txt
strip /tree/usr/bin/*
EOF
su packager -c 'sh /make.sh'
if readelf -W --dyn-syms /tree/usr/bin/unglorious-gui | grep PRIVATE_API; then
    echo "The program would only run with this exact version of Qt." >&2
    exit 1
fi

sh "$here/$KIND.sh"
chown "$OWNER" /out/*
