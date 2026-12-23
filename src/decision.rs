//! Bounded, context-gated layout decisions. The caller, not this pure engine,
//! establishes trusted field admission and owns the composition/range.
use crate::{convert, known_en, Direction, TH};

pub const MAX_TOKEN_BYTES: usize = 128;
pub const MAX_TOKEN_CHARS: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    English,
    Thai,
}

/// Fail closed unless the adapter has positively admitted a non-secure,
/// ordinary-text field. Auto must be explicitly enabled by the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Context {
    Blocked,
    PlainTextSuggestion,
    PlainTextAuto,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Preserve,
    Suggest,
    CorrectAndSwitch,
}

/// Qualitative lexicon evidence, NOT a calibrated probability of intent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confidence {
    None,
    ExactLexicalMatch,
    StrongLexicalMatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    ContextBlocked,
    EmptyOrTooLong,
    ProtectedShape,
    LayoutMismatch,
    KnownSource,
    NoDictionaryMatch,
    ConservativeShape,
    SuggestionMode,
    UniqueDictionaryMatch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub action: Action,
    pub replacement: Option<String>,
    pub desired_layout: Option<Layout>,
    pub confidence: Confidence,
    pub reason: Reason,
}

impl Decision {
    fn preserve(reason: Reason) -> Self {
        Self {
            action: Action::Preserve,
            replacement: None,
            desired_layout: None,
            confidence: Confidence::None,
            reason,
        }
    }
}

// Hand-authored generic starter words. No external dataset, personal corpus,
// statistical claims, or runtime dictionary updates are bundled.
pub(crate) const EXTRA_EN: &[&str] = &[
    "afternoon",
    "again",
    "and",
    "are",
    "begin",
    "build",
    "check",
    "clear",
    "continue",
    "day",
    "finish",
    "from",
    "help",
    "how",
    "input",
    "is",
    "later",
    "meeting",
    "next",
    "new",
    "open",
    "read",
    "run",
    "see",
    "start",
    "the",
    "time",
    "together",
    "use",
    "very",
    "wait",
    "write",
    "you",
    "your",
];
pub(crate) const EXTRA_TH: &[&str] = &[
    "กัน",
    "ก่อน",
    "กลับ",
    "ขอบใจ",
    "ข้อความ",
    "คำ",
    "คิด",
    "เจอ",
    "แจ้ง",
    "ดี",
    "ตื่น",
    "ต่อ",
    "ถาม",
    "ทำ",
    "เที่ยว",
    "นอน",
    "ใหม่",
    "ไป",
    "พบ",
    "เพื่อน",
    "กลับบ้าน",
    "มา",
    "มาก",
    "มี",
    "เริ่ม",
    "เรียน",
    "เรียนรู้",
    "เรา",
    "เวลา",
    "วัน",
    "วิธี",
    "เสร็จ",
    "ส่ง",
    "บ้าน",
    "หน้าจอ",
    "อ่าน",
    "เขียน",
    "เปิด",
    "ปิด",
    "ยัง",
    "อยู่",
    "อากาศ",
    "ใช่",
    "ไม่",
    "ด้วย",
    "ได้",
    "และ",
    "แล้ว",
    "เลย",
    "ครับผม",
    "อีกครั้ง",
    "พัฒนา",
];

pub(crate) fn thai_letter(c: char) -> bool {
    matches!(c, '\u{0e01}'..='\u{0e3a}' | '\u{0e40}'..='\u{0e4e}')
}
pub(crate) fn known(word: &str, layout: Layout) -> bool {
    match layout {
        Layout::English => known_en(word) || EXTRA_EN.iter().any(|w| word.eq_ignore_ascii_case(w)),
        Layout::Thai => TH.contains(&word) || EXTRA_TH.contains(&word),
    }
}
pub(crate) fn bounded(word: &str) -> bool {
    word.len() <= MAX_TOKEN_BYTES && word.chars().count() <= MAX_TOKEN_CHARS
}

// A deliberately narrow preflight: identifiers, protocol/URL syntax, digits,
// non-layout characters, mixed script, and whitespace are never corrected.
// A plaintext password can still resemble a word; callers MUST block secure
// or uncertain fields rather than relying on this pattern check.
pub(crate) fn protected_shape(word: &str) -> bool {
    let mixed_case_id = word.is_ascii()
        && (word.chars().skip(1).any(|c| c.is_ascii_uppercase())
            || (word.chars().filter(|c| c.is_ascii_alphabetic()).count() >= 2
                && word
                    .chars()
                    .filter(|c| c.is_ascii_alphabetic())
                    .all(|c| c.is_ascii_uppercase())));
    let dotted = word.is_ascii()
        && word.contains('.')
        && word
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphabetic()));
    let paired_bracket = word.contains('[') && word.contains(']');
    mixed_case_id
        || dotted
        || paired_bracket
        || word.chars().any(|c| {
            c.is_whitespace()
                || c.is_control()
                || c.is_numeric()
                || matches!(
                    c,
                    '@' | '#'
                        | '$'
                        | '='
                        | ':'
                        | '_'
                        | '\\'
                        | '/'
                        | '+'
                        | '*'
                        | '~'
                        | '%'
                        | '&'
                        | '|'
                        | '^'
                        | '`'
                        | '{'
                        | '}'
                        | '<'
                        | '>'
                        | '-'
                )
        })
        || (word.chars().any(|c| c.is_ascii_alphabetic()) && word.chars().any(thai_letter))
}

