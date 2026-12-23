# Draft shared Rust engine contract (v1)

This draft adds an **offline, cross-platform policy and prediction layer** to the
existing Kedmanee ↔ US QWERTY engine. It is not an installed IME, background
keyboard hook, or proof that either Windows or macOS can safely switch layouts.
The original `convert`, `suggest`, `sdt_convert`, `sdt_free`, 94-position table,
MIT/Apache attribution, and v0.1 AppKit preview behavior are retained. No new
Cargo dependency, dictionary download, network, file access or runtime learning.
The added lexicon and context pairs are small, hand-authored generic examples,
not third-party assets or user text.

## Rust API

```rust
use sundaytype::{decide_layout, predict, Action, Context, Layout};
let d = decide_layout("l;ylfu", Layout::English, Context::PlainTextAuto);
assert_eq!(d.action, Action::CorrectAndSwitch);
assert_eq!(d.replacement.as_deref(), Some("สวัสดี"));
assert_eq!(d.desired_layout, Some(Layout::Thai));
let choices = predict("mo", Some("good"), Layout::English,
                      Context::PlainTextSuggestion, 5);
assert_eq!(choices[0].text, "morning");
```

- `Layout::{English, Thai}` means the **actual active reading/layout**, not a
  guessed language from the UI or a default setting.
- `Context::{Blocked, PlainTextSuggestion, PlainTextAuto}`. Default to
  `Blocked` for password/secure fields, browser login, terminals/code editors,
  sensitive data, unknown clients/ranges, or disabled state. `PlainTextAuto`
  requires both positively admitted ordinary text and an explicit user opt-in.
- `decide_layout` evaluates **one completed token**, at most 24 Unicode scalars
  and 128 UTF-8 bytes. No document-wide auto-correction. `Action::Preserve` has
  no replacement or desired layout; `Suggest` is advisory; `CorrectAndSwitch`
  is a proposed joint replacement + target layout only for the opted-in context.
- `Confidence::{None, ExactLexicalMatch, StrongLexicalMatch}` is qualitative
  dictionary evidence, **not a probability or independent intent detector**.
  Auto requires unknown source spelling, exact known target, proper active
  script, >=4 scalar token and conservative unambiguous character shape.
  An exact match with short/bracket/punctuation/shifted shape can be shown
  for explicit acceptance, not automatically changed. Protected shapes and
  known source words are preserved. Unknown dictionary terms fail closed.
- `Reason` values identify the gate or exact match for UI debugging without
  logging input. Do not display/log candidate text in secure contexts.
- `predict(prefix, previous_word, layout, context, max_candidates)` has a
  hard cap of 8 deterministic candidates. Prefix completion ranks a matching
  authored context pair first, then shortest lexicon completion, then lexical
  order. Empty prefix yields next words only after an exact known previous
  word, using curated pairs; unknown previous word produces no next word.
  `PredictionKind::{Completion, NextWord}` and
  `PredictionBasis::{CuratedPair, LexiconPrefix}` describe the output.
  Prediction is **always** explicit-accept, even in Auto mode; no cloud model,
  neural probability, personal history or continuous sentence generation.
- `prepare_edit(token, active_layout, context, explicit_accept)` creates a
  short-lived `CorrectionEdit` with compare-and-swap helpers `apply(current,
  layout)` and `undo(current, layout)`; a suggestion requires explicit accept.
  `prepare_prediction_edit(prefix, previous_word, layout, context, limit,
  selected, explicit_accept)` similarly recomputes candidates, rejects stale or
  fabricated choices, and gives `PredictionEdit::apply(current_prefix,
  current_previous, layout)` / `undo(current, layout)`. Both are ephemeral,
  do not serialize/log, and refuse changed snapshots. Prediction next-word
  replacement is the word alone: adapter owns any inserted separator and range.
  The caller must also confirm context/ownership again immediately before
  applying/undoing; text equality alone cannot identify a session or field.

## Native C / Swift / Windows FFI

Stable **additive** UTF-8 ABI, separate from v0.1 NUL-terminated conversion:

```c
#include <stddef.h>
#include <stdint.h>
char *sdt_decide_utf8(const uint8_t *input, size_t len,
                      uint32_t active_layout, uint32_t field_context);
char *sdt_predict_utf8(const uint8_t *prefix, size_t prefix_len,
                       const uint8_t *previous, size_t previous_len,
                       uint32_t active_layout, uint32_t field_context,
                       uint32_t max_candidates);
void sdt_free(char *value);
```

