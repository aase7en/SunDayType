# Actual verification (2026-12-23)

`bash research/ime/check.sh` on Apple Silicon/macOS 26.5.1 (Rust 1.85.1, Swift 6.3.3) completed with exit 0:

- Existing Rust tests: 14 passed, 0 failed.
- Native SDK InputMethodKit subclass and Rust static library link: passed.
- Synthetic IME composition/state/range guard harness: 43 passed, 0 failed.
- All 94 printable physical positions in explicit Thai reading verified in the synthetic reducer. Two-way known-word conversion at Space and internal reading switch passed.
- Secure/unknown/non-main client refusal, range ownership, missing range/caret, session reset, focus interruptions, delete handling and bounded token suppression exercised as synthetic state inputs.

No real controller instantiation, no IMKServer, no selected input source, no input monitoring, no installed bundle, no Accessibility permission, no login item, no global key events, no live GUI or user typing. Actual IMK host behavior/secure fields/Undo/selection compatibility must be validated separately. These tests do not imply system-wide autocorrect is ready.

## Staged pilot bundle follow-up (2026-12-23)

`bash research/ime/build-bundle.sh` exited 0 on the same native Mac toolchain. Existing Rust tests 14/14, selected-source synthetic harness 44/44 including the exact Objective-C controller lookup, and separate package/arming checker 25/25 passed. The latter includes exact bundle metadata, actual TIFF icon, expected install location, deny detached/symlink path, missing marker, wrong owner, root, public permission, synthetic setuid bits, wrong phrase/extra bytes, symlink/hardlink, directory/FIFO without blocking, revocation by marker removal and staged-only identity.

Actual arm64 binary linked InputMethodKit and has `SunDayTypePilotController` in Objective-C metadata. `plutil -lint`, `codesign --verify --strict` on the staged bundle passed; signing is ad-hoc, not notarized. No third-party dependencies or public binary release. The build uses a new scratch directory for each package and a separate checker process; the staged server executable was not launched. No `IMKServer` initialized, no source installed/registered/selected, no real arming marker created, no GUI typing, no privileges changed. Discovery, runtime host callbacks, real secure-input/Undo and system integration remain NOT RUN.
