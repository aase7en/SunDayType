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
