#!/usr/bin/env bash
set -euo pipefail

workspace="${1:?GitHub workspace path required}"
cd "$workspace"

app_id=org.ifal.suapmobile.prototype
apk_dir="$workspace/rust/mobile-app/target/android/makepad-android-apk/suap_mobile/apk"
apk_path="$apk_dir/suap_mobile.apk"
if [ ! -s "$apk_path" ]; then
  echo "Aligned release APK not found at $apk_path. APK files visible in the workspace:"
  find "$workspace" -maxdepth 10 -type f -name '*.apk' -print
  exit 1
fi
arm64_library="$(unzip -Z1 "$apk_path" | grep -F 'lib/arm64-v8a/libmakepad.so' || true)"
if [ -z "$arm64_library" ]; then
  echo "The emulator smoke APK does not contain the ARM64 Makepad library."
  unzip -Z1 "$apk_path" | grep '^lib/' || true
  exit 1
fi

echo "Installing aligned release APK: $apk_path"
sha256sum "$apk_path"
adb install "$apk_path"
adb logcat -b all -c
manifest_path="$workspace/rust/mobile-app/target/android/makepad-android-apk/suap_mobile/tmp/AndroidManifest.xml"
echo "Generated manifest launcher entry:"
grep -n -B 2 -A 8 'intent-filter' "$manifest_path" || true
echo "Installed package path:"
adb shell pm path "$app_id" || true
echo "Emulator ABI and native bridge:"
adb shell getprop ro.product.cpu.abi || true
adb shell getprop ro.dalvik.vm.native.bridge || true
echo "Package-manager launcher resolution:"
resolver_output="$(adb shell cmd package resolve-activity --brief -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -p "$app_id" 2>&1 || true)"
printf '%s\n' "$resolver_output"
echo "Installed activity records:"
adb shell dumpsys package "$app_id" | grep -E -C 2 'Activity|MAIN|LAUNCHER|MakepadApp' | head -n 80 || true

resolved_activity="$(printf '%s\n' "$resolver_output" | grep -E '^[[:alnum:]_.]+/[[:alnum:]_.$]+' | tail -n 1 | tr -d '\r')"
if [ -z "$resolved_activity" ]; then
  echo "Package Manager did not return a launchable activity for $app_id."
  exit 1
fi
echo "Starting resolved launcher activity: $resolved_activity"
adb shell am force-stop "$app_id"
start_output="$(timeout 30s adb shell am start -W -n "$resolved_activity" 2>&1 || true)"
printf 'Activity start result:\n%s\n' "$start_output"

for attempt in $(seq 1 30); do
  resumed_activity="$(adb shell dumpsys activity activities | tr -d '\r' | grep -E 'mResumedActivity|topResumedActivity' | grep -F "$app_id" || true)"
  focused_window="$(adb shell dumpsys window windows | tr -d '\r' | grep -E 'mCurrentFocus|mFocusedApp' | grep -F "$app_id" || true)"
  if [ -n "$resumed_activity" ] || [ -n "$focused_window" ]; then
    printf '%s\n%s\n' "$resumed_activity" "$focused_window"
    mkdir -p "$workspace/artifacts"
    adb shell screencap -p /sdcard/suap-makepad.png
    adb pull /sdcard/suap-makepad.png "$workspace/artifacts/suap-makepad-emulator.png"
    exit 0
  fi
  sleep 1
done

echo "No foreground activity detected for $app_id."
echo "App process:"
adb shell pidof "$app_id" || true
echo "Emulator ABI:"
adb shell getprop ro.product.cpu.abi || true
adb shell getprop ro.product.cpu.abilist || true
echo "Recent process exit info:"
adb shell dumpsys activity exit-info "$app_id" 2>&1 | tail -n 80 || true
echo "Native tombstones:"
mkdir -p "$workspace/artifacts/tombstones"
adb root 2>&1 || true
adb pull /data/tombstones "$workspace/artifacts/tombstones" 2>&1 || true
echo "Matching activity/window state:"
adb shell dumpsys activity activities | grep -E 'mResumedActivity|topResumedActivity|org\.ifal\.suapmobile' || true
adb shell dumpsys window windows | grep -E 'mCurrentFocus|mFocusedApp|org\.ifal\.suapmobile' || true
adb shell dumpsys package "$app_id" | grep -E -C 2 'Activity|MAIN|LAUNCHER|MakepadApp' | head -n 80 || true
echo "Relevant Android logcat entries:"
mkdir -p "$workspace/artifacts"
adb logcat -b all -d -v threadtime -t 3000 > "$workspace/artifacts/android-logcat.txt" 2>&1 || true
grep -E 'AndroidRuntime|FATAL EXCEPTION|Fatal signal|am_crash|am_proc_died|org\.ifal\.suapmobile|ActivityTaskManager|libmakepad|linker|EGL' "$workspace/artifacts/android-logcat.txt" | tail -n 300 || true
echo "Full Android log saved to artifacts/android-logcat.txt"
exit 1
