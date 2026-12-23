//! Additive, length-bounded UTF-8 JSON ABI. Outputs never contain the caller's
//! original or prior word; `sdt_free` releases each owned result.
use crate::{
    decide_layout, predict, Action, Confidence, Context, Layout, PredictionBasis, PredictionKind,
    Reason, MAX_TOKEN_BYTES,
};
use std::ffi::{c_char, CString};
use std::{ptr, slice, str};

fn layout(value: u32) -> Option<Layout> {
    match value {
        0 => Some(Layout::English),
        1 => Some(Layout::Thai),
        _ => None,
    }
}
fn context(value: u32) -> Option<Context> {
    match value {
        0 => Some(Context::Blocked),
        1 => Some(Context::PlainTextSuggestion),
        2 => Some(Context::PlainTextAuto),
        _ => None,
    }
}
fn layout_name(value: Layout) -> &'static str {
    match value {
        Layout::English => "en",
        Layout::Thai => "th",
    }
}
fn action_name(value: Action) -> &'static str {
    match value {
        Action::Preserve => "preserve",
        Action::Suggest => "suggest",
        Action::CorrectAndSwitch => "correct_and_switch",
    }
}
fn confidence_name(value: Confidence) -> &'static str {
    match value {
        Confidence::None => "none",
        Confidence::ExactLexicalMatch => "exact_lexical_match",
        Confidence::StrongLexicalMatch => "strong_lexical_match",
    }
}
fn reason_name(value: Reason) -> &'static str {
    match value {
        Reason::ContextBlocked => "context_blocked",
        Reason::EmptyOrTooLong => "empty_or_too_long",
        Reason::ProtectedShape => "protected_shape",
        Reason::LayoutMismatch => "layout_mismatch",
        Reason::KnownSource => "known_source",
        Reason::NoDictionaryMatch => "no_dictionary_match",
        Reason::ConservativeShape => "conservative_shape",
        Reason::SuggestionMode => "suggestion_mode",
        Reason::UniqueDictionaryMatch => "unique_dictionary_match",
    }
}

// The ABI only serializes enum names and curated dictionary words; escaping
// nonetheless remains complete if future authored lexicon entries change.
fn json_quote(value: &str) -> String {
    let mut s = String::with_capacity(value.len() + 2);
    s.push('"');
    for c in value.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if c <= '\u{001f}' => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s.push('"');
    s
}
fn nullable_quote(value: Option<&str>) -> String {
    value.map(json_quote).unwrap_or_else(|| "null".to_owned())
}
fn owned_json(value: String) -> *mut c_char {
    CString::new(value).map_or(ptr::null_mut(), CString::into_raw)
}

// No scanning for NUL. Oversized and null/nonzero inputs are rejected BEFORE
// reading any byte. Caller must still guarantee ptr points to len valid bytes.
unsafe fn read_utf8<'a>(data: *const u8, len: usize) -> Option<&'a str> {
    if len > MAX_TOKEN_BYTES {
        return None;
    }
    if len == 0 {
        return Some("");
    }
    if data.is_null() {
        return None;
    }
    str::from_utf8(slice::from_raw_parts(data, len)).ok()
}

/// One-token decision JSON. Layout: 0 English, 1 Thai. Context: 0 blocked,
/// 1 suggestion only, 2 explicitly opted-in ordinary-text auto correction.
/// Unknown enum, length >128, invalid UTF-8 or embedded NUL => NULL.
///
/// # Safety
/// `input` must be readable for `len` bytes (or null iff `len==0`), with no
/// concurrent mutation during the call. Free nonnull result via `sdt_free`.
#[no_mangle]
pub unsafe extern "C" fn sdt_decide_utf8(
    input: *const u8,
    len: usize,
    active_layout: u32,
    field_context: u32,
) -> *mut c_char {
    let (Some(active), Some(ctx)) = (layout(active_layout), context(field_context)) else {
        return ptr::null_mut();
    };
    // Blocked context need not inspect the text at all. Still validate the
    // length/nonnull shape, but never dereference a blocked field's content.
    if len > MAX_TOKEN_BYTES || (len != 0 && input.is_null()) {
        return ptr::null_mut();
    }
    let text = if ctx == Context::Blocked {
        ""
    } else {
        let Some(text) = read_utf8(input, len) else {
            return ptr::null_mut();
        };
        if text.contains('\0') {
            return ptr::null_mut();
        }
        text
    };
    let d = decide_layout(text, active, ctx);
    owned_json(format!("{{\"version\":1,\"action\":{},\"replacement\":{},\"desired_layout\":{},\"confidence\":{},\"reason\":{}}}",
        json_quote(action_name(d.action)), nullable_quote(d.replacement.as_deref()), nullable_quote(d.desired_layout.map(layout_name)),
        json_quote(confidence_name(d.confidence)), json_quote(reason_name(d.reason))))
}

/// Prefix/next-word prediction JSON. `previous_len==0` means absent; each
/// nonempty input is bounded to 128 UTF-8 bytes. Result <=8 suggestions.
/// Output is advisory even with field_context=2, never a command to insert.
///
/// # Safety
/// Each nonempty pointer must be readable for exactly its length, without
/// concurrent mutation. Free nonnull result via `sdt_free`.
#[no_mangle]
pub unsafe extern "C" fn sdt_predict_utf8(
    prefix: *const u8,
    prefix_len: usize,
    previous: *const u8,
    previous_len: usize,
    active_layout: u32,
    field_context: u32,
    max_candidates: u32,
) -> *mut c_char {
    let (Some(active), Some(ctx)) = (layout(active_layout), context(field_context)) else {
        return ptr::null_mut();
    };
    if prefix_len > MAX_TOKEN_BYTES
        || previous_len > MAX_TOKEN_BYTES
        || (prefix_len != 0 && prefix.is_null())
        || (previous_len != 0 && previous.is_null())
    {
        return ptr::null_mut();
    }
    if ctx == Context::Blocked {
        return owned_json("{\"version\":1,\"predictions\":[]}".to_owned());
    }
    let (Some(prefix), Some(previous)) = (
        read_utf8(prefix, prefix_len),
        read_utf8(previous, previous_len),
    ) else {
        return ptr::null_mut();
    };
    if prefix.contains('\0') || previous.contains('\0') {
        return ptr::null_mut();
    }
    let predictions = predict(
        prefix,
        (previous_len != 0).then_some(previous),
        active,
        ctx,
        max_candidates as usize,
    );
    let mut json = String::from("{\"version\":1,\"predictions\":[");
    for (i, p) in predictions.iter().enumerate() {
        if i != 0 {
            json.push(',');
        }
        let kind = match p.kind {
            PredictionKind::Completion => "completion",
            PredictionKind::NextWord => "next_word",
        };
        let basis = match p.basis {
            PredictionBasis::CuratedPair => "curated_pair",
            PredictionBasis::LexiconPrefix => "lexicon_prefix",
        };
        json.push_str(&format!(
            "{{\"text\":{},\"layout\":{},\"kind\":{},\"basis\":{}}}",
            json_quote(&p.text),
            json_quote(layout_name(p.layout)),
            json_quote(kind),
            json_quote(basis)
        ));
    }
    json.push_str("]}");
    owned_json(json)
}
