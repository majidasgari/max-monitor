#!/bin/sh
# Install max-monitor for the current user: binary launcher, KDE/GNOME menu entry and icons.
# Re-run after rebuilding. Pass --uninstall to remove it.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
BIN="$ROOT/build/max-monitor"
LAUNCHER="$HOME/.local/bin/max-monitor"
DESKTOP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"

refresh() {
    update-desktop-database "$DESKTOP_DIR" 2>/dev/null || true
    rm -f "$HOME/.cache/icon-cache.kcache"
    kbuildsycoca6 --noincremental 2>/dev/null || true
}

if [ "${1:-}" = "--uninstall" ]; then
    rm -f "$LAUNCHER" "$DESKTOP_DIR/max-monitor.desktop" "$ICON_DIR/max-monitor.svg"
    refresh
    echo "max-monitor removed"
    exit 0
fi

if [ ! -x "$BIN" ]; then
    echo "binary missing: $BIN (run 'make build' first)" >&2
    exit 1
fi

mkdir -p "$HOME/.local/bin" "$DESKTOP_DIR" "$ICON_DIR"
printf '#!/bin/sh\nexec "%s" "$@"\n' "$BIN" > "$LAUNCHER"
chmod 755 "$LAUNCHER"
install -m 644 "$ROOT/packaging/max-monitor.desktop" "$DESKTOP_DIR/max-monitor.desktop"
install -m 644 "$ROOT/packaging/max-monitor.svg" "$ICON_DIR/max-monitor.svg"
refresh
echo "installed: $LAUNCHER, $DESKTOP_DIR/max-monitor.desktop, $ICON_DIR/max-monitor.svg"
