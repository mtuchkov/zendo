//! The rows after the items of the thread of the chat with no theme (MODEL-7): those of the thread,
//! the state of its Claude Code session, and what the link to the agent tells. The fit lays them
//! and the model of the chat view holds them; the view colors them and fills their places at the
//! draw (VIEW-1, VIEW-8, KEYMAP-11).
use super::{ALL_KEY, App, Pass, SESSIONS, info};
use crate::core::transcript::lay::after;
use crate::keys::Pane;
use crate::text::ink;
use crate::text::ink::Row;

/// The rows after the items of the thread of the chat at the width `w`: the status of the turn,
/// the queue and the state of the Claude Code session; with no item and no turn, what the chat
/// does.
pub(crate) fn thread_after(app: &App, pass: Pass, w: usize) -> Vec<Row> {
    let key = info::key(app);
    let mut out: Vec<Row> = match app
        .agent
        .threads()
        .get(&key)
        .filter(|th| !th.items.is_empty() || th.busy.is_some())
    {
        Some(th) => after::status(th, w, app.now.instant)
            .into_iter()
            .chain(after::queue(th, w))
            .collect(),
        None => after::said(&empty_thread(app, &info::scope(app, pass)), w),
    };
    out.extend(session_row(app));
    out
}

/// The same in the chat pane, with what the link to the agent tells: why it is down, or that it
/// starts.
pub(crate) fn transcript_after(app: &App, pass: Pass, w: usize) -> Vec<Row> {
    let mut rows = thread_after(app, pass, w);
    if let Some(down) = app.agent.link().down() {
        rows.extend(after::down(down, w));
    } else if !app.agent.link().ready() && app.agent.link().running() {
        rows.push(after::starting(
            &short_agent(&app.cfg.agent),
            app.docs.writer().seen(pass).last_edit(),
        ));
    }
    rows
}

/// The names in the keymap of the keys of the places of `rows`, for the steps of `update` that read
/// the text of the rows (KEYMAP-11).
pub(crate) fn key_names(app: &App, rows: &[Row]) -> Vec<(&'static str, String)> {
    let actions =
        rows.iter()
            .flat_map(|row| row.places.iter())
            .filter_map(|(_, place)| match place {
                ink::Place::Key(action) => Some(*action),
                _ => None,
            });
    actions
        .filter_map(|action| app.keys.key(Pane::Chat, action).map(|name| (action, name)))
        .collect()
}

/// The state of the Claude Code session of the agent session in the chat (SESSIONS-20), with the
/// key that shows it when the keymap has one.
fn session_row(app: &App) -> Option<Row> {
    let state = app.agent.cli().state(app.state.session.min(SESSIONS - 1))?;
    let key = app.keys.key(Pane::Chat, "handoff").map(|_| "handoff");
    Some(after::session(
        &info::names(app).cli,
        state,
        app.agent.cli().born(),
        key,
    ))
}

/// What the chat says before the first question about the scope `key`.
fn empty_thread(app: &App, key: &str) -> [String; 5] {
    let word = info::file_word(app);
    let what = if key == ALL_KEY {
        "all notes".to_string()
    } else {
        format!("this {word}")
    };
    let who = info::profile(app).map_or("The agent", |p| p.name);
    let reads = if key == ALL_KEY {
        "the notes".to_string()
    } else {
        format!("the {word} and the notes it links to")
    };
    [
        format!("Ask about {what}."),
        String::new(),
        format!("{who} reads {reads}, and edits files without a question."),
        String::new(),
        "Shell commands are blocked.".to_string(),
    ]
}

/// The name of the agent in its command: the program, with no path and no version.
fn short_agent(cmd: &str) -> String {
    let last = cmd
        .split_whitespace()
        .find(|p| !p.starts_with('-') && *p != "npx")
        .unwrap_or(cmd);
    last.rsplit('/')
        .next()
        .unwrap_or(last)
        .split('@')
        .next()
        .unwrap_or(last)
        .to_string()
}

#[cfg(test)]
#[path = "after_tests.rs"]
mod tests;
