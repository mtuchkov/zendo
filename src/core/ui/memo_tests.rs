//! The cache of the view alone.
use super::{GENERATION, WEIGHT, memo, stamp, stamp_text};
use crate::core::ui::memo::MEMO;
use crate::text::counts::bytes_hashed;
use std::cell;

#[test]
fn a_result_is_made_one_time_for_one_input() {
    // VIEW-6: the result is under the hash of its input; a different input has its own result.
    let made = cell::Cell::new(0);
    let make = |text: &str| {
        let key = stamp(("memo-test", text));
        memo("memo-test", key, 1, || {
            made.set(made.get() + 1);
            text.to_uppercase()
        })
    };
    assert_eq!(*make("one"), "ONE");
    assert_eq!(*make("one"), "ONE");
    assert_eq!(
        made.get(),
        1,
        "the second call takes the result of the first"
    );
    assert_eq!(*make("two"), "TWO");
    assert_eq!(made.get(), 2);
}

#[test]
fn two_functions_with_the_same_input_have_their_own_results() {
    let key = stamp("the same input");
    assert_eq!(*memo("memo-kind-a", key, 1, || 1_u8), 1);
    assert_eq!(*memo("memo-kind-b", key, 1, || 2_u8), 2);
    assert_eq!(*memo("memo-kind-a", key, 1, || 3_u8), 1);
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
    memo("memo-full", first, 1, || 0_usize);
    (1..=2 * GENERATION + 2)
        .for_each(|n| drop(memo("memo-full", stamp(("memo-full", n)), 1, || n)));
    let made = cell::Cell::new(false);
    memo("memo-full", first, 1, || {
        made.set(true);
        0_usize
    });
    assert!(made.get(), "the first result went with its generation");
}

#[test]
fn the_cache_holds_a_bounded_weight() {
    // VIEW-6: each result has the weight of its input, and a generation ends when its weight is
    // full: many results of a large document (one for each row of the cursor, or one for each
    // chunk of a streamed answer) do not fill the memory.
    let weight = WEIGHT / 4;
    (0..400).for_each(|n| {
        drop(memo("memo-heavy", stamp(("memo-heavy", n)), weight, || {
            vec![0_u8; 16]
        }))
    });
    let held = MEMO.with_borrow(|memo| memo.new.len() + memo.old.len());
    assert!(
        held <= 2 * (WEIGHT / weight) + 2,
        "the cache holds {held} heavy results"
    );
    // A result that is heavier than a whole generation is kept too, for the second use.
    let made = cell::Cell::new(0);
    let huge = || {
        memo("memo-huge", stamp("memo-huge"), 3 * WEIGHT, || {
            made.set(made.get() + 1)
        })
    };
    huge();
    huge();
    assert_eq!(
        made.get(),
        1,
        "update and the view share the result of a large input"
    );
}

/// One pass of a frame: the heavy results of `heavy`, then 20 messages; how many messages it made.
fn frame_pass(heavy: &[(&'static str, usize)], messages: &'static str) -> usize {
    let made = cell::Cell::new(0);
    heavy
        .iter()
        .for_each(|(kind, weight)| drop(memo(kind, stamp(*kind), *weight, || 0_u8)));
    (0..20).for_each(|n| {
        drop(memo(messages, stamp((messages, n)), 2000, || {
            made.set(made.get() + 1)
        }))
    });
    made.get()
}

#[test]
fn a_large_document_does_not_push_the_messages_out() {
    // VIEW-6: a large document, or a document and its delta, in each frame: the messages of the
    // transcript keep their results from one frame to the next.
    for (heavy, messages) in [
        (&[("memo-doc", 300 * 1024)][..], "memo-msg-a"),
        (
            &[("memo-doc2", 100 * 1024), ("memo-delta2", 200 * 1024)][..],
            "memo-msg-b",
        ),
    ] {
        assert_eq!(
            frame_pass(heavy, messages),
            20,
            "the first frame makes each message"
        );
        let again: usize = (0..2).map(|_| frame_pass(heavy, messages)).sum();
        assert_eq!(again, 0, "the later frames made {again} messages again");
    }
}

// BUDGET-1, TICKET-9 (D26-16): the hash of a long text, four words a step, counts its bytes as
// each hash of the cache does, and a change of any one byte, in each of the four words of a step
// and in the rest after the last step, gives another hash.
#[test]
fn the_hash_of_a_text_sees_each_byte() {
    let text: String = (0..101)
        .map(|i| char::from(b'a' + (i % 26) as u8))
        .collect();
    let before = bytes_hashed();
    let hash = stamp_text(&text);
    assert_eq!(
        bytes_hashed() - before,
        text.len(),
        "the bytes that it read"
    );
    let changed: Vec<u64> = (0..text.len())
        .map(|i| stamp_text(&format!("{}#{}", &text[..i], &text[i + 1..])))
        .collect();
    assert!(
        changed.iter().all(|h| *h != hash),
        "a change of one byte changes the hash"
    );
    assert_ne!(
        stamp_text("ab"),
        stamp_text("ab\0"),
        "the length is in the hash"
    );
    assert_eq!(stamp_text(&text), hash, "the same text, the same hash");
}

/// Each text of `text` with the byte at `at` set to `first` and the byte `distance` bytes after it
/// set to each printable value, for each place `at` in a step of four words and each distance up
/// to 64.
fn two_byte_edits(text: &str, first: u8) -> impl Iterator<Item = String> + '_ {
    let places = (0..32).flat_map(|at| (1..=64).map(move |distance| (at, at + distance)));
    places.flat_map(move |(at, second)| {
        let edit = move |value| {
            let mut bytes = text.as_bytes().to_vec();
            (bytes[at], bytes[second]) = (first, value);
            String::from_utf8(bytes).expect("ascii")
        };
        (b' '..=b'~').map(edit).filter(move |t| t != text)
    })
}

// TICKET-9, VIEW-6 (D26-19): a change of two bytes of a text, at each distance up to 64 bytes and
// at each place in a step of the hash, gives another hash, in the hash of a long text and in the
// hash of each input of the cache: the cache never gives the kinds of the old text.
#[test]
fn a_change_of_two_bytes_changes_the_hash() {
    let texts = [
        "    /// The hash of a long text, as `stamp` counts it: four words of eight bytes in a step,\n    fn one(&self) -> u64 { self.0 }\n        let (steps, rest) = bytes.as_chunks::<32>();\n",
        "//! The same char of a text, and the same char of another text: (a, b) and [c, d] and \"e\".\n//! A second line.\n",
    ];
    assert!(
        texts.iter().all(|t| t.len() > 96),
        "room for each place and distance"
    );
    for (text, first) in texts.iter().zip(*b"(\"") {
        let (long, short) = (stamp_text(text), stamp(text));
        let same: Vec<String> = two_byte_edits(text, first)
            .filter(|t| stamp_text(t) == long || stamp(t.as_str()) == short)
            .take(3)
            .collect();
        assert!(same.is_empty(), "texts with the old hash: {same:#?}");
    }
}