Layout code 0 = English, 1 = Thai. Field context code 0 = blocked, 1 =
suggestion, 2 = explicitly opted-in ordinary-text auto. Lengths are **bytes**,
not UTF-16 lengths. Each input is bounded to 128 bytes. `len==0` may use NULL;
`previous_len==0` means absent. The caller must supply valid readable immutable
memory for the length. Unknown enum values, oversized/nonzero-null inputs,
invalid UTF-8/embedded NUL in nonblocked contexts return NULL. Blocked calls
never decode or dereference the supplied input; preferably supply empty inputs
rather than obtaining sensitive text in the first place. Returned NUL-terminated
UTF-8 JSON is heap-owned; release each nonnull result once with existing
`sdt_free`; do not retain/log JSON or treat it as an executable instruction.
The adapter checks `version` and every enum; unknown schema/action fails closed.

Decision example (`l;ylfu`, 0, 2):

```json
{"version":1,"action":"correct_and_switch","replacement":"สวัสดี","desired_layout":"th","confidence":"strong_lexical_match","reason":"unique_dictionary_match"}
```

`action`: `preserve`, `suggest`, `correct_and_switch`.
`desired_layout`: `en`, `th`, or null; preserve has null replacement/layout.
`confidence`: `none`, `exact_lexical_match`, `strong_lexical_match`.
`reason`: `context_blocked`, `empty_or_too_long`, `protected_shape`,
`layout_mismatch`, `known_source`, `no_dictionary_match`, `conservative_shape`,
`suggestion_mode`, `unique_dictionary_match`.

Prediction example (empty prefix, previous `สวัสดี`, layout 1, context 1,
limit 2):

```json
{"version":1,"predictions":[{"text":"ครับ","layout":"th","kind":"next_word","basis":"curated_pair"},{"text":"ค่ะ","layout":"th","kind":"next_word","basis":"curated_pair"}]}
```

`kind`: `completion`, `next_word`; `basis`: `curated_pair`, `lexicon_prefix`.
This ABI does not return original input/previous text or an OS-native edit
receipt; adapters implement ownership checks and exact original/replacement
comparison using the current composition. Only a successful admitted apply
moves the reading. Reject stale offers or changed client/token/layout, and
restore original token+layout on explicit undo only if still owned and exactly
unchanged. Never inject global keystrokes, backspace arbitrary text, subscribe
to global keyboard events, inspect clipboard/history, or switch an unrelated
app. All input-source registration, field-admission UX, client-range behavior,
undo, secure field denial, and end-to-end runtime remain platform tests.

## Verified development evidence

```sh
cargo test --offline --locked
cargo run --offline --locked --release --example engine_bench
cargo build --offline --locked --release
# macOS arm64 native C ABI smoke, no input-source registration:
clang -Wall -Wextra -Werror examples/engine_ffi_smoke.c target/release/libsundaytype.a -o target/engine_ffi_smoke
target/engine_ffi_smoke
```

Mac arm64, Rust 1.85.1: **34/34** tests (14 original + 20 new), release
static library built, **native C ABI smoke 5/5**, four existing/new ABI
exported symbols verified. Release smoke:

| Authored synthetic measurement | Observed |
| --- | ---: |
| Wrong-layout examples | 32 |
| Clean/protected examples | 32 |
| Exact automatic correction | 14/32 (43.75%) |
| Additional exact advisory correction | 6/32 |
| Wrong-layout preserved (including deliberately uncovered terms) | 12/32 |
| False auto / false advisory across 64 cases | 0 / 0 |
| Blocked-context preservation | 64/64 |
| Prefix / next-word top-5 target hit (includes two deliberately uncovered terms) | 6/8 |
| Mean per call, 10k each, warm release loop (one sample) | decision 0.663 µs; prediction 1.116 µs |

These are **small authored smoke cases, not independent held-out evaluation or
production accuracy/latency**. Several examples derive from the same lexicon;
zero observed false positives does not imply zero real false positives. The
shape filter is intentionally coverage-conservative (e.g. punctuation/code-like
wrong-layout strings and unknown words). A lexical collision with an actual
plaintext password or unknown correct word remains possible; **only native
admission/consent and field isolation can prevent processing sensitive text**.
No OS runtime, real user typing, keyboard permission or system-wide hook was
exercised. Thai word segmentation, grapheme-aware composition, broad lexicon
coverage, accessibility and representative opt-in on-device trials are future
work. Do not call this RightLang parity.
