//! A file and its backup `name~`, as the core knows them (chapter 14 of the zendo book). The
//! types hold no path and no handle: the runtime reads and writes the file (MODEL-2, MODEL-5).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hash(pub [u8; 32]);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileText {
    pub text: String,
    pub hash: Hash,
}

/// A file and its backup `name~`, as the runtime found them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stored {
    pub file: Option<FileText>,
    pub backup: Option<String>,
}
