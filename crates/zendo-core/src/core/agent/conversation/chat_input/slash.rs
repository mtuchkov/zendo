//! `/` in the chat input: the slash commands of the agent and of zendo. zendo passes the commands
//! of the agent through: the list comes from the agent, and the command goes to the agent as the
//! user typed it. They show at the start of the input and after a space. zendo does its own
//! commands itself, and only at the start of the input (CLAUDE-28, ADR 0027).
use super::Composer;
use crate::core::shared::agent::Command;
use crate::keys;
use crate::keys::{KeyCode, KeyEvent};

/// The commands of the agent, and the open suggestions.
#[derive(Clone, Debug, Default)]
pub struct Slash {
    pub commands: Vec<Command>,
    /// The commands that match what follows `/`, best first, and the selected one.
    pub hits: Vec<Command>,
    pub sel: usize,
    pub open: bool,
}

/// The commands of zendo: zendo does them itself and does not send them (ADR 0027).
pub const OWN: &[(&str, &str, &str)] = &[
    (
        "new",
        "a new thread; the text after it goes to the new thread",
        "text for the new thread",
    ),
    (
        "side",
        "a side chat on a copy of the thread; the text after it is its first question",
        "question",
    ),
    ("btw", "a side chat, as /side", "question"),
    (
        "fork",
        "a fork of the agent session; the text after it is its first question",
        "question",
    ),
];

/// The command is one of zendo.
fn is_own(c: &Command) -> bool {
    OWN.iter().any(|(n, ..)| *n == c.name)
}

/// The `/name` before the cursor, at the start of a word.
struct Token {
    /// The column of the `/` in the line of the cursor.
    at: usize,
    name: String,
    /// The `/` is the first char of the input: the commands of zendo work there.
    start: bool,
}

/// The commands of zendo first, then the ones of the agent; a command of zendo wins over a command
/// of the agent with the same name (CLAUDE-28, ADR 0027).
pub fn with_own(agent: Vec<Command>) -> Vec<Command> {
    let own = OWN.iter().map(|(name, about, hint)| Command {
        name: (*name).into(),
        description: (*about).into(),
        hint: Some((*hint).into()),
    });
    own.chain(agent.into_iter().filter(|c| !is_own(c)))
        .collect()
}

/// The commands whose name starts with `q`, then the ones whose name has it.
pub fn matches(commands: &[Command], q: &str) -> Vec<Command> {
    let q = q.to_lowercase();
    let starts = commands
        .iter()
        .filter(|c| c.name.to_lowercase().starts_with(&q));
    let has = commands
        .iter()
        .filter(|c| !c.name.to_lowercase().starts_with(&q) && c.name.to_lowercase().contains(&q));
    starts.chain(has).cloned().collect()
}

impl Composer {
    /// The commands of the agent, as it sent them.
    pub(in crate::core::agent::conversation::chat_input::composer) fn set_commands(
        &mut self,
        commands: Vec<Command>,
    ) {
        self.slash.commands = with_own(commands);
    }

    /// The word before the cursor when it starts with `/`: at the start of the input, or after a
    /// space (CLAUDE-28).
    fn slash_token(&self) -> Option<Token> {
        let e = &self.input;
        let before: Vec<char> = e.lines.get(e.row)?.chars().take(e.col).collect();
        let at = before
            .iter()
            .rposition(|c| c.is_whitespace())
            .map_or(0, |i| i + 1);
        let name: String = before.get(at + 1..)?.iter().collect();
        let start = e.row == 0 && before[..at].iter().all(|c| c.is_whitespace());
        (before.get(at) == Some(&'/')).then_some(Token { at, name, start })
    }

    /// After a key in the chat input: open, update or close the suggestions. After a space, a word
    /// that matches no command, such as a path, opens none: the keys stay with the input.
    pub(in crate::core::agent::conversation::chat_input::composer) fn update_slash(&mut self) {
        let token = self
            .slash_token()
            .filter(|_| !self.slash.commands.is_empty());
        let Some(t) = token else {
            self.slash.open = false;
            return;
        };
        let here: Vec<Command> = self
            .slash
            .commands
            .iter()
            .filter(|c| t.start || !is_own(c))
            .cloned()
            .collect();
        let hits = matches(&here, &t.name);
        if hits.is_empty() && !t.start {
            self.slash.open = false;
            return;
        }
        if !self.slash.open || hits != self.slash.hits {
            self.slash.sel = 0;
        }
        self.slash.hits = hits;
        self.slash.open = true;
    }

    /// The keys of the open suggestions: the arrows choose, `tab` takes one, `esc` closes. `enter`
    /// takes one when the name is not complete yet; else it sends. True when the key was used.
    /// `take`: the key of `next_pane`, which takes a suggestion here.
    pub(in crate::core::agent::conversation::chat_input::composer) fn key_slash(
        &mut self,
        k: &KeyEvent,
        act: Option<keys::ChatAct>,
        take: bool,
    ) -> bool {
        use crate::keys::ChatAct;
        let n = self.slash.hits.len();
        let exact = self
            .slash_token()
            .is_some_and(|t| self.slash.hits.iter().any(|c| c.name == t.name));
        match act {
            _ if k.code == KeyCode::Esc => self.slash.open = false,
            Some(ChatAct::Down) if n > 0 => self.slash.sel = (self.slash.sel + 1).min(n - 1),
            Some(ChatAct::Up) => self.slash.sel = self.slash.sel.saturating_sub(1),
            _ if take && n > 0 => self.take_slash(),
            Some(ChatAct::Send) if n > 0 && !exact => self.take_slash(),
            _ => return false,
        }
        true
    }

    /// Put the selected command in place of the word of the `/`, and a space after it.
    fn take_slash(&mut self) {
        let (Some(c), Some(t)) = (
            self.slash.hits.get(self.slash.sel).cloned(),
            self.slash_token(),
        ) else {
            return;
        };
        let line = &mut self.input.lines[self.input.row];
        let head: String = line.chars().take(t.at).collect();
        let rest: String = line
            .chars()
            .skip(t.at)
            .skip_while(|ch| !ch.is_whitespace())
            .collect();
        *line = format!("{head}/{} {}", c.name, rest.trim_start());
        self.input.col = t.at + c.name.chars().count() + 2;
        self.input.dirty = true;
        self.slash.open = false;
    }
}

#[cfg(test)]
#[path = "slash_tests.rs"]
mod tests;
