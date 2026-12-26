//! A column of zendo, in chars, and a column of the server, in the units of its encoding (ADR
//! 0037; part of NAV-2: the place of a name).

use super::{Encoding, from_server, path_of, to_server, uri};
#[cfg(unix)]
use std::ffi::OsStr;
use std::path::Path;

/// A line with chars of one to four bytes, and of one and two UTF-16 units.
const LINE: &str = "aé漢😀b";

#[test]
fn the_encoding_comes_from_the_name_that_the_server_gives() {
    assert_eq!(Encoding::of(Some("utf-8")), Encoding::Utf8);
    assert_eq!(Encoding::of(Some("utf-16")), Encoding::Utf16);
    assert_eq!(
        Encoding::of(None),
        Encoding::Utf16,
        "the default of the protocol"
    );
    assert_eq!(
        Encoding::of(Some("utf-32")),
        Encoding::Utf16,
        "zendo offers no other encoding"
    );
}

#[test]
fn a_char_column_becomes_bytes_or_utf16_units() {
    let cases = [
        (0, 0, 0),
        (1, 1, 1),
        (2, 3, 2),
        (3, 6, 3),
        (4, 10, 5),
        (5, 11, 6),
    ];
    for (column, bytes, units) in cases {
        assert_eq!(
            to_server(LINE, column, Encoding::Utf8),
            bytes,
            "utf-8 of char {column}"
        );
        assert_eq!(
            to_server(LINE, column, Encoding::Utf16),
            units,
            "utf-16 of char {column}"
        );
    }
}

#[test]
fn a_column_beyond_the_end_of_the_line_is_its_end() {
    assert_eq!(to_server(LINE, 99, Encoding::Utf8), 11);
    assert_eq!(to_server(LINE, 99, Encoding::Utf16), 6);
    assert_eq!(from_server(LINE, 99, Encoding::Utf8), 5);
    assert_eq!(from_server(LINE, 99, Encoding::Utf16), 5);
    assert_eq!(from_server("", 3, Encoding::Utf16), 0);
}

#[test]
fn a_server_column_becomes_a_char_column() {
    let cases = [
        (0, 0, 0),
        (1, 1, 1),
        (3, 2, 2),
        (6, 3, 3),
        (10, 4, 5),
        (11, 5, 6),
    ];
    for (bytes, column, units) in cases {
        assert_eq!(
            from_server(LINE, bytes, Encoding::Utf8),
            column,
            "char of byte {bytes}"
        );
        assert_eq!(
            from_server(LINE, units, Encoding::Utf16),
            column,
            "char of unit {units}"
        );
    }
}

#[test]
fn a_column_inside_a_char_is_the_start_of_the_char() {
    assert_eq!(from_server(LINE, 4, Encoding::Utf8), 2, "a byte inside 漢");
    assert_eq!(
        from_server(LINE, 4, Encoding::Utf16),
        3,
        "the second unit of 😀"
    );
}

#[test]
fn a_path_and_its_uri_go_both_ways() {
    let path = Path::new("/home/a b/src/é#1%.rs");
    let uri = uri(path);
    assert_eq!(uri, "file:///home/a%20b/src/%C3%A9%231%25.rs");
    assert_eq!(path_of(&uri).as_deref(), Some(path));
    assert_eq!(
        path_of("file:///a/b%2Fc.rs").as_deref(),
        Some(Path::new("/a/b/c.rs"))
    );
    assert_eq!(
        path_of("file://localhost/x.rs").as_deref(),
        Some(Path::new("/x.rs"))
    );
    assert_eq!(path_of("untitled:x"), None);
}

#[cfg(unix)]
#[test]
fn a_path_that_is_no_utf8_keeps_its_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let path = Path::new(OsStr::from_bytes(b"/r/a\xffb.rs"));
    assert_eq!(uri(path), "file:///r/a%FFb.rs");
    assert_eq!(path_of("file:///r/a%FFb.rs").as_deref(), Some(path));
}
