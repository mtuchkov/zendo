use super::*;

/// A text of `n` bytes with no period of a word.
fn bytes(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i * 7 % 251) as u8).collect()
}

// A6b draft (read off the loop), A6W-33: the same bytes have the same sum in any chunks, also
// chunks that end inside a word.
#[test]
fn the_sum_does_not_depend_on_the_chunks() {
    let text = bytes(1000);
    let whole = Sum::of(&text);
    for size in [1, 3, 7, 8, 9, 64, 999] {
        let mut sum = Sum::default();
        text.chunks(size).for_each(|chunk| sum.update(chunk));
        assert_eq!(sum.end(), whole, "chunks of {size}");
    }
}

// A6b draft (read off the loop), A6W-22, A6W-33: a change of any one byte changes the sum, in a
// whole word and in the last bytes, and so does a longer text of zeros.
#[test]
fn a_change_of_one_byte_changes_the_sum() {
    let text = bytes(1003);
    let whole = Sum::of(&text);
    for at in [0, 5, 8, 500, 999, 1000, 1002] {
        let mut changed = text.clone();
        changed[at] ^= 0x20;
        assert_ne!(Sum::of(&changed), whole, "byte {at}");
    }
    assert_ne!(Sum::of(&[0; 8]), Sum::of(&[0; 16]));
    assert_ne!(Sum::of(&[0; 3]), Sum::of(&[0; 4]));
}
