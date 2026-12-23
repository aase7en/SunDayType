# SunDayType selected-input-source experiment (draft only)

**Status:** SDK-compiled research prototype plus a separately staged, disarmed application bundle with an explicit arming gate, **not** a ready/verified IME or a replacement for v0.1. Do not copy files into `Input Methods`, invoke input-source registration, change keyboard settings or grant privileges without separate approval and [supervised pilot plan](bundle/PILOT.md). The build executes separate synthetic harnesses only; the staged server executable has never been launched during this work.

## Decision and evidence

Use Apple InputMethodKit (IMK) as the next architecture candidate instead of global keyboard hooks. An IME receives text events from the session while the user-selected input source is active. It owns a marked composition and commits with `IMKTextInput`. Unlike a background key monitor, it does not observe events from unrelated, unselected input sources. This is not RightLang-style system-wide monitoring of the stock keyboards: users would explicitly select the SunDayType input source, which offers internal English/Thai readings.

Primary documentation checked 2026-12-23:

- [InputMethodKit](https://developer.apple.com/documentation/inputmethodkit) and [IMK server input](https://developer.apple.com/documentation/inputmethodkit/imkserverinput): event delivery and input-controller methods.
- [IMKInputController](https://developer.apple.com/documentation/inputmethodkit/imkinputcontroller), [recognizedEvents](https://developer.apple.com/documentation/inputmethodkit/imkstatesetting/recognizedevents(_:)), [updateComposition](https://developer.apple.com/documentation/inputmethodkit/imkinputcontroller/updatecomposition()), [replacementRange](https://developer.apple.com/documentation/inputmethodkit/imkinputcontroller/replacementrange()): marked composition, commit and replacement lifecycle.
- [IMKServer initializer](https://developer.apple.com/documentation/inputmethodkit/imkserver/init(name:bundleidentifier:)): server creation registers a named connection and requires input-method plist metadata. The staged bundle contains plist metadata and a guarded server entrypoint, but the build does **not** allocate or register that server.
- macOS SDK `InputMethodKit.framework/Headers/IMKInputController.h`, `Carbon.framework/.../HIToolbox.framework/Headers/IMKInputSession.h`: verified actual `handleEvent`, commit, `IMKTextInput.selectedRange`, `markedRange`, `insertText`, `setMarkedText`, `supportsUnicode`, `bundleIdentifier`, and session-level `overrideKeyboardWithKeyboardNamed`. Client range reporting can be unsupported (NSNotFound).
- macOS SDK `HIToolbox.framework/Headers/CarbonEventsCore.h`: `IsSecureEventInputEnabled()` reports secure event input across processes and is not thread safe. It is an additional fail-closed guard, **not** a universal field-security proof. No supported general API was established here that proves every custom client text field is non-sensitive.

The Swift subclass and static Rust linkage compile with the real Mac SDK. The prototype receives only the selected session's keydown events; it has no event tap, global monitor, clipboard IO, network IO, registration, login item, log of content or history.

## Current design

- Research scope hardcoded to **TextEdit only**, with secure-event input OFF, main-thread callback, known client identifier, Unicode capability, and known insertion/marked ranges. Every session starts English; explicit internal Thai reading or successful known-word conversion changes the reading only inside this IME. A future `overrideKeyboardWithKeyboardNamed("com.apple.keylayout.US")` call would apply to the admitted selected session, not change the global input-source selection. No registration or runtime of this controller was performed.
- The Rust keyboard position mapping from v0.1 is reused. Marked text shows the current reading while the user is entering one token. At an ASCII space boundary, exact known-word suggestion may switch the reading; otherwise commit the existing reading. Unknown/unsafe token shapes are not automatically corrected. Digits, unsupported punctuation, non-ASCII events and long tokens interrupt suggestion; explicit Thai reading can still map all 94 physical printable positions without buffering suppressed token tails.
- Up to 24 physical keys per active composition. Never read surrounding client text, selected text, document contents or clipboard; only session metadata and current IME input. No persistence or automatic learning. Swift string memory erasure is not guaranteed; do not enter real credentials or healthcare data in the pilot.
- Verify exact marked location/length, caret and session object on every subsequent write. If focus, range or secure gate changes, forget the token and **do not attempt to write**. Host must finish/cancel its mark; no speculative retries or synthetic keystrokes. A failed post-write range check also stops; do not send the same event twice.
- Backspace changes only the owned mark, navigation/modifier/focus interruptions commit the raw reading if and only if the exact session mark remains valid; no speculative autocorrection. Synthetic harness checks state transitions. The host may report ranges differently or reject the text silently: those behaviors are not verified yet.

## Build and actual scope

```sh
bash research/ime/check.sh
```

Compiles the native Swift adapter and executes a synthetic state-machine/Rust bridge harness only. Existing app build remains independent (`macos/build.sh`). No system changes.

To stage a separate pilot bundle **without running or installing the server**:

```sh
bash research/ime/build-bundle.sh
```

The script uses current SDK `TextInputSources.h` top-level `TISInputSourceID`/`TISIntendedLanguage`, verified IMK plist keys, and SDK `TextServices.h` TIFF icon resource. It compiles an app under `build/ime-research/package.*`, checks the Objective-C controller class name, InputMethodKit linkage, plist, ad-hoc signature, and then tests package metadata and marker logic in a **separate checker**. It does not invoke the staged app, create a real user marker, or call TIS registration/selection APIs. The source marker is checked before `IMKServer` startup and before every controller write. See [PILOT](bundle/PILOT.md) for opt-in and rollback.

## Acceptance gates before any installed preview

| Gate | Current status | Future acceptance |
| --- | --- | --- |
| Rust mapping and starter suggestion | existing synthetic PASS | no regressions, known two-way fixes and unknown/mixed text preservation |
| Native InputMethodKit API compile + synthetic state reducer | 44/44 synthetic tests PASS on Apple Silicon with local macOS 26.5.1, Rust 1.85.1, Swift 6.3.3; existing Rust tests 14/14 | reproducible SDK build |
| IMKServer packaged/discovery | staged bundle shape/link/signature and arming checks PASS; actual discovery/startup NOT RUN | explicit owner approval and isolated non-sensitive test account; no automatic registration/login |
| Real TextEdit marking, replacement, Undo | NOT RUN | inspect synthetic input l;ylfu → สวัสดี and Thai-key hello, backspace, selection, cursor moves, all keys/shift, newline/tab, duplicate or lost chars; undo must restore exact original |
| Secure event input & unknown app bypass | synthetic gate PASS only; real NOT RUN | deny secure callback before reading event.characters; unknown range/identity/unsupported or non-approved apps receive no mutations or retention; do not test with real secrets |
| Focus change/re-entrancy | synthetic reducer/mark guard PASS; real NOT RUN | no cross-document edits; empty buffer on switch; kit must safely own/cancel prior mark when gate lost |
| Host text insertion correctness | NOT RUN | verify exact UTF-16 ranges, Thai combining marks, emoji/unmapped text, menu actions, session lifetime and default template; no duplicate after unsupported mark reporting |
| Compatible client usability | TextEdit-only draft | independent acceptance before adding Notes or other apps. Browsers, terminals, password managers, clinical apps stay out of initial allowlist |
| Release | NOT READY | review actual findings, build/rollback/uninstall plan, user approval for input source selection, no privilege requests or Gatekeeper weakening |

### Known blockers

A real selected-input-source session cannot be verified by compiling a subclass alone. It requires a separately prepared IMKServer bundle discovered by macOS and then explicit manual selection in a controlled local account. Range/secure input semantics vary by host. In particular `IsSecureEventInputEnabled()` cannot categorically prove a custom field is safe if the client does not enable secure event input. The draft bundle is staged only and explicitly disarmed pending a supervised TextEdit-only proof and independent security review. The v0.1 explicit Services/window path is the usable fallback while that proof is outstanding.
