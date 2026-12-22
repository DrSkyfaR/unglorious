# The programs are built before, see container.sh.
%global debug_package %{nil}
%global _build_id_links none

Name:           unglorious
Version:        %{version_}
Release:        1
Summary:        Settings for the GMMK PRO keyboard
License:        GPL-3.0-or-later AND OFL-1.1 AND MIT AND Zlib
URL:            https://github.com/DrSkyfaR/unglorious
ExclusiveArch:  x86_64
Requires:       hicolor-icon-theme
# Not only the libraries: parts of the window are loaded when it opens.
Requires:       qt6-qtdeclarative%{?_isa}
Requires:       qt6-qtsvg%{?_isa}
Recommends:     xdg-desktop-portal

%description
Unglorious sets up lighting, key colours, key bindings, macros and profiles of
the GMMK PRO keyboard and writes them to the keyboard itself.

It is an independent project and not made by the maker of the keyboard.

%install
cp -a /tree/. %{buildroot}

%post
# Gives access to a keyboard that is already plugged in.
if [ -e /run/udev/control ]; then
    udevadm control --reload || :
    udevadm trigger --subsystem-match=hidraw --action=add || :
fi

%files
%license /usr/share/licenses/unglorious
/usr/bin/unglorious
/usr/bin/unglorious-gui
/usr/lib/udev/rules.d/70-unglorious.rules
/usr/share/applications/de.levelxstudios.Unglorious.desktop
/usr/share/icons/hicolor/*/apps/de.levelxstudios.Unglorious*.svg
/usr/share/metainfo/de.levelxstudios.Unglorious.metainfo.xml
