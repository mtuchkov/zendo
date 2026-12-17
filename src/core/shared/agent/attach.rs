//! The files and images that go with a prompt of the agent.

use std::path::{Path, PathBuf};

/// A file or an image that goes with a prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attachment {
    File(PathBuf),
    Image(PathBuf),
}

impl Attachment {
    pub fn path(&self) -> &Path {
        match self {
            Attachment::File(p) | Attachment::Image(p) => p,
        }
    }

    /// An image by its file name; anything else is a file.
    pub fn of(path: PathBuf) -> Attachment {
        match image_mime(&path) {
            Some(_) => Attachment::Image(path),
            None => Attachment::File(path),
        }
    }
}

pub fn image_mime(p: &Path) -> Option<&'static str> {
    match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "attach_tests.rs"]
mod tests;
