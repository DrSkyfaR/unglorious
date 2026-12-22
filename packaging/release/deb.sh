#!/bin/sh
# Packs /tree for Debian and Ubuntu.
set -eu
here=/build/packaging/release
documents=/tree/usr/share/doc/unglorious
mkdir -p "$documents" /tree/DEBIAN /pack/debian
{
    cat "$here/deb-copyright"
    for file in /tree/usr/share/licenses/unglorious/*; do
        printf '\n\n%s\n\n' "$(basename "$file")"
        cat "$file"
    done
} > "$documents/copyright"
rm -r /tree/usr/share/licenses

cd /pack
touch debian/control
dpkg-shlibdeps -O /tree/usr/bin/* > libraries
libraries=$(sed -n 's/^shlibs:Depends=//p' libraries)
size=$(du -sk --exclude=DEBIAN /tree | cut -f1)
sed -e "s/@VERSION@/$VERSION/" -e "s/@SIZE@/$size/" -e "s/@LIBRARIES@/$libraries/" \
    "$here/deb-control" > /tree/DEBIAN/control
install -m755 "$here/deb-postinst" /tree/DEBIAN/postinst
chmod -R u=rwX,go=rX /tree
dpkg-deb --root-owner-group -Zxz --build /tree "/out/unglorious_${VERSION}_amd64.deb"
