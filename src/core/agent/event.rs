//! The events of the agent in the agent group (COMP-3, COMP-7): each event is news of its thread
//! (ACT-2), and goes to the child that owns it: the jobs for a throwaway session of a job, the
//! image names for one of an image, the side chats for a request of a fork, the link for a
//! request that gets *no* and for the name of the agent, the chat inputs for the slash commands,
//! the transcript for the rest of a thread.
//! What needs the data of the root goes up as what the group heard. These are free functions of
//! the group: only `event` is open to it, and none is open past it (COMP-11).
use super::{Agent, Msg, Out, view};
use crate::agent::{Choice, Cmd, DiffView, Event};
use crate::core::chat_input::Msg as ChatMsg;
use crate::core::images::{self, IMAGE_PREFIX};
use crate::core::shared::{Ask, At, Item, RECAP_PREFIX, ToolUse};
use crate::core::side_chats::ForkEdit;
use crate::core::transcript::Msg as TMsg;
use crate::core::{jobs, link, side_chats, transcript};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// What the group heard from the agent that the root does with the data of the root: the docs,
/// the profile, the state, the attention and the side chats that the root keeps (COMP-3).
#[derive(Debug)]
pub enum Heard {
    /// The thread `key` got its session: a side chat sends its first question (ASIDE-3).
    Session { key: String },
    /// The agent asks the user in the thread `key` (ACT-4, ACT-11).
    Question { key: String, ask: Box<Ask> },
    /// The turn of the thread `key` ended with `stop`.
    TurnEnd { key: String, stop: String },
    /// The agent cannot make the fork of `key` (ASIDE-6).
    Refused { key: String, text: String },
    /// An error of the agent, in its thread or in none.
    Error { key: Option<String>, text: String },
    /// The agent process ended.
    Exited { text: String },
    /// The question of the thread `key` did not go to the agent: the write of a note that it
    /// reads failed, for the reason `why` (COMMAND-7).
    NotSent { key: String, why: String },
}

/// Where an event of a thread goes: to the transcript, or up to the root.
enum To {
    Thread(TMsg),
    Root(Heard),
}

/// An event of the agent, which `Agent::update` gives here; only the group calls it (COMP-11).
pub(super) fn event(g: &mut Agent, e: Event, at: At, out: &mut Vec<Out>) {
    g.event(e, at, out);
}

impl Agent {
    /// An event of the agent: news of its thread first (ACT-2), then the part that owns it.
    fn event(&mut self, e: Event, at: At, out: &mut Vec<Out>) {
        let key = event_key(&e);
        let late = key.clone().is_some_and(|key| self.news(key, at));
        match key {
            // Jobs run in throwaway sessions and never reach the chat.
            Some(k) if k.starts_with(RECAP_PREFIX) => self.job_event(e, at, out),
            Some(_) if late => self.dropped_event(e, at, out),
            Some(k) if self.closed_side(k.clone()) => self.closed_side_event(e, at, out),
            Some(k) if k.starts_with(IMAGE_PREFIX) => self.image_event(e, at, out),
            Some(k) => match side_chats::fork_id(&k) {
                Some(id) => self.fork_event(id, e, at, out),
                None => self.thread_event(e, at, out),
            },
            None => self.thread_event(e, at, out),
        }
    }

    /// The news of the thread `key` (ACT-2); true when the chat ended the late turn of the thread
    /// (HANDOFF-6), which the transcript tells.
    fn news(&mut self, key: String, at: At) -> bool {
        let msg = TMsg::News {
            key,
            now: at.instant,
        };
        view::before_event(&mut self.view, &self.threads, &msg);
        let told = transcript::update(&mut self.threads, msg);
        // The news tells only that the turn is late.
        matches!(told[..], [transcript::Out::Late(_)])
    }

    /// The side chats tell whether the thread `key` is of a side chat that the user closed: its
    /// late messages do not show, and it may not edit (ASIDE-2, ASIDE-4).
    fn closed_side(&mut self, key: String) -> bool {
        let told = self.sides.update(side_chats::Msg::Late(key));
        matches!(told[..], [side_chats::Out::Late(_)])
    }

    /// A command for the agent, which the link sends while the agent runs.
    fn send_agent(&mut self, cmd: Cmd, at: At, out: &mut Vec<Out>) {
        self.route(Msg::Link(link::Msg::Send(cmd)), at, out);
    }

