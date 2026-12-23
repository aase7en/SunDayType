//! Offline keyboard layout conversion. No filesystem, network, subprocess,
//! logging, persistence, or global input hooks.
mod decision;
mod engine_ffi;
mod layout;
mod prediction;
pub use decision::*;
pub use engine_ffi::{sdt_decide_utf8, sdt_predict_utf8};
pub use prediction::*;
use std::ffi::{c_char, CStr, CString};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    EnglishToThai,
    ThaiToEnglish,
    Suggest,
}

pub fn convert(input: &str, direction: Direction) -> String {
    match direction {
        Direction::EnglishToThai => input
            .chars()
            .map(|c| layout::PAIRS.iter().find(|p| p.0 == c).map_or(c, |p| p.1))
            .collect(),
        Direction::ThaiToEnglish => input
            .chars()
            .map(|c| layout::PAIRS.iter().find(|p| p.1 == c).map_or(c, |p| p.0))
            .collect(),
        Direction::Suggest => suggest(input),
    }
}

// Small, hand-authored starter lexicon. This is not a spell checker, and never
// attempts to infer unknown tokens. Keep data synthetic, local and auditable.
const EN: &[&str] = &[
    "hello",
    "correct",
    "android",
    "apple",
    "macbook",
    "windows",
    "computer",
    "keyboard",
    "language",
    "type",
    "sunday",
    "thank",
    "thanks",
    "please",
    "welcome",
    "good",
    "morning",
    "night",
    "today",
    "tomorrow",
    "hospital",
    "water",
    "test",
    "work",
    "project",
    "openbot",
    "rust",
    "swift",
    "github",
    "code",
    "data",
    "report",
    "file",
    "copy",
    "paste",
    "save",
    "cancel",
    "happy",
    "friend",
    "coffee",
    "world",
    "school",
    "doctor",
    "nurse",
    "safe",
    "privacy",
    "local",
    "program",
    "design",
    "review",
    "system",
    "server",
    "button",
    "text",
    "document",
    "science",
    "english",
    "thai",
    "example",
    "message",
    "software",
    "engineering",
    "ready",
    "status",
    "update",
    "monitor",
    "dashboard",
    "animation",
    "model",
    "agent",
];
const TH: &[&str] = &[
    "สวัสดี",
    "การบ้าน",
    "ทดสอบ",
    "ขอบคุณ",
    "ครับ",
    "ค่ะ",
    "ดีมาก",
    "ภาษาไทย",
    "ภาษาอังกฤษ",
    "โรงพยาบาล",
    "น้ำ",
    "น้ำเสีย",
    "บ่อบำบัด",
    "ส่งงาน",
    "ทำงาน",
    "โครงการ",
    "พรุ่งนี้",
    "วันนี้",
    "ตอนนี้",
    "เช้า",
    "เย็น",
    "สบายดี",
    "กินข้าว",
    "คิดถึง",
    "ขออนุญาต",
    "โปรแกรม",
    "คอมพิวเตอร์",
    "ข้อมูล",
    "รายงาน",
    "ระบบ",
    "แก้ไข",
    "แก้ภาษา",
    "ตั้งค่า",
    "เข้าใจ",
    "สวยมาก",
    "พร้อม",
    "เริ่มต้น",
    "บันทึก",
    "ตรวจสอบ",
    "สุขภาพ",
    "ทดลอง",
    "ประชุม",
    "ทำต่อ",
    "ออกแบบ",
    "สำเร็จ",
    "งาน",
    "ช่วยด้วย",
    "อยากได้",
    "ขอโทษ",
    "เจอกัน",
    "ยินดี",
    "สวัสดีครับ",
    "สวัสดีค่ะ",
];

fn is_thai(c: char) -> bool {
    ('\u{0e01}'..='\u{0e4e}').contains(&c)
}
fn known_en(s: &str) -> bool {
    EN.iter().any(|w| s.eq_ignore_ascii_case(w))
}
fn token_suggestion(word: &str) -> Option<String> {
    // Preserve URLs, identifiers, numeric text, secrets, mixed scripts and long
    // tokens. Suggest only a known converted word; nothing is applied silently.
    if !(3..=24).contains(&word.chars().count())
        || word.chars().any(|c| {
            c.is_ascii_digit() || matches!(c, '@' | '#' | '$' | '=' | ':' | '_' | '\\' | '/')
        })
    {
        return None;
    }
    let latin = word.chars().any(|c| c.is_ascii_alphabetic());
    let thai = word.chars().any(is_thai);
    if latin == thai || known_en(word) || TH.contains(&word) {
        return None;
    }
    if latin
        && word
            .chars()
            .all(|c| c.is_ascii_alphabetic() || matches!(c, ';' | ',' | '.' | '[' | ']' | '\''))
    {
        let converted = convert(word, Direction::EnglishToThai);
        TH.contains(&converted.as_str()).then_some(converted)
    } else if thai
        && word
            .chars()
            .all(|c| is_thai(c) || matches!(c, ',' | '.' | '(' | ')' | '"' | '?'))
    {
        let converted = convert(word, Direction::ThaiToEnglish);
        known_en(&converted).then_some(converted)
    } else {
        None
    }
}

pub fn suggest(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut current = String::new();
    for ch in input.chars() {
        if ch.is_whitespace() {
            result.push_str(&token_suggestion(&current).unwrap_or_else(|| current.clone()));
            current.clear();
            result.push(ch);
        } else {
            current.push(ch);
        }
    }
    result.push_str(&token_suggestion(&current).unwrap_or(current));
    result
}

/// UTF-8 C bridge. Caller must provide a valid NUL-terminated string and release
/// the returned buffer using `sdt_free`. 0=EN to TH, 1=TH to EN, 2=suggest.
#[no_mangle]
pub unsafe extern "C" fn sdt_convert(input: *const c_char, mode: u32) -> *mut c_char {
    if input.is_null() {
        return std::ptr::null_mut();
    }
    let Ok(text) = CStr::from_ptr(input).to_str() else {
        return std::ptr::null_mut();
    };
    let direction = match mode {
        0 => Direction::EnglishToThai,
        1 => Direction::ThaiToEnglish,
        2 => Direction::Suggest,
        _ => return std::ptr::null_mut(),
    };
    // Bound working memory and CPU for huge pasted documents.
    if text.len() > 1_048_576 {
        return std::ptr::null_mut();
    }
    CString::new(convert(text, direction)).map_or(std::ptr::null_mut(), CString::into_raw)
}

#[no_mangle]
pub unsafe extern "C" fn sdt_free(value: *mut c_char) {
    if !value.is_null() {
        drop(CString::from_raw(value));
    }
}
