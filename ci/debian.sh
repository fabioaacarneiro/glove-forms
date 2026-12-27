#!/bin/sh
# In a debian:trixie container (.github/workflows/release.yml): the build tools, Rust by
# rustup, the tests, the package (packaging/deb.sh), and the package installed and checked
# (the program finds every library it needs, the menu entry and the icon are in place).
set -e
export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y --no-install-recommends build-essential pkg-config cmake libxkbcommon-dev \
    fontconfig fonts-dejavu-core ca-certificates curl git dpkg-dev
if ! command -v cargo >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
. "$HOME/.cargo/env"
git config --global --add safe.directory '*'
cargo test --release --locked
sh packaging/deb.sh
apt-get install -y ./pacotes/glove-forms_*.deb
for f in /usr/bin/gforms /usr/bin/glove-forms /usr/share/applications/glove-forms.desktop /usr/share/icons/hicolor/256x256/apps/glove-forms.png /usr/share/mime/packages/glove-forms.xml; do
    [ -e "$f" ] || { echo "ERROR: the package did not install $f"; exit 1; }
done
falta=$(ldd /usr/bin/gforms | grep "not found" || true)
[ -z "$falta" ] || { echo "ERROR: gforms does not find:"; echo "$falta"; exit 1; }
gforms --version
echo "Package checked."
