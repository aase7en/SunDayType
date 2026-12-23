//! Public, authored synthetic examples only. This smoke is not a statistical
//! quality benchmark and does not model real credentials or patient data.
use std::hint::black_box;
use std::time::Instant;
use sundaytype::{convert, decide_layout, predict, Action, Context, Direction, Layout};

fn main() {
    use Layout::*;
    let wrong = [
        ("สวัสดี", English),
        ("การบ้าน", English),
        ("ทดสอบ", English),
        ("ขอบคุณ", English),
        ("ครับ", English),
        ("ค่ะ", English),
        ("ทำงาน", English),
        ("ข้อมูล", English),
        ("วันนี้", English),
        ("พรุ่งนี้", English),
        ("เรียนรู้", English),
        ("ข้อความ", English),
        ("เริ่ม", English),
        ("ดี", English),
        ("สัญญาณ", English),
        ("คำใหม่สมมติ", English),
        ("hello", Thai),
        ("correct", Thai),
        ("windows", Thai),
        ("language", Thai),
        ("computer", Thai),
        ("project", Thai),
        ("meeting", Thai),
        ("thank", Thai),
        ("you", Thai),
        ("start", Thai),
        ("afternoon", Thai),
        ("report", Thai),
        ("World", Thai),
        ("xyznonsense", Thai),
        ("integration", Thai),
        ("pseudonym", Thai),
    ];
    let clean = [
        ("hello", English),
        ("unknown", English),
        ("project", English),
        ("read", English),
        ("moon", English),
        ("boring", English),
        ("station", English),
        ("name", English),
        ("foo.bar", English),
        ("userId", English),
        ("newVar123", English),
        ("ABCDEF", English),
        ("test-uuid-1234", English),
        ("secret_example_123", English),
        ("a/b", English),
        ("foo[bar]", English),
        ("l;ylfu=abc", English),
        ("a@example.invalid", English),
        ("https://example.invalid", English),
        ("1234", English),
        ("สวัสดี", Thai),
        ("ขอบคุณ", Thai),
        ("ระบบ", Thai),
        ("ประชุม", Thai),
        ("คำที่ไม่รู้จัก", Thai),
        ("กลอน", Thai),
        ("ฝนตก", Thai),
        ("สายลม", Thai),
        ("ภาษาไทย123", Thai),
        ("abcภาษาไทย", Thai),
        ("🙂", Thai),
        ("๑๒๓", Thai),
    ];
    let cases: Vec<(String, Layout, Option<&str>)> = wrong
        .iter()
        .map(|&(correct, layout)| {
            let typed = convert(
                correct,
                match layout {
                    English => Direction::ThaiToEnglish,
                    Thai => Direction::EnglishToThai,
                },
            );
            (typed, layout, Some(correct))
        })
        .chain(
            clean
                .iter()
                .map(|&(word, layout)| (word.to_owned(), layout, None)),
        )
        .collect();
    let mut good_auto = 0;
    let mut good_suggest = 0;
    let mut missed = 0;
    let mut false_auto = 0;
    let mut false_suggest = 0;
    for (input, layout, wanted) in &cases {
        let result = decide_layout(input, *layout, Context::PlainTextAuto);
        match (wanted, result.action) {
            (Some(expected), Action::CorrectAndSwitch)
                if result.replacement.as_deref() == Some(*expected) =>
            {
                good_auto += 1
            }
            (Some(expected), Action::Suggest)
                if result.replacement.as_deref() == Some(*expected) =>
            {
                good_suggest += 1
            }
            (Some(_), Action::Preserve) => missed += 1,
            (Some(_), Action::CorrectAndSwitch) | (None, Action::CorrectAndSwitch) => {
                false_auto += 1
            }
            (Some(_), Action::Suggest) | (None, Action::Suggest) => false_suggest += 1,
            (None, Action::Preserve) => (),
        }
    }
    let blocked = cases
        .iter()
        .filter(|(input, layout, _)| {
            decide_layout(input, *layout, Context::Blocked).action == Action::Preserve
        })
        .count();
    println!(
        "synthetic wrong-layout cases={} clean/protected cases={}",
        wrong.len(),
        clean.len()
    );
    println!("auto correct={good_auto}, correct suggestions={good_suggest}, wrong-layout preserved={missed}, false auto={false_auto}, false suggestions={false_suggest}");
    println!("blocked context preserved={blocked}/{}", cases.len());
    let predictions = [
        ("mo", Some("good"), English, "morning"),
        ("", Some("thank"), English, "you"),
        ("ค", Some("สวัสดี"), Thai, "ครับ"),
        ("", Some("ขอบคุณ"), Thai, "ครับ"),
        ("hel", None, English, "hello"),
        ("ทด", None, Thai, "ทดสอบ"),
        ("unlisted", None, English, "unlistedfiction"),
        ("หิมะ", None, Thai, "หิมะตก"),
    ];
    let hit = predictions
        .iter()
        .filter(|&&(prefix, previous, layout, expected)| {
            predict(prefix, previous, layout, Context::PlainTextSuggestion, 5)
                .iter()
                .any(|p| p.text == expected)
        })
        .count();
    println!("synthetic completion/next-word top-5 hit={hit}/{} (including deliberately uncovered terms)",predictions.len());
    let rounds = 10_000;
    let start = Instant::now();
    for i in 0..rounds {
        let (token, layout, _) = &cases[i % cases.len()];
        black_box(decide_layout(
            black_box(token),
            *layout,
            Context::PlainTextAuto,
        ));
    }
    let d = start.elapsed().as_nanos() as f64 / rounds as f64 / 1_000.0;
    let start = Instant::now();
    for i in 0..rounds {
        let (prefix, prev, layout, _) = predictions[i % predictions.len()];
        black_box(predict(
            black_box(prefix),
            prev,
            layout,
            Context::PlainTextAuto,
            5,
        ));
    }
    let p = start.elapsed().as_nanos() as f64 / rounds as f64 / 1_000.0;
    println!("release mean per call (10k each, includes loop/timer overhead): decision {d:.3} us, prediction {p:.3} us");
    assert_eq!(false_auto, 0, "synthetic false auto");
    assert_eq!(false_suggest, 0, "synthetic false suggestion");
    assert_eq!(blocked, cases.len());
}
