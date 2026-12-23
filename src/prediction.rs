//! Deterministic, offline predictions from a small authored starter corpus.
//! Prediction is always advisory and must never be inserted without consent.
use crate::{
    decision::{bounded, known, plain_word, protected_shape, Context, Layout, EXTRA_EN, EXTRA_TH},
    EN, TH,
};

pub const MAX_PREDICTIONS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PredictionKind {
    Completion,
    NextWord,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PredictionBasis {
    CuratedPair,
    LexiconPrefix,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prediction {
    pub text: String,
    pub layout: Layout,
    pub kind: PredictionKind,
    pub basis: PredictionBasis,
}

// Hand-authored examples, ordered by simple editorial priority; not corpus
// frequencies, learned probabilities, or user typing data.
const EN_PAIRS: &[(&str, &str)] = &[
    ("good", "morning"),
    ("good", "night"),
    ("good", "afternoon"),
    ("thank", "you"),
    ("hello", "world"),
    ("hello", "friend"),
    ("see", "you"),
    ("see", "tomorrow"),
    ("how", "are"),
    ("are", "you"),
    ("please", "wait"),
    ("please", "read"),
    ("please", "continue"),
    ("new", "project"),
    ("new", "day"),
    ("start", "work"),
    ("write", "code"),
    ("read", "file"),
    ("save", "file"),
    ("open", "file"),
    ("next", "time"),
    ("good", "day"),
    ("happy", "day"),
    ("data", "report"),
];
const TH_PAIRS: &[(&str, &str)] = &[
    ("สวัสดี", "ครับ"),
    ("สวัสดี", "ค่ะ"),
    ("ขอบคุณ", "ครับ"),
    ("ขอบคุณ", "ค่ะ"),
    ("ดี", "มาก"),
    ("ขออนุญาต", "ครับ"),
    ("ขออนุญาต", "ค่ะ"),
    ("ทำ", "งาน"),
    ("ไป", "โรงพยาบาล"),
    ("กลับ", "บ้าน"),
    ("เจอ", "กัน"),
    ("เริ่ม", "ทำงาน"),
    ("เปิด", "โปรแกรม"),
    ("ปิด", "โปรแกรม"),
    ("อ่าน", "ข้อมูล"),
    ("เขียน", "รายงาน"),
    ("ส่ง", "งาน"),
    ("ตรวจสอบ", "ข้อมูล"),
    ("เริ่มต้น", "วันนี้"),
    ("ทำงาน", "ต่อ"),
    ("คิดถึง", "เพื่อน"),
];

/// `prefix` is a single admitted token; the optional previous word is only a
/// transient caller-owned hint. Empty prefix suggests a next word ONLY after
/// an exact known previous word. An unknown or protected previous word is not
/// used for context; protected shape disables predictions entirely. At most
/// 8 candidates, stable ranking, no I/O, storage, network or adaptive learning.
pub fn predict(
    prefix: &str,
    previous_word: Option<&str>,
    layout: Layout,
    context: Context,
    max_candidates: usize,
) -> Vec<Prediction> {
    let limit = max_candidates.min(MAX_PREDICTIONS);
    if context == Context::Blocked
        || limit == 0
        || !bounded(prefix)
        || (!prefix.is_empty() && !plain_word(prefix, layout))
    {
        return Vec::new();
    }
    if let Some(previous) = previous_word {
        if !bounded(previous) || protected_shape(previous) || !plain_word(previous, layout) {
            return Vec::new();
        }
    }
    let (base, extra, pairs) = match layout {
        Layout::English => (EN, EXTRA_EN, EN_PAIRS),
        Layout::Thai => (TH, EXTRA_TH, TH_PAIRS),
    };
    let kind = if prefix.is_empty() {
        PredictionKind::NextWord
    } else {
        PredictionKind::Completion
    };
    let mut result = Vec::with_capacity(limit);
    let mut add = |word: &str, basis| {
        if result.len() < limit
            && word.starts_with(prefix)
            && word != prefix
            && known(word, layout)
            && !result.iter().any(|p: &Prediction| p.text == word)
        {
            result.push(Prediction {
                text: word.to_owned(),
                layout,
                kind,
                basis,
            });
        }
    };
    if let Some(prev) = previous_word.filter(|w| known(w, layout)) {
        for &(a, b) in pairs {
            if a == prev {
                add(b, PredictionBasis::CuratedPair);
            }
        }
    }
    if !prefix.is_empty() {
        // Prefix suggestions not conditioned on unknown words. Shorter
        // completions first, then Unicode lexical order for reproducibility.
        let mut words: Vec<&str> = base
            .iter()
            .chain(extra)
            .copied()
            .filter(|w| w.starts_with(prefix) && *w != prefix)
            .collect();
        words.sort_by(|a, b| a.chars().count().cmp(&b.chars().count()).then(a.cmp(b)));
        for word in words {
            add(word, PredictionBasis::LexiconPrefix);
        }
    }
    result
}

/// Short-lived receipt for an explicitly selected completion or next word.
/// The caller owns the target range and must invalidate this on focus change,
/// failed admission, or any user edit outside the saved composition.
#[derive(PartialEq, Eq)]
pub struct PredictionEdit {
    prefix: String,
    previous: Option<String>,
    replacement: String,
    layout: Layout,
}

/// Recompute displayed options, reject fabricated selections, and require an
/// explicit acceptance gesture. The edit will only apply to the exact snapshot
/// that was offered. The adapter must separately verify native ownership.
pub fn prepare_prediction_edit(
    prefix: &str,
    previous_word: Option<&str>,
    layout: Layout,
    context: Context,
    max_candidates: usize,
    selected: &Prediction,
    explicit_accept: bool,
) -> Option<PredictionEdit> {
    if !explicit_accept {
        return None;
    }
    let chosen = predict(prefix, previous_word, layout, context, max_candidates)
        .into_iter()
        .find(|p| p == selected)?;
    Some(PredictionEdit {
        prefix: prefix.to_owned(),
        previous: previous_word.map(str::to_owned),
        replacement: chosen.text,
        layout,
    })
}
impl PredictionEdit {
    pub fn apply(
        &self,
        current_prefix: &str,
        current_previous: Option<&str>,
        layout: Layout,
    ) -> Option<&str> {
        (current_prefix == self.prefix
            && current_previous == self.previous.as_deref()
            && layout == self.layout)
            .then_some(&self.replacement)
    }
    /// For next-word predictions the original prefix is empty: adapter removes
    /// only the inserted owned range (including any separator it explicitly added).
    pub fn undo(&self, current: &str, layout: Layout) -> Option<&str> {
        (current == self.replacement && layout == self.layout).then_some(&self.prefix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curated_pairs_are_known_unique_plain_words() {
        for (pairs, layout) in [(EN_PAIRS, Layout::English), (TH_PAIRS, Layout::Thai)] {
            for (i, &(previous, next)) in pairs.iter().enumerate() {
                assert!(
                    known(previous, layout) && plain_word(previous, layout),
                    "{previous}"
                );
                assert!(known(next, layout) && plain_word(next, layout), "{next}");
                assert!(!pairs[..i].contains(&(previous, next)), "{previous} {next}");
            }
        }
    }
}