    /// An event of a thread of the chat, or of none: the transcript takes it, or the link, or the
    /// chat inputs, or the root.
    fn thread_event(&mut self, e: Event, at: At, out: &mut Vec<Out>) {
        let to = match e {
            Event::Ready {
                agent,
                can_image,
                can_fork,
                ..
            } => return self.ready(agent, can_image, can_fork, at, out),
            Event::Session { key, id, resumed } => return self.session(key, id, resumed, at, out),
            Event::Replay { key, user, text } => To::Thread(TMsg::Replay { key, user, text }),
            Event::UserText { key, text } => To::Thread(TMsg::User {
                key,
                text,
                now: at.instant,
            }),
            Event::Text { key, text } => To::Thread(TMsg::Text {
                key,
                text,
                now: at.instant,
            }),
            Event::Thought { key } => To::Thread(TMsg::Thought { key }),
            Event::Blocked { key, title } => To::Thread(blocked(key, title, at.instant)),
            Event::Permission {
                request, choices, ..
            } => return self.allow(request, &choices, at, out),
            Event::Question {
                key,
                request,
                questions,
            } => To::Root(Heard::Question {
                key,
                ask: Box::new(Ask::new(request, questions)),
            }),
            Event::Tool {
                key,
                id,
                title,
                kind,
                state,
                mut info,
            } => {
                info.place = info.place.map(|p| in_root(&self.root, p));
                info.error = info.error.and_then(first_line);
                let tool = ToolUse {
                    id,
                    title,
                    kind,
                    state,
                    info,
                    ..Default::default()
                };
                To::Thread(TMsg::Tool {
                    key,
                    tool,
                    now: at.instant,
                })
            }
            Event::TurnEnd { key, stop } => To::Root(Heard::TurnEnd { key, stop }),
            Event::Refused { key, text } => To::Root(Heard::Refused { key, text }),
            Event::Error { key, text } => To::Root(Heard::Error { key, text }),
            Event::Exited { text } => To::Root(Heard::Exited { text }),
            Event::Commands { list } => return self.chat_msg(ChatMsg::Commands(list), at, out),
        };
        match to {
            To::Thread(msg) => self.route(Msg::Transcript(msg), at, out),
            To::Root(heard) => out.push(Out::Heard(heard)),
        }
    }

    /// An event of the thread of the fork `id`: its request for an edit asks the runtime whether the
    /// edit stays in the worktree of the fork, and an edit that shows no file may go anywhere
    /// (FORK-10). Each other event is an event of its thread.
    fn fork_event(&mut self, id: usize, e: Event, at: At, out: &mut Vec<Out>) {
        let Event::Permission {
            key,
            request,
            title,
            kind,
            diffs,
            choices,
        } = e
        else {
            return self.thread_event(e, at, out);
        };
        let blind = diffs.is_empty() && matches!(kind.as_str(), "edit" | "delete" | "move");
        let paths = files_of(&self.root, diffs);
        let tree = side_chats::fork_tree(&self.root, id);
        let edit = ForkEdit {
            key,
            request,
            title,
            choices,
            tree,
            paths,
            blind,
        };
        self.route(
            Msg::Sides(side_chats::Msg::AskEdit(Box::new(edit))),
            at,
            out,
        );
    }

    /// The agent told its name, and whether it takes images in a prompt and forks sessions.
    fn ready(&mut self, name: String, images: bool, fork: bool, at: At, out: &mut Vec<Out>) {
        let ready = link::Msg::Ready { name, images, fork };
        self.route(Msg::Link(ready), at, out);
    }

    /// The thread `key` got its Claude session `id`; the root sends the first question of a side
    /// chat that waited for it.
    fn session(&mut self, key: String, id: String, resumed: bool, at: At, out: &mut Vec<Out>) {
        let session = TMsg::Session {
            key: key.clone(),
            id,
            resumed,
        };
        self.route(Msg::Transcript(session), at, out);
        out.push(Out::Heard(Heard::Session { key }));
    }

    /// The agent edits without a question to the user (CLAUDE-33); the tool line shows it. The answer
    /// is the choice that allows the edit once, else one that allows it.
    fn allow(&mut self, request: u64, choices: &[Choice], at: At, out: &mut Vec<Out>) {
        let once = choices.iter().find(|c| c.allow && !c.always);
        let option = once
            .or_else(|| choices.iter().find(|c| c.allow))
            .map(|c| c.id.clone());
        self.send_agent(Cmd::Answer { request, option }, at, out);
    }

