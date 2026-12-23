#!/bin/bash
# Native build on host architecture. No install/launch or privilege changes.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo test --locked
cargo build --locked --release
out=build/SunDayType.app/Contents
mkdir -p "$out/MacOS" "$out/Resources"
cp macos/Info.plist "$out/Info.plist"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$out/Resources/"
swiftc -O -target "$(uname -m)-apple-macos13.0" -import-objc-header macos/sundaytype.h macos/main.swift target/release/libsundaytype.a -framework AppKit -o "$out/MacOS/SunDayType"
plutil -lint "$out/Info.plist"
codesign --force --sign - build/SunDayType.app
codesign --verify --strict build/SunDayType.app
"$out/MacOS/SunDayType" --self-test
printf 'Built %s\n' "$PWD/build/SunDayType.app"
