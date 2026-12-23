# Supervised SunDayType Pilot — approval required before installation

This document prepares a future test only. The build scripts do **not** install or launch the server, add or select an input source, create the real arming marker, or change macOS settings. Do not run the pilot in your normal work account. The v0.1 standalone app is independent and remains the daily-use option.

## Preconditions

1. Independent privacy/source review and explicit owner approval for this exact staged version and isolated, non-sensitive test. Use a disposable standard macOS account that is not signed in to work, financial, hospital or personal accounts. No real patient records, passwords, tokens, medical notes or personal text during testing.
2. Confirm the reviewed branch/commit, native architecture and SHA-256 from the private build receipt. The bundle is ad-hoc signed, not Apple-notarized. If macOS blocks it, stop; do not disable Gatekeeper, remove quarantine programmatically, elevate privileges or grant Accessibility/Input Monitoring. Build independently from reviewed source in the approved test account if needed.
3. Note the test account's existing input sources and active input source. Close other sensitive apps and use only an empty, unsaved plain-text TextEdit document. Keep a clean standard English input source available for immediate rollback.

## Installation and arming (only after approval)

Apple's SDK `TextInputSources.h` describes per-user application bundles in `~/Library/Input Methods/`. The Apple [QA1810](https://developer.apple.com/library/archive/qa/qa1810/index.html) notes keyboard input methods are managed through Keyboard Input Sources. This is a historical document; current discovery behavior on the tested macOS release is still unverified.

- Manually copy the exact new `SunDayTypePilot.app` into the isolated account's `~/Library/Input Methods/` only. Do not overwrite any existing app or use `/Library`, root, `sudo`, automated registration or input-source selection. If the exact path already exists, stop and inspect rather than overwrite.
- In that isolated account, choose the Apple Keyboard settings' Input Sources interface and inspect whether the distinct **SunDayType Pilot (Synthetic Only)** source appears. If unavailable, stop. No programmatic registration, cache deletion, policy changes or unsolicited reboot. A separate approved test-account sign-out/in may be needed, not the user's normal session.
- The pilot refuses to start outside `~/Library/Input Methods/SunDayTypePilot.app` or without an owner-only regular file at `~/Library/Application Support/SunDayTypePilot/SYNTHETIC-TEXTEDIT-ONLY.arm`. Its exact content is `SUN DAY TYPE SYNTHETIC TEXTEDIT PILOT` followed by one LF newline; permissions exactly `0600`; no symlink/hardlink. This marker is **not a secret**: it records conscious consent for the synthetic test account. Do not create it before approval. The user can remove the marker to revoke admission. The code never creates it.
- **The user selects the experimental source manually** only for the synthetic TextEdit trial. No auto-start or changes to existing stock input sources.

## Test matrix (all currently NOT RUN in real input session)

Record only PASS/FAIL, test names and aggregate counts. No text logs/screenshots of private data. The samples below are synthetic and known from source.

| Test | Expected result |
|---|---|
| Unarmed package, marker absent | Server gate refuses startup before IMKServer allocation (no active correction). |
| TextEdit, current English reading, `l;ylfu` then Space | Visible marked text changes to `สวัสดี `, internal reading shows Thai. No duplicate/lost space. |
| Thai reading, physical `hello` then Space | Marked Thai reading changes to `hello ` and internal reading shows English. |
| Correct words in preferred reading | Remain unchanged. Unknown words not silently guessed. |
| Manual reading menu | Changes internal English/Thai reading only when no owned mark; stock sources are unaffected. |
| Printable positions in Thai reading | Match Kedmanee table, including shifted/punctuation/number-row keys. |
| Backspace, Delete, Enter, Escape, Tab, arrow, command/control shortcuts | Current mark changes only as intended and external commands pass. No duplicate or lost chars. |
| Caret/selection movement, two documents, app switch and existing marked text | No stale mutation of a different mark/document/session. Host may cancel existing marked text; stop if anything is lost or altered. |
| Thai combining marks, multiline and emoji; Undo | Correct UTF-16 selection/ranges; original text exactly restores on Undo. Host-specific behavior must be observed, not inferred from reducer tests. |
| Unknown or non-TextEdit client only in a synthetic fixture | No event-text capture/processing or mutations, no internal history. Do not use browser accounts, terminals with credentials, or hospital apps. |
| Secure input using a separate controlled synthetic secure-input fixture | Never type real credentials; verify no event-text processing/writes when system secure-event flag is enabled. If platform behavior cannot be independently demonstrated, this gate remains NOT RUN. No claim of universal field detection. |
| Marker removed while active | Subsequent controller admission and writes denied; no speculative recovery. Switch back to stock source immediately. |
| Unsupported range/mark behavior | Prototype refuses to write or abandons its mark without retry. Host resolves its own mark; report any lost input as failure. |

## Stop and rollback / removal

At the first unexpected edit, missing character, permission request, server crash or unknown secure behavior, stop. Switch back to the prior stock English source. Move only the exact consent marker to Trash (the server also checks it before writes; already-issued synchronous writes cannot be revoked retroactively). Disable/remove only the pilot input source using the Keyboard settings UI. Move only the exact newly copied `SunDayTypePilot.app` out of the isolated account's `Input Methods` directory. Do not touch other input methods, system caches, global settings or v0.1 SunDayType. If a process remains or UI is stale, save unrelated work and sign out of the isolated account under owner approval; no force-killing broad process groups. Recheck existing input sources and stock typing with synthetic text. Do not expand the app allowlist until independent evidence and approval.

## Secure input limitations

`IsSecureEventInputEnabled()` is a system-level signal, not guaranteed identification of every sensitive custom field. IMK session delivery is not proof a field is safe. The code restricts the trial to TextEdit, main-thread eligible Unicode clients with exact caret/mark ownership and explicit marker. If a custom secure field fails to enable the platform flag, that signal cannot identify it; this is why the prototype is not a general-use keyboard app, not ready for passwords or hospital systems, and must be tested in an empty disposable account. There is no keyboard event tap, global monitor, clipboard reader, network, key history, or telemetry. The marker check reads only the fixed test-consent phrase; transient Swift/Rust text memory is not guaranteed to be forensically erasable.
