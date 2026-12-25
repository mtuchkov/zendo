//! The base window of the worktree changed view (FILES-91 to FILES-99): two clicks on the name of
//! the view open it; a field and the local branches that match it; enter makes a branch the base,
//! and a name that the repository does not have can come from `origin`. The model runs no git: it
//! asks the runtime with its `Cmd`, and the root gives it the answers in its `Msg` (COMP-5,
//! COMP-6).
use crate::core::shared::Latest;
use crate::core::shared::base_window::BaseView;
use crate::keys::{KeyCode, KeyEvent};
use crate::keys::{ListAct, QuestionAct};
use crate::text::field::Typed;
use crate::text::git_ref;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

mod window;
use crate::core::shared::base_git::Unfetched;
pub use crate::core::shared::base_git::{Answer, Cmd, Found};
pub use window::{Stage, Window};

/// The name of the view in the head of the tree, as a click finds it: the repository and the
/// checkout whose changes the view shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    pub root: PathBuf,
    pub dir: PathBuf,
}

/// The button of the name of the view, the window, and the fetch that runs.
#[derive(Default)]
pub struct BasePick {
    /// The name that the first click made a button (FILES-91).
    armed: Option<Label>,
    window: Option<Window>,
    /// The fetches that run, one for each checkout and branch: the checkout, the branch, and the last
    /// choice of the user that asked for it. The success of the last choice sets the base also when the window closed
    /// meanwhile; an older one only fetches (FILES-94).
    fetching: Vec<(PathBuf, String, u64)>,
    /// The last choice of the user for each checkout: a base, or a fetch (FILES-93, FILES-94).
    choices: BTreeMap<PathBuf, u64>,
    /// The ask for the branches that the open window waits for. Each open takes a new ticket, and
    /// the window takes only the list of its own ticket: the list of an older open of the same
    /// checkout, or a second answer, is old (TICKET-1, TICKET-4).
    lists: Latest<()>,
}

#[derive(Clone, Debug)]
pub enum Msg {
    /// A click: on the name of the view, or elsewhere (none).
    Click(Option<Label>),
    /// A key elsewhere, or a change of the view or of the session: the button goes (FILES-91).
    Disarm,
    /// A key, with its actions of `[textbox]`, `[list]` and `[question]` (KEYMAP-2).
    Key {
        key: KeyEvent,
        field: Option<&'static str>,
        list: Option<ListAct>,
        answer: Option<QuestionAct>,
    },
    Paste(String),
    /// A click on a row of the window.
    Row(usize),
    /// What git told; the window takes it only while it waits for it (TICKET-1).
    Answer(Answer),
    Close,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Ask git.
    Ask(Cmd),
    /// The base of the checkout `dir` is the ref `name` now (FILES-93).
    SetBase {
        dir: PathBuf,
        name: String,
    },
    /// Copy the text; read the clipboard into the field.
    Copy(String),
    Paste,
    /// A line for the status bar: the fetch of a closed window failed.
    Flash(String),
}

impl BasePick {
    /// The name that is a button now: the next click on it opens the window (FILES-91). The unit
    /// tests read it.
    #[cfg(test)]
    fn armed(&self) -> Option<&Label> {
        self.armed.as_ref()
    }

    /// The checkout of the name that is a button now (FILES-91).
    pub fn armed_dir(&self) -> Option<&Path> {
        self.armed.as_ref().map(|label| label.dir.as_path())
    }

    /// The open window: the unit tests read it.
    #[cfg(test)]
    fn window(&self) -> Option<&Window> {
        self.window.as_ref()
    }

    /// The window is open (FILES-92).
    pub fn is_open(&self) -> bool {
        self.window.is_some()
    }

