#!/usr/bin/env bash
# Installs Folio for the current user (Linux) from a clone of the source: main
# (the latest stable release) or dev. It builds Folio, then installs the binary,
# the icon and a launcher entry.
#
#   ./install.sh               build and install
#   ./install.sh --no-build    install the binary already built in target/release
#   ./install.sh --uninstall   remove what this script installed
#
# PREFIX (default ~/.local) chooses where everything goes.
set -euo pipefail

ID=app.folio.document
ROOT=$(cd "$(dirname "$0")" && pwd)
PREFIX=${PREFIX:-$HOME/.local}
BIN=$PREFIX/bin/$ID
ICONS=$PREFIX/share/icons/hicolor
DESKTOP=$PREFIX/share/applications/$ID.desktop
# The launcher and icons of the old identifier, removed so they do not show up twice.
OLD_ID=com.caionazario.folio
OLD_DESKTOP=$PREFIX/share/applications/$OLD_ID.desktop
# The old binary name, removed because it hid Omarchy's file manager, also `folio`.
OLD_BIN=$PREFIX/bin/folio
ICON_SIZES=(32x32:32x32.png 64x64:64x64.png 128x128:128x128.png 256x256:128x128@2x.png 512x512:icon.png scalable:icon.svg)

BUILT=$ROOT/target/release/$ID
ICON_DIR=$ROOT/src-tauri/icons

fail() {
  echo "install.sh: $*" >&2
  exit 1
}

require() {
  for tool in "$@"; do
    command -v "$tool" >/dev/null || fail "'$tool' not found; install it and run again"
  done
}

# Building needs WebKitGTK's development files.
check_webkit() {
  ! command -v pkg-config >/dev/null || pkg-config --exists webkit2gtk-4.1 ||
    fail "WebKitGTK 4.1 not found (Arch: webkit2gtk-4.1, Debian/Ubuntu: libwebkit2gtk-4.1-dev)"
}

build() {
  require cargo npm
  cd "$ROOT"
  [ -d node_modules ] || npm ci
  npm run tauri build -- --no-bundle
}

remove_icons() {
  for entry in "${ICON_SIZES[@]}"; do
    rm -f "$ICONS/${entry%%:*}/apps/$1".{png,svg}
  done
}

remove_old_entry() {
  rm -f "$OLD_DESKTOP" "$OLD_BIN"
  remove_icons "$OLD_ID"
}

install_icons() {
  for entry in "${ICON_SIZES[@]}"; do
    local file=${entry#*:}
    install -Dm644 "$ICON_DIR/$file" "$ICONS/${entry%%:*}/apps/$ID.${file##*.}"
  done
}

write_desktop_entry() {
  mkdir -p "$(dirname "$DESKTOP")"
  cat >"$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=Folio
Comment=Local document reader and manager
Comment[pt_BR]=Leitor e gerenciador local de documentos
Exec=$BIN
Icon=$ID
Terminal=false
Categories=Office;Viewer;
StartupWMClass=$ID
EOF
}

refresh_caches() {
  command -v update-desktop-database >/dev/null && update-desktop-database -q "$(dirname "$DESKTOP")" || true
  command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$ICONS" 2>/dev/null || true
}

install_app() {
  [ -x "$BUILT" ] || fail "$BUILT not found; run without --no-build"
  install -Dm755 "$BUILT" "$BIN"
  remove_old_entry
  install_icons
  write_desktop_entry
  refresh_caches
  echo "Folio installed: $BIN"
  case ":$PATH:" in *":$PREFIX/bin:"*) ;; *) echo "Note: $PREFIX/bin is not in your PATH." ;; esac
}

uninstall_app() {
  rm -f "$BIN" "$DESKTOP"
  remove_icons "$ID"
  remove_old_entry
  refresh_caches
  echo "Folio removed. Your documents and settings were left in place."
}

[ "$(uname -s)" = Linux ] || fail "only Linux is supported for now"
case "${1:-}" in
  "") check_webkit && build && install_app ;;
  --no-build) install_app ;;
  --uninstall) uninstall_app ;;
  *) sed -n '2,10p' "$0"; exit 2 ;;
esac
