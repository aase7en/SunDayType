//! Regression coverage for the v0.1 explicit Suggest contract.
//! All examples are authored synthetic; no credentials, clipboard or user text.
use sundaytype::{
    convert, suggest,
    Direction::{EnglishToThai, ThaiToEnglish},
};

#[test]
fn preserves_every_unicode_whitespace_separator() {
    let separators = [
        '\u{0009}', '\u{000a}', '\u{000b}', '\u{000c}', '\u{000d}', ' ',
        '\u{0085}', '\u{00a0}', '\u{1680}', '\u{2000}', '\u{2001}',
        '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}',
        '\u{2007}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}',
        '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}',
    ];
    for separator in separators {
        let input = format!("l;ylfu{separator}แนพพำแะ");
        let expected = format!("สวัสดี{separator}correct");
        assert_eq!(
            suggest(&input),
            expected,
            "separator U+{:04X}",
            separator as u32
        );
    }
    let sequence: String = separators.into_iter().collect();
    assert_eq!(
        suggest(&format!("{sequence}l;ylfu{sequence}แนพพำแะ{sequence}")),
        format!("{sequence}สวัสดี{sequence}correct{sequence}")
    );
}

#[test]
fn convertible_substrings_inside_guarded_tokens_are_not_suggested() {
    // These are synthetic nonsensitive identifiers, NOT evidence of DLP coverage.
    let protected = [
        "l;ylfu1", "1l;ylfu", "l;ylfu@x", "l;ylfu#x", "l;ylfu$x",
        "l;ylfu=x", "l;ylfu:x", "l;ylfu_x", "l;ylfu\\x", "l;ylfu/x",
        "แนพพำแะ1", "แนพพำแะ@x", "แนพพำแะ#x", "แนพพำแะ_x",
    ];
    for token in protected {
        assert_eq!(suggest(token), token);
        let mixed = format!("l;ylfu {token} แนพพำแะ");
        assert_eq!(suggest(&mixed), format!("สวัสดี {token} correct"));
    }
}

#[test]
fn mixed_scripts_and_combining_sequences_are_preserved_as_whole_tokens() {
    let preserved = [
        "l;ylfuก", "แนพพำแะA", "l;ylfu漢字", "l;ylfuΩ", "l;ylfué",
        "l;ylfu\u{0301}", "l;ylfu\u{200d}🙂", "l;ylfu\u{200b}",
        "แนพพำแะ漢字", "แนพพำแะ\u{200c}", "แนพพำแะ🙂",
        "नमस्ते", "e\u{0301}", "👩\u{200d}💻", "\u{fe0f}",
    ];
    let input = preserved.join(" ");
    assert_eq!(suggest(&input), input);
    assert_eq!(
        suggest(&format!("l;ylfu {input} แนพพำแะ")),
        format!("สวัสดี {input} correct")
    );
}

#[test]
fn manual_conversion_preserves_nonmapped_unicode_scalars() {
    // Manual conversion intentionally maps supported characters; test only
    // scalars absent from both directions of the pinned keyboard table.
    let text = "漢字Ωéनमस्तेα\u{0301}👩\u{200d}💻\u{fe0f}\u{200b}";
    assert_eq!(convert(text, EnglishToThai), text);
    assert_eq!(convert(text, ThaiToEnglish), text);
}

#[test]
fn accepted_synthetic_suggestions_are_stable_on_repeat() {
    let input = "l;ylfu\u{00a0}แนพพำแะ\nHeLLo\tสวัสดี\t l;ylfu#x";
    let expected = "สวัสดี\u{00a0}correct\nHeLLo\tสวัสดี\t l;ylfu#x";
    let first = suggest(input);
    assert_eq!(first, expected);
    assert_eq!(suggest(&first), first);
}
