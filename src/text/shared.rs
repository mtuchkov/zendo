//! A text that several parts of the model hold with no copy (BUDGET-1): the loglet of a document,
//! the library, the writes that wait and the command of a write share the text of one save. A
//! clone counts a reference; a view of the start of the text shares it too.
use std::fmt;
use std::fmt::{Debug, Display, Formatter};
use std::ops::Deref;
use std::sync::Arc;

/// The text `all[..len]`, shared, and the number of its lines when its maker counted them.
#[derive(Clone, Default)]
pub struct Shared {
    all: Arc<String>,
    len: usize,
    lines: Option<usize>,
}

impl Shared {
    /// The text with no copy of its bytes.
    pub fn new(text: String) -> Self {
        Self {
            len: text.len(),
            all: Arc::new(text),
            lines: None,
        }
    }

    /// The text with the number of its lines as `Note::line_count` counts them, which its maker
    /// knew: a reader takes the count with no read of the text (BUDGET-1).
    pub fn counted(text: String, lines: usize) -> Self {
        Self {
            lines: Some(lines),
            ..Self::new(text)
        }
    }

    /// The lines of the text, when its maker counted them.
    pub fn lines(&self) -> Option<usize> {
        self.lines
    }

    /// The bytes of the text, emptied for a new text, when no other part holds them: the new text
    /// takes memory that is in use already, with no new pages (BUDGET-1). While another part holds
    /// the text, the text stays as it is: none.
    pub fn reuse(self) -> Option<String> {
        Arc::try_unwrap(self.all).ok().map(|mut bytes| {
            bytes.clear();
            bytes
        })
    }

    /// The text with the new line after it, of `lines` lines, with no copy, when its bytes hold that
    /// new line: the text of a save after its text with no new line (BUDGET-1).
    pub fn and_new_line(&self, lines: usize) -> Option<Self> {
        (self.all.as_bytes().get(self.len) == Some(&b'\n')).then(|| Self {
            all: Arc::clone(&self.all),
            len: self.len + 1,
            lines: Some(lines),
        })
    }

    /// The bytes that the text has room for.
    pub fn capacity(&self) -> usize {
        self.all.capacity()
    }

    /// The place of the bytes: two texts that live at the same time in two places have two places.
    pub fn place(&self) -> usize {
        self.all.as_ptr() as usize
    }

    /// The start of the text up to the byte `end`, with no copy. `end` is on a char boundary of the
    /// text.
    pub fn start(&self, end: usize) -> Self {
        assert!(
            self.is_char_boundary(end),
            "the end of a view is a char boundary of the text"
        );
        Self {
            all: Arc::clone(&self.all),
            len: end,
            lines: self.lines.filter(|_| end == self.len),
        }
    }

    /// The text without the new lines at its end, with no copy.
    pub fn trim_new_lines(&self) -> Self {
        self.start(self.trim_end_matches('\n').len())
    }

    pub fn as_str(&self) -> &str {
        self
    }

    /// The two are one text in one place: true with no compare of the bytes.
    pub fn same(a: &Shared, b: &Shared) -> bool {
        Arc::ptr_eq(&a.all, &b.all) && a.len == b.len
    }
}

/// Room for a text of `bytes` bytes, with its pages written: a text made in it takes no new pages
/// (BUDGET-1). The runtime makes it off the loop.
pub fn spare(bytes: usize) -> String {
    let mut room = " ".repeat(bytes);
    room.clear();
    room
}

impl Deref for Shared {
    type Target = str;

    fn deref(&self) -> &str {
        &self.all[..self.len]
    }
}

impl AsRef<str> for Shared {
    fn as_ref(&self) -> &str {
        self
    }
}

impl From<String> for Shared {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

impl From<&String> for Shared {
    fn from(text: &String) -> Self {
        Self::new(text.clone())
    }
}

impl From<&str> for Shared {
    fn from(text: &str) -> Self {
        Self::new(text.to_string())
    }
}

/// Two texts are equal by their bytes; one text in one place is equal with no compare.
impl PartialEq for Shared {
    fn eq(&self, other: &Self) -> bool {
        Self::same(self, other) || **self == **other
    }
}

impl Eq for Shared {}

impl PartialEq<str> for Shared {
    fn eq(&self, other: &str) -> bool {
        **self == *other
    }
}

impl PartialEq<&str> for Shared {
    fn eq(&self, other: &&str) -> bool {
        **self == **other
    }
}

impl PartialEq<String> for Shared {
    fn eq(&self, other: &String) -> bool {
        **self == **other
    }
}

impl Debug for Shared {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&**self, f)
    }
}

impl Display for Shared {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self)
    }
}

impl serde::Serialize for Shared {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self)
    }
}

impl<'de> serde::Deserialize<'de> for Shared {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(Self::new)
    }
}

#[cfg(test)]
#[path = "shared_tests.rs"]
mod tests;
