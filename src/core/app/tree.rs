//! The file tree: views, the structure, opening files, the name filter.
use super::*;
use crate::keys::TreeAct as TreeKey;

impl App {
    pub fn toggle_tree(&mut self) {
        self.state.tree = !self.state.tree;
        crate::app::cmd::save_state(self);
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
        tree(self, TreeMsg::FollowAgain);
        if self.state.tree {
            tree(self, TreeMsg::FollowCurrent);
        }
    }

    /// The saved tree view, else the structure when the repo has one, else docs.
    pub fn apply_tree_view(&mut self) {
        let (saved, all) = (self.state.tree_view.clone(), self.state.tree_all);
        tree(self, TreeMsg::ApplyView { saved, all });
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
        tree(self, TreeMsg::NextView(self.now.instant));
        self.scan_tree();
        tree(self, TreeMsg::RevealCurrent);
    }

    /// A click on a letter of the view strip or a name of its hint; `o` (FILES-73, FILES-76).
    pub fn show_tree_view(&mut self, view: crate::docs::tree::View) {
        tree(self, TreeMsg::PickView(view));
        self.scan_tree();
        tree(self, TreeMsg::RevealCurrent);
        tree(self, TreeMsg::FirstViewRow);
    }

    /// Enter on a tree row: open the file, or open / close the folder.
    pub fn tree_activate(&mut self, focus_note: bool) {
        let picked = tree(self, TreeMsg::Activate).into_iter().find_map(|o| if let TreeOut::Picked(p) = o { Some(p) } else { None });
        match picked.unwrap_or(Picked::Nothing) {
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
        let Some(act) = act.filter(|a| tree(self, TreeMsg::Key(*a)).iter().any(|o| matches!(o, TreeOut::Unused))) else { return };
        let file = |a: &Self, what| TreeAct::File(a.docs.files.tree_file(), what);
        match act {
            TreeKey::Close => self.toggle_tree(),
            TreeKey::Open => self.tree_activate(true),
            TreeKey::Preview => self.tree_activate(false),
            TreeKey::View => self.toggle_tree_filter(),
            TreeKey::Notes => crate::app::modes::open_notes(self),
            TreeKey::Delete => crate::app::worktree::tree_act(self, file(self, 'd')),
            TreeKey::Rename => crate::app::worktree::tree_act(self, file(self, 'r')),
            TreeKey::Move => crate::app::worktree::tree_act(self, file(self, 'm')),
            TreeKey::NewFile => crate::app::worktree::tree_act(self, TreeAct::New { folder: false }),
            TreeKey::NewFolder => crate::app::worktree::tree_act(self, TreeAct::New { folder: true }),
            TreeKey::AddToChat => attach_tree_file(self),
            // FILES-69: `n` writes a new note in the Notes view.
            TreeKey::NewNote if self.docs.files.tree().view == crate::docs::tree::View::Notes => crate::app::float::open_float(self),
            TreeKey::Delta => self.toggle_delta(),
            TreeKey::Chat => self.toggle_chat(),
            _ => {}
        }
    }

    /// Typing in the file name filter of the tree.
    pub(crate) fn key_tree_find(&mut self, k: KeyEvent) {
        // The filter takes the keys of `[textbox]`; the files do the typing (TEXT-1).
        if let Some(changed) = crate::app::field_keys::field_action(self, &k, crate::core::docs::FieldAt::Filter) {
            if changed {
                tree(self, TreeMsg::FilterChanged);
            }
            return;
        }
        let act = self.keys.get::<crate::keys::ListAct>(&k);
        let done = tree(self, TreeMsg::Filter { key: k, act }).into_iter().find_map(|o| if let TreeOut::Filter(f) = o { Some(f) } else { None });
        match done.unwrap_or(FilterKey::Done) {
            FilterKey::Done => {}
            FilterKey::Act(act) => crate::app::worktree::tree_act(self, act),
            FilterKey::Open(rel) => {
                self.open_file(self.cfg.root.join(&rel));
                tree(self, TreeMsg::Reveal(rel));
                self.focus = Focus::Note;
            }
        }
    }

    /// `[+]` or `[-]` in the head of the tree: open or close every folder (FILES-57).
    pub fn fold_all(&mut self, open: bool) {
        self.focus = Focus::Tree;
        crate::app::count::did_by_mouse(self, crate::keys::Pane::Tree, if open { "expand_all" } else { "collapse_all" });
        tree(self, if open { TreeMsg::ExpandAll } else { TreeMsg::CollapseAll });
    }
}

/// A message of the file tree; the outs for the caller come back, and the root keeps the view and
/// draws a changed tree.
pub(crate) fn tree(app: &mut App, msg: TreeMsg) -> Vec<TreeOut> {
    let outs = app.docs.update(crate::core::docs::Msg::Tree(msg));
    let tree: Vec<TreeOut> = outs.into_iter().filter_map(|o| if let crate::core::docs::Out::Tree(t) = o { Some(t) } else { None }).collect();
    tree.iter().for_each(|o| tree_said(app, o));
    tree
}

/// What the tree tells the root: the state keeps its view; a changed tree is drawn again.
pub(crate) fn tree_said(app: &mut App, out: &TreeOut) {
    match out {
        TreeOut::View(name) => {
            app.state.tree_view = (*name).to_string();
            crate::app::cmd::save_state(app);
        }
        TreeOut::Changed => app.mark_tree(),
        // The caller reads them (`tree`).
        TreeOut::Picked(_) | TreeOut::Unused | TreeOut::Filter(_) => {}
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
