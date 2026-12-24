use super::{Op, bytes_scanned};
use proptest::prelude;
use proptest::prelude::ProptestConfig;
use proptest::test_runner::RngSeed;
use std::env;
use std::time::{Duration, Instant};
use zendo_test_support::testing;

fn ins(at: usize, s: &str, len: usize) -> Op {
    Op::diff(
        &"x".repeat(len),
        &format!("{}{s}{}", "x".repeat(at), "x".repeat(len - at)),
    )
}

// UNDO-2: an operation from a diff makes the new text from the old one, and its inverse the old one.
#[test]
fn a_diff_applies_and_its_inverse_undoes_it() {
    for (a, b) in [
        ("alpha", "alpha beta"),
        ("alpha beta", "alpha"),
        ("héllo wörld", "hello world"),
        ("", "new"),
        ("same", "same"),
    ] {
        let op = Op::diff(a, b);
        assert_eq!(op.apply(a).as_deref(), Some(b), "{a} -> {b}");
        assert_eq!(op.invert().apply(b).as_deref(), Some(a), "{b} -> {a}");
    }
    assert!(Op::diff("same", "same").is_noop());
}

// UNDO-11: an operation does not apply to a text that it does not fit.
#[test]
fn an_operation_does_not_apply_to_another_text() {
    let op = Op::diff("alpha", "alpha beta");
    assert_eq!(op.apply("alp"), None, "too short");
    assert_eq!(
        Op::diff("alpha", "al").apply("alXXa"),
        None,
        "the deleted text differs"
    );
}

// UNDO-6: two changes at other places both stay, in either order.
#[test]
fn transform_keeps_both_changes() {
    let base = "one two three";
    let pairs = [
        ("one 2 two three", "one two three!"),
        ("one two three", "ONE two three"),
        ("e", "one tw"),
        ("one X two three", "one Y two three"),
        ("one", "three"),
    ];
    for (x, y) in pairs {
        let (a, b) = (Op::diff(base, x), Op::diff(base, y));
        let (a2, b2) = Op::transform(&a, &b);
        let ab = b2.apply(&a.apply(base).unwrap()).unwrap();
        let ba = a2.apply(&b.apply(base).unwrap()).unwrap();
        assert_eq!(ab, ba, "{x} and {y}");
    }
}

// UNDO-6: an insert of the first operation at the same place goes first.
#[test]
fn transform_puts_the_first_insert_first() {
    let (a, b) = (ins(2, "A", 4), ins(2, "B", 4));
    let (a2, _) = Op::transform(&a, &b);
    assert_eq!(
        a2.apply(&b.apply("xxxx").unwrap()).as_deref(),
        Some("xxABxx")
    );
}

// UNDO-8: the end of the change is where the cursor goes after the operation.
#[test]
fn the_end_of_a_change() {
    assert_eq!(Op::diff("alpha", "alpha beta").end(), 10);
    assert_eq!(Op::diff("alpha beta", "alpha").end(), 5);
    assert_eq!(Op::diff("ab", "aXYb").end(), 3);
}

// UNDO-4: an operation goes to JSON and comes back.
#[test]
fn an_operation_goes_to_json_and_back() {
    let op = Op::diff("alpha beta", "alpha gamma");
    let json = serde_json::to_string(&op).unwrap();
    assert_eq!(serde_json::from_str::<Op>(&json).unwrap(), op);
}

// UNDO-13: the cursor moves with the change of another writer.
#[test]
fn a_position_moves_over_a_change() {
    let op = Op::diff("abcd", "abXcd");
    assert_eq!((op.map(1), op.map(3)), (1, 4));
    assert_eq!(
        Op::diff("abcdef", "af").map(3),
        1,
        "in a deleted range: its start"
    );
    assert_eq!(Op::diff("abcdef", "af").map(6), 2);
}

/// The diff of the chars of two texts, as the operation had it before (C31): the reference
/// of the diff on the bytes.
fn char_diff(a: &str, b: &str) -> Op {
    let (ac, bc): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let pre = ac.iter().zip(&bc).take_while(|(x, y)| x == y).count();
    let most = ac.len().min(bc.len()) - pre;
    let suf = ac
        .iter()
        .rev()
        .zip(bc.iter().rev())
        .take(most)
        .take_while(|(x, y)| x == y)
        .count();
    let text = |c: &[char]| c.iter().collect::<String>();
    let mut op = Op::default();
    op.retain(pre);
    op.insert(&text(&bc[pre..bc.len() - suf]));
    op.delete(&text(&ac[pre..ac.len() - suf]));
    op.retain(suf);
    op
}

proptest::proptest! {
    #![proptest_config(ProptestConfig { cases: 2000, failure_persistence: None, rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)), ..ProptestConfig::default() })]
    // UNDO-2 (C31): the diff on the bytes is the diff on the chars, also where a change cuts
    // into a char of more than one byte.
    #[test]
    fn the_diff_of_the_bytes_is_the_diff_of_the_chars(a in "[aé©èü€₤😀😁\n]{0,12}", b in "[aé©èü€₤😀😁\n]{0,12}") {
        proptest::prop_assert_eq!(Op::diff(&a, &b), char_diff(&a, &b));
    }
}

