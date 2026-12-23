#!/usr/bin/env bash
# Installs target/real.apk on the connected device, taps through it and saves pictures to target/try.
set -uo pipefail
cd "$(dirname "$0")/.."; o=target/try; mkdir -p $o
adb install -r target/real.apk || exit 1
adb logcat -c
# Real always runs sideways, so the long side is the width.
size=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1); h=${size%x*} w=${size#*x}
[ "$w" -gt "$h" ] || { t=$w; w=$h; h=$t; }
tap() { adb shell input tap $((w * $1 / 1000)) $((h * $2 / 1000)); sleep "${3:-2}"; }
pic() { adb exec-out screencap -p > "$o/$1.png"; }
adb shell am start -W -n app.real.studio/.MainActivity
sleep 12; pic 1-menu
tap 150 495 5; pic 2-editor
tap 955 190 3; pic 3-add
tap 720 420 4; pic 4-added
adb shell input swipe $((w * 2 / 5)) $((h / 4)) $((w * 3 / 5)) $((h / 4)) 400; sleep 2; pic 5-turned
tap 955 483 3; pic 6-properties
tap 760 480 3; pic 7-typing
adb shell input text 5; adb shell input keyevent ENTER; sleep 2; pic 8-typed
adb shell input keyevent HOME; sleep 3
adb shell am start -n app.real.studio/.MainActivity; sleep 4; pic 9-back
adb shell input keyevent 4; sleep 2
# Effects use a shader of their own, so draw one here too.
tap 333 60 3; tap 955 190 3; pic a-effects
tap 560 420 6; pic b-fire
tap 955 924 3; pic c-all
tap 955 924 2; tap 390 60 3; pic d-animate
tap 690 60 3; pic e-light
tap 690 60 2; tap 640 60 3; pic f-connect
adb logcat -d > $o/log.txt; grep -E " Real |FATAL|F DEBUG|AndroidRuntime" $o/log.txt | head -60
adb shell pidof app.real.studio || { echo "Real is not running"; exit 1; }
! grep -qE "FATAL EXCEPTION|Fatal signal.*real" $o/log.txt
