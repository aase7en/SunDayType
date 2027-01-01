//! Exact physical-key mapping regression against the NOTICE-pinned upstream.
//! RightType-mac e6451fe7ebe9b9000c1cc17fd663d9493a00ef8b,
//! src/layout/kedmanee.rs (MIT OR Apache-2.0; RightType contributors).
//! Independent expected outputs catch wrong bijections that round trips miss.

use sundaytype::{convert, Direction};

// Physical key order: unshifted/shifted number, top, home, bottom rows.
// This is a fixed reference fixture, not generated from the implementation.
const ROWS: &[(&str, &str)] = &[
    ("`1234567890-=", "_ๅ/-ภถุึคตจขช"),
    ("~!@#$%^&*()_+", "%+๑๒๓๔ู฿๕๖๗๘๙"),
    ("qwertyuiop[]\\", "ๆไำพะัีรนยบลฃ"),
    ("QWERTYUIOP{}|", "๐\"ฎฑธํ๊ณฯญฐ,ฅ"),
    ("asdfghjkl;'", "ฟหกดเ้่าสวง"),
    ("ASDFGHJKL:\"", "ฤฆฏโฌ็๋ษศซ."),
    ("zxcvbnm,./", "ผปแอิืทมใฝ"),
    ("ZXCVBNM<>?", "()ฉฮฺ์?ฒฬฦ"),
];

#[test]
fn every_physical_key_matches_pinned_reference() {
    let mut covered = std::collections::BTreeSet::new();
    for &(english, thai) in ROWS {
        assert_eq!(english.chars().count(), thai.chars().count());
        for (key, expected) in english.chars().zip(thai.chars()) {
            assert!(covered.insert(key), "duplicate key {key:?}");
            assert_eq!(
                convert(&key.to_string(), Direction::EnglishToThai),
                expected.to_string(),
                "forward key {key:?}"
            );
            assert_eq!(
                convert(&expected.to_string(), Direction::ThaiToEnglish),
                key.to_string(),
                "reverse character {expected:?}"
            );
        }
    }
    assert_eq!(covered, (33u8..=126).map(char::from).collect());
}
