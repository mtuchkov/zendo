use super::Sum;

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

/// The text of `bytes` with the words `a` and `b`, of 8 bytes each, swapped.
fn swapped(text: &[u8], a: usize, b: usize) -> Vec<u8> {
    let mut words: Vec<[u8; 8]> = text.as_chunks::<8>().0.to_vec();
    words.swap(a, b);
    words.concat()
}

// A6b draft (read off the loop), A6W-42, A6W-53: a change of the top bit of one word and of bit 28
// or bit 63 of the next word, or of the next word of its lane, or of the two top bits of a word and of a byte of the
// next, changes the sum, at each word of a block.
#[test]
fn a_change_of_two_bits_in_two_words_changes_the_sum() {
    let text = bytes(64 << 10);
    let whole = Sum::of(&text);
    let pairs = (0..text.len() / 8 - 4).flat_map(|word| {
        [
            (word, word + 1, 3, 0x10),
            (word, word + 4, 3, 0x10),
            (word, word + 4, 7, 0x80),
            (word, word + 1, 7, 0x80),
        ]
    });
    for (word, next, byte, bit) in pairs {
        let mut changed = text.clone();
        changed[8 * word + 7] ^= 0x80;
        changed[8 * next + byte] ^= bit;
        assert_ne!(
            Sum::of(&changed),
            whole,
            "words {word} and {next}, bit {bit:#x} of byte {byte}"
        );
    }
    assert_ne!(Sum::of(b"abcdefg\xE1abcd"), Sum::of(b"abcdefgaabct"));
    for (top, next) in [(0xC0u8, 0x01u8), (0x40, 0x80), (0xC0, 0xFF)] {
        let mut changed = text.clone();
        changed[8 * 100 + 7] ^= top;
        changed[8 * 101 + 2] ^= next;
        assert_ne!(Sum::of(&changed), whole, "bits {top:#x} and {next:#x}");
    }
}

// A6b draft (read off the loop), A6W-42: two words swapped, near or far, change the sum; a plain
// xor or a plain sum of the words would keep it.
#[test]
fn two_swapped_words_change_the_sum() {
    let text = bytes(1024);
    let whole = Sum::of(&text);
    for other in 1..64 {
        assert_ne!(
            Sum::of(&swapped(&text, 0, other)),
            whole,
            "words 0 and {other}"
        );
        assert_ne!(
            Sum::of(&swapped(&text, 37, 37 + other)),
            whole,
            "words 37 and {}",
            37 + other
        );
    }
}

// A6b draft (read off the loop), A6W-42: a text shifted by whole words, with the same bytes and
// the same length, has another sum.
#[test]
fn a_text_shifted_by_words_has_another_sum() {
    let text = bytes(1024);
    let whole = Sum::of(&text);
    for words in 1..16 {
        let mut shifted = text.clone();
        shifted.rotate_left(8 * words);
        assert_ne!(Sum::of(&shifted), whole, "shifted by {words} words");
    }
}
