//! "Say it here" as the docs group decides it (seam 1 of `docs/zendo/internals/seams.md`, NOTE-25):
//! the place of the mark in read mode or in write mode, the selected text, the context of the chip
//! and its question, from the data of the documents and the lines that the screen shows. The root
//! opens the chat, sets the mark with the key of the thread, and gives the chip to the agent.
use super::say_text::{cursor_place, default_question, say_context, say_label, with_the_idea};
use super::{Docs, Out, editing};
use crate::core::shared as core_shared;
use crate::core::shared::edit_mode::Say;
use crate::core::shared::read_place::Pass;
use crate::core::shared::wrap;
use std::path::PathBuf;

/// What "say it here" starts: the mark (its key comes from the root), the chip of the input, the
/// default question after it, and whether a float keeps the keys (FLOAT-3, FLOAT-10).
#[derive(Clone, Debug)]
pub struct SayStart {
    pub say: Say,
    /// The label of the chip, as `write here :386:5` (CLAUDE-87).
    pub label: String,
    /// The context of the chip: the place, the text around it, the task, and the idea.
    pub context: String,
    /// The default question that follows the chip in the input, selected (NOTE-33, NOTE-44).
    pub question: String,
    /// What the question is about: the mark or the selection.
    pub about: &'static str,
    /// A float is in front: it keeps the keys and the focus of the screen behind it.
    pub keeps: bool,
}

/// The mark (line, char), the first and last selected line, the selected text, and the source
/// lines.
type Place = ((usize, usize), (usize, usize), Option<String>, Vec<String>);

impl Docs {
    /// `say` in read mode or write mode: the read selection ends, and the group tells what starts;
    /// with no note in front, it says so. `shown` and `lines`: the key of the rows of read mode
    /// and the source lines that the screen shows, facts of the screen (NOTE-25, NOTE-26).
    pub(super) fn say(
        &mut self,
        shown: Option<u64>,
        lines: Vec<String>,
        at: core_shared::At,
    ) -> Vec<Out> {
        let front = if self.float_in(Pass::Front) {
            self.path_in(Pass::Front)
        } else {
            self.library_view().current
        };
        let Some(path) = front.cloned() else {
            return vec![Out::Flash("open a note first".into())];
        };
        let (mark, range, picked, lines) = if self.writes_in(Pass::Front) {
            self.say_in_editor()
        } else {
            self.say_in_read(shown, lines)
        };
        let start = self.say_start(path, (mark, range, picked, lines));
        let mut outs = self.editing_update(editing::Msg::read_unselect(), at);
        outs.push(Out::Say(Box::new(start)));
        outs
    }

    /// What starts at the place `place` of the document `path`.
    fn say_start(&self, path: PathBuf, (mark, range, picked, lines): Place) -> SayStart {
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let root = self.library_view().root;
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();
        let code = !wrap::prose(&path);
        let ctx = format!(
            "{}\n{}",
            cursor_place(&rel, mark),
            say_context(&rel, &refs, range, picked.as_deref(), code)
        );
        let rewrite = picked.is_some();
        SayStart {
            say: Say {
                path,
                line: mark.0,
                col: mark.1,
                key: String::new(),
                rewrite,
            },
            label: say_label(mark, picked.as_deref()),
            context: with_the_idea(&ctx),
            question: default_question(rewrite, code).to_string(),
            about: if rewrite { "the selection" } else { "the mark" },
            keeps: self.float_in(Pass::Front),
        }
    }

    /// The mark, the source lines around it, the selected text, and the source: from the read
    /// cursor, in the lines that the screen shows.
    fn say_in_read(&self, shown: Option<u64>, lines: Vec<String>) -> Place {
        let to_src = |p| self.read_to_source(shown, &lines, p);
        let selection = self.read_selection();
        let (start, end) = match selection {
            Some((a, b)) => (to_src(a), to_src(b)),
            None => {
                let p = to_src(self.read_cursor());
                (p, p)
            }
        };
        let picked = selection.map(|_| self.read_selection_text(shown));
        (start, (start.0, end.0), picked, lines)
    }

    /// The same from the editor in write mode.
    fn say_in_editor(&self) -> Place {
        let lines = self.edit_lines().to_vec();
        match self.edit_selection() {
            Some((a, b)) => (a, (a.0, b.0), self.edit_selected_text(), lines),
            None => {
                let (row, col) = self.edit_cursor();
                ((row, col), (row, row), None, lines)
            }
        }
    }
}
