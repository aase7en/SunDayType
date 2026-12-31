use sundaytype::{convert, suggest, Direction::*};
#[test]
fn known_thai() {
    assert_eq!(convert("l;ylfu", EnglishToThai), "สวัสดี");
    assert_eq!(convert("dki[hko", EnglishToThai), "การบ้าน");
}
#[test]
fn known_english() {
    assert_eq!(convert("แนพพำแะ", ThaiToEnglish), "correct");
    assert_eq!(convert("้ำสสน", ThaiToEnglish), "hello");
}
#[test]
fn shifted() {
    assert_eq!(convert("A!?", EnglishToThai), "ฤ+ฦ");
}
#[test]
fn whitespace_and_emoji() {
    assert_eq!(convert("l;ylfu\n\t🙂", EnglishToThai), "สวัสดี\n\t🙂");
}
#[test]
fn all_letters_roundtrip() {
    let s = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    assert_eq!(convert(&convert(s, EnglishToThai), ThaiToEnglish), s);
}
#[test]
fn all_printable_roundtrip() {
    let s: String = (33u8..=126).map(char::from).collect();
    assert_eq!(convert(&convert(&s, EnglishToThai), ThaiToEnglish), s);
}
#[test]
fn two_way_suggest() {
    assert_eq!(suggest("l;ylfu แนพพำแะ"), "สวัสดี correct");
}
#[test]
fn preserve_known_words() {
    assert_eq!(
        suggest("hello สวัสดี correct การบ้าน"),
        "hello สวัสดี correct การบ้าน"
    );
}
#[test]
fn preserve_unknown_mixed() {
    assert_eq!(
        suggest("jQxzunknown ABCสวัสดี 🙂 unknown"),
        "jQxzunknown ABCสวัสดี 🙂 unknown"
    );
}
#[test]
fn preserve_secret_like() {
    let text="https://example.invalid user@example.invalid token_1234 ABC1234567890 sk-test123fake 123456 qwerty-123";
    assert_eq!(suggest(text), text);
}
#[test]
fn no_implicit_mutation() {
    assert_eq!(suggest("l;ylfu  \n\tแนพพำแะ"), "สวัสดี  \n\tcorrect");
}
#[test]
fn bridge_null() {
    unsafe {
        assert!(sundaytype::sdt_convert(std::ptr::null(), 0).is_null());
        sundaytype::sdt_free(std::ptr::null_mut());
    }
}
#[test]
fn bridge_modes() {
    let s = std::ffi::CString::new("l;ylfu").unwrap();
    unsafe {
        let p = sundaytype::sdt_convert(s.as_ptr(), 0);
        assert!(!p.is_null());
        assert_eq!(std::ffi::CStr::from_ptr(p).to_str().unwrap(), "สวัสดี");
        sundaytype::sdt_free(p);
        assert!(sundaytype::sdt_convert(s.as_ptr(), 99).is_null());
    }
}
#[test]
fn bridge_large_input_refused() {
    let s = std::ffi::CString::new("x".repeat(1_048_577)).unwrap();
    unsafe {
        assert!(sundaytype::sdt_convert(s.as_ptr(), 2).is_null());
    }
}

// The C bridge owns its returned allocation. Copy bytes before releasing it,
// including the empty-string case; callers must not retain a borrowed buffer.
fn bridge_bytes(input: &std::ffi::CStr, mode: u32) -> Option<Vec<u8>> {
    unsafe {
        let output = sundaytype::sdt_convert(input.as_ptr(), mode);
        if output.is_null() {
            return None;
        }
        let bytes = std::ffi::CStr::from_ptr(output).to_bytes().to_vec();
        sundaytype::sdt_free(output);
        Some(bytes)
    }
}

#[test]
fn bridge_empty_input_is_valid_in_all_modes() {
    let input = std::ffi::CString::new("").unwrap();
    for mode in 0..=2 {
        assert_eq!(bridge_bytes(&input, mode), Some(Vec::new()));
    }
}

#[test]
fn bridge_invalid_utf8_refused_in_all_modes() {
    // A valid NUL-terminated buffer, but not valid UTF-8.
    let input = std::ffi::CStr::from_bytes_with_nul(&[0xff, 0]).unwrap();
    for mode in 0..=2 {
        assert_eq!(bridge_bytes(input, mode), None);
    }
}

#[test]
fn bridge_thai_to_english_and_suggest_modes() {
    let thai = std::ffi::CString::new("้ำสสน").unwrap();
    let mixed = std::ffi::CString::new("l;ylfu แนพพำแะ").unwrap();
    assert_eq!(bridge_bytes(&thai, 1), Some(b"hello".to_vec()));
    assert_eq!(
        bridge_bytes(&mixed, 2),
        Some("สวัสดี correct".as_bytes().to_vec())
    );
}

#[test]
fn bridge_exact_ascii_byte_limit_accepted() {
    let text = "x".repeat(1_048_576);
    let input = std::ffi::CString::new(text.as_str()).unwrap();
    assert_eq!(bridge_bytes(&input, 2), Some(text.into_bytes()));
}

#[test]
fn bridge_multibyte_byte_limit_is_inclusive() {
    // Three UTF-8 bytes per Thai character plus one ASCII byte.
    // The mixed-script token is intentionally preserved by suggestion mode.
    let text = "ก".repeat(349_525) + "x";
    assert_eq!(text.len(), 1_048_576);
    assert!(text.chars().count() < text.len());
    let accepted = std::ffi::CString::new(text.as_str()).unwrap();
    assert_eq!(bridge_bytes(&accepted, 2), Some(text.as_bytes().to_vec()));

    let oversized = text + "x";
    assert_eq!(oversized.len(), 1_048_577);
    let rejected = std::ffi::CString::new(oversized).unwrap();
    assert_eq!(bridge_bytes(&rejected, 2), None);
}
