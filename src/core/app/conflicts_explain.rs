//! The explanation of the lost changes by the agent (WRITE-20): the question of a backup asks the
//! light model, off the loop, with a ticket; only the answer of the question that still waits
//! counts (TICKET-1).
use super::{Conflicts, Out, Waiting, name, rows};

/// The most chars of each version, and of the list of the lost changes, that go to the model: the
/// prompt has a bound.
const PART_CHARS: usize = 20_000;
/// The most chars of the name of the note in the prompt: with the three parts, the prompt has at
/// most 62,000 chars.
const NAME_CHARS: usize = 80;
/// The most cells of the answer that the question shows: it fits the screen, and the list of the
/// lost changes stays (S74-9).
const ANSWER_CELLS: usize = 600;
/// The most cells of an error that the question shows (S74-9).
const ERROR_CELLS: usize = 200;

/// The light model at a click on the button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    /// The model is there: the question goes.
    Ready,
    /// zendo still checks the login of the model (NAMES-21): the button waits.
    Checking,
    /// No light model is there to ask.
    Missing,
}

/// What the agent says about the lost changes of a question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Explain {
    /// The question to the model with this ticket runs.
    Asking(u64),
    Told(String),
    /// zendo still checks the login of the model.
    Checking,
    /// No light model is there to ask.
    NoModel,
    Failed(String),
}

impl Conflicts {
    /// The user asks the agent `agent` about the question that shows: once while it runs or after
    /// it told.
    pub(super) fn explain(&mut self, light: Light, agent: String) -> Vec<Out> {
        let Some(path) = self.asking().map(|(path, _)| path.clone()) else { return Vec::new() };
        self.explains += 1;
        let ticket = self.explains;
        self.agent = agent;
        let waiting = self.waiting.get_mut(&path).expect("the question that shows");
        if !matches!(waiting.explain, Some(Explain::Asking(_) | Explain::Told(_))) {
            waiting.explain = Some(match light {
                Light::Ready => Explain::Asking(ticket),
                Light::Checking => Explain::Checking,
                Light::Missing => Explain::NoModel,
            });
        }
        Vec::new()
    }

    /// The answer of the question with `ticket`; the answer of a question that waits no more, of
    /// a choice or of other versions, goes (TICKET-1).
    pub(super) fn explained(&mut self, ticket: u64, answer: Result<String, String>) -> Vec<Out> {
        let asked = |w: &&mut Waiting| w.chosen.is_none() && w.explain == Some(Explain::Asking(ticket));
        if let Some(waiting) = self.waiting.values_mut().find(asked) {
            waiting.explain = Some(match answer {
                Ok(text) => Explain::Told(short(&text, ANSWER_CELLS)),
                Err(why) => Explain::Failed(short(&why, ERROR_CELLS)),
            });
        }
        Vec::new()
    }

    /// The ticket and the words of the question to the model that runs for the question that shows.
    pub fn explain_ask(&self) -> Option<(u64, String)> {
        let (path, waiting) = self.asking()?;
        let Some(Explain::Asking(ticket)) = waiting.explain else { return None };
        let versions = waiting.versions.as_ref()?;
        let (file, backup) = (versions.file.text().unwrap_or(""), versions.backup.text().unwrap_or(""));
        Some((ticket, prompt(&name(path), &rows(&waiting.lost).into_iter().map(|(_, row)| row).collect::<Vec<_>>(), file, backup)))
    }

    /// The question that shows has changes that it loses, and the agent neither explains them now
    /// nor told: its button asks (WRITE-20).
    pub fn can_explain(&self) -> bool {
        self.asking().is_some_and(|(_, w)| !w.lost.is_empty() && !matches!(w.explain, Some(Explain::Asking(_) | Explain::Told(_))))
    }
}

/// The words of the question about the explanation, for the words of the question of a backup,
/// with the name of the agent `agent` (CODEXCLI-4).
pub(super) fn words(explain: Option<&Explain>, agent: &str) -> String {
    match explain {
        None => String::new(),
        Some(Explain::Asking(_)) => format!(" {agent} explains the lost changes…"),
        Some(Explain::Told(text)) => format!(" {agent}: {text}"),
        Some(Explain::Checking) => format!(" zendo still checks the light model of {agent}: try again in a moment."),
        Some(Explain::NoModel) => format!(" zendo has no light model of {agent} to explain the changes: `zendo doctor` tells why."),
        Some(Explain::Failed(why)) => format!(" {agent} could not explain the changes ({why}): try again."),
    }
}

/// The answer or the error on one line, at most `cells` wide on the screen: a wide char takes two
/// cells.
fn short(text: &str, cells: usize) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut used = 0;
    let end = line.char_indices().find(|(_, c)| {
        used += unicode_width::UnicodeWidthChar::width(*c).unwrap_or(0);
        used > cells
    });
    match end {
        Some((at, _)) => format!("{}…", &line[..at]),
        None => line,
    }
}

/// `text` with at most `PART_CHARS` chars, cut on a char; the cut says that the rest of `what`
/// is not shown.
fn cut(text: &str, what: &str) -> String {
    match text.char_indices().nth(PART_CHARS) {
        Some((at, _)) => format!("{}\n[… the rest of {what} is not shown]", &text[..at]),
        None => text.to_string(),
    }
}

/// The question to the model: the lost changes, and both versions, each with a bound.
fn prompt(name: &str, lost: &[String], file: &str, backup: &str) -> String {
    let name = match name.char_indices().nth(NAME_CHARS) {
        Some((at, _)) => format!("{}…", &name[..at]),
        None => name.to_string(),
    };
    format!(
        "You help the user of zendo, a notes app in a terminal, choose between two versions of the note {name}. \
         Another program changed the file while zendo had changes of its own: the file {name} keeps the version \
         from outside, and {name}~~ keeps the text of zendo. If the user keeps the file, these changes of \
         {name}~~ are lost (− a lost line, + the line of the file in its place):\n\n{lost}\n\n\
         The version from outside, the file {name}:\n<<<\n{file}\n>>>\n\n\
         The text of zendo, {name}~~:\n<<<\n{backup}\n>>>\n\n\
         In at most three short sentences, explain what the lost changes are and what the note loses with them. \
         Answer in plain text, with no markdown.",
        lost = cut(&lost.join("\n"), "the list of the lost changes"),
        file = cut(file, "the version"),
        backup = cut(backup, "the version"),
    )
}
