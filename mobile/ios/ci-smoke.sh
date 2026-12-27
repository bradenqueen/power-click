#!/usr/bin/env bash
# iOS simulator lifecycle test (macOS runner).
# Usage: ci-smoke.sh <path-to/PowerTycoon.app>
# Writes ios-sim.png and ios-sim.log (all phases, appended) in the cwd.
# Every check records a failure instead of exiting, so one run reports everything.
set -u
APP="${1:?usage: ci-smoke.sh <PowerTycoon.app>}"
BID=com.powertycoon.game
PROC=PowerTycoon
status=0
: > ios-sim.log

fail() { echo "::error::$*"; status=1; }
note() { echo "=== $*"; }

# Newest iOS runtime, first iPhone on it.
UDID=$(xcrun simctl list devices available -j | python3 -c "
import json, re, sys
d = json.load(sys.stdin)['devices']
found = [([int(n) for n in re.findall(r'\d+', k.split('.')[-1])], x['udid'])
         for k, v in d.items() if '.iOS-' in k for x in v if x['name'].startswith('iPhone 1')]
top = max(v for v, _ in found)
print(next(u for v, u in found if v == top))") || { echo "::error::no iPhone simulator available"; exit 1; }
xcrun simctl list devices | grep "$UDID"
echo "Simulator: $UDID"

# Pid of the app from launchd (empty if not running; the pid column is "-" when stopped).
app_pid() {
  xcrun simctl spawn "$UDID" launchctl list 2> /dev/null \
    | awk -v b="UIKitApplication:$BID" 'index($3, b) == 1 && $1 ~ /^[0-9]+$/ { print $1; exit }'
}

# `simctl launch` prints "<bundle id>: <pid>" and brings a running app to the front (same pid).
launch_pid() { xcrun simctl launch "$UDID" "$BID" 2> /dev/null | awk -F': ' 'END { print $NF }' | tr -d '[:space:]'; }

# Append the unified log since $1 (a "YYYY-MM-DD HH:MM:SS" start) to ios-sim.log and $PHASE_LOG.
# Rust info! logs need --info --debug; winit's per-event spam is dropped.
PHASE_LOG=ios-phase.log
capture() {
  xcrun simctl spawn "$UDID" log show --start "$2" --info --debug --style compact \
    --predicate "process == \"$PROC\"" 2>&1 | grep -v "processing non \`RedrawRequested\` event" > "$PHASE_LOG" || true
  { echo "##### log: $1"; cat "$PHASE_LOG"; } >> ios-sim.log
  tail -25 "$PHASE_LOG"
}

# The simulator's clock is the host's; `log show --start` takes local time.
now() { date '+%Y-%m-%d %H:%M:%S'; }

positive() { python3 -c 'import sys; sys.exit(0 if float(sys.argv[1]) > 0 else 1)' "$1" 2> /dev/null; }

lifetime_earned() {
  python3 -c 'import json,sys
try: print(json.load(open(sys.argv[1])).get("lifetime_earned", 0))
except Exception: print(0)' "$1"
}

xcrun simctl boot "$UDID"
xcrun simctl bootstatus "$UDID" -b
xcrun simctl install "$UDID" "$APP" || { echo "::error::simctl install failed"; exit 1; }

DATA=$(xcrun simctl get_app_container "$UDID" "$BID" data)
SAVE="$DATA/Library/Application Support/power_tycoon/save.json"
echo "save file: $SAVE"

# ---- a. seed, launch ----------------------------------------------------------------------
note "a. seed save, launch"
mkdir -p "$(dirname "$SAVE")"
cat > "$SAVE" <<'JSON'
{"cash":1000.0,"last_seen_unix":0,"tiers":[{"owned":50,"progress":0.0,"running":true,"automated":true}]}
JSON
T0=$(now)
PID1=$(launch_pid)
echo "launched pid: ${PID1:-none}"
sleep 20
xcrun simctl io "$UDID" screenshot ios-sim.png
if [ -z "$(app_pid)" ]; then fail "$PROC is not running 20 s after launch (crashed or exited)"; fi
capture a "$T0"
grep -q "window attached to scene" "$PHASE_LOG" || fail "phase a: the window was not attached to a UIScene (black screen)"
grep "safe area: " "$PHASE_LOG" | tail -1
# The game draws saturated colours; a black screen or a system screen on failure does not.
sips -s format bmp ios-sim.png --out ios-sim.bmp > /dev/null
python3 - ios-sim.bmp <<'PY' || fail "phase a: the screen looks blank (nothing drawn)"
import struct, sys
b = open(sys.argv[1], 'rb').read()
start, (w, h), bpp = struct.unpack_from('<I', b, 10)[0], struct.unpack_from('<ii', b, 18), struct.unpack_from('<H', b, 28)[0]
step, stride = bpp // 8, (w * bpp // 8 + 3) & ~3
total = vivid = 0
for y in range(0, abs(h), 8):
    for x in range(0, w, 8):
        p = b[start + y * stride + x * step:][:3]
        total += 1
        vivid += max(p) - min(p) > 90
print(f'{w}x{abs(h)}, {100 * vivid / total:.1f}% vivid pixels')
sys.exit(vivid / total < 0.01)
PY
grep -q "loaded save from" "$PHASE_LOG" || fail "phase a: 'loaded save from' not logged (seeded save not loaded)"

# ---- b. background 70 s, resume -----------------------------------------------------------
note "b. background via Preferences, wait 70 s, resume"
T1=$(now)
xcrun simctl launch "$UDID" com.apple.Preferences > /dev/null || fail "phase b: could not launch Preferences"
sleep 70
PID2=$(launch_pid)
sleep 8
echo "resumed pid: ${PID2:-none} (was ${PID1:-none})"
if [ -z "$(app_pid)" ]; then
  fail "phase b: $PROC died while backgrounded"
elif [ -n "$PID1" ] && [ "$PID2" != "$PID1" ]; then
  fail "phase b: pid changed ($PID1 -> $PID2); the app was killed in the background"
fi
capture b "$T1"
grep -q "suspending, saving" "$PHASE_LOG" || fail "phase b: 'suspending, saving' not logged (no save on suspend)"
RES=$(grep "resumed after " "$PHASE_LOG" | tail -1)
if [ -z "$RES" ]; then
  fail "phase b: 'resumed after' not logged"
else
  echo "$RES"
  EARNED=$(echo "$RES" | sed -n 's/.*earned \([0-9.eE+-]*\).*/\1/p')
  if [ -z "$EARNED" ] || ! positive "$EARNED"; then
    fail "phase b: resume reported no offline earnings ('$RES')"
  fi
fi

# ---- c. terminate, check save, relaunch ---------------------------------------------------
note "c. terminate, check save, relaunch"
xcrun simctl terminate "$UDID" "$BID" || fail "phase c: terminate failed"
sleep 2
LE=$(lifetime_earned "$SAVE")
echo "lifetime_earned in save.json: $LE"
positive "$LE" || fail "phase c: save.json has lifetime_earned=$LE (expected > 0; save not written)"
T2=$(now)
launch_pid > /dev/null
sleep 15
if [ -z "$(app_pid)" ]; then fail "phase c: $PROC is not running after relaunch"; fi
capture c "$T2"
grep -q "loaded save from" "$PHASE_LOG" || fail "phase c: 'loaded save from' not logged after relaunch"

# ---- final checks -------------------------------------------------------------------------
if grep -q "panicked" ios-sim.log; then
  grep "panicked" ios-sim.log | head
  fail "Rust panic in the simulator log"
fi

if [ "$status" -eq 0 ]; then echo "All lifecycle checks passed"; fi
exit "$status"
