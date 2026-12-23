//! The explanation of the lost changes by the agent (WRITE-20): the question of a backup asks the
//! light model, off the loop, with a ticket; only the answer of the question that still waits
//! counts (TICKET-1).
use super::{Cmd, Conflicts, Out, Waiting, name, rows};
use crate::core::shared::agent::api::Api;

/// The most chars of each version, and of the list of the lost changes, that go to the model: the
/// prompt has a bound.
const PART_CHARS: usize = 20_000;
/// The most chars of the name of the note in the prompt: with the three parts, the prompt has at
/// most 62,000 chars.
const NAME_CHARS: usize = 80;
/// The most cells of the answer that the question keeps; it shows the rows of it that the screen
/// has (S74-9).
const ANSWER_CELLS: usize = 600;
/// The most cells of an error that the question shows (S74-9).
const ERROR_CELLS: usize = 200;

/// The light model that explains, which the root tells when it changes (WRITE-20).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Light {
    /// The model `api` is there: the question goes to it.
    Ready(Api),
    /// zendo still checks the login of the model (NAMES-21): the button waits.
    Checking,
    /// No light model is there to ask.
    #[default]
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
    /// it told. A new question to the light model goes up as a command with its ticket.
    pub(super) fn explain(&mut self, agent: String) -> Vec<Out> {
        let Some(path) = self.asking().map(|(path, _)| path.clone()) else {
            return Vec::new();
        };
        self.explains += 1;
        let ticket = self.explains;
        self.agent = agent;
        let waiting = self
            .waiting
            .get_mut(&path)
            .expect("the question that shows");
        if matches!(waiting.explain, Some(Explain::Asking(_) | Explain::Told(_))) {
            return Vec::new();
        }
        let (explain, api) = match self.light.clone() {
            Light::Ready(api) => (Explain::Asking(ticket), Some(api)),
            Light::Checking => (Explain::Checking, None),
            Light::Missing => (Explain::NoModel, None),
        };
        waiting.explain = Some(explain);
        self.explain_ask()
            .zip(api)
            .map(|((ticket, prompt), api)| {
                Out::Ask(Cmd::Explain {
                    api,
                    ticket,
                    prompt,
                })
            })
            .into_iter()
            .collect()
    }

    /// The answer of the question with `ticket`; the answer of a question that waits no more, of
    /// a choice or of other versions, goes (TICKET-1).
    pub(super) fn explained(&mut self, ticket: u64, answer: Result<String, String>) -> Vec<Out> {
        let asked =
            |w: &&mut Waiting| w.chosen.is_none() && w.explain == Some(Explain::Asking(ticket));
        if let Some(waiting) = self.waiting.values_mut().find(asked) {
            waiting.explain = Some(match answer {
                Ok(text) => told(&text),
                Err(why) => Explain::Failed(short(&why, ERROR_CELLS)),
            });
        }
        Vec::new()
    }

    /// The ticket and the words of the question to the model that runs for the question that shows.
    pub(super) fn explain_ask(&self) -> Option<(u64, String)> {
        let (path, waiting) = self.asking()?;
        let Some(Explain::Asking(ticket)) = waiting.explain else {
            return None;
        };
        let versions = waiting.versions.as_ref()?;
        let (file, backup) = (
            versions.file.text().unwrap_or(""),
            versions.backup.text().unwrap_or(""),
        );
        Some((
            ticket,
            prompt(
                &name(path),
                &rows(&waiting.lost)
                    .into_iter()
                    .map(|(_, row)| row)
                    .collect::<Vec<_>>(),
                file,
                backup,
            ),
        ))
    }

    /// What the agent says about the lost changes of the question that shows, or why it says
    /// nothing, with its name `agent` (CODEXCLI-4): the question shows it over its button
    /// (WRITE-20).
    pub(super) fn explanation(&self) -> Option<String> {
        let (_, waiting) = self.asking()?;
        Some(words(waiting.explain.as_ref()?, &self.agent))
    }

    /// The question that shows has changes that it loses, and the agent neither explains them now
    /// nor told: its button asks (WRITE-20).
    pub(super) fn can_explain(&self) -> bool {
        self.asking().is_some_and(|(_, w)| {
            !w.lost.is_empty() && !matches!(w.explain, Some(Explain::Asking(_) | Explain::Told(_)))
        })
    }
}

/// The words about the explanation, with the name of the agent `agent` (CODEXCLI-4).
fn words(explain: &Explain, agent: &str) -> String {
    match explain {
        Explain::Asking(_) => format!("{agent} explains the lost changes…"),
        Explain::Told(text) => format!("{agent}: {text}"),
        Explain::Checking => {
            format!("zendo still checks the light model of {agent}: try again in a moment.")
        }
        Explain::NoModel => format!(
            "zendo has no light model of {agent} to explain the changes: `zendo doctor` tells why."
        ),
        Explain::Failed(why) => {
            format!("{agent} could not explain the changes ({why}): try again.")
        }
    }
}

/// The answer of the model, cut. An answer whose kept part has no visible char, one that is no
/// white space and takes a cell, is no answer, and the button asks again (A7R-22, A7R-40). A
/// control char has no width.
fn told(text: &str) -> Explain {
    let visible = |c: char| {
        !c.is_whitespace() && unicode_width::UnicodeWidthChar::width(c).is_some_and(|w| w > 0)
    };
    let (kept, cut) = kept(text, ANSWER_CELLS);
    if !kept.chars().any(visible) {
        return Explain::Failed("it gave no answer".into());
    }
    Explain::Told(if cut { format!("{kept}…") } else { kept })
}

/// The answer or the error on one line, at most `cells` wide on the screen, with "…" at a cut.
fn short(text: &str, cells: usize) -> String {
    match kept(text, cells) {
        (kept, true) => format!("{kept}…"),
        (kept, false) => kept,
    }
}

/// The part of `text` on one line that fits `cells` cells, and whether the rest is cut: the cut
/// is between grapheme clusters; a wide cluster takes two cells, and a cluster of no width one, so
/// that chars of no width have a bound; a cluster takes at most 4 bytes for each cell.
fn kept(text: &str, cells: usize) -> (String, bool) {
    use unicode_segmentation::UnicodeSegmentation;
    let mut line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let (mut used, mut bytes) = (0, 0);
    let end = line.grapheme_indices(true).find(|(_, g)| {
        used += unicode_width::UnicodeWidthStr::width(*g).max(1);
        bytes += g.len();
        used > cells || bytes > 4 * cells
    });
    let end = end.map(|(at, _)| at);
    if let Some(at) = end {
        line.truncate(at);
    }
    (line, end.is_some())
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
