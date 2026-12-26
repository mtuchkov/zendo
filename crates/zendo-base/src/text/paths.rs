//! The lexical form of a path (TABS-6, TABS-21).
use std::path::{Path, PathBuf};

/// The path `p` without `.` and without `name/..`, with no look at the disk: a link can name a
/// file through `..`, and the key of its tab names the file (TABS-6, TABS-21). Through a linked
/// folder `link/..` is not the folder of the link, so it serves only paths with no link in them or
/// paths that the runtime resolved already, as the target of a link (LINK-2).
pub fn lexical(p: &Path) -> PathBuf {
    use std::path::Component;
    p.components().fold(PathBuf::new(), |mut out, part| {
        match part {
            Component::CurDir => {}
            Component::ParentDir
                if matches!(out.components().next_back(), Some(Component::Normal(_))) =>
            {
                out.pop();
            }
            // `..` of the root is the root.
            Component::ParentDir if out.has_root() => {}
            part => out.push(part),
        }
        out
    })
}

#[cfg(test)]
#[path = "paths_tests.rs"]
mod tests;
