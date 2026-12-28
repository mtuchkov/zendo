//! The events of the agent in the agent group (COMP-3, COMP-7): each event is news of its thread
//! (ACT-2), and goes to the child that owns it: the jobs for a throwaway session of a job, the
//! image names for one of an image, the side chats for a request of a fork, the link for a
//! request that gets *no* and for the name of the agent, the chat inputs for the slash commands,
//! the transcript for the rest of a thread.
//! What needs the data of the root goes up as what the group heard. These are free functions of
//! the group: only `event` is open to it, and none is open past it (COMP-11).
use super::{Agent, Msg, Out};
use crate::core::agent::conversation::{self, Msg as Talk};
use crate::core::agent::{background_work, connection, sessions};
use crate::core::shared::agent::{Choice, Cmd, Event, ForkPermission, SideOut, fork_id};
use crate::core::shared::{Ask, At, IMAGE_PREFIX, Item, RECAP_PREFIX, ToolUse};
use std::path::Path;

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
    /// An error of the agent, in its thread or in none.
    Error { key: Option<String>, text: String },
    /// The agent process ended.
    Exited { text: String },
    /// The question of the thread `key` did not go to the agent: the write of a note that it
    /// reads failed, and the thread said why (COMMAND-7). The root takes its queue and ends its
    /// turn.
    NotSent { key: String },
}

