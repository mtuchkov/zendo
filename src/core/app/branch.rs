//! The branch of the context (docs/zendo/files/files-branch.md): the top line names the branch of
//! the checkout of the active agent session, of the open document while the note pane has the focus,
//! and of the view while the file tree has the focus; the float names the branch of its note.
use super::version::Other;
use super::*;
use crate::docs::tree::worktree;

impl App {
    /// The branch in the top line (FILES-59, FILES-60, FILES-61).
    pub fn top_branch(&self) -> Option<String> {
        match self.focus {
            Focus::Tree if self.state.tree => self.view_branch(),
            Focus::Note if matches!(self.writer.mode(), Mode::Read | Mode::Write) => self.doc_branch(),
            _ => self.session_branch(),
        }
    }

    /// The branch of the checkout of the active agent session: its worktree, or the main checkout
    /// while it has none (FILES-59).
    pub fn session_branch(&self) -> Option<String> {
        match self.files.worktree_of(self.state.session) {
            Some(wt) => self.files.branch_at(&self.cfg.root.join(wt)),
            None => self.main_branch(),
        }
    }

    /// The branch of the checkout of the document on the screen: the version that `m` or `u` shows
    /// (FILES-63), the note in write mode, else the open document. A new note goes to the checkout of
    /// the session (FILES-49, FILES-62).
    pub fn doc_branch(&self) -> Option<String> {
        let path = match (self.files.peek().on, self.writer.mode()) {
            (Some(Other::Main), _) => return Some("main".into()),
            (Some(Other::Disk), _) => return self.main_branch(),
            (None, Mode::Write) => self.writer.path().map(PathBuf::as_path),
            (None, _) => self.files.current_path(),
        };
        path.map_or_else(|| self.session_branch(), |p| self.branch_at(p))
    }

    /// The branch of the checkout that the view of the tree lists; none in a worktree view while
    /// the session has no worktree (FILES-61, FILES-64).
    fn view_branch(&self) -> Option<String> {
        let tree = self.files.tree();
        match tree.view.is_worktree() {
            true => tree.worktree.as_ref().and_then(|wt| self.files.branch_at(&self.cfg.root.join(wt))),
            false => self.main_branch(),
        }
    }

    /// The branch of the checkout that holds a file: a worktree, the main checkout, or another repo.
    fn branch_at(&self, p: &Path) -> Option<String> {
        let rel = p.strip_prefix(&self.cfg.root).ok().map(|r| r.to_string_lossy().into_owned());
        match rel {
            Some(r) if worktree::split(&r).is_none() => self.main_branch(),
            _ => self.files.branch_at(p),
        }
    }

    /// The branch of the main checkout, as the last look at the disk found it; the branch of the
    /// start where git does not say it (FILES-65).
    fn main_branch(&self) -> Option<String> {
        self.files.branch_at(&self.cfg.root).or_else(|| self.files.branch().filter(|b| !b.is_empty()).map(str::to_string))
    }

    /// The paths that the screen names and whose file can be gone: the files of the chips in the
    /// chat input, the recent files, and the last document of each agent session in its checkout.
    pub(crate) fn named_paths(&self) -> Vec<PathBuf> {
        let root = &self.cfg.root;
        let chips = self.composer().chips().iter().filter_map(|c| c.attach.as_ref()).map(|a| a.path().to_path_buf());
        let recent = self.state.recent.iter().map(|o| root.join(&o.path));
        let docs = self.state.session_docs.iter().map(|(n, last)| root.join(self.files.worktree_of(*n).unwrap_or_default()).join(&last.path));
        let mut paths: Vec<PathBuf> = chips.chain(recent).chain(docs).collect();
        paths.sort();
        paths.dedup();
        paths
    }

    /// The paths whose branch the screen can show: the main checkout, the worktree of each agent
    /// session and of the tree view, and a document in a worktree or outside the repository.
    pub(crate) fn branch_paths(&self) -> Vec<PathBuf> {
        let root = &self.cfg.root;
        let sessions = (1..SESSIONS).map(|n| root.join(worktree::rel(n)));
        let view = self.files.tree().worktree.as_ref().map(|wt| root.join(wt));
        let docs = [self.writer.path().cloned(), self.files.current().cloned()];
        let outside = |p: &PathBuf| p.strip_prefix(root).map_or(true, |rel| worktree::split(&rel.to_string_lossy()).is_some());
        std::iter::once(root.clone()).chain(sessions).chain(view).chain(docs.into_iter().flatten().filter(outside)).collect()
    }
}
