//! The keys that the router gives the mechanisms of the platform, so that the platform matches no
//! command of a pillar (PILLAR-18): what the user loses when a command of the lane is not done at
//! the exit (WRITE-7), what the writer of the documents queues (WRITE-1, WRITE-2), the gate of the
//! agent (COMMAND-7), what goes to the sources (SUB-3), and the effects of the loop (ASYNC-2).
use crate::core::app::{Cmd, Msg, Own, SafeCmd};
use crate::core::media::{self, attention};
use crate::core::screen::look::{self, fonts};
use crate::core::screen::{copies, rekey};
use crate::core::shared::large_read;
use crate::core::shared::library_io;
use crate::core::shared::tree_io;
use crate::core::shared::writes_io;
use crate::core::{agent, docs};
use crate::runtime::Executor;
use crate::runtime::agent::agent_gate::{self, AgentGate};
use crate::runtime::platform::event_loop::Effect;
use crate::runtime::platform::gate::Gate;
use crate::runtime::platform::sources::Asked;
use crate::runtime::platform::writer::{self, Writer};
use crate::runtime::sink::Sink;
use crate::runtime::{Engine, Router};
use crate::text::osc52;
use ratatui::buffer::Buffer;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Notify;
use zendo_core::core::shared::agent::ChatAsk as ChatCmd;

/// What the user loses when `command` is not done: its name for a message. None: the command
/// only gives an answer, and at the exit nobody reads the answer.
pub(in crate::runtime) fn change_of(command: &Cmd) -> Option<&'static str> {
    Some(match command {
        Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
        | Cmd::LoadState { .. }
        | Cmd::Docs(docs::Cmd::Tree(tree_io::Cmd::LoadStructure { .. }))
        | Cmd::ReadClipboard { .. }
        | Cmd::Agent(agent::Cmd::ChatInput(ChatCmd::DroppedFiles { .. })) => {
            return None;
        }
        Cmd::Write {
            file: Own::State, ..
        } => "the write of the state of zendo",
        Cmd::Write {
            file: Own::Logs, ..
        } => "the write of the undo history",
        Cmd::Docs(docs::Cmd::Writes(_)) | Cmd::Safe(SafeCmd::NoteFollowed { .. }) => {
            "the write of a document"
        }
        Cmd::Docs(docs::Cmd::Conflicts(_)) => "the choice of a version of a document",
        Cmd::File(_) => "a file operation",
        Cmd::SetConfig { .. }
        | Cmd::Rekey {
            ask: rekey::Cmd::Write { .. },
            ..
        } => "the write of the config",
        Cmd::Agent(agent::Cmd::Stop { .. } | agent::Cmd::Log(_)) => "the signals of the quit",
        _ => "a command",
    })
}

/// The quit waits for `command` in the lane: a write of user data or of a file of zendo, a choice
/// of a version, a file operation, a write of the config or the keymap; not the signals and the log
/// of the agent or another command, which keep the time limit of the end of the exit (WRITE-7).
pub(in crate::runtime) fn awaited(command: &Cmd) -> bool {
    matches!(
        command,
        Cmd::Write { .. }
            | Cmd::Docs(docs::Cmd::Writes(_) | docs::Cmd::Conflicts(_))
            | Cmd::Safe(SafeCmd::NoteFollowed { .. })
            | Cmd::File(_)
            | Cmd::SetConfig { .. }
            | Cmd::Rekey {
                ask: rekey::Cmd::Write { .. },
                ..
            }
    )
}

/// The gate of the commands for the agent that wait for the writes of their step (COMMAND-7):
/// over the writer of the documents `writer`; the loop wakes by `wake` when the writes end.
pub(in crate::runtime) fn gate(
    writer: Writer<Router>,
    wake: Arc<Notify>,
) -> Box<dyn Gate<Router> + Send> {
    Box::new(AgentGate::new(writer, wake))
}

/// A command of the gate: a command for the agent (COMMAND-7).
pub(in crate::runtime) fn to_gate(command: &Cmd) -> bool {
    agent_gate::for_agent(command).is_some()
}

/// A look at the disk or a scan of the tree that the core asked for goes to the sources, in the
/// sequence of the facts of their source (SUB-3, TICKET-1); each other command goes on.
pub(in crate::runtime) fn to_sources(command: Cmd) -> ControlFlow<Asked, Cmd> {
    match command {
        Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LookAtDisk(look))) => {
            ControlFlow::Break(Asked::Look(look))
        }
        Cmd::Docs(docs::Cmd::Tree(tree_io::Cmd::ScanTree(scan))) => {
            ControlFlow::Break(Asked::Scan(scan))
        }
        other => ControlFlow::Continue(other),
    }
}

