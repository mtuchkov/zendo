//! `f3` a new file and `f4` a new folder, from the file tree. The field starts with the folder of the
//! selection; `tab` completes a folder name.
use super::{FilePrompt, Library, Out};
use crate::core::shared::FileOp;
use std::path::{Path, PathBuf};

impl Library {
    /// `f3` or `f4` in the tree.
    /// `at`: the folder of the selection of the tree, with a `/` at the end; empty at the root.
    pub(super) fn ask_new(&mut self, folder: bool, at: String) {
        self.prompt = Some(if folder {
            FilePrompt::NewFolder(at.into())
        } else {
            FilePrompt::NewFile(at.into())
        });
    }

    /// A new file; a name without an extension is a markdown note with its title.
    pub(super) fn make_file(&mut self, root: &Path, text: &str) -> Option<Out> {
        let path = match inside(root, text) {
            Ok(p) if text.ends_with('/') => {
                return super::out::flash(format!("give a file name after {}", p.display()));
            }
            Ok(p) => p,
            Err(e) => return super::out::flash(e),
        };
        let path = if path.extension().is_none() {
            path.with_extension("md")
        } else {
            path
        };
        // The first text of the file: the template of its folder with the title in it, a title,
        // or nothing for a file that is not markdown.
        let markdown = path.extension().is_some_and(|e| e == "md");
        let rel = path.strip_prefix(root).unwrap_or(&path);
        let template = self
            .structure
            .as_ref()
            .filter(|_| markdown)
            .and_then(|st| st.template_for(rel))
            .map(|t| root.join(t));
        let title = markdown.then(|| title_of_name(&path));
        Some(Out::File(FileOp::Make {
            path,
            title,
            template,
        }))
    }

    /// The runtime made the file `path` with the text `body`: the lists have it, with no read.
    pub(super) fn made(&mut self, path: &Path, body: &str, at: chrono::DateTime<chrono::Local>) {
        self.has_text(path.to_path_buf(), &body.into(), at);
        self.as_is = self.as_is.take().filter(|p| *p == path);
    }

    /// A new folder. The text view shows it, also while it is empty (FILES-17).
    pub(super) fn make_folder(&mut self, root: &Path, text: &str) -> Option<Out> {
        let path = match inside(root, text) {
            Ok(p) => p,
            Err(e) => return super::out::flash(e),
        };
        Some(Out::File(FileOp::MakeFolder { path }))
    }
}

/// A path of the repository from a typed text, or why not.
fn inside(root: &Path, text: &str) -> Result<PathBuf, String> {
    let t = text.trim().trim_start_matches('/');
    if t.is_empty() || t.split('/').any(|p| p == "..") {
        return Err("give a path inside the repository".into());
    }
    Ok(root.join(t))
}

/// A title from a file name: `audit-log.md` → `Audit log`.
fn title_of_name(path: &Path) -> String {
    let words = path
        .file_stem()
        .map(|s| s.to_string_lossy().replace(['-', '_'], " "))
        .unwrap_or_default();
    let mut cs = words.chars();
    cs.next()
        .map(|c| c.to_uppercase().chain(cs).collect())
        .unwrap_or_default()
}
