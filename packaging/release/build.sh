#!/bin/sh
# Builds the packages of a release in fresh containers, so that they run on
# every x86_64 processor and hold nothing of this computer.
# Usage: [JOBS=8] packaging/release/build.sh arch|deb|rpm [commit or tag]
# Needs Docker. The results are in target/release-files. The package is then
# installed and started in the same system that it was built in.
set -eu
cd "$(dirname "$0")/../.."
kind=${1:?arch, deb or rpm}
# Always the oldest supported version: newer ones run what was built there.
case $kind in
    arch) image=archlinux:base-devel file=unglorious-VERSION-x86_64.tar.zst ;;
    deb) image=debian:13 file=unglorious_VERSION_amd64.deb ;;
    rpm) image=fedora:44 file=unglorious-VERSION-1.x86_64.rpm ;;
    *) echo "Unknown kind of package: $kind" >&2; exit 2 ;;
esac
if [ -z "${2:-}" ] && [ -n "$(git status --porcelain)" ]; then
    echo "Warning: changes that are not committed are not in the package." >&2
fi
commit=$(git rev-parse --verify "${2:-HEAD}^{commit}")
version=$(git show "$commit:Cargo.toml" | sed -n 's/^version = "\(.*\)"/\1/p' | head -n1)
out=$PWD/target/release-files
mkdir -p "$out"
file=$out/$(echo "$file" | sed "s/VERSION/$version/")
# Nobody shall take an old one for the result of a failed build.
rm -f "$file"

git archive --format=tar "$commit" | docker run --rm -i \
    -e KIND="$kind" -e VERSION="$version" -e JOBS="${JOBS:-$(nproc)}" \
    -e OWNER="$(id -u):$(id -g)" -e SOURCE_DATE_EPOCH="$(git log -1 --format=%ct "$commit")" \
    -v "$out:/out" "${IMAGE:-$image}" \
    sh -c 'mkdir /build && tar -x -C /build && exec sh /build/packaging/release/container.sh'
if [ "$kind" != arch ]; then
    packaging/release/check.sh "$file" "$image"
fi
echo "Built from $commit"
sha256sum "$file"
