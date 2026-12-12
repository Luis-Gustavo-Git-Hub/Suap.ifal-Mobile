#!/usr/bin/env bash

adb_install_retry() {
  local serial="${1:?ADB serial required}"
  local apk="${2:?APK path required}"
  local attempt output status ready

  for attempt in $(seq 1 5); do
    if output="$(adb -s "$serial" install -r "$apk" 2>&1)"; then
      printf '%s\n' "$output"
      return 0
    else
      status=$?
    fi

    printf '%s\n' "$output" >&2
    if ! grep -Eqi 'Broken pipe|Failure calling service package|device offline|device not found|cannot connect to daemon' <<<"$output"; then
      return "$status"
    fi
    if [ "$attempt" -eq 5 ]; then
      break
    fi

    echo "Transient ADB/package-manager failure; restarting ADB ($attempt/5)." >&2
    adb kill-server >/dev/null 2>&1 || true
    adb start-server >/dev/null 2>&1 || true
    adb -s "$serial" wait-for-device

    ready=false
    for _ in $(seq 1 15); do
      if output="$(adb -s "$serial" shell cmd package list packages 2>&1)" &&
        ! grep -Eqi 'Failure calling service package|Broken pipe|device offline|device not found' <<<"$output"; then
        ready=true
        break
      fi
      sleep 2
    done
    if [ "$ready" != true ]; then
      echo "Android package manager did not recover after restarting ADB." >&2
      return 1
    fi
  done

  echo "APK installation failed after 5 attempts due to repeated transient ADB/package-manager errors." >&2
  return 1
}
