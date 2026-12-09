//! A text that several parts of the model hold with no copy (BUDGET-1): the loglet of a document,
//! the library, the writes that wait and the command of a write share the text of one save. A
//! clone counts a reference; a view of the start of the text shares it too.
use std::sync::Arc;

/// The text `all[..len]`, shared.
#[derive(Clone, Default)]
pub struct Shared {
    all: Arc<String>,
    len: usize,
}

impl Shared {
    /// The text with no copy of its bytes.
    pub fn new(text: String) -> Self {
        Self { len: text.len(), all: Arc::new(text) }
    }

    /// The start of the text up to the byte `end`, with no copy. `end` is on a char boundary of the
    /// text.
    pub fn start(&self, end: usize) -> Self {
        assert!(self.is_char_boundary(end), "the end of a view is a char boundary of the text");
        Self { all: Arc::clone(&self.all), len: end }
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

impl std::ops::Deref for Shared {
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

impl std::fmt::Debug for Shared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&**self, f)
    }
}

impl std::fmt::Display for Shared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
