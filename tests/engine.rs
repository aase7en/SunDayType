use std::ffi::CStr;
use std::ptr;
use sundaytype::{
    convert, decide_layout, predict, prepare_edit, prepare_prediction_edit, sdt_decide_utf8,
    sdt_free, sdt_predict_utf8, Action, Confidence, Context, Direction, Layout, PredictionBasis,
    PredictionKind, Reason, MAX_PREDICTIONS,
};
use Context::*;
use Layout::*;

#[test]
fn strong_matches_both_directions_with_explicit_auto() {
    for (input, active, expected, target) in [
        ("l;ylfu", English, "สวัสดี", Thai),
        ("แนพพำแะ", Thai, "correct", English),
        ("้ำสสน", Thai, "hello", English),
    ] {
        let d = decide_layout(input, active, PlainTextAuto);
        assert_eq!(d.action, Action::CorrectAndSwitch, "{input}");
        assert_eq!(d.replacement.as_deref(), Some(expected));
        assert_eq!(d.desired_layout, Some(target));
        assert_eq!(d.confidence, Confidence::StrongLexicalMatch);
        assert_eq!(d.reason, Reason::UniqueDictionaryMatch);
    }
}
#[test]
fn suggestion_mode_never_changes_layout_implicitly() {
    let d = decide_layout("l;ylfu", English, PlainTextSuggestion);
    assert_eq!(d.action, Action::Suggest);
    assert_eq!(d.replacement.as_deref(), Some("สวัสดี"));
    assert_eq!(d.desired_layout, Some(Thai));
    assert_eq!(d.reason, Reason::SuggestionMode);
    assert!(prepare_edit("l;ylfu", English, PlainTextSuggestion, false).is_none());
}
#[test]
fn blocked_context_has_no_proposal() {
    let d = decide_layout("l;ylfu", English, Blocked);
    assert_eq!(d.action, Action::Preserve);
    assert_eq!(d.replacement, None);
    assert_eq!(d.desired_layout, None);
    assert_eq!(d.reason, Reason::ContextBlocked);
    assert!(prepare_edit("l;ylfu", English, Blocked, true).is_none());
}
#[test]
fn short_match_and_bracket_syntax_are_advisory_only() {
    let short = convert("you", Direction::EnglishToThai);
    for (input, active) in [(&short[..], Thai), ("dki[hko", English)] {
        let d = decide_layout(input, active, PlainTextAuto);
        assert_eq!(d.action, Action::Suggest, "{input}");
        assert_eq!(d.confidence, Confidence::ExactLexicalMatch);
        assert_eq!(d.reason, Reason::ConservativeShape);
        assert!(prepare_edit(input, active, PlainTextAuto, false).is_none());
    }
}
#[test]
fn protected_shapes_are_never_suggested() {
    let samples = [
        "l;ylfu123",
        "https://example.invalid",
        "name@example.invalid",
        "token_1234",
        "foo.bar",
        "foo[bar]",
        "userId",
        "ABCDEF",
        "abc-def",
        "a/b",
        "a\\b",
        "abc=def",
        "abc:xyz",
        "abc_sวัสดี",
        "ภาษา123",
        "ภาษา๑๒",
        "สวัสดีabc",
        "a\n",
        "u\0x",
    ];
    for input in samples {
        for layout in [English, Thai] {
            for context in [PlainTextAuto, PlainTextSuggestion] {
                let d = decide_layout(input, layout, context);
                assert_eq!(d.action, Action::Preserve, "{input}");
                assert_eq!(d.replacement, None);
            }
        }
    }
}
#[test]
fn known_and_unknown_source_tokens_preserved() {
    for (input, layout) in [
        ("hello", English),
        ("สวัสดี", Thai),
        ("unknown", English),
        ("คำไม่รู้จักสมมติ", Thai),
        ("l;ylfu", Thai),
        ("แนพพำแะ", English),
        ("😀", English),
        ("", Thai),
    ] {
        assert_eq!(
            decide_layout(input, layout, PlainTextAuto).action,
            Action::Preserve,
            "{input}"
        );
    }
}
#[test]
fn bounded_decisions_do_not_accept_multi_token_or_long_data() {
    assert_eq!(
        decide_layout("l;ylfu test", English, PlainTextAuto).action,
        Action::Preserve
    );
    assert_eq!(
        decide_layout(&"l;ylfu".repeat(30), English, PlainTextAuto).reason,
        Reason::EmptyOrTooLong
    );
    assert_eq!(
        decide_layout(&"ก".repeat(25), Thai, PlainTextAuto).reason,
        Reason::EmptyOrTooLong
    );
}
#[test]
fn auto_edit_compares_exact_token_and_layout_then_undo() {
    let edit = prepare_edit("l;ylfu", English, PlainTextAuto, false).unwrap();
    assert_eq!(edit.apply("l;ylfu", English), Some(("สวัสดี", Thai)));
    assert_eq!(edit.apply("l;ylfux", English), None);
    assert_eq!(edit.apply("l;ylfu", Thai), None);
    assert_eq!(edit.undo("สวัสดี", Thai), Some(("l;ylfu", English)));
    assert_eq!(edit.undo("สวัสดีครับ", Thai), None);
    assert_eq!(edit.undo("สวัสดี", English), None);
}
#[test]
fn explicit_suggestion_can_prepare_an_edit() {
    let edit = prepare_edit("dki[hko", English, PlainTextSuggestion, true).unwrap();
    assert_eq!(edit.apply("dki[hko", English), Some(("การบ้าน", Thai)));
}
#[test]
fn english_prefix_and_context_rank_are_stable() {
    let list = predict("mo", Some("good"), English, PlainTextAuto, 8);
    assert_eq!(list[0].text, "morning");
    assert_eq!(list[0].basis, PredictionBasis::CuratedPair);
    assert_eq!(list[0].kind, PredictionKind::Completion);
    assert_eq!(list, predict("mo", Some("good"), English, PlainTextAuto, 8));
    assert!(list
        .iter()
        .all(|p| p.text.starts_with("mo") && p.layout == English));
}
#[test]
fn thai_prefix_and_next_word() {
    let list = predict("ค", Some("สวัสดี"), Thai, PlainTextSuggestion, 4);
    assert_eq!(list[0].text, "ครับ");
    assert_eq!(list[1].text, "ค่ะ");
    let list = predict("", Some("สวัสดี"), Thai, PlainTextAuto, 8);
    assert_eq!(
        list.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(),
        ["ครับ", "ค่ะ"]
    );
    assert!(list.iter().all(|p| p.kind == PredictionKind::NextWord));
}
#[test]
fn english_next_word_only_curated_pairs() {
    let list = predict("", Some("good"), English, PlainTextAuto, 8);
    assert_eq!(
        list.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(),
        ["morning", "night", "afternoon", "day"]
    );
    assert!(predict("", None, English, PlainTextAuto, 8).is_empty());
    assert!(predict("", Some("zzunknown"), English, PlainTextAuto, 8).is_empty());
}
#[test]
fn prediction_bounds_and_context_guards() {
    assert!(predict("a", None, English, Blocked, 8).is_empty());
    assert!(predict("a", None, English, PlainTextAuto, 0).is_empty());
    let list = predict("a", None, English, PlainTextAuto, usize::MAX);
    assert!(list.len() <= MAX_PREDICTIONS && !list.is_empty());
    assert!(predict("a", Some("token_1234"), English, PlainTextAuto, 8).is_empty());
    assert!(predict("a", Some("ภาษา"), English, PlainTextAuto, 8).is_empty());
    assert!(predict("a@", None, English, PlainTextAuto, 8).is_empty());
    assert!(predict("ก1", None, Thai, PlainTextAuto, 8).is_empty());
    assert!(predict("a", None, Thai, PlainTextAuto, 8).is_empty());
    assert!(predict("ก", None, English, PlainTextAuto, 8).is_empty());
    assert!(predict(&"a".repeat(129), None, English, PlainTextAuto, 8).is_empty());
}
#[test]
fn explicit_prediction_acceptance_and_stale_reject() {
    let p = predict("mo", Some("good"), English, PlainTextAuto, 8).remove(0);
    assert!(
        prepare_prediction_edit("mo", Some("good"), English, PlainTextAuto, 8, &p, false).is_none()
    );
    let edit =
        prepare_prediction_edit("mo", Some("good"), English, PlainTextAuto, 8, &p, true).unwrap();
    assert_eq!(edit.apply("mo", Some("good"), English), Some("morning"));
    assert_eq!(edit.apply("m", Some("good"), English), None);
    assert_eq!(edit.apply("mo", Some("bad"), English), None);
    assert_eq!(edit.apply("mo", Some("good"), Thai), None);
    assert_eq!(edit.undo("morning", English), Some("mo"));
    assert_eq!(edit.undo("morning!", English), None);
    let mut fabricated = p.clone();
    fabricated.text = "not_a_word".to_owned();
    assert!(prepare_prediction_edit(
        "mo",
        Some("good"),
        English,
        PlainTextAuto,
        8,
        &fabricated,
        true
    )
    .is_none());
}
#[test]
fn next_word_undo_only_own_inserted_word() {
    let chosen = predict("", Some("ขอบคุณ"), Thai, PlainTextSuggestion, 8).remove(0);
    let edit = prepare_prediction_edit(
        "",
        Some("ขอบคุณ"),
        Thai,
        PlainTextSuggestion,
        8,
        &chosen,
        true,
    )
    .unwrap();
    assert_eq!(edit.apply("", Some("ขอบคุณ"), Thai), Some("ครับ"));
    assert_eq!(edit.undo("ครับ", Thai), Some(""));
    assert_eq!(edit.undo("ครับค่ะ", Thai), None);
}
unsafe fn result(p: *mut std::ffi::c_char) -> String {
    assert!(!p.is_null());
    let s = CStr::from_ptr(p).to_str().unwrap().to_owned();
    sdt_free(p);
    s
}
#[test]
fn additive_ffi_decision_outputs_exact_json() {
    unsafe {
        let text = "l;ylfu";
        assert_eq!(result(sdt_decide_utf8(text.as_ptr(),text.len(),0,2)),
            "{\"version\":1,\"action\":\"correct_and_switch\",\"replacement\":\"สวัสดี\",\"desired_layout\":\"th\",\"confidence\":\"strong_lexical_match\",\"reason\":\"unique_dictionary_match\"}");
        let s = result(sdt_decide_utf8(text.as_ptr(), text.len(), 0, 0));
        assert!(s.contains("\"reason\":\"context_blocked\""));
        assert!(!s.contains(text));
    }
}
#[test]
fn additive_ffi_rejects_invalid_inputs_before_processing() {
    unsafe {
        assert!(sdt_decide_utf8(ptr::null(), 1, 0, 2).is_null());
        let bad = [0xffu8];
        assert!(sdt_decide_utf8(bad.as_ptr(), 1, 0, 2).is_null());
        let nul = [0u8];
        assert!(sdt_decide_utf8(nul.as_ptr(), 1, 0, 2).is_null());
        assert!(sdt_decide_utf8(ptr::null(), 129, 0, 2).is_null());
        assert!(sdt_decide_utf8(ptr::null(), 0, 2, 2).is_null());
        assert!(sdt_decide_utf8(ptr::null(), 0, 0, 9).is_null());
        // Even malformed UTF-8 is not read/decoded when explicitly blocked.
        assert!(result(sdt_decide_utf8(bad.as_ptr(), 1, 0, 0)).contains("context_blocked"));
        assert!(result(sdt_decide_utf8(ptr::null(), 0, 0, 2)).contains("empty_or_too_long"));
    }
}
#[test]
fn additive_ffi_predictions_output_and_caps() {
    unsafe {
        let prev = "สวัสดี";
        let s = result(sdt_predict_utf8(
            ptr::null(),
            0,
            prev.as_ptr(),
            prev.len(),
            1,
            2,
            1,
        ));
        assert_eq!(s,"{\"version\":1,\"predictions\":[{\"text\":\"ครับ\",\"layout\":\"th\",\"kind\":\"next_word\",\"basis\":\"curated_pair\"}]}");
        assert_eq!(
            result(sdt_predict_utf8(
                ptr::null(),
                0,
                ptr::null(),
                0,
                0,
                2,
                u32::MAX
            )),
            "{\"version\":1,\"predictions\":[]}"
        );
        assert!(sdt_predict_utf8(ptr::null(), 1, ptr::null(), 0, 0, 2, 1).is_null());
        assert!(sdt_predict_utf8(ptr::null(), 0, ptr::null(), 129, 0, 2, 1).is_null());
        let bad = [0xffu8];
        assert!(sdt_predict_utf8(bad.as_ptr(), 1, ptr::null(), 0, 0, 2, 1).is_null());
        assert_eq!(
            result(sdt_predict_utf8(bad.as_ptr(), 1, ptr::null(), 0, 0, 0, 5)),
            "{\"version\":1,\"predictions\":[]}"
        );
    }
}
