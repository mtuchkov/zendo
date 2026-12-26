//! What the library tells its parent (COMP-3, ADR 0008): the library changes its own fields; an
//! out-message is for what it cannot reach, and its commands go up as `Out::Do`. The out-message
//! is plain data of `library_io`, so that the root takes it with no type of the library.
pub use crate::core::shared::library_io::Out;

/// The words of the flash line, as the out of a step of the library.
pub(super) fn flash(text: impl Into<String>) -> Option<Out> {
    Some(Out::Flash(text.into()))
}
