//! The rows of the tree are made once for each change of what they are made of, not each frame
//! (BUDGET-1): the files and the folders, the view, the file name filter, the open folders, the
//! structure, the worktree and the notes. `update` makes them (`Tree::settle`, MODEL-3); a draw
//! only reads them.
use super::listing::Need;
use super::{BTreeSet, PathBuf, Rc, Row, Structure, Tree, View};
use std::borrow::Cow;

/// What the rows are made of: each field of the tree that `Tree::rows` reads. A call compares it,
/// borrowed, with what the last rows were made of.
#[derive(PartialEq)]
pub(super) struct Inputs<'a> {
    /// The number of changes of the files and the folders.
    files: u64,
    view: View,
    find: Option<Cow<'a, str>>,
    find_regex: bool,
    /// The number of changes of the open folders.
    opened: u64,
    worktree: Cow<'a, Option<PathBuf>>,
    main_checkout: bool,
    structure: Cow<'a, Option<Structure>>,
    named_files: Cow<'a, BTreeSet<PathBuf>>,
    notes: Cow<'a, Option<PathBuf>>,
    notes_files: Cow<'a, [PathBuf]>,
    notes_view: Cow<'a, [Row]>,
}

impl Inputs<'_> {
    fn owned(self) -> Inputs<'static> {
        let Inputs {
            files,
            view,
            find,
            find_regex,
            opened,
            worktree,
            main_checkout,
            structure,
            named_files,
            notes,
            notes_files,
            notes_view,
        } = self;
        Inputs {
            files,
            view,
            find: find.map(|f| Cow::Owned(f.into_owned())),
            find_regex,
            opened,
            worktree: Cow::Owned(worktree.into_owned()),
            main_checkout,
            structure: Cow::Owned(structure.into_owned()),
            named_files: Cow::Owned(named_files.into_owned()),
            notes: Cow::Owned(notes.into_owned()),
            notes_files: Cow::Owned(notes_files.into_owned()),
            notes_view: Cow::Owned(notes_view.into_owned()),
        }
    }
}

/// The rows of the tree, with what they were made of.
pub(super) type Shown = Option<(Inputs<'static>, Rc<[Row]>)>;

impl Tree {
    /// The rows of the tree: the ones that `settle` made when nothing changed since, else new ones.
    pub fn rows(&self) -> Rc<[Row]> {
        match &self.shown {
            Some((was, rows)) if *was == self.inputs() => Rc::clone(rows),
            _ => self.make_rows().into(),
        }
    }

    /// Makes what the view needs of the files and the rows, when what they are made of changed;
    /// `update` calls it at the end of each message.
    pub fn settle(&mut self) {
        self.listing.make(self.need());
        if !self
            .shown
            .as_ref()
            .is_some_and(|(was, _)| *was == self.inputs())
        {
            let rows: Rc<[Row]> = self.make_rows().into();
            self.shown = Some((self.inputs().owned(), rows));
        }
    }

    /// What the view needs of the files: the tree of the folders and the files, the tree of the
    /// files, and while the filter is on, the lower-case paths.
    pub(super) fn need(&self) -> Need {
        let (sections, notes) = (self.structured().is_some(), self.view == View::Notes);
        let bare = self.view.is_worktree() || sections;
        Need {
            full: !bare && !notes,
            bare,
            lower: self.find.is_some(),
        }
    }

    pub(super) fn inputs(&self) -> Inputs<'_> {
        Inputs {
            files: self.listing.rev(),
            view: self.view,
            find: self.find.as_deref().map(Cow::Borrowed),
            find_regex: self.find_regex,
            opened: self.opened.rev(),
            worktree: Cow::Borrowed(&self.worktree),
            main_checkout: self.main_checkout,
            structure: Cow::Borrowed(&self.structure),
            named_files: Cow::Borrowed(&self.named_files),
            notes: Cow::Borrowed(&self.notes),
            notes_files: Cow::Borrowed(&self.notes_files),
            notes_view: Cow::Borrowed(&self.notes_view),
        }
    }
}
