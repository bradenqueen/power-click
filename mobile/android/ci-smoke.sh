#!/usr/bin/env bash
# Emulator smoke test, run inside reactivecircus/android-emulator-runner.
# Usage: ci-smoke.sh <path-to.apk>   (writes emulator.png and logcat.txt in the cwd)
set -u
APK="$1"
PKG=com.powertycoon.game

adb install -r "$APK" || exit 1
adb logcat -c
adb shell am start -n "$PKG/.MainActivity" || exit 1
sleep 20
adb exec-out screencap -p > emulator.png
adb logcat -d > logcat.txt

status=0
if ! adb shell pidof "$PKG" > /dev/null; then
  echo "::error::$PKG is not running after 20 s (crashed or exited)"
  status=1
fi
if grep -E "FATAL EXCEPTION|panicked" logcat.txt; then
  echo "::error::crash markers found in logcat"
  status=1
fi
exit $status