/// Where an event of a thread goes: to the transcript, or up to the root.
enum To {
    Thread(Talk),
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
            Some(k) if self.closed_side(k.clone(), at) => self.closed_side_event(e, at, out),
            Some(k) if k.starts_with(IMAGE_PREFIX) => self.image_event(e, at, out),
            Some(k) => match fork_id(&k) {
                Some(id) => self.fork_event(id, e, at, out),
                None => self.thread_event(e, at, out),
            },
            None => self.thread_event(e, at, out),
        }
    }

    /// The news of the thread `key` (ACT-2); true when the chat ended the late turn of the thread
    /// (HANDOFF-6), which the transcript tells.
    fn news(&mut self, key: String, at: At) -> bool {
        let told = self.conversation.update(Talk::thread_news(key), at);
        // The news tells only that the turn is late.
        matches!(told[..], [conversation::Out::Late])
    }

    /// The side chats tell whether the thread `key` is of a side chat that the user closed: its
    /// late messages do not show, and it may not edit (ASIDE-2, ASIDE-4).
    fn closed_side(&mut self, key: String, at: At) -> bool {
        let told = self.sessions_update(sessions::Msg::side_late(key.clone()), at);
        matches!(&told[..], [sessions::Out::Sides(SideOut::Late(k))] if *k == key)
    }

    /// A command for the agent, which the link sends while the agent runs.
    fn send_agent(&mut self, cmd: Cmd, at: At, out: &mut Vec<Out>) {
        self.route(Msg::send(cmd), at, out);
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
            e @ Event::Forked { .. } => return self.forked(e, at, out),
            Event::Replay { key, user, text } => To::Thread(Talk::thread_replay(key, user, text)),
            Event::UserText { key, text } => To::Thread(Talk::thread_user(key, text)),
            Event::Text { key, text } => To::Thread(Talk::thread_text(key, text)),
            Event::Thought { key } => To::Thread(Talk::thread_thought(key)),
            Event::Blocked { key, title } => To::Thread(blocked(key, title)),
            Event::Permission {
                request, choices, ..
            } => return self.allow(request, &choices, at, out),
            Event::Question {
                key,
                request,
                questions,
            } => To::Root(Heard::Question {
                key,
                ask: Box::new(Ask::in_turn(request, questions)),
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
                To::Thread(Talk::thread_tool(key, tool))
            }
            Event::TurnEnd { key, stop } => To::Root(Heard::TurnEnd { key, stop }),
            Event::Refused { key, text } => return self.side_refused(key, text, at, out),
            Event::Error { key, text } => To::Root(Heard::Error { key, text }),
            Event::Exited { text } => To::Root(Heard::Exited { text }),
            Event::Commands { list } => {
                let commands = Talk::chat_commands(list);
                return self.route(Msg::Conversation(commands), at, out);
            }
            Event::Steering { zendo, steers } => {
                let steering = connection::Msg::steering(zendo, steers);
                return self.route(Msg::Connection(steering), at, out);
            }
            Event::Steered {
                key,
                ticket,
                outcome,
            } => To::Thread(Talk::thread_steered(key, ticket, outcome)),
            Event::HandedOver { key, ids } => To::Thread(Talk::thread_handed_over(key, ids)),
            Event::Dropped { key, ids } => To::Thread(Talk::thread_dropped(key, ids)),
        };
        match to {
            To::Thread(msg) => self.route(Msg::Conversation(msg), at, out),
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
        let permission = ForkPermission {
            id,
            key,
            request,
            title,
            kind,
            diffs,
            choices,
            root: self.root.clone(),
        };
        let msg = sessions::Msg::fork_permission(permission);
        self.route(Msg::Sessions(msg), at, out);
    }

    /// The agent told its name, and whether it takes images in a prompt and forks sessions.
    fn ready(&mut self, name: String, images: bool, fork: bool, at: At, out: &mut Vec<Out>) {
        let ready = connection::Msg::ready(name, images, fork);
        self.route(Msg::Connection(ready), at, out);
    }

    /// The thread `key` got its Claude session `id`; the root sends the first question of a side
    /// chat that waited for it.
    fn session(&mut self, key: String, id: String, resumed: bool, at: At, out: &mut Vec<Out>) {
        self.route(Msg::thread_session(key.clone(), id, resumed), at, out);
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
            Event::Text { text, .. } => {
                self.route(Msg::Work(background_work::Msg::job_text(text)), at, out)
            }
            Event::Permission { request, .. } => self.send_agent(
                Cmd::Answer {
                    request,
                    option: None,
                },
                at,
                out,
            ),
            Event::Error { text, .. } => {
                self.route(Msg::Work(background_work::Msg::job_failed(text)), at, out)
            }
            Event::TurnEnd { key, .. } => {
                self.route(Msg::Work(background_work::Msg::job_ended(key)), at, out)
            }
            _ => {}
        }
    }

    /// An event of the throwaway session that names a pasted image (CLAUDE-37 to CLAUDE-39).
    fn image_event(&mut self, e: Event, at: At, out: &mut Vec<Out>) {
        let msg = match e {
            Event::Text { key, text } => Talk::image_text(key, text),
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
            Event::TurnEnd { key, .. } => Talk::image_ended(key, true),
            Event::Error { key: Some(key), .. } => Talk::image_ended(key, false),
            _ => return,
        };
        self.route(Msg::Conversation(msg), at, out);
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
            Event::TurnEnd { key, .. } => {
                self.route(Msg::Conversation(Talk::thread_undrop(key)), at, out)
            }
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

/// A shell command of the thread `key` that a policy blocked, as an item of the thread.
fn blocked(key: String, title: String) -> Talk {
    Talk::thread_item(key, Item::Blocked(title))
}

/// The thread an event belongs to.
fn event_key(e: &Event) -> Option<String> {
    match e {
        Event::Session { key, .. }
        | Event::Forked { key, .. }
        | Event::UserText { key, .. }
        | Event::Replay { key, .. }
        | Event::Text { key, .. }
        | Event::Thought { key }
        | Event::Tool { key, .. }
        | Event::Permission { key, .. }
        | Event::Question { key, .. }
        | Event::Blocked { key, .. }
        | Event::TurnEnd { key, .. }
        | Event::Steered { key, .. }
        | Event::HandedOver { key, .. }
        | Event::Dropped { key, .. }
        | Event::Refused { key, .. } => Some(key.clone()),
        Event::Error { key, .. } => key.clone(),
        _ => None,
    }
}

#[cfg(test)]
#[path = "event_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "view_events_tests.rs"]
mod view_tests;
