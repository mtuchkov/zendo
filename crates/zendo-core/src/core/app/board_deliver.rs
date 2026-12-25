//! What the board tells the chats: the messages that it delivers, the fuse, the watched messages
//! and the question of the session of a task without a target; the board decides them
//! (BOARD-1 to BOARD-3, BOARD-6, BOARD-10, BOARD-11, BOARD-37).
use super::{App, Ask, Commands, Item, Outgoing, SESSIONS};
use crate::core::agent;
use crate::core::agent::Agent;
use crate::core::agent::{side_chats, terms_io, transcript};
use crate::core::app::side_info::zendo_name;
use crate::core::app::work::names;
use crate::core::app::{attention as app_attention, board, chat, events, sound as app_sound};
use crate::core::media;
use crate::core::shared::agent::Question;
use crate::core::shared::board::{FUSE, Msg, label, tagged};
use crate::core::shared::session;
use crate::text::session_ids as ids;

/// Send `msgs` to session `r` as one question: to Claude Code while it runs, else to the
/// current thread of the chat, which opens if no agent runs (BOARD-2, BOARD-9, SESSIONS-4).
pub(in crate::core) fn board_send(app: &mut App, cmds: &mut Commands, r: usize, msgs: &[Msg]) {
    let shown = msgs
        .iter()
        .map(|m| label(m, &zendo_name(app, m.from).unwrap_or_default()))
        .collect::<Vec<_>>()
        .join("\n");
    let tags = msgs.iter().map(tagged).collect::<Vec<_>>().join("\n\n");
    let key = Agent::key_of_id(r);
    // A session or a fork that runs in its terminal gets the messages there (BOARD-2, FORK-18,
    // SESSIONS-4).
    if let Some(n) = app.agent.board_slot(r) {
        return board_send_cli(app, cmds, (n, &key), &shown, &tags);
    }
    chat::ensure_agent(app, cmds);
    let mut text = String::new();
    if !app.agent.threads().get(&key).is_some_and(|t| t.primed) {
        text.push_str(app.docs.library_view().prompt_text);
        text.push_str("\n\n");
    }
    text.push_str(&board::board_posts_context(app, r));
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
    // question waits for the copy, or a turn runs, the message waits in its queue. A fork that
    // the user does not see blinks, with no bell, as a session does below (ATTN-13).
    if side_chats::is_tab(&key) {
        let ask = transcript::Msg::Ask {
            key: key.clone(),
            out,
        };
        events::agent_msg(app, cmds, agent::Msg::Transcript(ask));
        return app_attention::calls(app, cmds, &key);
    }
    let known = app.state.session(&app.cfg.threads_key(), &key);
    chat::send_now(app, cmds, key, out, known);
    // Only an agent session gets here: a fork returned above, and its id is not a slot. The sound
    // group blinks it unless the user sees it (BOARD-2, ATTN-11).
    if r < SESSIONS {
        let shown = super::attention::shown(app, r);
        let blink = media::Msg::blink(r, shown, app.now.instant);
        app_sound::sound_msg(app, cmds, blink);
    }
}

/// The fuse holds the messages of session `r`: its chat tells the user once, and calls the user
/// as at the end of a turn; a fork blinks with no bell (BOARD-37, ATTN-13).
pub(super) fn board_held(app: &mut App, cmds: &mut Commands, r: usize) {
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Transcript(transcript::Msg::Item {
            key: Agent::key_of_id(r),
            item: Item::Info(format!(
                "the board started {FUSE} turns in a row: messages from other sessions wait until you ask a question"
            )),
        }),
    );
    app_attention::calls(app, cmds, &Agent::key_of_id(r));
}

/// A message that a watch printed shows in the chat of its session (BOARD-21).
pub(super) fn board_show_watched(app: &mut App, cmds: &mut Commands, r: usize, m: &Msg) {
    let shown = format!(
        "{} · watched",
        label(m, &zendo_name(app, m.from).unwrap_or_default())
    );
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Transcript(transcript::Msg::Item {
            key: Agent::key_of_id(r),
            item: Item::User(shown),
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
            ids::show(m.from),
            m.text
        ),
        choices,
        many: false,
        other: None,
    };
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Transcript(transcript::Msg::Item {
            key: Agent::key_of_id(m.from),
            item: Item::Question(Box::new(Ask::new(request, vec![q]))),
        }),
    );
    // A fork blinks with no bell, and its tab shows the waiting question with `!` (ATTN-13,
    // ASIDE-20).
    app_attention::calls(app, cmds, &Agent::key_of_id(m.from));
}

/// The messages go to Claude Code, which queues them while it works (BOARD-2, SESSIONS-4).
fn board_send_cli(
    app: &mut App,
    cmds: &mut Commands,
    (n, key): (usize, &str),
    shown: &str,
    text: &str,
) {
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Terms(terms_io::Msg::Paste {
            n,
            text: text.to_string(),
            soft: true,
            submit: true,
        }),
    );
    let (sent, shown) = (session::plain(text), shown.to_string());
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Transcript(transcript::Msg::ToCli {
            key: key.to_string(),
            sent,
            shown,
            info: None,
        }),
    );
}

fn board_choice_title(app: &App, n: usize) -> String {
    let name = names::session_name(app, n)
        .map(|s| format!(" · {s}"))
        .unwrap_or_default();
    format!("session {n}{name} · {}", app.agent.session_state(n))
}

#[cfg(test)]
#[path = "board_deliver_tests.rs"]
mod tests;
