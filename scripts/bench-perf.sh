#!/usr/bin/env bash
set -euo pipefail

DURATION="${1:-10}"
LABEL="${2:-current}"

PID="$(pgrep -xo fcitx5-osk-dev || pgrep -xo fcitx5-osk || true)"
if [[ -z "$PID" ]]; then
    echo "[error] No running fcitx5-osk or fcitx5-osk-dev process found."
    exit 1
fi

CLK_TCK="$(getconf CLK_TCK)"
read_ticks() {
    awk '{print $14 + $15}' "/proc/${1}/stat"
}
read_status_kb() {
    awk -v k="$2" '$1 == k":" {print $2}' "/proc/${1}/status"
}

RSS_BEFORE="$(read_status_kb "$PID" VmRSS)"
VCTX_BEFORE="$(read_status_kb "$PID" voluntary_ctxt_switches)"
NVCTX_BEFORE="$(read_status_kb "$PID" nonvoluntary_ctxt_switches)"
TICKS_BEFORE="$(read_ticks "$PID")"

echo "[bench] Label: ${LABEL} | PID: ${PID} | Idle sampling for ${DURATION}s..."
sleep "$DURATION"

if ! kill -0 "$PID" 2>/dev/null; then
    echo "[error] Process ${PID} exited during measurement."
    exit 1
fi

RSS_AFTER="$(read_status_kb "$PID" VmRSS)"
VCTX_AFTER="$(read_status_kb "$PID" voluntary_ctxt_switches)"
NVCTX_AFTER="$(read_status_kb "$PID" nonvoluntary_ctxt_switches)"
TICKS_AFTER="$(read_ticks "$PID")"

DTICKS=$((TICKS_AFTER - TICKS_BEFORE))
CPU_PCT="$(awk -v dt="$DTICKS" -v clk="$CLK_TCK" -v dur="$DURATION" 'BEGIN {printf "%.2f", (dt / clk) / dur * 100.0}')"
VCTX_DIFF=$((VCTX_AFTER - VCTX_BEFORE))
NVCTX_DIFF=$((NVCTX_AFTER - NVCTX_BEFORE))
RSS_MB="$(awk -v kb="$RSS_AFTER" 'BEGIN {printf "%.2f", kb / 1024.0}')"

echo "----------------------------------------"
echo "Label                  : ${LABEL}"
echo "VmRSS (before/after)   : ${RSS_BEFORE} kB / ${RSS_AFTER} kB (${RSS_MB} MB)"
echo "Idle CPU (${DURATION}s)        : ${CPU_PCT}%"
echo "Voluntary ctx switches : ${VCTX_DIFF} ($(awk -v c="$VCTX_DIFF" -v d="$DURATION" 'BEGIN {printf "%.1f", c/d}')/s)"
echo "Involuntary ctx switch : ${NVCTX_DIFF}"
echo "----------------------------------------"