    /// What the window shows, while it is open (FILES-92).
    pub fn view(&self) -> Option<BaseView> {
        self.window.as_ref().map(Window::view)
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Click(label) => return self.click(label),
            Msg::Disarm => self.armed = None,
            Msg::Key {
                key,
                field,
                list,
                answer,
            } => return self.key(key, field, (list, answer)),
            Msg::Paste(text) => {
                if let Some(w) = self.window.as_mut().filter(|w| w.stage == Stage::Pick) {
                    w.field.paste(&text);
                    w.typed();
                }
            }
            Msg::Row(i) => {
                let Some(w) = self.window.as_mut().filter(|w| w.stage == Stage::Pick) else {
                    return Vec::new();
                };
                return w
                    .rows()
                    .get(i)
                    .map(|r| r.to_string())
                    .map(|name| w.check(name))
                    .unwrap_or_default();
            }
            Msg::Answer(answer) => return self.answer(answer),
            Msg::Close => self.window = None,
        }
        Vec::new()
    }

    /// The first click on the name makes it a button, the second opens the window; any other
    /// click takes the button back (FILES-91).
    fn click(&mut self, label: Option<Label>) -> Vec<Out> {
        let Some(label) = label else {
            self.armed = None;
            return Vec::new();
        };
        if self.armed.as_ref() != Some(&label) {
            self.armed = Some(label);
            return Vec::new();
        }
        self.armed = None;
        let ask = Cmd::Branches {
            root: label.root.clone(),
            dir: label.dir.clone(),
            ticket: self.lists.start().0,
        };
        self.window = Some(Window::new(label));
        vec![Out::Ask(ask)]
    }

    fn key(
        &mut self,
        k: KeyEvent,
        act: Option<&'static str>,
        (list, answer): (Option<ListAct>, Option<QuestionAct>),
    ) -> Vec<Out> {
        self.armed = None;
        let Some(w) = self.window.as_mut() else {
            return Vec::new();
        };
        // Esc closes the window; over the question of a fetch, it goes back to the list.
        if k.code == KeyCode::Esc && !matches!(w.stage, Stage::Ask(_)) {
            self.window = None;
            return Vec::new();
        }
        match (&w.stage, list) {
            (Stage::Ask(name), _) if answer == Some(QuestionAct::Yes) => {
                let (name, dir) = (name.clone(), w.label.dir.clone());
                let out = w.fetch(name.clone());
                let choice = self.choose(&dir);
                // A fetch of the same branch that runs is the last choice now: no second git.
                if let Some(running) = self
                    .fetching
                    .iter_mut()
                    .find(|(d, n, _)| *d == dir && *n == name)
                {
                    running.2 = choice;
                    return Vec::new();
                }
                self.fetching.push((dir, name, choice));
                return vec![out];
            }
            (Stage::Ask(_) | Stage::Failed(_), _) => w.stage = Stage::Pick,
            (Stage::Wait { .. }, _) => {}
            (Stage::Pick, Some(ListAct::Open)) => {
                return w.chosen().map(|name| w.check(name)).unwrap_or_default();
            }
            (Stage::Pick, Some(ListAct::Down | ListAct::Up)) => w.step(list == Some(ListAct::Down)),
            (Stage::Pick, _) if answer == Some(QuestionAct::Complete) => w.complete(),
            (Stage::Pick, _) => return typed(w, act, &k),
        }
        Vec::new()
    }

    /// What git told: the branches, the check of a name, or the fetch (FILES-93 to FILES-95,
    /// FILES-99).
    fn answer(&mut self, answer: Answer) -> Vec<Out> {
        if let Answer::Fetched { dir, name, result } = answer {
            return self.fetched(dir, name, result);
        }
        let Some(w) = self.window.as_mut() else {
            return Vec::new();
        };
        match answer {
            Answer::Branches { ticket, list } if self.lists.resolve(ticket, ()) => {
                w.note = list
                    .as_ref()
                    .err()
                    .map(|e| format!("the branches did not come: {e}"));
                w.branches = Some(list.unwrap_or_default());
            }
            Answer::Checked { dir, name, found } if w.waits(&dir, &name, false) => match found {
                Found::Commit(full) => {
                    self.window = None;
                    self.choose(&dir);
                    return vec![Out::SetBase { dir, name: full }];
                }
                Found::Missing => w.stage = Stage::Ask(name),
                Found::Invalid => w.stage = Stage::Failed(no_branch(&name)),
                Found::Error(e) => w.stage = Stage::Failed(e),
            },
            _ => {}
        }
        Vec::new()
    }

    /// A new choice of the user for the checkout `dir`: its number.
    fn choose(&mut self, dir: &Path) -> u64 {
        let n = self.choices.entry(dir.to_path_buf()).or_default();
        *n += 1;
        *n
    }

    /// The fetch of `name` in `dir` ended. The last choice of the user for `dir` sets its
    /// branch as the base, also when the window closed meanwhile; an older one only fetched. A
    /// failure of the last choice shows in the window that waits for it, else in the status bar
    /// (FILES-94, FILES-95).
    fn fetched(&mut self, dir: PathBuf, name: String, result: Result<(), Unfetched>) -> Vec<Out> {
        let Some(i) = self
            .fetching
            .iter()
            .position(|(d, n, _)| *d == dir && *n == name)
        else {
            return Vec::new();
        };
        let (_, _, choice) = self.fetching.remove(i);
        let last = self.choices.get(&dir) == Some(&choice);
        let waits = last
            && self
                .window
                .as_ref()
                .is_some_and(|w| w.waits(&dir, &name, true));
        match result {
            Ok(()) if !last => Vec::new(),
            Ok(()) => {
                if waits {
                    self.window = None;
                }
                vec![Out::SetBase {
                    dir,
                    name: format!("refs/heads/{name}"),
                }]
            }
            Err(why) => {
                let e = match why {
                    Unfetched::Invalid => no_branch(&name),
                    Unfetched::Error(e) => e,
                };
                let text = format!("{} did not come from origin: {e}", git_ref::short(&name));
                match self.window.as_mut().filter(|_| waits) {
                    Some(w) => w.stage = Stage::Failed(text),
                    None => return vec![Out::Flash(text)],
                }
                Vec::new()
            }
        }
    }
}

/// A key that types in the field.
fn typed(w: &mut Window, act: Option<&'static str>, k: &KeyEvent) -> Vec<Out> {
    match w.field.key(act, k) {
        Typed::Changed => w.typed(),
        Typed::Copy(text) => return vec![Out::Copy(text)],
        Typed::Cut(text) => {
            w.typed();
            return vec![Out::Copy(text)];
        }
        Typed::Paste => return vec![Out::Paste],
        _ => {}
    }
    Vec::new()
}

/// The words for a name that is no branch (FILES-99).
fn no_branch(name: &str) -> String {
    format!("{name} is not a branch")
}

#[cfg(test)]
#[path = "base_pick_tests.rs"]
mod tests;
