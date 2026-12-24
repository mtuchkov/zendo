//! The base of a write, alone (WRITE-10, WRITE-13).
use super::BaseHash;

// WRITE-10, WRITE-13, BUDGET-1 (A6R-23): the base of a write that holds the shared text of the
// file is the base of the hash of that text: the runtime takes the file with those bytes, and no
// other file.
#[test]
fn the_base_of_a_shared_text_is_the_base_of_its_hash() {
    let shared = BaseHash::shared("# A\n\ntext\n".into());
    assert_eq!(
        shared,
        BaseHash::of("# A\n\ntext\n"),
        "the same base as the hash of the text"
    );
    assert_ne!(shared, BaseHash::of("# A\n"));
    assert!(
        shared.is_of(b"# A\n\ntext\n") && BaseHash::of("# A\n\ntext\n").is_of(b"# A\n\ntext\n"),
        "the file with the bytes of the text"
    );
    assert!(
        !shared.is_of(b"# A\n\ntext") && !BaseHash::of("# A\n\ntext\n").is_of(b"# A\n"),
        "no file with other bytes"
    );
}
