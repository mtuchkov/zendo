//! The plain data of the tab row of the note pane that the screen draws and the runtime answers
//! (TABS-5, TABS-12, TABS-21, TABS-22; docs/zendo/panes/tab-colors.md): the paths of the tabs and
//! the active one, whose file each tab shows, the files that a question names, and the facts of the
//! disk that the runtime finds. The tabs of the docs group decide; no model lives here.
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// What the tab row draws of the tabs: the path of each tab, and the active one (TABS-5, TABS-12).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TabsView {
    pub paths: Vec<String>,
    pub active: usize,
}

/// What the tab row draws of whose files the tabs show (TABS-21, TABS-22, VIEW-1): the files of the
/// last answer, and whose each one is, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WhoseView<'a> {
    pub files: &'a Files,
    pub whose: &'a [Whose],
}

impl WhoseView<'_> {
    /// Whose the file `file` of the tab `path` of the checkout `checkout` is, when the answer named
    /// that tab with that file.
    pub fn of(&self, checkout: &Path, path: &str, file: &Path) -> Option<Whose> {
        let i = self
            .files
            .tabs
            .iter()
            .position(|(p, f)| p == path && f == file)
            .filter(|_| self.files.checkout == checkout)?;
        self.whose.get(i).copied()
    }
}

/// Whose file a tab shows: the color of the tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Whose {
    /// The checkout of the session owns it: the plain colors of a tab (TABS-5). A tab whose class
    /// is not known yet has them too.
    #[default]
    Ours,
    /// The checkout of the session holds it, but git ignores it or a submodule holds it: the
    /// foreign color (TABS-22).
    Foreign,
    /// Outside the checkout of the session, also in another checkout whose folder is in it: the
    /// danger color (TABS-6, TABS-21).
    Outside,
}

/// What the disk tells of the file of a tab, as the runtime found it; `whose` makes the class of
/// it (TABS-21, TABS-22).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// The path of the file, without `.` and `name/..`, is in the checkout of the session. The
    /// other facts are found only then.
    pub inside: bool,
    /// The file is in the `.git` folder of the checkout.
    pub in_git: bool,
    /// The `.git` of the outermost folder between the checkout and the file that has one of its
    /// own.
    pub nested: Option<Nested>,
    /// The file is there, and the rules of git ignore it.
    pub ignored: bool,
}

/// The `.git` of a folder in the checkout, also as a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nested {
    /// A `.git` file that names the git folder of a linked worktree: it has a `commondir` file, or
    /// it is in a folder `worktrees`.
    Worktree,
    /// Any other `.git` file, as git keeps a submodule.
    GitFile,
    /// A `.git` folder of a folder that `.gitmodules` of the checkout names.
    Listed,
    /// A `.git` folder of a folder that `.gitmodules` does not name.
    Unlisted,
}

/// The files that a question names: the checkout of the session, and for each tab its path and
/// the file that it shows; with the facts of the disk that the question is for, as the looks of the
/// core found them: a change of them asks again, so the class follows the disk with no look of its
/// own (TABS-21, TABS-22).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Files {
    pub checkout: PathBuf,
    pub tabs: Vec<(String, PathBuf)>,
    /// The tabs whose file the last look did not find.
    pub missing: Vec<String>,
    /// When the head of git moved last: a checkout of another branch, a pull.
    pub head: Option<SystemTime>,
    /// The number of the walks of the tree that came: one follows each change of the rules of git.
    pub walks: u64,
    /// The stamps of the files of the rules of git that the last answer listed, as a look found
    /// them: an edit of one asks again, also with the tree hidden.
    pub stamps: Vec<(PathBuf, Option<(SystemTime, u64)>)>,
}
