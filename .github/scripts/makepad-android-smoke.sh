#!/usr/bin/env bash
set -euo pipefail

workspace="${1:?GitHub workspace path required}"
cd "$workspace"

app_id=org.ifal.suapmobile.prototype
apk_path="$workspace/rust/mobile-app/artifacts/suap_mobile.apk"
if [ ! -s "$apk_path" ]; then
  echo "Aligned release APK not found at $apk_path. APK files visible in the workspace:"
  find "$workspace/rust/mobile-app/target" -maxdepth 12 -type f -name '*.apk' -print
  exit 1
fi
arm64_library="$(unzip -Z1 "$apk_path" | grep -F 'lib/arm64-v8a/libmakepad.so' || true)"
if [ -z "$arm64_library" ]; then
  echo "The emulator smoke APK does not contain the ARM64 Makepad library."
  unzip -Z1 "$apk_path" | grep '^lib/' || true
  exit 1
fi
adb start-server >/dev/null 2>&1 || true
adb_device_ready=false
for attempt in $(seq 1 60); do
  adb_state="$(adb get-state 2>/dev/null || true)"
  if [ "$adb_state" = "device" ]; then
    boot_completed="$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r' || true)"
    if [ "$boot_completed" = "1" ]; then
      adb_device_ready=true
      break
    fi
  fi
  echo "Waiting for Android emulator ADB and boot completion ($attempt/60)."
  adb start-server >/dev/null 2>&1 || true
  sleep 2
done
if [ "$adb_device_ready" != true ]; then
  echo "Android emulator did not become ready through ADB."
  adb devices -l || true
  exit 1
fi
adb_shell_retry() {
  local attempt output status
  for attempt in $(seq 1 5); do
    if output="$(adb shell "$@" 2>&1)"; then
      printf '%s\n' "$output"
      return 0
    else
      status=$?
    fi
    if [[ "$output" != *"Broken pipe"* && "$output" != *"cannot connect to daemon"* && "$output" != *"device offline"* ]]; then
      printf '%s\n' "$output" >&2
      return "$status"
    fi
    echo "ADB transport failed; restarting the server ($attempt/5)." >&2
    adb start-server >/dev/null 2>&1 || true
    sleep 2
  done
  echo "ADB shell did not recover after 5 retries." >&2
  return 1
}
page_size="$(adb_shell_retry getconf PAGE_SIZE | tr -d '\r')"
if [ "$page_size" != "16384" ]; then
  echo "Expected a 16 KB Android emulator, but getconf PAGE_SIZE returned '$page_size'."
  exit 1
fi
python3 "$workspace/.github/scripts/validate-makepad-android-16kb.py" "$apk_path"
apk_entries="$(unzip -Z1 "$apk_path")"
for asset in \
  assets/makepad/makepad_widgets/resources/IBMPlexSans-Text.ttf \
  assets/makepad/makepad_fonts_emoji/resources/NotoColorEmoji.ttf \
  assets/makepad/makepad_fonts_chinese_regular/resources/LXGWWenKaiRegular.ttf \
  assets/makepad/makepad_fonts_chinese_regular_2/resources/LXGWWenKaiRegular.ttf.2; do
  if ! grep -Fxq "$asset" <<<"$apk_entries"; then
    echo "Makepad APK is missing a required font asset: $asset"
    exit 1
  fi
done

echo "Installing aligned release APK: $apk_path"
sha256sum "$apk_path"
source "$workspace/.github/scripts/adb-install-retry.sh"
adb_install_retry emulator-5554 "$apk_path"
adb logcat -b all -c
manifest_path="$workspace/rust/mobile-app/artifacts/AndroidManifest.xml"
echo "Generated manifest launcher entry:"
grep -n -B 2 -A 8 'intent-filter' "$manifest_path" || true
if ! grep -Fq 'android:extractNativeLibs="true"' "$manifest_path"; then
  echo "The generated manifest must extract compressed native libraries for 16 KB devices."
  exit 1
fi
if ! grep -Fq 'android:glEsVersion="0x00030000"' "$manifest_path"; then
  echo "The generated manifest must require GLES 3 for the Android renderer."
  exit 1
fi
if grep -Fq 'android:glEsVersion="0x00020000"' "$manifest_path"; then
  echo "The generated manifest still declares GLES 2 for a GLES 3 renderer."
  exit 1
fi
if grep -Eq 'android.permission.(READ_EXTERNAL_STORAGE|READ_MEDIA_VIDEO|READ_MEDIA_IMAGES|ACCESS_NETWORK_STATE|BLUETOOTH|BLUETOOTH_CONNECT|CAMERA|ACCESS_COARSE_LOCATION|ACCESS_FINE_LOCATION|USE_BIOMETRIC|QUERY_ALL_PACKAGES)|android.hardware.bluetooth_le|android.software.midi|android:allowBackup="true"|android:debuggable="true"|android:largeHeap="true"' "$manifest_path"; then
  echo "Generated manifest still contains an unused permission, required device feature, or unsafe app setting."
  grep -nE 'android.permission.|android.hardware.bluetooth_le|android.software.midi|android:allowBackup|android:debuggable|android:largeHeap' "$manifest_path" || true
  exit 1
