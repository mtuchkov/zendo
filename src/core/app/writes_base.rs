//! What a write of a document is built on (WRITE-13): the base that the runtime checks before the
//! write (WRITE-10), and the text that the model knows under it.
use crate::text::shared::Shared;

/// The base of a write (WRITE-13): the hash of the bytes of the file as the model knows it, with
/// the new lines at its end. The runtime writes only over a file with this hash (WRITE-10). The
/// base of a write of a document holds the text that the model shares: the runtime makes its hash,
/// or compares the bytes, off the loop (BUDGET-1).
#[derive(Clone)]
pub enum BaseHash {
    Hash([u8; 32]),
    Text(Shared),
}

fn digest(bytes: &[u8]) -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(bytes).into()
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

/// Two bases are equal when their hashes are.
impl PartialEq for BaseHash {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Text(a), Self::Text(b)) => a == b,
            _ => self.digest() == other.digest(),
        }
    }
}

impl Eq for BaseHash {}

impl std::fmt::Debug for BaseHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Hash(hash) => write!(f, "BaseHash({:02x?})", &hash[..4]),
            Self::Text(text) => write!(f, "BaseHash(a text of {} bytes)", text.len()),
        }
    }
}

/// What a write is built on (WRITE-13, WRITE-2): the text of the file, none for no file; with
/// `queued`, that text is the body of the write before it, which still waits or runs.
#[derive(Debug, PartialEq, Eq)]
pub struct Base {
    pub text: Option<Shared>,
    pub queued: bool,
}
