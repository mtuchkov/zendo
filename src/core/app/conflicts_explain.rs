//! The explanation of the lost changes by Claude (WRITE-20): the question of a backup asks the
//! light model, off the loop, with a ticket; only the answer of the question that still waits
//! counts (TICKET-1).
use super::{Conflicts, Out, Waiting, name, rows};

/// The most chars of each version that go to Claude.
const VERSION_CHARS: usize = 20_000;
/// The most chars of the answer that the question shows: it fits the screen (S74-9).
const ANSWER_CHARS: usize = 600;

/// What Claude says about the lost changes of a question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Explain {
    /// The question to Claude with this ticket runs.
    Asking(u64),
    Told(String),
    /// No light model is there to ask.
    NoModel,
    Failed(String),
}

impl Conflicts {
    /// The user asks Claude about the question that shows: once while it runs or after it told.
    pub(super) fn explain(&mut self, model: bool) -> Vec<Out> {
        let Some(path) = self.asking().map(|(path, _)| path.clone()) else { return Vec::new() };
        self.explains += 1;
        let ticket = self.explains;
        let waiting = self.waiting.get_mut(&path).expect("the question that shows");
        if !matches!(waiting.explain, Some(Explain::Asking(_) | Explain::Told(_))) {
            waiting.explain = Some(if model { Explain::Asking(ticket) } else { Explain::NoModel });
        }
        Vec::new()
    }

    /// The answer of the question with `ticket`; the answer of a question that waits no more, of
    /// a choice or of other versions, goes (TICKET-1).
    pub(super) fn explained(&mut self, ticket: u64, answer: Result<String, String>) -> Vec<Out> {
        let asked = |w: &&mut Waiting| w.chosen.is_none() && w.explain == Some(Explain::Asking(ticket));
        if let Some(waiting) = self.waiting.values_mut().find(asked) {
            waiting.explain = Some(match answer {
                Ok(text) => Explain::Told(short(&text)),
                Err(why) => Explain::Failed(why),
            });
        }
        Vec::new()
    }

    /// The ticket and the words of the question to Claude that runs for the question that shows.
    pub fn explain_ask(&self) -> Option<(u64, String)> {
        let (path, waiting) = self.asking()?;
        let Some(Explain::Asking(ticket)) = waiting.explain else { return None };
        let versions = waiting.versions.as_ref()?;
        let (file, backup) = (versions.file.text().unwrap_or(""), versions.backup.text().unwrap_or(""));
        Some((ticket, prompt(&name(path), &rows(&waiting.lost).into_iter().map(|(_, row)| row).collect::<Vec<_>>(), file, backup)))
    }

    /// The question that shows has changes that it loses, and Claude neither explains them now
    /// nor told: its button asks (WRITE-20).
    pub fn can_explain(&self) -> bool {
        self.asking().is_some_and(|(_, w)| !w.lost.is_empty() && !matches!(w.explain, Some(Explain::Asking(_) | Explain::Told(_))))
    }
}

/// The words of the question about the explanation, for the words of the question of a backup;
/// `{agent}` marks the name of the agent (CODEXCLI-4).
pub(super) fn words(explain: Option<&Explain>) -> String {
    match explain {
        None => String::new(),
        Some(Explain::Asking(_)) => " {agent} explains the lost changes…".into(),
        Some(Explain::Told(text)) => format!(" {{agent}}: {text}"),
        Some(Explain::NoModel) => " zendo has no light model of {agent} to explain the changes: `zendo doctor` tells why.".into(),
        Some(Explain::Failed(why)) => format!(" {{agent}} could not explain the changes ({why}): try again."),
    }
}

/// The answer on one line, at most `ANSWER_CHARS` chars.
fn short(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(ANSWER_CHARS) {
        Some((at, _)) => format!("{}…", &line[..at]),
        None => line,
    }
}

/// `text` with at most `VERSION_CHARS` chars.
fn cut(text: &str) -> String {
    match text.char_indices().nth(VERSION_CHARS) {
        Some((at, _)) => format!("{}\n[… the rest of the version is not shown]", &text[..at]),
        None => text.to_string(),
    }
}

/// The question to Claude: the lost changes, and both versions.
fn prompt(name: &str, lost: &[String], file: &str, backup: &str) -> String {
    format!(
        "You help the user of zendo, a notes app in a terminal, choose between two versions of the note {name}. \
         Another program changed the file while zendo had changes of its own: the file {name} keeps the version \
         from outside, and {name}~~ keeps the text of zendo. If the user keeps the file, these changes of \
         {name}~~ are lost (− a lost line, + the line of the file in its place):\n\n{lost}\n\n\
         The version from outside, the file {name}:\n<<<\n{file}\n>>>\n\n\
         The text of zendo, {name}~~:\n<<<\n{backup}\n>>>\n\n\
         In at most three short sentences, explain what the lost changes are and what the note loses with them. \
         Answer in plain text, with no markdown.",
        lost = lost.join("\n"),
        file = cut(file),
        backup = cut(backup),
    )
}
