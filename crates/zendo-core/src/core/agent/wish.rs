//! What the root asks of the agent group, which the group decides with its own facts (ADR 0048,
//! rule 2; plan part 9): the root names the act and gives its own facts (the focus of its pane,
//! the words of its status bar), and the group chooses what its terminals and its view do.
use super::{Agent, InputWish, Msg, Out, Told};
use crate::core::shared::At;
use crate::core::shared::CHAT_MARK;
use crate::core::shared::agent::Cmd;
use crate::core::shared::chip_text::text_label;
use chrono::{DateTime, Local};
use std::path::PathBuf;
use std::time::Instant;

/// An act that the root asks of the agent group.
#[derive(Debug)]
pub enum Wish {
    /// `F5` (`run`: `alt-F5`): with the chat pane on the screen showing the transcript, in focus
    /// (`focused`), the shell block under the cursor of the transcript goes to the first terminal
    /// that does not run a command; else the next terminal shows (TERM-1, TERM-4, TERM-11,
    /// TERM-21).
    TerminalKey { run: bool, focused: bool },
    /// The command `command` goes into the first free terminal, typed and not run; with every
    /// terminal busy the group tells the words `busy` (FILES-105).
    PutCommand { command: String, busy: String },
    /// The float that opened at `opened` closed with its note in `path` and the text `text`: the
    /// titles decide whether a title is asked, quietly while zendo is `offline` or a question for
    /// this float runs (FLOAT-19, FLOAT-21).
    TitleClosed {
        opened: DateTime<Local>,
        path: PathBuf,
        text: String,
        offline: bool,
    },
    /// The terminal of the fork `0`: its own slot, else a free one, never the slot that waits for
    /// the end of a turn, which the group holds; the group tells `ForkSlot` (FORK-20, HANDOFF-1).
    ForkSlot(usize),
    /// `a` on a step of the thread `key` with no selection: its title, its input and the end of
    /// its output go into the chat input of the slot `slot` as a chip, and the group tells
    /// `Told::StepAdded`; with the cursor on no step, nothing (INTER-10).
    StepToChat { key: String, slot: usize },
    /// The changes of a worktree that differ from those of its last recap came: the recap of the
    /// worktree `rel` under the key `key`, of the changes with the hash `hash`, starts with the
    /// prompt `prompt` while the agent has time for it; else the group tells `Told::RecapBusy`,
    /// and the next check asks for the changes again (FILES-29, FILES-100).
    WorktreeRecap {
        key: String,
        rel: String,
        hash: String,
        prompt: String,
    },
    /// The background processes ask for the thread of each new group of a scan, `groups`, by the
    /// process that it runs under and its start; `fallback` is the thread of the chat (BG-1,
    /// COMP-9).
    Place {
        groups: Vec<(u32, Instant)>,
        fallback: String,
    },
    /// Claude Code runs in the slot `slot` of the thread `key`: another question of its chat does
    /// not go, the thread says so with `words`, and the group tells `Told::CliBlocks` (SESSIONS-4).
    CliBlocks {
        slot: usize,
        key: String,
        words: String,
    },
    /// An act on a chat input, which the group decides with its inputs and threads.
    Input(InputWish),
    /// The question of the thread `key` that did not go goes back into the input of the thread,
    /// else into the input of slot `fallback` (S72-10, CLAUDE-47).
    QuestionBack { key: String, fallback: usize },
    /// The agent stopped: the side chats stay, and their next questions go to new forks
    /// (ASIDE-24).
    ReopenSides,
    /// The turn of the thread of agent session `session` ended: each fork of it shows the thread
    /// again, if its first question went now (`go`), or if it asked nothing yet and the
    /// repository keeps no session of it (`kept`, the forks whose sessions the root keeps)
    /// (FORK-1, FORK-13).
    CopyForks {
        session: usize,
        go: Vec<String>,
        kept: Vec<String>,
    },
    /// The chat key: a chat that shows hides and lets go of its pin, and the group tells
    /// `Told::ChatHidden`; else it tells `Out::OpenPanel`, as the open of the chat falls on the
    /// root, the float and the look (PANES-15).
    ToggleChat,
}

impl Agent {
    /// The act that the root asks: the group decides it with its facts (ADR 0048, rule 2).
    pub(super) fn wish(&mut self, wish: Wish, at: At, out: &mut Vec<Out>) {
        match wish {
            Wish::TerminalKey { run, focused } => {
                let pane = self.chat_shown() && self.pane_slot().is_none() && self.transcript_on();
                let block = self.transcript_block().filter(|_| focused && pane);
                let msg = match block {
                    Some(command) => Msg::term_put(command, run),
                    None => Msg::term_next(),
                };
                self.route(msg, at, out);
            }
            Wish::PutCommand { busy, .. } if self.free_terminal().is_none() => {
                out.push(Out::TermFlash(busy));
            }
            Wish::PutCommand { command, .. } => self.route(Msg::term_put(command, false), at, out),
            Wish::TitleClosed {
                opened,
                path,
                text,
                offline,
            } => {
                let quiet = offline || self.asks_title(opened);
                self.route(Msg::title_closed(opened, path, text, quiet), at, out);
            }
            Wish::ForkSlot(zid) => {
                let held = self.hold().map(|h| h.n);
                self.route(Msg::term_fork_slot(zid, held), at, out);
            }
            Wish::StepToChat { key, slot } => {
                let Some((title, ctx)) = self.step_chip(&key) else {
                    return;
                };
                let base = format!("{CHAT_MARK} {}", text_label(&title));
                self.route(Msg::input_chip(slot, base, Some(ctx), None, true), at, out);
                out.push(Out::Told(Told::StepAdded));
            }
            Wish::WorktreeRecap { .. } if !self.takes_worktree_recap() => {
                out.push(Out::Told(Told::RecapBusy));
            }
            Wish::WorktreeRecap {
                key,
                rel,
                hash,
                prompt,
            } => {
                let ask = Cmd::Prompt {
                    key: key.clone(),
                    known: None,
                    text: prompt,
                    attach: vec![],
                    reads: vec![],
                };
                self.route(Msg::send(ask), at, out);
                self.route(Msg::recap_job(key, rel, hash, String::new(), true), at, out);
            }
            Wish::Place { groups, fallback } => self.place((groups, fallback), at, out),
            Wish::CliBlocks { slot, key, words } => {
                self.cli_blocks((slot, key, words), at, out);
            }
            Wish::Input(wish) => self.input_wish(wish, at, out),
            Wish::QuestionBack { key, fallback } => self.question_back(&key, fallback, at, out),
            Wish::ReopenSides => self.reopen_sides(at, out),
            Wish::CopyForks { session, go, kept } => self.copy_forks((session, go, kept), at, out),
            Wish::ToggleChat if self.chat_shown() => {
                self.route(Msg::view_hide(), at, out);
                self.route(Msg::view_unpin(), at, out);
                out.push(Out::Told(Told::ChatHidden));
            }
            Wish::ToggleChat => out.push(Out::OpenPanel),
        }
    }
}

#[cfg(test)]
#[path = "wish_tests.rs"]
mod tests;
