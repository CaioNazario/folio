#!/usr/bin/env bash
# Installs Folio for the current user (Linux): the binary, the icon and a
# launcher entry.
#
# Run from a clone of the source (main, the latest stable release, or dev), it
# builds Folio first:
#
#   ./install.sh               build and install
#   ./install.sh --no-build    install the binary already built in target/release
#   ./install.sh --uninstall   remove what this script installed
#
# Piped from the web, it downloads the source of main into a temporary folder
# under ~/.cache, runs that copy's install.sh (which builds and installs) and
# deletes the folder:
#
#   curl -fsSL https://raw.githubusercontent.com/CaioNazario/folio/main/install.sh | bash
#   curl -fsSL https://raw.githubusercontent.com/CaioNazario/folio/main/install.sh | bash -s -- --uninstall
#
# PREFIX (default ~/.local) chooses where everything goes.
set -euo pipefail

ID=app.folio.document
# Empty when the script is piped into bash instead of run from a clone.
SCRIPT=${BASH_SOURCE[0]:-}
ROOT=
[ -f "$SCRIPT" ] && ROOT=$(cd "$(dirname "$SCRIPT")" && pwd)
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
SOURCE=https://github.com/CaioNazario/folio/archive/refs/heads/main.tar.gz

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

# Without a clone: download the source of main and run its install.sh. The
# build goes under ~/.cache, not /tmp, which is often in RAM and too small.
install_from_web() {
  require curl tar cargo npm
  check_webkit
  local cache=${XDG_CACHE_HOME:-$HOME/.cache}
  mkdir -p "$cache"
  WORK=$(mktemp -d "$cache/folio-install.XXXXXX")
  trap 'rm -rf "$WORK"' EXIT
  echo "Downloading Folio's source..."
  curl -fsSL "$SOURCE" | tar -xz -C "$WORK" --strip-components=1 || fail "could not download Folio's source"
  bash "$WORK/install.sh"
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

usage() {
  [ -n "$ROOT" ] && sed -n '2,19p' "$SCRIPT" || echo "usage: install.sh [--no-build | --uninstall]"
  exit 2
}

[ "$(uname -s)" = Linux ] || fail "only Linux is supported for now"
case "${1:-}" in
  "") if [ -n "$ROOT" ]; then check_webkit && build && install_app; else install_from_web; fi ;;
  --no-build) [ -n "$ROOT" ] || fail "--no-build only works from a clone"; install_app ;;
  --uninstall) uninstall_app ;;
  *) usage ;;
esac
