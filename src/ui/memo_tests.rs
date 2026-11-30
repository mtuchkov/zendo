//! The cache of the view alone.
use super::*;

#[test]
fn a_result_is_made_one_time_for_one_input() {
    // VIEW-6: the result is under the hash of its input; a different input has its own result.
    let made = std::cell::Cell::new(0);
    let make = |text: &str| {
        let key = stamp(("memo-test", text));
        memo("memo-test", key, || {
            made.set(made.get() + 1);
            text.to_uppercase()
        })
    };
    assert_eq!(*make("one"), "ONE");
    assert_eq!(*make("one"), "ONE");
    assert_eq!(made.get(), 1, "the second call takes the result of the first");
    assert_eq!(*make("two"), "TWO");
    assert_eq!(made.get(), 2);
}

#[test]
fn two_functions_with_the_same_input_have_their_own_results() {
    let key = stamp("the same input");
    assert_eq!(*memo("memo-kind-a", key, || 1_u8), 1);
    assert_eq!(*memo("memo-kind-b", key, || 2_u8), 2);
    assert_eq!(*memo("memo-kind-a", key, || 3_u8), 1);
}

#[test]
fn texts_that_differ_in_one_char_have_different_hashes() {
    let text = "a line of a document\n".repeat(200);
    let mut other = text.clone();
    other.replace_range(1000..1001, "X");
    assert_ne!(stamp(&text), stamp(&other));
    assert_ne!(stamp("ab"), stamp("a\0b"));
    assert_ne!(stamp(("a", "bc")), stamp(("ab", "c")));
    assert_eq!(stamp(&text), stamp(text.clone()));
}

#[test]
fn an_old_result_goes_when_the_cache_is_full() {
    // The cache holds at most two generations: it does not grow without an end.
    let first = stamp("memo-full-first");
    memo("memo-full", first, || 0_usize);
    (1..=2 * GENERATION + 2).for_each(|n| drop(memo("memo-full", stamp(("memo-full", n)), || n)));
    let made = std::cell::Cell::new(false);
    memo("memo-full", first, || {
        made.set(true);
        0_usize
    });
    assert!(made.get(), "the first result went with its generation");
}