fi
grep -q 'android.permission.INTERNET' "$manifest_path" || {
  echo "Generated manifest is missing INTERNET permission."
  exit 1
}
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

resolved_activity="$(python3 "$workspace/.github/scripts/resolve-makepad-launcher.py" \
  "$manifest_path" "$app_id" "$resolver_output" 2>/dev/null || true)"
if [ -z "$resolved_activity" ]; then
  echo "No exported launcher activity was found in the generated manifest."
  exit 1
fi
if ! grep -Fq "$resolved_activity" <<<"$resolver_output"; then
  echo "Package Manager omitted the launcher resolution; using the exported MAIN/LAUNCHER activity from the verified manifest: $resolved_activity"
fi

mkdir -p "$workspace/artifacts"
smoke_notes_path="$workspace/artifacts/suap-makepad-smoke-notes.txt"
: > "$smoke_notes_path"
live_log_path="$workspace/artifacts/android-logcat-live.txt"
adb logcat -b all -v threadtime > "$live_log_path" 2>&1 &
logcat_pid=$!
trap 'kill "$logcat_pid" 2>/dev/null || true; wait "$logcat_pid" 2>/dev/null || true' EXIT

adb_input() {
  local attempt output status
  for attempt in $(seq 1 10); do
    if output="$(adb shell input "$@" 2>&1)"; then
      if [ -n "$output" ]; then
        printf '%s\n' "$output"
      fi
      return 0
    else
      status=$?
    fi
    if [[ "$output" == *"Broken pipe"* || "$output" == *"cannot connect to daemon"* || "$output" == *"device offline"* ]]; then
      echo "ADB transport failed during input; restarting the server ($attempt/10)." >&2
      adb start-server >/dev/null 2>&1 || true
      sleep 2
      continue
    fi
    if [[ "$output" != *"Can't find service: input"* ]]; then
      printf '%s\n' "$output" >&2
      return "$status"
    fi
    echo "Android input service unavailable; retry $attempt/10." >&2
    sleep 1
  done
  echo "Android input service did not recover after 10 retries." >&2
  return 1
}

capture_exit_info() {
  echo "App process after failed foreground check:"
  adb shell pidof "$app_id" || true
  adb shell dumpsys activity exit-info "$app_id" > "$workspace/artifacts/android-exit-info.txt" 2>&1 || true
  tail -n 80 "$workspace/artifacts/android-exit-info.txt" || true
  adb logcat -b crash -d -v threadtime > "$workspace/artifacts/android-crash-log.txt" 2>&1 || true
}

read_all_diagnostics() {
  adb shell 'for directory in /sdcard/Documents/SUAP /sdcard/Android/data/org.ifal.suapmobile.prototype/files/Documents/SUAP; do for file in "$directory"/suap-mobile-diagnostics-*.txt; do if [ -f "$file" ]; then cat "$file"; fi; done; done; true' \
    | tr -d '\r' \
    | awk '!seen[$0]++'
}

capture_diagnostics_snapshot() {
  local snapshot_path="$workspace/artifacts/suap-mobile-diagnostics.txt"
  local candidate_path="$workspace/artifacts/.suap-mobile-diagnostics-candidate.txt"
  if ! read_all_diagnostics > "$candidate_path" 2>/dev/null; then
    rm -f "$candidate_path"
    return 0
  fi
  if [ ! -s "$candidate_path" ]; then
    rm -f "$candidate_path"
    return 0
  fi
  local candidate_size current_size
  candidate_size="$(wc -c < "$candidate_path" | tr -d '[:space:]')"
  current_size=0
  if [ -s "$snapshot_path" ]; then
    current_size="$(wc -c < "$snapshot_path" | tr -d '[:space:]')"
  fi
  if [ "$candidate_size" -ge "$current_size" ]; then
    mv "$candidate_path" "$snapshot_path"
  else
    rm -f "$candidate_path"
  fi
}

assert_app_foreground() {
  local step="$1"
  local foreground
  foreground="$(adb shell dumpsys activity activities | tr -d '\r' | grep -E 'mResumedActivity|topResumedActivity' | grep -F "$app_id" || true)"
  if [ -z "$foreground" ]; then
    echo "The app left the foreground $step."
    echo "Recent Android process-exit information:"
    capture_diagnostics_snapshot
    capture_exit_info
    return 1
  fi
  printf '%s\n' "$foreground"
}

