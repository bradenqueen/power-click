#!/usr/bin/env bash
# Emulator lifecycle test, run inside reactivecircus/android-emulator-runner.
# Usage: ci-smoke.sh <path-to.apk>
# Writes emulator.png, emulator-resume.png and logcat.txt (all phases, appended) in the cwd.
# The APK must be a debug build (the test uses `run-as` to seed and read the save file).
# Every check records a failure instead of exiting, so one run reports everything.
set -u
APK="${1:?usage: ci-smoke.sh <apk>}"
PKG=com.powertycoon.game
ACT="$PKG/.MainActivity"
status=0
PHASE_LOG=phase.txt
: > logcat.txt

fail() { echo "::error::$*"; status=1; }
note() { echo "=== $*"; }

# Pid of the app, or empty. pidof prints CRLF-terminated output through adb and may list several.
app_pid() { adb shell pidof "$PKG" 2> /dev/null | tr -d '\r' | awk '{print $1}'; }

# Wait up to $1 seconds for the app process to exist; echo its pid.
wait_pid() {
  local i p
  for ((i = 0; i < $1; i++)); do
    p=$(app_pid)
    if [ -n "$p" ]; then echo "$p"; return 0; fi
    sleep 1
  done
  return 1
}

# Append the logcat since the last clear to logcat.txt under a header, keep it in $PHASE_LOG, clear.
capture() {
  adb logcat -d > "$PHASE_LOG" 2> /dev/null
  { echo "##### logcat: $1"; cat "$PHASE_LOG"; } >> logcat.txt
  adb logcat -c
}

# Is the app process alive? $1 = label for the error message.
check_running() {
  if [ -z "$(app_pid)" ]; then fail "$PKG is not running ($1)"; return 1; fi
  return 0
}

launch() {
  adb shell am start -W -n "$ACT" > /dev/null || fail "am start failed ($1)"
}

press() { adb shell input keyevent "$1"; }

# Read the save file through run-as (CRLF stripped). Empty output if missing.
read_save() { adb shell "run-as $PKG cat files/save.json" 2> /dev/null | tr -d '\r'; }

# Print lifetime_earned from the save (0 if unreadable).
lifetime_earned() {
  read_save | python3 -c 'import json,sys
try: print(json.load(sys.stdin).get("lifetime_earned", 0))
except Exception: print(0)' 2> /dev/null || echo 0
}

positive() { python3 -c 'import sys; sys.exit(0 if float(sys.argv[1]) > 0 else 1)' "$1" 2> /dev/null; }

seed_save() {
  cat > seed.json <<'JSON'
{"cash":1000.0,"last_seen_unix":0,"tiers":[{"owned":50,"progress":0.0,"running":true,"automated":true}]}
JSON
  adb push seed.json /data/local/tmp/seed.json > /dev/null || { fail "could not push seed save"; return; }
  adb shell chmod 644 /data/local/tmp/seed.json
  adb shell "run-as $PKG mkdir -p files && run-as $PKG cp /data/local/tmp/seed.json files/save.json" \
    || fail "could not seed save.json with run-as (is the APK a debug build?)"
  adb shell rm -f /data/local/tmp/seed.json
}

# ---- a. install, seed, launch -------------------------------------------------------------
note "a. install, seed save, launch"
adb install -r "$APK" || { echo "::error::adb install failed"; exit 1; }
adb shell settings put global always_finish_activities 0
adb logcat -c
seed_save
launch a
sleep 20
adb exec-out screencap -p > emulator.png
check_running "20 s after launch (crashed or exited)"
PID1=$(app_pid)
capture a
grep -q "loaded save from" "$PHASE_LOG" || fail "phase a: 'loaded save from' not logged (seeded save not loaded)"

# ---- b. background 70 s, resume -----------------------------------------------------------
note "b. HOME, wait 70 s, resume"
press KEYCODE_HOME
sleep 70
launch b
sleep 8
adb exec-out screencap -p > emulator-resume.png
PID2=$(app_pid)
if [ -z "$PID2" ]; then
  fail "phase b: app process died while backgrounded"
