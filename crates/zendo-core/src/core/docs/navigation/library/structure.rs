//! What the library gives the file tree and takes from it: the changes of the notes, the marks of
//! the changed files, the project structure, and the file actions that the tree asks for, with the
//! popup before one in a worktree view (FILES-37, FILES-69).
use super::{Library, Out, TreeAct};
use crate::core::shared::Ticket;
use crate::core::shared::structure::Structure;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

impl Library {
    /// The project structure, as the last read of `project-structure.toml` gave it: the chat, the
    /// templates, find and the new files read it; the unit tests read it here.
    #[cfg(test)]
    pub fn structure(&self) -> Option<&Structure> {
        self.structure.as_ref()
    }

    /// The templates that the structure names, each with the folder of the entry that uses it for
    /// new documents (STRUCT-13).
    pub fn templates(&self) -> Vec<(String, String)> {
        let named = self.structure.iter().flat_map(Structure::templates);
        named
            .map(|(t, at)| (t.to_string(), at.to_string()))
            .collect()
    }

    /// The rules of the structure for the file `rel` of the repository: the project rules first,
    /// then each folder; empty with no structure (STRUCT-1).
    pub fn rules_for(&self, rel: &Path) -> String {
        self.structure
            .as_ref()
            .map(|s| s.rules_for(rel))
            .unwrap_or_default()
    }

    /// The word limit of the file `rel` of the repository that the structure sets (LENGTH-1).
    pub fn words_for(&self, rel: &Path) -> Option<usize> {
        self.structure.as_ref().and_then(|s| s.words_for(rel))
    }

    /// The forms of a requirement ID that the structure names (FIND-34).
    pub fn tag_patterns(&self) -> Vec<String> {
        let set = self
            .structure
            .as_ref()
            .and_then(|s| s.project.tag_patterns.clone());
        set.unwrap_or_default()
    }

    /// The documents, the newest first, each with its title (FIND-2).
    pub fn titles(&self) -> Vec<(PathBuf, String)> {
        let notes = self.notes.value().iter();
        notes.map(|n| (n.path.clone(), n.title.clone())).collect()
    }

    /// The notes of the notes folder with the day of today, when they or the day changed since the
    /// tree took them last (FILES-58, FILES-69).
    pub(super) fn notes_due(&mut self) -> Option<Out> {
        (self.notes_rev != self.notes_given).then(|| {
            self.notes_given = self.notes_rev;
            Out::Notes {
                notes: self.notes_of_folder(),
                today: self.today,
            }
        })
    }

    /// The notes of the notes folder, the newest first, for the Notes view: the path of each from
    /// the root of the repository, its title, and the day of its last change (FILES-69).
    fn notes_of_folder(&self) -> Vec<(PathBuf, String, chrono::NaiveDate)> {
        let ours = self
            .notes
            .value()
            .iter()
            .filter(|n| n.path.starts_with(&self.store.dir));
        ours.map(|n| {
            (
                n.path
                    .strip_prefix(&self.store.root)
                    .unwrap_or(&n.path)
                    .to_path_buf(),
                n.title.clone(),
                n.modified.date_naive(),
            )
        })
        .collect()
    }

    /// The open document, from the root of the repository.
    pub fn current_rel(&self) -> Option<PathBuf> {
        Some(self.store.rel(self.current.as_ref()?).to_path_buf())
    }

    /// The path `path` from the root of the repository, when it is in the repository.
    pub fn in_root(&self, path: &Path) -> Option<PathBuf> {
        path.strip_prefix(&self.store.root)
            .ok()
            .map(Path::to_path_buf)
    }

    /// The notes changed, or the day: the Notes view of the tree lists them again (FILES-69).
    pub(super) fn notes_changed(&mut self) {
        self.notes_rev += 1;
    }

    /// The ticket of a new ask for the marks of the tree, and the ticket of the ask that it
    /// replaces, which is cancelled (TICKET-6).
    pub(super) fn mark_ticket(&mut self) -> (Ticket, Option<Ticket>) {
        self.marks.start()
    }

    /// The files that changed since the last visit that counted, as the answer of the ask
    /// `ticket` told: they get a mark in the tree. An older answer is discarded (TICKET-1).
    pub(super) fn mark_changed(&mut self, ticket: Ticket, changed: BTreeSet<PathBuf>) {
        self.marks.resolve(ticket, changed);
    }

    /// The files with a mark in the tree (Δ).
    pub fn marked(&self) -> &BTreeSet<PathBuf> {
        self.marks.value()
    }

    /// A file action from the tree; `at` is the folder of the selection of the tree, where a new
    /// file or folder starts. While the agent of a worktree that a worktree view shows answers
    /// (`works`), a popup asks first (FILES-37).
    pub(super) fn tree_act(&mut self, act: TreeAct, works: bool, at: String) -> Option<Out> {
        if works {
            self.worktree.confirm = Some(act);
            return None;
        }
        self.run_tree_act(act, at)
    }

    fn run_tree_act(&mut self, act: TreeAct, at: String) -> Option<Out> {
        match act {
            TreeAct::File(rel, what) => self.ask_file(rel, what),
            TreeAct::New { folder } => {
                self.ask_new(folder, at);
                None
            }
        }
    }

    /// The popup is open: `y` goes on with the action; any other key drops it.
    pub(super) fn key_confirm(&mut self, yes: bool, at: String) -> Option<Out> {
        let act = self.worktree.confirm.take()?;
        if yes {
            self.run_tree_act(act, at)
        } else {
            None
        }
    }

    /// The text of the popup, for agent session `session`, from 0; `yes` is the name of the key
    /// of `yes` in the keymap (KEYMAP-11).
    pub fn confirm_text(&self, session: usize, yes: &str) -> Option<String> {
        let act = self.worktree.confirm.as_ref()?;
        let n = session + 1;
        Some(format!(
            "The agent of session {n} works in this worktree and can change the same files. Go on with the {}? {yes} yes · any other key no",
            act.name()
        ))
    }
}
