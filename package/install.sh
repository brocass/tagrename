#!/bin/sh
# Installs Tag:Rename for the current user (no administrator rights needed).
#
#   ./install.sh             install into ~/.local
#   ./install.sh --uninstall remove it again
set -e

HERE="$(cd "$(dirname "$0")" && pwd)"
BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_BASE="$HOME/.local/share/icons"
ICON_ROOT="$ICON_BASE/hicolor"
SIZES="16 32 48 64 128 256 512"
OMARCHY_ICONS_DIR="$HOME/.config/omarchy/icons"
OMARCHY_ICON_SETS="papercraft arcade"

clear_old_icons() {
    rm -f "$ICON_ROOT"/*/apps/tagrename.png
    rm -f "$ICON_ROOT/scalable/apps/tagrename.svg"
    rm -f "$ICON_BASE/TagRename.png"
    find "$ICON_ROOT" -type f -name '*_TagRename*.png' -delete 2>/dev/null || true
}

on_omarchy() {
    [ -d "$OMARCHY_ICONS_DIR" ] || [ -d "$HOME/.local/state/omarchy" ]
}

clear_omarchy_icons() {
    [ -d "$OMARCHY_ICONS_DIR" ] || return 0
    removed=0
    for set in $OMARCHY_ICON_SETS; do
        dst="$OMARCHY_ICONS_DIR/$set/tagrename.svg.tpl"
        src="$HERE/omarchy/$set/tagrename.svg.tpl"
        # Remove only the overlay we installed; leave a custom icon alone.
        if [ -f "$dst" ] && { [ ! -f "$src" ] || cmp -s "$src" "$dst"; }; then
            rm -f "$dst"
            rmdir "$OMARCHY_ICONS_DIR/$set" 2>/dev/null || true
            removed=1
        fi
    done
    if [ "$removed" = 1 ] && command -v omarchy-theme-set-icons >/dev/null 2>&1; then
        omarchy-theme-set-icons >/dev/null 2>&1 || true
    fi
}

install_omarchy_icons() {
    [ -d "$HERE/omarchy" ] || return 0
    # Only on Omarchy: overlay the templates into the active icon sets, where
    # Omarchy redraws them in the live theme's colours.
    on_omarchy || return 0
    installed=0
    for set in $OMARCHY_ICON_SETS; do
        src="$HERE/omarchy/$set/tagrename.svg.tpl"
        [ -f "$src" ] || continue
        mkdir -p "$OMARCHY_ICONS_DIR/$set"
        install -m 644 "$src" "$OMARCHY_ICONS_DIR/$set/tagrename.svg.tpl"
        installed=1
    done
    if [ "$installed" = 1 ] && command -v omarchy-theme-set-icons >/dev/null 2>&1; then
        omarchy-theme-set-icons >/dev/null 2>&1 || true
    fi
}

if [ "$1" = "--uninstall" ]; then
    rm -f "$BIN_DIR/tagrename" "$APP_DIR/tagrename.desktop"
    clear_old_icons
    clear_omarchy_icons
    echo "Tag:Rename was removed. Your settings in ~/.config/tagrename were kept."
    exit 0
fi

mkdir -p "$BIN_DIR" "$APP_DIR"
install -m 755 "$HERE/tagrename" "$BIN_DIR/tagrename"
# Clear every old icon, including the scalable SVG the launcher may prefer.
clear_old_icons
if on_omarchy; then
    # Omarchy's themed icon is a scalable SVG. Smaller fixed-size PNGs in the
    # same user theme would outrank it and keep showing the old icon, and a
    # static scalable SVG would stop Omarchy linking its themed one, so keep
    # just one large PNG as the fallback for Omarchy's "Original" icon set.
    mkdir -p "$ICON_ROOT/512x512/apps"
    install -m 644 "$HERE/icons/tagrename-512.png" "$ICON_ROOT/512x512/apps/tagrename.png"
else
    for s in $SIZES; do
        mkdir -p "$ICON_ROOT/${s}x${s}/apps"
        install -m 644 "$HERE/icons/tagrename-$s.png" "$ICON_ROOT/${s}x${s}/apps/tagrename.png"
    done
    mkdir -p "$ICON_ROOT/scalable/apps"
    install -m 644 "$HERE/icons/tagrename.svg" "$ICON_ROOT/scalable/apps/tagrename.svg"
fi
install_omarchy_icons
sed "s|^Exec=.*|Exec=$BIN_DIR/tagrename %f|" "$HERE/tagrename.desktop" > "$APP_DIR/tagrename.desktop"
chmod 644 "$APP_DIR/tagrename.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$ICON_ROOT" >/dev/null 2>&1 || true
fi

echo "Tag:Rename is installed in $BIN_DIR/tagrename."
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) echo "Note: $BIN_DIR is not on your PATH yet, so start it from the app menu or with its full path." ;;
esac
