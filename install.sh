#!/usr/bin/env bash
# Installs Folio for the current user (Linux): the binary, the icon and a
# launcher entry. From a clone of the source (the dev branch) it builds Folio
# first; from a clone of the main branch it installs the binary built there.
#
#   ./install.sh               build (source only) and install
#   ./install.sh --no-build    install the release binary already built
#   ./install.sh --uninstall   remove what this script installed
#
# PREFIX (default ~/.local) chooses where everything goes.
set -euo pipefail

ID=app.folio.document
ROOT=$(cd "$(dirname "$0")" && pwd)
PREFIX=${PREFIX:-$HOME/.local}
BIN=$PREFIX/bin/folio
ICONS=$PREFIX/share/icons/hicolor
DESKTOP=$PREFIX/share/applications/$ID.desktop
# The launcher and icons of the old identifier, removed so they do not show up twice.
OLD_ID=com.caionazario.folio
OLD_DESKTOP=$PREFIX/share/applications/$OLD_ID.desktop
ICON_SIZES=(32x32:32x32.png 64x64:64x64.png 128x128:128x128.png 256x256:128x128@2x.png 512x512:icon.png scalable:icon.svg)

# The source has a Cargo workspace; the main branch has only the build.
if [ -f "$ROOT/Cargo.toml" ]; then
  SOURCE=1 BUILT=$ROOT/target/release/folio ICON_DIR=$ROOT/src-tauri/icons
else
  SOURCE=0 BUILT=$ROOT/folio ICON_DIR=$ROOT/icons
fi

fail() {
  echo "install.sh: $*" >&2
  exit 1
}

require() {
  for tool in "$@"; do
    command -v "$tool" >/dev/null || fail "'$tool' not found; install it and run again"
  done
}

# Building needs WebKitGTK's development files; running needs only the library.
check_webkit() {
  if [ "$SOURCE" = 1 ]; then
    ! command -v pkg-config >/dev/null || pkg-config --exists webkit2gtk-4.1 ||
      fail "WebKitGTK 4.1 not found (Arch: webkit2gtk-4.1, Debian/Ubuntu: libwebkit2gtk-4.1-dev)"
    return 0
  fi
  ! command -v ldconfig >/dev/null || ldconfig -p | grep 'libwebkit2gtk-4\.1\.so' >/dev/null ||
    fail "WebKitGTK 4.1 not found (Arch: webkit2gtk-4.1, Debian/Ubuntu: libwebkit2gtk-4.1-0)"
}

build() {
  [ "$SOURCE" = 1 ] || return 0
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
  rm -f "$OLD_DESKTOP"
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
StartupWMClass=folio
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
  --no-build) check_webkit && install_app ;;
  --uninstall) uninstall_app ;;
  *) sed -n '2,10p' "$0"; exit 2 ;;
esac