echo "Starting resolved launcher activity: $resolved_activity"
adb shell am force-stop "$app_id"
start_output="$(timeout 30s adb shell am start -W -n "$resolved_activity" 2>&1 || true)"
printf 'Activity start result:\n%s\n' "$start_output"

for attempt in $(seq 1 30); do
  resumed_activity="$(adb shell dumpsys activity activities | tr -d '\r' | grep -E 'mResumedActivity|topResumedActivity' | grep -F "$app_id" || true)"
  focused_window="$(adb shell dumpsys window windows | tr -d '\r' | grep -E 'mCurrentFocus|mFocusedApp' | grep -F "$app_id" || true)"
  if [ -n "$resumed_activity" ] || [ -n "$focused_window" ]; then
    printf '%s\n%s\n' "$resumed_activity" "$focused_window"
    break
  fi
  sleep 1
done

if [ -n "${resumed_activity:-}" ] || [ -n "${focused_window:-}" ]; then
  capture_screen() {
    local destination="$1"
    adb shell screencap -p /sdcard/suap-makepad.png
    adb pull /sdcard/suap-makepad.png "$destination" >/dev/null
  }

  set_clipboard_from_sharesheet() {
    local value="$1"
    local hierarchy="$workspace/artifacts/suap-makepad-share-sheet.xml"
    local selected_hierarchy="$workspace/artifacts/suap-makepad-share-sheet-selected.xml"
    local copy_coordinates
    local confirm_coordinates
    adb_shell_retry am start -a android.intent.action.SEND -t text/plain \
      --es android.intent.extra.TEXT "$value"
    sleep 2
    adb_shell_retry uiautomator dump /sdcard/suap-makepad-share-sheet.xml >/dev/null
    adb pull /sdcard/suap-makepad-share-sheet.xml "$hierarchy" >/dev/null
    if copy_coordinates="$(python3 "$workspace/.github/scripts/find-android-sharesheet-copy.py" \
      "$hierarchy" 2>/dev/null)"; then
      read -r copy_x copy_y <<< "$copy_coordinates"
      adb_input tap "$copy_x" "$copy_y"
      # On this Android image, Copy to clipboard is an app in the Resolver.
      # Selecting it only enables the one-time confirmation; it does not copy
      # text until the user taps "Just once".
      sleep 1
      adb_shell_retry uiautomator dump /sdcard/suap-makepad-share-sheet-selected.xml >/dev/null
      adb pull /sdcard/suap-makepad-share-sheet-selected.xml "$selected_hierarchy" >/dev/null
      if ! confirm_coordinates="$(python3 "$workspace/.github/scripts/find-android-sharesheet-copy.py" \
        "$selected_hierarchy" --confirm-once 2>&1)"; then
        echo "$confirm_coordinates" >&2
        cat "$selected_hierarchy" >&2
        return 1
      fi
      read -r confirm_x confirm_y <<< "$confirm_coordinates"
      adb_input tap "$confirm_x" "$confirm_y"
      sleep 1
    else
      # The Resolver can stop listing the one-time target after its first use.
      # Launch that same Android send target explicitly to keep later field
      # checks independent of Resolver history.
      echo "Resolver omitted its Copy target; launching the native clipboard share activity directly."
      adb_input keyevent KEYCODE_BACK
      sleep 1
      local copy_output
      if ! copy_output="$(adb_shell_retry am start -W \
        -n com.google.android.apps.docs/com.google.android.apps.docs.drive.clipboard.SendTextToClipboardActivity \
        -a android.intent.action.SEND -t text/plain --es android.intent.extra.TEXT "$value" 2>&1)"; then
        echo "$copy_output" >&2
        return 1
      fi
      printf '%s\n' "$copy_output"
      if grep -Eq '(^|[[:space:]])(Error:|Exception)' <<< "$copy_output"; then
        echo "Android could not launch the native clipboard share activity." >&2
        return 1
      fi
    fi
    adb_shell_retry am start -W -n "$resolved_activity" >/dev/null
    sleep 1
    assert_app_foreground "after copying synthetic text from Android Sharesheet" || return 1
  }

  paste_profile_value() {
    local value="$1" field_x="$2" field_y="$3" label="$4"
    local before="$workspace/artifacts/suap-makepad-paste-$label-before.png"
    local after="$workspace/artifacts/suap-makepad-paste-$label-after.png"
    local diagnostic_stage="clipboard_paste_requested_${label//-/_}"
    set_clipboard_from_sharesheet "$value"
    adb_input tap "$field_x" "$field_y"
    sleep 1
    capture_screen "$before"
    adb_input tap "$paste_button_x" "$field_y"
    sleep 1
    assert_app_foreground "after pasting into the $label field" || return 1
    refresh_diagnostics "$diagnostic_stage"
    capture_screen "$after"
    python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
      --check-credential-paste "$before" "$after" "$field_x" "$field_y"
  }

  initial_screen="$workspace/artifacts/suap-makepad-emulator.png"
  initial_rendered=false
  for attempt in $(seq 1 12); do
    capture_screen "$initial_screen"
    if python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
      --check-nonblank "$initial_screen" >/dev/null 2>&1; then
      initial_rendered=true
      break
    fi
    echo "Waiting for the first Makepad frame ($attempt/12)."
    sleep 1
  done
  if [ "$initial_rendered" != true ]; then
    echo "Makepad did not render its initial screen after launch."
    capture_diagnostics_snapshot
    exit 1
  fi

  diagnostics_path="$(adb shell 'for directory in /sdcard/Documents/SUAP /sdcard/Android/data/org.ifal.suapmobile.prototype/files/Documents/SUAP; do find "$directory" -maxdepth 1 -type f -name "suap-mobile-diagnostics-*.txt" -print 2>/dev/null; done | sort | tail -n 1' | tr -d '\r')"
  if [ -z "$diagnostics_path" ]; then
    echo "The app did not create a shared or app-private diagnostics file."
    adb shell ls -la /sdcard/Documents/SUAP /sdcard/Android/data/org.ifal.suapmobile.prototype/files/Documents/SUAP 2>&1 || true
    exit 1
  fi
  echo "App diagnostics file: $diagnostics_path"
  adb pull "$diagnostics_path" "$workspace/artifacts/suap-mobile-diagnostics.txt" >/dev/null
  diagnostics_content="$(adb shell cat "$diagnostics_path" | tr -d '\r')"
  for marker in \
    'SUAP_DIAGNOSTIC: app_start' \
    'activity_onCreate' \
    'SUAP_DIAGNOSTIC: native Android entry started' \
    'SUAP_DIAGNOSTIC: EGL library loaded' \
    'SUAP_DIAGNOSTIC: renderer_shader_compilation_completed' \
    'surface_created'; do
    if ! grep -Fq "$marker" <<<"$diagnostics_content"; then
      echo "The diagnostics file is missing the startup marker: $marker"
      cat "$workspace/artifacts/suap-mobile-diagnostics.txt"
      capture_diagnostics_snapshot
      exit 1
    fi
  done
  echo "Automatic Documents diagnostics passed: Activity, native startup, and surface markers were recorded."

  refresh_diagnostics() {
    local expected_marker="$1"
    local attempt
    for attempt in $(seq 1 5); do
      diagnostics_content="$(read_all_diagnostics)"
      if grep -Fq "$expected_marker" <<<"$diagnostics_content"; then
        capture_diagnostics_snapshot
        tail -n 32 "$workspace/artifacts/suap-mobile-diagnostics.txt"
        return 0
      fi
      sleep 1
    done
    echo "The diagnostics file is missing the expected event: $expected_marker"
    read_all_diagnostics || true
    capture_diagnostics_snapshot
    return 1
  }

  screen_size="$(adb shell wm size | tr -d '\r' | awk -F': ' '/Physical size/ { print $2 }' | tail -n 1)"
  density="$(adb shell wm density | tr -d '\r' | awk -F': ' '/Physical density/ { print $2 }' | tail -n 1)"
  screen_width="${screen_size%x*}"
  screen_height="${screen_size#*x}"
  if [[ ! "$screen_width" =~ ^[0-9]+$ || ! "$screen_height" =~ ^[0-9]+$ || ! "$density" =~ ^[0-9]+$ ]]; then
    echo "Could not read emulator dimensions/density: size='$screen_size' density='$density'"
    exit 1
  fi
  # The bottom navigation sits above Android's system bar; tap its center.
  # The navigation pill sits above Android's system bar; its button centers
  # are about 60 dp above the physical display bottom.
  tab_y=$((screen_height - (60 * density / 160)))
  # Visit all four content tabs, then return to the dashboard to exercise all
  # five targets and confirm the home tab restores the dashboard.
  nav_inset=$((10 * density / 160))
  nav_gap=$((4 * density / 160))
  nav_button_width=$(((screen_width - 2 * nav_inset - 4 * nav_gap) / 5))
  for tab in 1 2 3 4; do
    assert_app_foreground "before tapping tab $tab" || exit 1
    tab_x=$((nav_inset + tab * (nav_button_width + nav_gap) + nav_button_width / 2))
    adb_input tap "$tab_x" "$tab_y"
    sleep 2
    assert_app_foreground "after tapping tab $tab" || exit 1
    capture_screen "$workspace/artifacts/suap-makepad-tab-$tab.png"
  done

  # The Profile tab keeps the old app's privacy control. Verify that toggling
  # it changes the visible state without relying on institutional credentials.
  privacy_x=$((screen_width - (44 * density / 160)))
  privacy_y=$((70 * density / 160))
  # Makepad 1.0 ScrollYView consumes Scroll events, but the Android backend
  # sends direct touch updates. The Profile page is longer than the viewport;
  # verify a real swipe moves its content.
  # Keep gestures in the left gutter so ending a scroll on a credential
  # control does not focus it and reopen Android's keyboard.
  scroll_x=$((screen_width / 50))
  scroll_start_y=$((screen_height * 4 / 5))
  scroll_end_y=$((screen_height * 2 / 5))
  profile_scrolled_screen="$workspace/artifacts/suap-makepad-profile-scrolled.png"
  scroll_validated=false
  scroll_validation_error=""
  for attempt in $(seq 1 3); do
    adb_input swipe "$scroll_x" "$scroll_start_y" "$scroll_x" "$scroll_end_y" 600
    sleep 1
    capture_screen "$profile_scrolled_screen"
    if scroll_output="$(python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
      --check-scroll "$workspace/artifacts/suap-makepad-tab-4.png" "$profile_scrolled_screen" 2>&1)"; then
      echo "$scroll_output"
      scroll_validated=true
      break
    fi
    scroll_validation_error="$scroll_output"
    echo "Profile scroll did not move enough content; retrying gesture ($attempt/3)." >&2
  done
  if [ "$scroll_validated" != true ]; then
    echo "$scroll_validation_error" >&2
    exit 1
  fi
  # One reverse gesture may not restore the top when the Profile has a long
  # content stack. Repeat it so the header privacy action is actually visible
  # before tapping the fixed header coordinate.
  for attempt in $(seq 1 3); do
    adb_input swipe "$scroll_x" "$scroll_end_y" "$scroll_x" "$scroll_start_y" 600
    sleep 1
  done
  capture_screen "$workspace/artifacts/suap-makepad-tab-4.png"
  adb_input tap "$privacy_x" "$privacy_y"
  sleep 1
  profile_private_screen="$workspace/artifacts/suap-makepad-profile-private.png"
  capture_screen "$profile_private_screen"
  python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
    --check-profile-privacy "$workspace/artifacts/suap-makepad-tab-4.png" "$profile_private_screen"

  assert_app_foreground "before returning to the dashboard" || exit 1
  home_tab_x=$((screen_width / 10))
  adb_input tap "$home_tab_x" "$tab_y"
  sleep 1
  capture_screen "$workspace/artifacts/suap-makepad-tab-0.png"

  python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
    "$initial_screen" \
    "$workspace/artifacts/suap-makepad-tab-0.png" \
    "$workspace/artifacts/suap-makepad-tab-1.png" \
    "$workspace/artifacts/suap-makepad-tab-2.png" \
    "$workspace/artifacts/suap-makepad-tab-3.png" \
    "$workspace/artifacts/suap-makepad-tab-4.png"

  # The dashboard shortcut opens Profile, where credentials are stored.
  connect_account_x=$((screen_width - (70 * density / 160)))
  connect_account_y=$((190 * density / 160))
  adb_input tap "$connect_account_x" "$connect_account_y"
  sleep 1
  assert_app_foreground "after opening Profile from the dashboard" || exit 1
  # Profile may retain the position visited in the earlier tab smoke. Return
  # to the top before taking the baseline screenshot for the scroll check.
  for reset_attempt in $(seq 1 3); do
    adb_input swipe "$scroll_x" "$scroll_end_y" "$scroll_x" "$scroll_start_y" 600
    sleep 1
  done
  assert_app_foreground "while resetting Profile to the top" || exit 1
  profile_entry_screen="$workspace/artifacts/suap-makepad-profile-entry.png"
  capture_screen "$profile_entry_screen"
  python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
    --check-profile-entry "$initial_screen" "$profile_entry_screen"

  adb_input swipe "$scroll_x" "$scroll_start_y" "$scroll_x" "$scroll_end_y" 600
  sleep 1
  profile_credentials_screen="$workspace/artifacts/suap-makepad-profile-credentials.png"
  capture_screen "$profile_credentials_screen"
  python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
    --check-scroll "$profile_entry_screen" "$profile_credentials_screen"

  # Continue through Profile until its credential inputs and save button
  # are visible. The synthetic values are never submitted to SUAP.
  credential_controls_found=false
  credential_control_error=""
  for attempt in $(seq 1 3); do
    if credential_controls="$(python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
      --find-profile-credential-controls "$profile_credentials_screen" 2>&1)"; then
      credential_controls_found=true
      break
    fi
    credential_control_error="$credential_controls"
    if [ "$attempt" -lt 3 ]; then
      adb_input swipe "$scroll_x" "$scroll_start_y" "$scroll_x" "$scroll_end_y" 600
      sleep 1
      assert_app_foreground "while scrolling to Profile credentials" || exit 1
      capture_screen "$profile_credentials_screen"
    fi
  done
  if [ "$credential_controls_found" != true ]; then
    echo "$credential_control_error" >&2
    echo "Profile credential controls remained outside the visible area after three swipes." >&2
    exit 1
  fi

  # Test the official portal button before writing synthetic credentials. The
  # CTA sits below the form, so detect its position from the screenshot and
  # scroll to it instead of tapping a fixed screen coordinate.
  official_login_found=false
  official_login_error=""
  for attempt in $(seq 1 3); do
    if official_login_controls="$(python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
      --find-profile-official-login "$profile_credentials_screen" 2>&1)"; then
      official_login_found=true
      break
    fi
    official_login_error="$official_login_controls"
    if [ "$attempt" -lt 3 ]; then
      adb_input swipe "$scroll_x" "$scroll_start_y" "$scroll_x" "$scroll_end_y" 600
      sleep 1
      assert_app_foreground "while scrolling to the official login action" || exit 1
      capture_screen "$profile_credentials_screen"
    fi
  done
  if [ "$official_login_found" != true ]; then
    echo "$official_login_error" >&2
    echo "The official SUAP action remained outside the visible Profile area after three swipes." >&2
    exit 1
  fi
  read -r official_login_x official_login_y <<< "$official_login_controls"
  adb_input tap "$official_login_x" "$official_login_y"
  sleep 2
  verification_screen="$workspace/artifacts/suap-makepad-login-webview.png"
  capture_screen "$verification_screen"
  python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
    --check-login-webview "$verification_screen"
  refresh_diagnostics 'SUAP_AUTH: stage=webview_open mode=manual'
  echo "Automatic Documents diagnostics include the SUAP WebView login attempt."
  close_x=$((screen_width * 88 / 100))
  close_y=$((52 * density / 160))
  adb_input tap "$close_x" "$close_y"
  sleep 1
  assert_app_foreground "after closing SUAP login WebView" || exit 1
  refresh_diagnostics 'SUAP_AUTH: stage=webview_destroyed'
  echo "Automatic Documents diagnostics include the SUAP WebView teardown."
  # Returning from the native WebView can restore the previously focused
  # credential input and reopen Android's IME. Clear it before swiping to the
  # separate SIGAA controls, otherwise gestures land on keyboard keys instead
  # of scrolling the Profile.
  adb_input keyevent 4
  sleep 1
  assert_app_foreground "after dismissing the Profile keyboard" || exit 1

  # Open SIGAA only after the SUAP WebView's delayed teardown completed. There
  # are no saved SIGAA credentials yet, so this opens its official login page
  # without filling or submitting a form. This catches regressions when the
  # app starts a second WebView in the same process.
  sigaa_action_found=false
  sigaa_action_error=""
  sigaa_profile_screen="$workspace/artifacts/suap-makepad-profile-sigaa.png"
  for attempt in $(seq 1 12); do
    capture_screen "$sigaa_profile_screen"
    if [ "$attempt" -ge 8 ]; then
      if sigaa_action_controls="$(python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
        --find-profile-sigaa-login "$sigaa_profile_screen" 2>&1)"; then
        sigaa_action_found=true
        break
      fi
      sigaa_action_error="$sigaa_action_controls"
    fi
    if [ "$attempt" -lt 12 ]; then
      adb_input swipe "$scroll_x" "$scroll_start_y" "$scroll_x" "$scroll_end_y" 600
      sleep 1
      assert_app_foreground "while scrolling to the SIGAA Profile action" || exit 1
    fi
  done
  if [ "$sigaa_action_found" != true ]; then
    echo "$sigaa_action_error" >&2
    echo "The official SIGAA action remained outside the visible Profile area after twelve swipes." >&2
    exit 1
  fi
  read -r sigaa_login_x sigaa_login_y <<< "$sigaa_action_controls"
  adb_input tap "$sigaa_login_x" "$sigaa_login_y"
  sleep 2
  sigaa_webview_screen="$workspace/artifacts/suap-makepad-sigaa-login-webview.png"
  capture_screen "$sigaa_webview_screen"
  python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
    --check-sigaa-login-webview "$sigaa_webview_screen"
  refresh_diagnostics 'SUAP_AUTH: stage=sigaa_webview_open mode=login credentials=absent'
  sigaa_close_x=$((screen_width * 88 / 100))
  adb_input tap "$sigaa_close_x" "$close_y"
  sleep 1
  assert_app_foreground "after closing SIGAA login WebView" || exit 1
  refresh_diagnostics 'SUAP_AUTH: stage=sigaa_webview_destroyed'

  # Save synthetic SIGAA credentials locally and verify the UI changes without
  # submitting them to the official portal. This exercises the SIGAA-specific
  # Keystore alias and vault, independently from the SUAP test below.
  sigaa_credentials_found=false
  sigaa_credentials_error=""
  for attempt in $(seq 1 12); do
    capture_screen "$sigaa_profile_screen"
    if sigaa_credential_controls="$(python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
      --find-profile-sigaa-credential-controls "$sigaa_profile_screen" 2>&1)"; then
      sigaa_credentials_found=true
      break
    fi
    sigaa_credentials_error="$sigaa_credential_controls"
    if [ "$attempt" -lt 12 ]; then
      # The SIGAA login action is below the credential fields. Returning from
      # its WebView can leave the Profile scrolled past the top of the form, so
      # move back toward the username and password instead of farther down.
      adb_input swipe "$scroll_x" "$scroll_end_y" "$scroll_x" "$scroll_start_y" 600
      sleep 1
      assert_app_foreground "while scrolling to SIGAA credentials" || exit 1
    fi
  done
  if [ "$sigaa_credentials_found" != true ]; then
    echo "$sigaa_credentials_error" >&2
    echo "SIGAA credential fields remained outside the visible Profile area after twelve swipes." >&2
    exit 1
  fi
  read -r sigaa_username_x sigaa_username_y sigaa_password_x sigaa_password_y sigaa_save_x sigaa_save_y \
    <<< "$sigaa_credential_controls"
  sigaa_credentials_before="$workspace/artifacts/suap-makepad-profile-sigaa-credentials.png"
  capture_screen "$sigaa_credentials_before"
  paste_button_x=$((screen_width * 84 / 100))
  paste_profile_value "ciPasteSIGAAUser" "$sigaa_username_x" "$sigaa_username_y" "sigaa-username"
  paste_profile_value "ciPasteSIGAAPassword" "$sigaa_password_x" "$sigaa_password_y" "sigaa-password"
  adb_input tap "$sigaa_password_x" "$sigaa_password_y"
  adb_input keyevent KEYCODE_BACK
  sleep 1
  sigaa_credentials_after_keyboard="$workspace/artifacts/suap-makepad-profile-sigaa-after-keyboard.png"
  capture_screen "$sigaa_credentials_after_keyboard"
  sigaa_save_found=false
  if refreshed_sigaa_controls="$(python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
    --find-profile-sigaa-save-button "$sigaa_credentials_after_keyboard" 2>&1)"; then
    sigaa_save_found=true
  fi
  for attempt in $(seq 1 3); do
    if [ "$sigaa_save_found" = true ]; then
      break
    fi
    adb_input swipe "$scroll_x" "$scroll_end_y" "$scroll_x" "$scroll_start_y" 600
    sleep 1
    assert_app_foreground "while returning to the SIGAA save button" || exit 1
    capture_screen "$sigaa_credentials_after_keyboard"
    if refreshed_sigaa_controls="$(python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
      --find-profile-sigaa-save-button "$sigaa_credentials_after_keyboard" 2>&1)"; then
      sigaa_save_found=true
    fi
  done
  if [ "$sigaa_save_found" != true ]; then
    echo "$refreshed_sigaa_controls" >&2
    echo "The SIGAA save button was not visible after entering credentials." >&2
    exit 1
  fi
  # Opening the keyboard can resize and scroll the Profile, so use the current
  # screenshot for the save-button coordinates instead of reusing stale ones.
  read -r sigaa_save_x sigaa_save_y <<< "$refreshed_sigaa_controls"
  adb_input tap "$sigaa_save_x" "$sigaa_save_y"
  sleep 2
  assert_app_foreground "after saving local SIGAA credentials" || exit 1
  sigaa_credentials_saved_screen="$workspace/artifacts/suap-makepad-profile-sigaa-credentials-saved.png"
  capture_screen "$sigaa_credentials_saved_screen"
  sigaa_saved_form_visible=false
  for attempt in $(seq 1 3); do
    if python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
      --find-profile-sigaa-save-button "$sigaa_credentials_saved_screen"; then
      sigaa_saved_form_visible=true
      break
    fi
    adb_input swipe "$scroll_x" "$scroll_end_y" "$scroll_x" "$scroll_start_y" 600
    sleep 1
    assert_app_foreground "while restoring the saved SIGAA credential form" || exit 1
    capture_screen "$sigaa_credentials_saved_screen"
  done
  if [ "$sigaa_saved_form_visible" != true ]; then
    echo "Saving SIGAA credentials did not return to the visible Profile form." >&2
    exit 1
  fi
  python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
    --check-sigaa-credentials-saved "$sigaa_credentials_before" "$sigaa_credentials_saved_screen"

  # Return to the form before entering the synthetic local-storage values.
  credential_controls_found=false
  credential_control_error=""
  for attempt in $(seq 1 3); do
    if credential_controls="$(python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
      --find-profile-credential-controls "$profile_credentials_screen" 2>&1)"; then
      credential_controls_found=true
      break
    fi
    credential_control_error="$credential_controls"
    if [ "$attempt" -lt 3 ]; then
      adb_input swipe "$scroll_x" "$scroll_end_y" "$scroll_x" "$scroll_start_y" 600
      sleep 1
      assert_app_foreground "while returning to Profile credentials" || exit 1
      capture_screen "$profile_credentials_screen"
    fi
  done
  if [ "$credential_controls_found" != true ]; then
    echo "$credential_control_error" >&2
    echo "Profile credential controls did not return to view after closing the official portal." >&2
    exit 1
  fi
  read -r username_x username_y password_x password_y save_x save_y <<< "$credential_controls"
  echo "Detected Profile credential controls at y=$username_y,$password_y,$save_y."
  paste_button_x=$((screen_width * 84 / 100))
  paste_profile_value "ciPasteSUAP123" "$username_x" "$username_y" "suap-username"
  paste_profile_value "ciPasteSUAPPassword" "$password_x" "$password_y" "suap-password"
  adb_input tap "$password_x" "$password_y"
  adb_input keyevent KEYCODE_BACK
  sleep 1
  adb_input tap "$save_x" "$save_y"
  sleep 2
  assert_app_foreground "after saving Profile credentials" || exit 1
  profile_credentials_saved_screen="$workspace/artifacts/suap-makepad-profile-credentials-saved.png"
  capture_screen "$profile_credentials_saved_screen"
  python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
    --check-profile-credentials-saved "$profile_credentials_screen" "$profile_credentials_saved_screen"

  # Restart and verify that the Keystore-encrypted credential record is still
  # readable. Do not scroll after restart: this checks persistence without
  # submitting the synthetic test password to the official service.
  adb shell am force-stop "$app_id"
  timeout 30s adb shell am start -W -n "$resolved_activity"
  sleep 2
  adb_input tap "$((9 * screen_width / 10))" "$tab_y"
  sleep 2
  profile_credentials_restored_screen="$workspace/artifacts/suap-makepad-profile-credentials-restored.png"
  capture_screen "$profile_credentials_restored_screen"
  python3 "$workspace/.github/scripts/validate-makepad-screenshots.py" \
    --check-profile-credentials-saved "$profile_entry_screen" "$profile_credentials_restored_screen"
  capture_diagnostics_snapshot
  adb shell pm clear "$app_id" >/dev/null

  kill "$logcat_pid" 2>/dev/null || true
  wait "$logcat_pid" 2>/dev/null || true
  trap - EXIT
  if grep -Eq 'Android asset failed|Error parsing live file|Apply error: src/main.rs|SHADER::LINK::COMPILATION_FAILED|GL_MAX_FRAGMENT_UNIFORM|SUAP_DIAGNOSTIC: rust_panic' "$live_log_path"; then
    echo "Makepad reported a live-design error or crashed while rendering/navigating."
    grep -E 'Android asset failed|Error parsing live file|Apply error: src/main.rs|SHADER::LINK::COMPILATION_FAILED|GL_MAX_FRAGMENT_UNIFORM|SUAP_DIAGNOSTIC: rust_panic' "$live_log_path" | tail -n 40
    exit 1
  fi
  exit 0
