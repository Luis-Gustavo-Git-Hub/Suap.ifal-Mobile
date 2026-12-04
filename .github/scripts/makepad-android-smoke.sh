#!/usr/bin/env bash
set -euo pipefail

workspace="${1:?GitHub workspace path required}"
cd "$workspace"

app_id=org.ifal.suapmobile.prototype
apk_dir="$workspace/rust/mobile-app/target/android/makepad-android-apk/suap_mobile/apk"
apk_path="$(find "$apk_dir" -maxdepth 1 -type f -name '*.apk' -print -quit)"
if [ -z "$apk_path" ]; then
  echo "No APK found in $apk_dir. APK files visible in the workspace:"
  find "$workspace" -maxdepth 10 -type f -name '*.apk' -print
  exit 1
fi

adb install "$apk_path"
adb logcat -c
adb shell monkey -p "$app_id" 1

for attempt in $(seq 1 30); do
  resumed_activity="$(adb shell dumpsys activity activities | tr -d '\r' | grep -F 'mResumedActivity' | grep -F "$app_id" || true)"
  if [ -n "$resumed_activity" ]; then
    printf '%s\n' "$resumed_activity"
    mkdir -p "$workspace/artifacts"
    adb shell screencap -p /sdcard/suap-makepad.png
    adb pull /sdcard/suap-makepad.png "$workspace/artifacts/suap-makepad-emulator.png"
    exit 0
  fi
  sleep 1
done

adb logcat -d -t 500 | tail -n 160
exit 1
