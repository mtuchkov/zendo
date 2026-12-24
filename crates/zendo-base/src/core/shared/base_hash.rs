//! The base of a write (WRITE-13), which the writes, the backups and the large documents name:
//! the hash of the bytes of a file, or the text that the model shares.
use crate::text::note_hash;
use crate::text::shared::Shared;
use std::fmt;
use std::fmt::{Debug, Formatter};

/// The base of a write (WRITE-13): the file as the model knows it, with the new lines at its end.
/// The base of a write of a document is the text of the file, which the model shares, and the
/// runtime compares the bytes of the file with it off the loop: the model makes no hash of it
/// (BUDGET-1). Another base is the hash of the bytes. The runtime writes only over a file of the
/// base (WRITE-10). WRITE-10 and WRITE-13 name a hash: a compare with the text is as strict.
#[derive(Clone)]
pub enum BaseHash {
    Hash([u8; 32]),
    Text(Shared),
}

fn digest(bytes: &[u8]) -> [u8; 32] {
    note_hash::digest(bytes)
}

impl BaseHash {
    pub fn of(text: &str) -> Self {
        Self::of_bytes(text.as_bytes())
    }

    pub fn of_bytes(bytes: &[u8]) -> Self {
        Self::Hash(digest(bytes))
    }

    /// The base of the text `text`, which the model shares: no hash is made now.
    pub fn shared(text: Shared) -> Self {
        Self::Text(text)
    }

    fn digest(&self) -> [u8; 32] {
        match self {
            Self::Hash(hash) => *hash,
            Self::Text(text) => digest(text.as_bytes()),
        }
    }

    /// The file with the bytes `bytes` has this base: the hash of the bytes, or the bytes of the
    /// text, with no hash.
    pub fn is_of(&self, bytes: &[u8]) -> bool {
        match self {
            Self::Hash(hash) => digest(bytes) == *hash,
            Self::Text(text) => text.as_bytes() == bytes,
        }
    }
}

/// Two bases are equal when their texts are, or else their hashes.
impl PartialEq for BaseHash {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Text(a), Self::Text(b)) => a == b,
            _ => self.digest() == other.digest(),
        }
    }
}

impl Eq for BaseHash {}

impl Debug for BaseHash {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hash(hash) => write!(f, "BaseHash({:02x?})", &hash[..4]),
            Self::Text(text) => write!(f, "BaseHash(a text of {} bytes)", text.len()),
        }
    }
}

#[cfg(test)]
#[path = "base_hash_tests.rs"]
mod tests;