    /// An event of the throwaway session of a job: its text and its error go to the job, a request
    /// gets *no*, and its end gives the job back.
    fn job_event(&mut self, e: Event, at: At, out: &mut Vec<Out>) {
        match e {
            Event::Text { text, .. } => self.route(Msg::Jobs(jobs::Msg::Text(text)), at, out),
            Event::Permission { request, .. } => self.send_agent(
                Cmd::Answer {
                    request,
                    option: None,
                },
                at,
                out,
            ),
            Event::Error { text, .. } => self.route(Msg::Jobs(jobs::Msg::Failed(text)), at, out),
            Event::TurnEnd { key, .. } => self.route(Msg::Jobs(jobs::Msg::Ended(key)), at, out),
            _ => {}
        }
    }

    /// An event of the throwaway session that names a pasted image (CLAUDE-37 to CLAUDE-39).
    fn image_event(&mut self, e: Event, at: At, out: &mut Vec<Out>) {
        let msg = match e {
            Event::Text { key, text } => images::Msg::Text { key, text },
            Event::Permission { request, .. } => {
                return self.send_agent(
                    Cmd::Answer {
                        request,
                        option: None,
                    },
                    at,
                    out,
                );
            }
            Event::TurnEnd { key, .. } => images::Msg::Ended { key, ok: true },
            Event::Error { key: Some(key), .. } => images::Msg::Ended { key, ok: false },
            _ => return,
        };
        self.route(Msg::Images(msg), at, out);
    }

    /// A late message of a turn that the chat ended (HANDOFF-6): it does not show, the agent may not
    /// edit, and the end of the turn makes the thread take messages again.
    fn dropped_event(&mut self, e: Event, at: At, out: &mut Vec<Out>) {
        match e {
            Event::Permission { request, .. } => self.send_agent(
                Cmd::Answer {
                    request,
                    option: None,
                },
                at,
                out,
            ),
            Event::TurnEnd { key, .. } => self.route(Msg::Transcript(TMsg::Undrop(key)), at, out),
            _ => {}
        }
    }

    /// A late message of a side chat that the user closed: it does not show, and the agent gets *no*
    /// to each of its requests (ASIDE-2, ASIDE-4).
    fn closed_side_event(&mut self, e: Event, at: At, out: &mut Vec<Out>) {
        let cmd = match e {
            Event::Permission { request, .. } => Cmd::Answer {
                request,
                option: None,
            },
            Event::Question { request, .. } => Cmd::Reply {
                request,
                picks: None,
            },
            _ => return,
        };
        self.send_agent(cmd, at, out);
    }
}

/// The first line of the error of a tool call that has text (ACT-8).
fn first_line(error: String) -> Option<String> {
    let line = error.lines().map(str::trim).find(|l| !l.is_empty());
    line.map(str::to_string)
}

/// A path that the agent names, from the root of the repository when it is inside it (ACT-6).
fn in_root(root: &Path, p: String) -> String {
    let inside = Path::new(&p)
        .strip_prefix(root)
        .map(|r| r.display().to_string());
    inside.unwrap_or(p)
}

/// The files of the diffs of an edit, from the root of the repository.
fn files_of(root: &Path, diffs: Vec<DiffView>) -> Vec<PathBuf> {
    diffs.into_iter().map(|d| root.join(d.path)).collect()
}

/// A shell command of the thread `key` that a policy blocked, as an item of the thread.
fn blocked(key: String, title: String, now: Instant) -> TMsg {
    let item = Item::Blocked(title);
    TMsg::Item { key, item, now }
}

/// The thread an event belongs to.
fn event_key(e: &Event) -> Option<String> {
    match e {
        Event::Session { key, .. }
        | Event::UserText { key, .. }
        | Event::Replay { key, .. }
        | Event::Text { key, .. }
        | Event::Thought { key }
        | Event::Tool { key, .. }
        | Event::Permission { key, .. }
        | Event::Question { key, .. }
        | Event::Blocked { key, .. }
        | Event::TurnEnd { key, .. }
        | Event::Refused { key, .. } => Some(key.clone()),
        Event::Error { key, .. } => key.clone(),
        _ => None,
    }
}

#[cfg(test)]
#[path = "event_tests.rs"]
mod tests;
