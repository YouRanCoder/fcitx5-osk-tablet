#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
YAY_TARGET="${HOME}/.cache/yay/fcitx5-osk-git/src/build-0.2.1/cargo_target"
if [[ -z "${CARGO_TARGET_DIR:-}" && -d "$YAY_TARGET" ]]; then
    export CARGO_TARGET_DIR="$YAY_TARGET"
    echo "[info] Reusing yay Cargo build cache: ${CARGO_TARGET_DIR}"
fi
TARGET_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}"

INSTALL_DIR="${HOME}/.local/bin"
DEV_BIN="${INSTALL_DIR}/fcitx5-osk-dev"
CONFIG_DIR="${XDG_CONFIG_HOME:-${HOME}/.config}/fcitx5-osk"
THEMES_DIR="${CONFIG_DIR}/themes"
CONFIG_FILE="${CONFIG_DIR}/config.toml"
BACKUP_FILE="${CONFIG_DIR}/config.toml.bak-upstream"

echo "[1/5] Building fcitx5-osk (release)..."
(cd "$REPO_ROOT" && cargo build --release -p fcitx5-osk --target-dir "$TARGET_DIR")

echo "[2/5] Installing standalone dev binary to ${DEV_BIN} (system /usr/bin untouched)..."
mkdir -p "$INSTALL_DIR" "$THEMES_DIR"
cp -f "${TARGET_DIR}/release/fcitx5-osk" "$DEV_BIN"
chmod +x "$DEV_BIN"

echo "[3/5] Installing built-in tablet themes into ${THEMES_DIR} (mocha-slate.toml preserved)..."
for f in mocha-oled.toml breeze-dark.toml pure-black-oled.toml; do
    cp -f "${REPO_ROOT}/pkg/share/fcitx5-osk/themes/${f}" "${THEMES_DIR}/${f}"
done

if [[ -f "$CONFIG_FILE" && ! -f "$BACKUP_FILE" ]]; then
    cp -a "$CONFIG_FILE" "$BACKUP_FILE"
    echo "[info] Backed up original config to ${BACKUP_FILE}"
elif [[ ! -f "$CONFIG_FILE" ]]; then
    cp -f "${REPO_ROOT}/pkg/share/fcitx5-osk/config.example.toml" "$CONFIG_FILE"
    echo "[info] Created default tablet config at ${CONFIG_FILE}"
fi

echo "[4/5] Requesting running fcitx5-osk to shut down gracefully via D-Bus..."
busctl --user call fyi.fortime.Fcitx5Osk /fyi/fortime/Fcitx5Osk/Controller \
    fyi.fortime.Fcitx5Osk.Controller1 Shutdown >/dev/null 2>&1 || true
sleep 0.6

echo "[5/5] Launching ${DEV_BIN} and showing keyboard..."
nohup "$DEV_BIN" keyboard --modifier-workaround >/tmp/fcitx5-osk-dev.log 2>&1 &
DEV_PID=$!
sleep 1.2
"$DEV_BIN" force-show >/dev/null 2>&1 || true

echo ""
echo "[done] Dev build running (PID ${DEV_PID})."
echo "       Logs: /tmp/fcitx5-osk-dev.log"
echo "       Rollback: ${REPO_ROOT}/scripts/rollback.sh"
echo "       Note: Your system /usr/bin/fcitx5-osk was NOT modified."
