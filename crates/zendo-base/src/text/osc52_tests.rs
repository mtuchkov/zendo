//! The base64 of the text of a copy.
use super::base64;

#[test]
fn base64_matches_known_values() {
    assert_eq!(base64(b"Man"), "TWFu");
    assert_eq!(base64(b"Ma"), "TWE=");
    assert_eq!(base64(b"M"), "TQ==");
    assert_eq!(base64("кэш".as_bytes()), "0LrRjdGI");
}
