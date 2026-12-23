# SunDayType roadmap

- **V0.1 Preview**: native AppKit menu bar, Rust keyboard mapping, explicit manual/preview suggestions, macOS Services integration code, 1MB-bound input. Core/FFI synthetic test required, user GUI acceptance pending.
- **V0.2**: verify Services in TextEdit and Notes with non-sensitive synthetic text, record undo/selection/multiline behavior; better onboarding and keyboard shortcuts via native Services. Consider verified licensed dictionaries and corpus test for false positives. No personal corpus, no telemetry.
- **V0.3**: design optional global correction with explicit opt-in; never start monitoring automatically. Avoid reading text in secure/unknown focus or protected fields, password managers, terminals, browsers and hospital applications. Fail closed; scope only explicit user-approved non-sensitive apps. Clear buffer on focus/selection/key-source changes. No clipboard capture/restoration race. Independently review source and test synthetic focus switches, mixed text, shortcuts, interrupted operations, no raw logs/learning, before release. Global correction is NOT implemented by v0.1.
- **V1**: reproducible native builds, compatibility matrix, accessibility and safe undo. Notarization only if user later elects an appropriate Apple signing path; no subscription required by this project.

Every milestone: design → synthetic RED/GREEN → source review → native QA → documented limitations → exact commit/release. Do not publish data or claim live test evidence that was not run.

### Selected input source research

The draft [`research/ime`](../research/ime/README.md) checks an InputMethodKit approach that avoids system-wide background monitoring: a user-selected input source with marked text and an internal English/Thai reading. It includes a compiled synthetic research harness and an ad-hoc signed, separately staged, disarmed pilot bundle; neither is a registered input method or ready release. A supervised, owner-approved TextEdit-only isolated account pilot is required before installing or selecting the bundle; unsupported clients and secure/unknown ranges must fail closed. The v0.1 explicit Services/window remains unchanged.
