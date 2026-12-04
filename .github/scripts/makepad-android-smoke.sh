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
manifest_path="$workspace/rust/mobile-app/target/android/makepad-android-apk/suap_mobile/tmp/AndroidManifest.xml"
echo "Generated manifest launcher entry:"
grep -n -B 2 -A 8 'intent-filter' "$manifest_path" || true
echo "Installed package path:"
adb shell pm path "$app_id" || true
echo "Package-manager launcher resolution:"
resolver_output="$(adb shell cmd package resolve-activity --brief -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -p "$app_id" 2>&1 || true)"
printf '%s\n' "$resolver_output"
echo "Installed activity records:"
adb shell dumpsys package "$app_id" | grep -E -C 2 'Activity|MAIN|LAUNCHER|MakepadApp' | head -n 80 || true

launcher_output="$(timeout 20s adb shell am start -W -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -p "$app_id" 2>&1 || true)"
printf 'Launcher start result:\n%s\n' "$launcher_output"
launcher_resolved=false
if printf '%s\n' "$launcher_output" | grep -q 'Status: ok'; then
  launcher_resolved=true
else
  direct_output="$(timeout 20s adb shell am start -W -n "$app_id/.MakepadApp" 2>&1 || true)"
  printf 'Direct MakepadApp start result:\n%s\n' "$direct_output"
fi

for attempt in $(seq 1 30); do
  resumed_activity="$(adb shell dumpsys activity activities | tr -d '\r' | grep -E 'mResumedActivity|topResumedActivity' | grep -F "$app_id" || true)"
  focused_window="$(adb shell dumpsys window windows | tr -d '\r' | grep -E 'mCurrentFocus|mFocusedApp' | grep -F "$app_id" || true)"
  if [ -n "$resumed_activity" ] || [ -n "$focused_window" ]; then
    printf '%s\n%s\n' "$resumed_activity" "$focused_window"
    mkdir -p "$workspace/artifacts"
    adb shell screencap -p /sdcard/suap-makepad.png
    adb pull /sdcard/suap-makepad.png "$workspace/artifacts/suap-makepad-emulator.png"
    if [ "$launcher_resolved" != true ]; then
      echo "MakepadApp opened directly, but Android did not resolve a launcher intent."
      exit 1
    fi
    exit 0
  fi
  sleep 1
done

echo "No foreground activity detected for $app_id."
echo "App process:"
adb shell pidof "$app_id" || true
echo "Matching activity/window state:"
adb shell dumpsys activity activities | grep -E 'mResumedActivity|topResumedActivity|org\.ifal\.suapmobile' || true
adb shell dumpsys window windows | grep -E 'mCurrentFocus|mFocusedApp|org\.ifal\.suapmobile' || true
adb shell dumpsys package "$app_id" | grep -E -C 2 'Activity|MAIN|LAUNCHER|MakepadApp' | head -n 80 || true
echo "Relevant Android logcat entries:"
adb logcat -d -v threadtime -t 1000 | grep -E 'AndroidRuntime|FATAL EXCEPTION|Fatal signal|am_crash|am_proc_died|org\.ifal\.suapmobile|ActivityTaskManager' | tail -n 200 || true
exit 1