pub(crate) fn plain_word(word: &str, layout: Layout) -> bool {
    bounded(word)
        && !word.is_empty()
        && match layout {
            Layout::English => word.chars().all(|c| c.is_ascii_lowercase()),
            Layout::Thai => word.chars().all(thai_letter),
        }
}

/// Decide one *completed token* while preserving text in blocked, unknown,
/// ambiguous, wrong-script or protected contexts. No I/O or state is used.
/// The adapter must apply replacement and desired input layout together only
/// after checking ownership, current text, field and layout again.
pub fn decide_layout(token: &str, active_layout: Layout, context: Context) -> Decision {
    if context == Context::Blocked {
        return Decision::preserve(Reason::ContextBlocked);
    }
    if token.is_empty() || !bounded(token) {
        return Decision::preserve(Reason::EmptyOrTooLong);
    }
    if protected_shape(token) {
        return Decision::preserve(Reason::ProtectedShape);
    }
    let (target, direction, script_matches) = match active_layout {
        Layout::English => (
            Layout::Thai,
            Direction::EnglishToThai,
            token.chars().any(|c| c.is_ascii_alphabetic())
                && token.chars().all(|c| {
                    c.is_ascii_alphabetic() || matches!(c, ';' | ',' | '.' | '[' | ']' | '\'')
                }),
        ),
        Layout::Thai => (
            Layout::English,
            Direction::ThaiToEnglish,
            token.chars().any(thai_letter)
                && token
                    .chars()
                    .all(|c| thai_letter(c) || matches!(c, ',' | '.' | '(' | ')' | '"' | '?')),
        ),
    };
    if !script_matches {
        return Decision::preserve(Reason::LayoutMismatch);
    }
    if known(token, active_layout) {
        return Decision::preserve(Reason::KnownSource);
    }
    let replacement = convert(token, direction);
    if replacement == token || !known(&replacement, target) {
        return Decision::preserve(Reason::NoDictionaryMatch);
    }
    // Preserve short or syntactically suggestive tokens in automatic mode.
    // A known correction can be shown for explicit acceptance instead.
    let strong = token.chars().count() >= 4
        && match active_layout {
            Layout::English => {
                token
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || matches!(c, ';' | ','))
                    && token.chars().filter(|c| !c.is_ascii_lowercase()).count() <= 1
                    && plain_word(&replacement, target)
            }
            Layout::Thai => token.chars().all(thai_letter) && plain_word(&replacement, target),
        };
    let (action, reason, confidence) = if !strong {
        (
            Action::Suggest,
            Reason::ConservativeShape,
            Confidence::ExactLexicalMatch,
        )
    } else if context == Context::PlainTextAuto {
        (
            Action::CorrectAndSwitch,
            Reason::UniqueDictionaryMatch,
            Confidence::StrongLexicalMatch,
        )
    } else {
        (
            Action::Suggest,
            Reason::SuggestionMode,
            Confidence::StrongLexicalMatch,
        )
    };
    Decision {
        action,
        replacement: Some(replacement),
        desired_layout: Some(target),
        confidence,
        reason,
    }
}

/// A short-lived in-memory compare-and-swap receipt for one admitted token.
/// Do not log, serialize or store it in history. Discard on focus change,
/// expired range, failed apply/undo or session end. Text match alone does not
/// establish that a token belongs to the current app/session/range.
#[derive(PartialEq, Eq)]
pub struct CorrectionEdit {
    original: String,
    replacement: String,
    from: Layout,
    to: Layout,
}

pub fn prepare_edit(
    token: &str,
    layout: Layout,
    context: Context,
    explicit_accept: bool,
) -> Option<CorrectionEdit> {
    let decision = decide_layout(token, layout, context);
    if decision.action == Action::Preserve
        || (decision.action == Action::Suggest && !explicit_accept)
    {
        return None;
    }
    Some(CorrectionEdit {
        original: token.to_owned(),
        replacement: decision.replacement?,
        from: layout,
        to: decision.desired_layout?,
    })
}

impl CorrectionEdit {
    /// Adapter must separately verify field/client/session/range admission.
    pub fn apply(&self, current: &str, layout: Layout) -> Option<(&str, Layout)> {
        (current == self.original && layout == self.from).then_some((&self.replacement, self.to))
    }
    /// Reverts only an unchanged, owned correction; never rewrites later edits.
    pub fn undo(&self, current: &str, layout: Layout) -> Option<(&str, Layout)> {
        (current == self.replacement && layout == self.to).then_some((&self.original, self.from))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_curated_source_word_is_preserved() {
        for word in crate::EN.iter().chain(EXTRA_EN) {
            assert_eq!(
                decide_layout(word, Layout::English, Context::PlainTextAuto).action,
                Action::Preserve,
                "{word}"
            );
        }
        for word in crate::TH.iter().chain(EXTRA_TH) {
            assert_eq!(
                decide_layout(word, Layout::Thai, Context::PlainTextAuto).action,
                Action::Preserve,
                "{word}"
            );
        }
    }
}
