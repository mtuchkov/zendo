//! The file tree: views, the structure, opening files, the name filter.
use super::*;
use crate::keys::TreeAct as TreeKey;

impl App {
    pub fn toggle_tree(&mut self) {
        self.state.tree = !self.state.tree;
        self.save_state();
        if self.state.tree {
            self.apply_tree_view();
            self.scan_tree();
            self.mark_tree();
            self.follow_open_file();
            self.focus = Focus::Tree;
        } else if self.focus == Focus::Tree {
            self.focus = Focus::Note;
        }
    }

    /// While the tree shows, it shows the open document now, also when it did not change: the
    /// pane opens, the session changes, a file opens (FILES-58). Each draw follows other changes.
    pub fn follow_open_file(&mut self) {
        self.docs.files.follow_again();
        if self.state.tree {
            self.docs.files.follow_current();
        }
    }

    /// The saved tree view, else the structure when the repo has one, else docs.
    pub fn apply_tree_view(&mut self) {
        self.docs.files.apply_tree_view(&self.state.tree_view, self.state.tree_all);
    }

    /// The time of the next scan of the open tree.
    pub(crate) fn tree_stale_at(&self) -> Option<Instant> {
        self.docs.files.tree_stale_at(self.now.instant).filter(|_| self.state.tree)
    }

    /// Ask for `project-structure.toml` again.
    pub fn load_structure(&mut self) {
        self.out.push(Cmd::LoadStructure { root: self.cfg.root.clone() });
    }

    pub fn toggle_tree_filter(&mut self) {
        self.state.tree_view = self.docs.files.next_view(self.now.instant).to_string();
        self.save_state();
        self.scan_tree();
        self.docs.files.reveal_current();
    }

    /// A click on a letter of the view strip or a name of its hint; `o` (FILES-73, FILES-76).
    pub fn show_tree_view(&mut self, view: crate::docs::tree::View) {
        self.state.tree_view = self.docs.files.pick_view(view).to_string();
        self.save_state();
        self.scan_tree();
        self.docs.files.reveal_current();
        self.docs.files.first_view_row();
    }

    /// Enter on a tree row: open the file, or open / close the folder.
    pub fn tree_activate(&mut self, focus_note: bool) {
        match self.docs.files.activate() {
            Picked::Nothing => {}
            Picked::Deleted => self.flash("deleted in the worktree: it does not open"),
            Picked::File(rel) => {
                self.open_file(self.cfg.root.join(rel));
                if focus_note {
                    self.focus = Focus::Note;
                }
            }
        }
    }

    pub(crate) fn key_tree(&mut self, act: Option<TreeKey>) {
        let Some(act) = act.filter(|a| !self.docs.files.key_tree(*a)) else { return };
        let file = |a: &Self, what| TreeAct::File(a.docs.files.tree_file(), what);
        match act {
            TreeKey::Close => self.toggle_tree(),
            TreeKey::Open => self.tree_activate(true),
            TreeKey::Preview => self.tree_activate(false),
            TreeKey::View => self.toggle_tree_filter(),
            TreeKey::Notes => self.open_notes(),
            TreeKey::Delete => self.tree_act(file(self, 'd')),
            TreeKey::Rename => self.tree_act(file(self, 'r')),
            TreeKey::Move => self.tree_act(file(self, 'm')),
            TreeKey::NewFile => self.tree_act(TreeAct::New { folder: false }),
            TreeKey::NewFolder => self.tree_act(TreeAct::New { folder: true }),
            TreeKey::AddToChat => attach_tree_file(self),
            // FILES-69: `n` writes a new note in the Notes view.
            TreeKey::NewNote if self.docs.files.tree().view == crate::docs::tree::View::Notes => self.open_float(),
            TreeKey::Delta => self.toggle_delta(),
            TreeKey::Chat => self.toggle_chat(),
            _ => {}
        }
    }

    /// Typing in the file name filter of the tree.
    pub(crate) fn key_tree_find(&mut self, k: KeyEvent) {
        // The filter takes the keys of `[textbox]`; the files do the typing (TEXT-1).
        if let Some(changed) = self.field_action(&k, |a| a.docs.files.filter_field()) {
            if changed {
                self.docs.files.filter_changed();
            }
            return;
        }
        let act = self.keys.get::<crate::keys::ListAct>(&k);
        match self.docs.files.key_filter(k, act) {
            FilterKey::Done => {}
            FilterKey::Act(act) => self.tree_act(act),
            FilterKey::Open(rel) => {
                self.open_file(self.cfg.root.join(&rel));
                self.docs.files.reveal(&rel);
                self.focus = Focus::Note;
            }
        }
    }

    /// `[+]` or `[-]` in the head of the tree: open or close every folder (FILES-57).
    pub fn fold_all(&mut self, open: bool) {
        self.focus = Focus::Tree;
        self.did_by_mouse(crate::keys::Pane::Tree, if open { "expand_all" } else { "collapse_all" });
        if open { self.docs.files.expand_all() } else { self.docs.files.collapse_all() }
    }
}

/// `a` in the tree: the file goes to the chat as an attachment; the focus stays in the tree.
fn attach_tree_file(app: &mut App) {
    let Some(rel) = app.docs.files.tree_file() else { return app.flash("select a file first") };
    app.attach(Attachment::of(app.cfg.root.join(rel)));
    let back = app.focus;
    app.open_panel();
    if app.agent.view.shown() {
        app.focus = back;
    }
}
