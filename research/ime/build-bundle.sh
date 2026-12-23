#!/bin/bash
# Build/check only. Never installs the bundle, registers/selects an input
# source, creates the real arm marker, or executes the server binary.
set -euo pipefail
cd "$(dirname "$0")/../.."
bash research/ime/check.sh
root=$(mktemp -d "$PWD/build/ime-research/package.XXXXXX")
app="$root/SunDayTypePilot.app"
contents="$app/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources"
cp research/ime/bundle/Info.plist "$contents/Info.plist"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$contents/Resources/"
swift research/ime/bundle/make-icon.swift "$contents/Resources/SunDayTypePilot.tif"
swiftc -O -target "$(uname -m)-apple-macos13.0" -import-objc-header macos/sundaytype.h \
  research/ime/Composition.swift research/ime/PilotGate.swift research/ime/Controller.swift research/ime/bundle/main.swift \
  target/release/libsundaytype.a -framework AppKit -framework InputMethodKit -framework Carbon \
  -o "$contents/MacOS/SunDayTypePilot"
plutil -lint "$contents/Info.plist"
nm -m "$contents/MacOS/SunDayTypePilot" | grep -F 'OBJC_CLASS_$_SunDayTypePilotController'
otool -L "$contents/MacOS/SunDayTypePilot" | grep -F 'InputMethodKit.framework'
codesign --force --sign - "$app"
codesign --verify --strict "$app"
swiftc -O research/ime/PilotGate.swift research/ime/bundle/check/main.swift -o "$root/check-bundle"
"$root/check-bundle" "$app"
printf 'STAGED ONLY: %s\n' "$app"
