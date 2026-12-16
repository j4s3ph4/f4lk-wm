#!/bin/sh
# Install the f4lk-wm Grayman profile without overwriting user configuration.
set -eu
umask 077

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
CONFIG_HOME=${XDG_CONFIG_HOME:-"$HOME/.config"}
NIRI_DIR="$CONFIG_HOME/niri"
MAIN_CONFIG="$NIRI_DIR/config.kdl"
PROFILE_DIR="$NIRI_DIR/f4lk-wm"
PROFILE="$PROFILE_DIR/grayman-layout.kdl"
SOURCE_PROFILE="$ROOT/config/niri/grayman-layout.kdl"
DEFAULT_CONFIG="$ROOT/vendor/niri/resources/default-config.kdl"

if [ ! -f "$SOURCE_PROFILE" ]; then
    echo "error: missing Grayman profile: $SOURCE_PROFILE" >&2
    exit 1
fi
if [ -L "$MAIN_CONFIG" ]; then
    echo "error: refusing to modify a symlinked config: $MAIN_CONFIG" >&2
    exit 1
fi

mkdir -p "$NIRI_DIR" "$PROFILE_DIR"

PROFILE_CREATED=0
if [ -e "$PROFILE" ]; then
    if ! cmp -s "$SOURCE_PROFILE" "$PROFILE"; then
        echo "error: $PROFILE already exists and differs; back it up or merge manually" >&2
        exit 1
    fi
else
    cp "$SOURCE_PROFILE" "$PROFILE"
    chmod 600 "$PROFILE"
    PROFILE_CREATED=1
fi

TMP_CONFIG=$(mktemp "$NIRI_DIR/.config.kdl.XXXXXX")
cleanup() {
    rm -f "$TMP_CONFIG"
    if [ "$PROFILE_CREATED" -eq 1 ]; then
        rm -f "$PROFILE"
    fi
}
trap cleanup EXIT HUP INT TERM

if [ -f "$MAIN_CONFIG" ]; then
    cp -p "$MAIN_CONFIG" "$TMP_CONFIG"
else
    if [ ! -f "$DEFAULT_CONFIG" ]; then
        echo "error: Niri default config missing; initialize vendor/niri submodule first" >&2
        exit 1
    fi
    cp "$DEFAULT_CONFIG" "$TMP_CONFIG"
fi

INCLUDE_LINE='include "f4lk-wm/grayman-layout.kdl"'
if ! grep -Fqx "$INCLUDE_LINE" "$TMP_CONFIG"; then
    printf '\n// f4lk-wm Grayman profile (managed include).\n%s\n' "$INCLUDE_LINE" >> "$TMP_CONFIG"
fi
chmod 600 "$TMP_CONFIG"

if command -v niri >/dev/null 2>&1; then
    if ! NIRI_CONFIG="$TMP_CONFIG" niri validate; then
        echo "error: Niri rejected the resulting config; existing config was not changed" >&2
        exit 1
    fi
else
    echo "note: niri is not installed in PATH; validate after building with:" >&2
    echo "NIRI_CONFIG='$MAIN_CONFIG' niri validate" >&2
fi

if [ -f "$MAIN_CONFIG" ]; then
    BACKUP="$MAIN_CONFIG.f4lk-backup"
    if [ -e "$BACKUP" ]; then
        echo "error: backup already exists: $BACKUP; move it before retrying" >&2
        exit 1
    fi
    cp -p "$MAIN_CONFIG" "$BACKUP"
    echo "Backup: $BACKUP"
fi

mv "$TMP_CONFIG" "$MAIN_CONFIG"
trap - EXIT HUP INT TERM
echo "Installed Grayman profile: $PROFILE"
echo "Niri config: $MAIN_CONFIG"
echo "Your existing desktop session was not changed."
