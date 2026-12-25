//! The facts of the root for the rows after the items of the thread of the chat (MODEL-7): what
//! the chat says with no item, the names of Claude Code and of the agent, the key that shows the
//! session, and the last edit. The agent group lays the rows from them with its threads, its link
//! and its terminals; the view colors them and fills their places at the draw (VIEW-1, VIEW-8,
//! KEYMAP-11).
use super::{ALL_KEY, App, Pass, SESSIONS, info};
use crate::core::shared::agent::AfterFacts;
use crate::keys::Pane;

/// The facts of the root for the rows after the items of the thread of the chat in the pass
/// `pass`: the scope of the thread and the last edit are of that pass.
pub(in crate::core) fn facts(app: &App, pass: Pass) -> AfterFacts {
    AfterFacts {
        empty: empty_thread(app, &info::scope(app, pass)).into(),
        cli: info::names(app).cli,
        slot: app.state.session.min(SESSIONS - 1),
        handoff_key: app.keys.key(Pane::Chat, "handoff"),
        agent: short_agent(&app.cfg.agent),
        last_edit: app.docs.last_edit_in(pass),
    }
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