fi

echo "No foreground activity detected for $app_id."
echo "App process:"
adb shell pidof "$app_id" || true
echo "Emulator ABI:"
adb shell getprop ro.product.cpu.abi || true
adb shell getprop ro.product.cpu.abilist || true
echo "Recent process exit info:"
adb shell dumpsys activity exit-info "$app_id" > "$workspace/artifacts/android-exit-info.txt" 2>&1 || true
tail -n 80 "$workspace/artifacts/android-exit-info.txt" || true
capture_diagnostics_snapshot
echo "Capturing Android logs before collecting root-only tombstones."
kill "$logcat_pid" 2>/dev/null || true
wait "$logcat_pid" 2>/dev/null || true
trap - EXIT
adb logcat -b all -d -v threadtime > "$workspace/artifacts/android-logcat.txt" 2>&1 || true
adb logcat -b crash -d -v threadtime > "$workspace/artifacts/android-crash-log.txt" 2>&1 || true
echo "Native tombstones:"
mkdir -p "$workspace/artifacts/tombstones"
adb root 2>&1 || true
adb pull /data/tombstones "$workspace/artifacts/tombstones" 2>&1 || true
echo "Matching activity/window state:"
adb shell dumpsys activity activities | grep -E 'mResumedActivity|topResumedActivity|org\.ifal\.suapmobile' || true
adb shell dumpsys window windows | grep -E 'mCurrentFocus|mFocusedApp|org\.ifal\.suapmobile' || true
adb shell dumpsys package "$app_id" | grep -E -C 2 'Activity|MAIN|LAUNCHER|MakepadApp' | head -n 80 || true
echo "Relevant Android logcat entries:"
grep -E 'AndroidRuntime|FATAL EXCEPTION|Fatal signal|am_crash|am_proc_died|org\.ifal\.suapmobile|ActivityTaskManager|libmakepad|linker|EGL' "$workspace/artifacts/android-logcat.txt" | tail -n 300 || true
echo "Full Android logs saved to artifacts/android-logcat*.txt"
exit 1
