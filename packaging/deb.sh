#!/bin/sh
# Builds Glove Forms and makes its Debian package (pacotes/glove-forms_<version>_<arch>.deb):
# /usr/bin/gforms (and glove-forms, a link), the menu entry, the icon in hicolor and the
# type of the .gform files (so the file manager opens them here).
# Run it from the repository root, on Debian trixie or newer (CI: .github/workflows/release.yml).
set -e
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
case $(uname -m) in x86_64) a=amd64 ;; aarch64) a=arm64 ;; *) a=$(uname -m) ;; esac
cargo build --release --locked --bin gforms
tmp=$(mktemp -d)
install -Dm755 target/release/gforms "$tmp/usr/bin/gforms"
ln -s gforms "$tmp/usr/bin/glove-forms"
install -Dm644 packaging/glove-forms.desktop "$tmp/usr/share/applications/glove-forms.desktop"
install -Dm644 packaging/glove-forms-mime.xml "$tmp/usr/share/mime/packages/glove-forms.xml"
cargo run --release --locked --example icones -- "$tmp/usr/share/icons" >/dev/null
install -Dm644 LICENSE "$tmp/usr/share/doc/glove-forms/copyright"
mkdir -p "$tmp/DEBIAN"
kb=$(du -sk "$tmp" | cut -f1)
cat > "$tmp/DEBIAN/control" <<CTL
Package: glove-forms
Version: $version
Architecture: $a
Maintainer: Fabio Carneiro <fabio@Aspire5>
Installed-Size: $kb
Depends: libc6, libxkbcommon0, libwayland-client0, libwayland-egl1, libegl1, libgles2, fonts-dejavu-core
Recommends: glove-code
Section: devel
Priority: optional
Homepage: https://github.com/fabioaacarneiro/glove-forms
Description: screen designer of Glove apps
 Glove Forms (gforms) draws the screens of Glove apps (.gform files): the components
 from the palette, dragged into place, their properties in the inspector. Each change
 edits the XML in its place, so the file stays readable and Glove Code opens the same one.
CTL
printf '#!/bin/sh\nset -e\ncommand -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t /usr/share/icons/hicolor || true\ncommand -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q /usr/share/applications || true\ncommand -v update-mime-database >/dev/null 2>&1 && update-mime-database /usr/share/mime || true\n' > "$tmp/DEBIAN/postinst"
cp "$tmp/DEBIAN/postinst" "$tmp/DEBIAN/postrm"
chmod 755 "$tmp/DEBIAN/postinst" "$tmp/DEBIAN/postrm"
mkdir -p pacotes
dpkg-deb --root-owner-group -Zxz --build "$tmp" "pacotes/glove-forms_${version}_$a.deb" >/dev/null
rm -rf "$tmp"
ls -l pacotes/
