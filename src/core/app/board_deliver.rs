//! What the board tells the chats: the messages that it delivers, the fuse, the watched messages
//! and the question of the session of a task without a target; the board decides them
//! (BOARD-1 to BOARD-3, BOARD-6, BOARD-10, BOARD-11, BOARD-37).
use super::{App, Ask, Commands, Item, Outgoing, SESSIONS};
use crate::agent::Question;
use crate::board::{FUSE, Msg, label, tagged};
use crate::core::app::side_info::{key_of_id, zendo_name};

/// Send `msgs` to session `r` as one question: to Claude Code while it runs, else to the
/// current thread of the chat, which opens if no agent runs (BOARD-2, BOARD-8, BOARD-9).
pub(crate) fn board_send(app: &mut App, cmds: &mut Commands, r: usize, msgs: &[Msg]) {
    let shown = msgs
        .iter()
        .map(|m| label(m, &zendo_name(app, m.from).unwrap_or_default()))
        .collect::<Vec<_>>()
        .join("\n");
    let tags = msgs.iter().map(tagged).collect::<Vec<_>>().join("\n\n");
    let key = key_of_id(r);
    // A session or a fork that runs in its terminal gets the messages there (BOARD-8).
    if let Some(n) = crate::core::app::board::board_slot(app, r) {
        return board_send_cli(app, cmds, (n, &key), &shown, &tags);
    }
    crate::core::app::chat::ensure_agent(app, cmds);
    let mut text = String::new();
    if !app.agent.threads().get(&key).is_some_and(|t| t.primed) {
        text.push_str(app.docs.library_view().prompt_text);
        text.push_str("\n\n");
    }
    text.push_str(&crate::core::app::board::board_posts_context(app, r));
    text.push_str(&tags);
    let out = Outgoing {
        question: shown,
        text,
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 0,
        fresh: false,
    };
    // A fork with no session yet copies the thread of its parent first (FORK-1); while its first
    // question waits for the copy, or a turn runs, the message waits in its queue.
    if crate::core::side_chats::is_tab(&key) {
        return crate::core::app::events::agent_msg(
            app,
            cmds,
            crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Ask { key, out }),
        );
    }
    let known = app.state.session(&app.cfg.threads_key(), &key);
    crate::core::app::chat::send_now(app, cmds, key, out, known);
    // Only an agent session gets here: a fork returned above, and its id is not a slot.
    if r < SESSIONS && !super::attention::sees(app, r) {
        crate::core::app::attention::attention_msg(
            app,
            cmds,
            crate::core::attention::Msg::Blink {
                slot: r,
                at: app.now.instant,
            },
        );
    }
}

/// The fuse holds the messages of session `r`: its chat tells the user once (BOARD-37).
pub(super) fn board_held(app: &mut App, cmds: &mut Commands, r: usize) {
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Item {
            key: key_of_id(r),
            item: Item::Info(format!(
                "the board started {FUSE} turns in a row: messages from other sessions wait until you ask a question"
            )),
            now: app.now.instant,
        }),
    );
    if r < SESSIONS {
        crate::core::app::attention::turn_ended(app, cmds, r);
    }
}

/// A message that a watch printed shows in the chat of its session (BOARD-21).
pub(super) fn board_show_watched(app: &mut App, cmds: &mut Commands, r: usize, m: &Msg) {
    let shown = format!(
        "{} · watched",
        label(m, &zendo_name(app, m.from).unwrap_or_default())
    );
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Item {
            key: key_of_id(r),
            item: Item::User(shown),
            now: app.now.instant,
        }),
    );
}

/// A task without a target: its chat asks the user which session takes it (BOARD-10).
pub(super) fn board_ask(app: &mut App, cmds: &mut Commands, request: u64, m: &Msg) {
    let choices = (0..SESSIONS)
        .filter(|n| *n != m.from)
        .map(|n| (n.to_string(), board_choice_title(app, n)))
        .collect();
    let q = Question {
        field: "session".into(),
        text: format!(
            "Session {} hands off a task. Which session takes it?\n\n{}",
            crate::board::ids::show(m.from),
            m.text
        ),
        choices,
        many: false,
        other: None,
    };
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Item {
            key: key_of_id(m.from),
            item: Item::Question(Box::new(Ask::new(request, vec![q]))),
            now: app.now.instant,
        }),
    );
    // A fork's id is not a slot: its tab shows the waiting question with `!` (ASIDE-20).
    if m.from < SESSIONS {
        crate::core::app::attention::turn_ended(app, cmds, m.from);
    }
}

/// The messages go to Claude Code, which queues them while it works (BOARD-8).
fn board_send_cli(
    app: &mut App,
    cmds: &mut Commands,
    (n, key): (usize, &str),
    shown: &str,
    text: &str,
) {
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Paste {
            n,
            text: text.to_string(),
            soft: true,
            submit: true,
        }),
    );
    let (sent, shown) = (crate::session::plain(text), shown.to_string());
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::ToCli {
            key: key.to_string(),
            sent,
            shown,
            info: None,
            now: app.now.instant,
        }),
    );
}

fn board_choice_title(app: &App, n: usize) -> String {
    let name = crate::core::app::work::names::session_name(app, n)
        .map(|s| format!(" · {s}"))
        .unwrap_or_default();
    format!(
        "session {n}{name} · {}",
        crate::core::app::board::board_state_name(app, n)
    )
}

#[cfg(test)]
#[path = "board_deliver_tests.rs"]
mod tests;
