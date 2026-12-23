# Actual verification (2026-12-23)

`bash research/ime/check.sh` on Apple Silicon/macOS 26.5.1 (Rust 1.85.1, Swift 6.3.3) completed with exit 0:

- Existing Rust tests: 14 passed, 0 failed.
- Native SDK InputMethodKit subclass and Rust static library link: passed.
- Synthetic IME composition/state/range guard harness: 43 passed, 0 failed.
- All 94 printable physical positions in explicit Thai reading verified in the synthetic reducer. Two-way known-word conversion at Space and internal reading switch passed.
- Secure/unknown/non-main client refusal, range ownership, missing range/caret, session reset, focus interruptions, delete handling and bounded token suppression exercised as synthetic state inputs.

No real controller instantiation, no IMKServer, no selected input source, no input monitoring, no installed bundle, no Accessibility permission, no login item, no global key events, no live GUI or user typing. Actual IMK host behavior/secure fields/Undo/selection compatibility must be validated separately. These tests do not imply system-wide autocorrect is ready.