elif [ "$PID2" != "$PID1" ]; then
  fail "phase b: pid changed ($PID1 -> $PID2); the app was killed in the background"
fi
capture b
grep -q "suspending, saving" "$PHASE_LOG" || fail "phase b: 'suspending, saving' not logged (no save on suspend)"
RES=$(grep -E "resumed after " "$PHASE_LOG" | tail -1)
if [ -z "$RES" ]; then
  fail "phase b: 'resumed after' not logged"
else
  echo "$RES"
  EARNED=$(echo "$RES" | sed -n 's/.*earned \([0-9.eE+-]*\).*/\1/p')
  if [ -z "$EARNED" ] || ! positive "$EARNED"; then
    fail "phase b: resume reported no offline earnings ('$RES')"
  fi
fi

# ---- c. force-stop, check the save, relaunch ----------------------------------------------
note "c. HOME, force-stop, check save, relaunch"
press KEYCODE_HOME
sleep 3
adb shell am force-stop "$PKG"
sleep 2
LE=$(lifetime_earned)
echo "lifetime_earned in save.json: $LE"
positive "$LE" || fail "phase c: save.json has lifetime_earned=$LE (expected > 0; save not written on suspend)"
capture c-stop
launch c
sleep 15
check_running "after relaunch from saved state (phase c)"
capture c
grep -q "loaded save from" "$PHASE_LOG" || fail "phase c: 'loaded save from' not logged after relaunch"

# ---- d. BACK key keeps the process, relaunch ----------------------------------------------
note "d. BACK key"
PID3=$(app_pid)
press KEYCODE_BACK
sleep 5
FOCUS=$(adb shell dumpsys activity activities 2> /dev/null | tr -d '\r' | grep -E "topResumedActivity|mResumedActivity" | head -2)
echo "$FOCUS"
if echo "$FOCUS" | grep -q "$PKG"; then
  fail "phase d: BACK left the app in the foreground"
fi
PID4=$(app_pid)
if [ -z "$PID4" ]; then
  fail "phase d: process is gone after BACK (expected moveTaskToBack, process alive)"
elif [ -n "$PID3" ] && [ "$PID4" != "$PID3" ]; then
  fail "phase d: pid changed after BACK ($PID3 -> $PID4)"
fi
launch d
sleep 10
check_running "after relaunch following BACK (phase d)"
capture d

# ---- e. always_finish_activities: exercises onDestroy -------------------------------------
note "e. always_finish_activities (onDestroy)"
adb shell settings put global always_finish_activities 1
press KEYCODE_HOME
sleep 5
launch e
sleep 12
adb shell settings put global always_finish_activities 0
if ! wait_pid 10 > /dev/null; then
  fail "phase e: app did not come back after onDestroy"
else
  sleep 5
  check_running "after destroy and relaunch (phase e)"
  # The activity must be the resumed one, not just a lingering process.
  if ! adb shell dumpsys activity activities 2> /dev/null | tr -d '\r' | grep -E "topResumedActivity|mResumedActivity" | grep -q "$PKG"; then
    fail "phase e: $PKG is not the resumed activity after relaunch"
  fi
fi
capture e

# ---- f. crash markers in everything captured ----------------------------------------------
note "f. crash scan"
# FATAL EXCEPTION is followed by a "Process: <pkg>, PID: n" line; only ours counts.
if grep -A3 "FATAL EXCEPTION" logcat.txt | grep -q "Process: $PKG"; then
  grep -A12 "FATAL EXCEPTION" logcat.txt | head -40
  fail "FATAL EXCEPTION for $PKG in logcat"
fi
if grep -q "panicked" logcat.txt; then
  grep "panicked" logcat.txt | head
  fail "Rust panic in logcat"
fi
if grep -E "ANR in $PKG|Fatal signal .*$PKG|>>> $PKG <<<" logcat.txt | head -5 | grep .; then
  fail "ANR or native crash for $PKG in logcat"
fi

if [ "$status" -eq 0 ]; then echo "All lifecycle checks passed"; fi
exit "$status"
