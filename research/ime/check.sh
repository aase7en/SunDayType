#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
# Pure Rust core + compiled Apple SDK adapter, no real IMKServer or system install.
cargo test --locked
cargo build --locked --release
mkdir -p build/ime-research
swiftc -O -target "$(uname -m)-apple-macos13.0" -import-objc-header macos/sundaytype.h \
  research/ime/Composition.swift research/ime/PilotGate.swift research/ime/Controller.swift research/ime/main.swift \
  target/release/libsundaytype.a -framework AppKit -framework InputMethodKit -framework Carbon \
  -o build/ime-research/sundaytype-ime-synthetic
build/ime-research/sundaytype-ime-synthetic
