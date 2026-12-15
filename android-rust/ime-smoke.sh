#!/usr/bin/env bash
set -euo pipefail
adb install /tmp/medledger-ime/MedLedger-Rust-Android-Preview.apk
adb shell am start -n local.medledger.rustpreview/.MainActivity
sleep 12
adb shell pidof local.medledger.rustpreview
adb shell screencap -p /sdcard/before.png
adb pull /sdcard/before.png before.png
adb shell wm size
found=false
for y in 280 340 400 460 520 580 640 700 760 820 880 940 1000 1060 1120; do
  adb shell input tap 290 "$y"
  sleep 1
  state="$(adb shell dumpsys input_method | grep 'mInputShown=' | head -1 || true)"
  echo "Tap y=$y: $state"
  if echo "$state" | grep -q 'mInputShown=true'; then
    found=true
    adb shell input text TEST123
    break
  fi
done
adb shell screencap -p /sdcard/after.png
adb pull /sdcard/after.png after.png
adb shell pidof local.medledger.rustpreview
if adb logcat -d -t 3000 | grep -E 'FATAL EXCEPTION.*local.medledger.rustpreview|Process: local.medledger.rustpreview'; then exit 1; fi
if [ "$found" != true ]; then echo 'Keyboard never opened'; exit 1; fi