/// What the loop does itself with `command` (ASYNC-2): the bytes of an escape sequence of the font
/// recipe (FONT-35), the bell (ATTN-12), the bytes of a copy for the clipboard of the terminal, or
/// a read of the last frame, whose answer goes to the pointer (MOUSE-2); the executor runs each
/// other command.
pub(in crate::runtime) fn effect(command: Cmd) -> Effect<Engine> {
    match command {
        Cmd::Safe(SafeCmd::Look(look::SafeCmd::Fonts(fonts::SafeCmd::Escape(text)))) => {
            Effect::Bytes(text.into_bytes())
        }
        Cmd::Safe(SafeCmd::Sound(media::SafeCmd::Attention(attention::SafeCmd::Ring))) => {
            Effect::Ring
        }
        Cmd::Copies(copies::Cmd::Copy(text)) => Effect::Copy(
            osc52::osc52(&text).into_bytes(),
            Cmd::Copies(copies::Cmd::Copy(text)),
        ),
        Cmd::Pointer(ask) => Effect::Read(Box::new(
            |frame: Option<&Buffer>, engine: &Engine, executor: &Executor| {
                Sink::new(executor.results()).send(engine.screen_text(frame, ask));
            },
        )),
        other => Effect::Run(other),
    }
}

/// What the router tells the writer of the documents (WRITE-1, WRITE-2): which commands go to
/// it, the queue of the path of each, and what the answers of a write say. So the writer matches
/// no command of a pillar (PILLAR-18).
pub(in crate::runtime) const WRITES: writer::Keys<Router> = writer::Keys {
    goes: to_writer,
    queue: queue_of,
    write: write_of,
    failure,
    replace,
};

/// A command of the writer: a write of a document, or a command of its backup (WRITE-1,
/// WRITE-29); the writer does a command with no path at once.
fn to_writer(command: &Cmd) -> bool {
    matches!(
        command,
        Cmd::Docs(docs::Cmd::Writes(_) | docs::Cmd::Conflicts(_))
    )
}

/// The path of a command that goes into the queue of a path: a write of a document, or a command
/// of its backup.
fn queue_of(command: &Cmd) -> Option<&PathBuf> {
    match command {
        Cmd::Docs(docs::Cmd::Conflicts(r)) => r.path(),
        command => write_of(command),
    }
}

/// The path of the write of a document that `command` is; none for any other command.
pub(in crate::runtime) fn write_of(command: &Cmd) -> Option<&PathBuf> {
    match command {
        Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { path, .. })) => Some(path),
        _ => None,
    }
}

/// The file that `command` writes when the lane holds it and it never runs: a write of a document
/// or the save of a large document (B4B-173, DOC-36).
pub(in crate::runtime) fn unsent_of(command: &Cmd) -> Option<&PathBuf> {
    match command {
        Cmd::Docs(docs::Cmd::Large(large_read::Cmd::Save { path, .. })) => Some(path),
        other => write_of(other),
    }
}

/// Why the write of `path` with the answers `answers` did not write the file; none when it did.
fn failure(path: &Path, answers: &[Msg]) -> Option<String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    match answers.iter().find_map(|msg| {
        if let Msg::Docs(docs::News::Writes(writes_io::News::Written { result, .. })) = msg {
            Some(result)
        } else {
            None
        }
    }) {
        Some(Ok(_)) => None,
        Some(Err(why)) => Some(why.clone()),
        None if answers.iter().any(|msg| {
            matches!(
                msg,
                Msg::Docs(docs::News::Writes(writes_io::News::Waits { .. }))
            )
        }) =>
        {
            Some(format!("{name}: {name}~~ waits for a choice"))
        }
        None => Some(format!("{name}: the file changed outside zendo")),
    }
}

/// The request `new` takes the place of `old`, which never runs (WRITE-2). When the core built
/// `new` on the body of `old` (`queued`), the file holds the base of `old` when `new` runs, so
/// `new` takes that base, and what `old` was built on. Else the core built `new` on the file that
/// an answer told, a change from outside with `old` merged in, and its own base names that file
/// (WRITE-10). The core says which, as no hash can tell it (S71-13).
fn replace(old: Cmd, new: Cmd) -> Cmd {
    use writes_io::Cmd::Write;
    let (
        Cmd::Docs(docs::Cmd::Writes(Write {
            base: under,
            queued: was_queued,
            new: fresh,
            ..
        })),
        Cmd::Docs(docs::Cmd::Writes(Write {
            path,
            body,
            base,
            queued,
            new,
        })),
    ) = (old, new)
    else {
        unreachable!("the queue of a path holds writes of documents")
    };
    let write = match queued {
        true => Write {
            path,
            body,
            base: under,
            queued: was_queued,
            new: fresh || new,
        },
        false => Write {
            path,
            body,
            base,
            queued,
            new,
        },
    };
    Cmd::docs(write)
}

#[cfg(test)]
#[path = "perform_keys_tests.rs"]
mod tests;