// BUDGET-1 (C31): the diff of a save of a large note does not copy the chars of both texts: a
// change of 100,000 lines is a scan of their bytes.
#[test]
fn the_diff_of_a_large_text_is_a_scan() {
    let a: String = (0..100_000)
        .map(|n| format!("    let value_{n} = compute({n}) + other_{n};\n"))
        .collect();
    // Two changes far apart: the scan finds the first from the start and the last from the end.
    let b = a
        .replacen("value_500 ", "value_50X ", 1)
        .replacen("value_99000 ", "value_9900X ", 1);
    // About 6 ms in a debug build, and about 450 ms with the chars of both texts. A bound on the
    // time of a run: the first of at most three runs within it counts (AGENTS.md, Tests).
    testing::within_three_runs_now(|| {
        let start = Instant::now();
        let op = Op::diff(&a, &b);
        let took = start.elapsed();
        assert_eq!(op.apply(&a).as_deref(), Some(b.as_str()));
        testing::over("the diff", took, Duration::from_millis(150))
    });
}

// UNDO-2 (C31): a change next to the edge of a block of the scan, in a text of chars of two
// bytes, is the diff of the chars.
#[test]
fn a_change_at_the_edge_of_a_block_is_the_diff_of_the_chars() {
    let a = "é".repeat(5000);
    for at in [2046, 2047, 2048, 2049, 2500, 4999] {
        let b: String = a
            .chars()
            .enumerate()
            .map(|(n, c)| if n == at { 'x' } else { c })
            .collect();
        assert_eq!(Op::diff(&a, &b), char_diff(&a, &b), "a change at char {at}");
        let shorter: String = a.chars().take(at).chain(a.chars().skip(at + 1)).collect();
        assert_eq!(
            Op::diff(&a, &shorter),
            char_diff(&a, &shorter),
            "a delete at char {at}"
        );
    }
}

// UNDO-2 (S81-43): two texts that differ in one byte next to the edge of a block, counted from
// the start and from the end, also in the last byte of a char of two bytes: the diff is the diff
// of the chars.
#[test]
fn a_change_of_one_byte_at_the_edge_of_a_block_is_the_diff_of_the_chars() {
    let len = 3 * 4096;
    let a = "x".repeat(len);
    for at in (4094..=4098).chain((4094..=4098).map(|back| len - back)) {
        let mut b = a.clone().into_bytes();
        b[at] = b'y';
        let b = String::from_utf8(b).unwrap();
        assert_eq!(Op::diff(&a, &b), char_diff(&a, &b), "a change at byte {at}");
        assert_eq!(Op::diff(&a, &b).apply(&a).as_deref(), Some(b.as_str()));
    }
    // é to è changes only the second byte of the char: the byte 4095, the last of the first block.
    let (a, b) = (
        format!("{}é{}", "x".repeat(4094), "x".repeat(5000)),
        format!("{}è{}", "x".repeat(4094), "x".repeat(5000)),
    );
    assert_eq!(Op::diff(&a, &b), char_diff(&a, &b));
    let (a, b) = (
        format!("{}é{}", "x".repeat(5000), "x".repeat(4094)),
        format!("{}è{}", "x".repeat(5000), "x".repeat(4094)),
    );
    assert_eq!(Op::diff(&a, &b), char_diff(&a, &b));
}

proptest::proptest! {
    #![proptest_config(ProptestConfig { cases: 2000, failure_persistence: None, rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)), ..ProptestConfig::default() })]
    // UNDO-2, BUDGET-1 (A6R-42): a diff that knows a shared start and a shared end of the two texts,
    // and the chars of the first text, is the diff of the chars, and it counts the chars of the
    // second text; the known ends may cut into a char.
    #[test]
    fn a_diff_with_known_ends_is_the_diff_of_the_chars(common in "[aé😀\n]{0,8}", a in "[aé©😀\n]{0,8}", b in "[aé©😀\n]{0,8}", tail in "[aé😀\n]{0,8}", start in 0usize..40, end in 0usize..40, counted in prelude::any::<bool>()) {
        let (a, b) = (format!("{common}{a}{tail}"), format!("{common}{b}{tail}"));
        let known = (start.min(common.len()), end.min(tail.len()));
        let (op, chars) = Op::diff_counted(&a, &b, known, counted.then(|| a.chars().count()));
        proptest::prop_assert_eq!(&op, &char_diff(&a, &b));
        proptest::prop_assert_eq!(chars, b.chars().count());
        proptest::prop_assert_eq!(Op::diff_known(&a, &b, known), op);
    }
}

// BUDGET-1 (A6R-42): a diff that knows the shared start and end of a large text and its chars scans
// only the bytes of the change and of the shorter end: a change at the end scans no byte of the
// rest.
#[test]
fn a_diff_with_known_ends_scans_only_the_change() {
    let a = "word ".repeat(200_000);
    let b = format!("{}new{}", &a[..999_990], &a[999_990..]);
    let before = bytes_scanned();
    let (op, chars) = Op::diff_counted(&a, &b, (999_980, 5), Some(a.len()));
    assert!(
        bytes_scanned() - before < 100,
        "{} bytes",
        bytes_scanned() - before
    );
    assert_eq!(
        (op.apply(&a).as_deref(), chars),
        (Some(b.as_str()), b.len())
    );
}
