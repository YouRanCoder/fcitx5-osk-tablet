#!/usr/bin/env bash
set -euo pipefail

INSTALL_DIR="${HOME}/.local/bin"
DEV_BIN="${INSTALL_DIR}/fcitx5-osk-dev"
CONFIG_DIR="${XDG_CONFIG_HOME:-${HOME}/.config}/fcitx5-osk"
CONFIG_FILE="${CONFIG_DIR}/config.toml"
BACKUP_FILE="${CONFIG_DIR}/config.toml.bak-upstream"

echo "[1/4] Stopping dev fcitx5-osk via D-Bus..."
busctl --user call fyi.fortime.Fcitx5Osk /fyi/fortime/Fcitx5Osk/Controller \
    fyi.fortime.Fcitx5Osk.Controller1 Shutdown >/dev/null 2>&1 || true
sleep 0.6

if [[ -f "$BACKUP_FILE" ]]; then
    echo "[2/4] Restoring original config from ${BACKUP_FILE}..."
    cp -a "$BACKUP_FILE" "$CONFIG_FILE"
else
    echo "[2/4] No backup config found at ${BACKUP_FILE}, keeping current config."
fi

if [[ -f "$DEV_BIN" ]]; then
    echo "[3/4] Removing ${DEV_BIN}..."
    rm -f "$DEV_BIN"
else
    echo "[3/4] ${DEV_BIN} already removed."
fi

if command -v fcitx5-osk >/dev/null 2>&1; then
    echo "[4/4] Restarting upstream /usr/bin/fcitx5-osk..."
    nohup fcitx5-osk keyboard --modifier-workaround >/tmp/fcitx5-osk-upstream.log 2>&1 &
    sleep 1.0
    fcitx5-osk force-show >/dev/null 2>&1 || true
    echo "[done] Reverted to upstream fcitx5-osk."
else
    echo "[4/4] Upstream fcitx5-osk not found in PATH; KWin launcher can restart it when needed."
fi
