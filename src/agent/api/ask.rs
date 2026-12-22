//! The questions to the light model. The runtime asks each one away from the UI loop, and the
//! answer comes as a message, so the UI never waits for `claude -p` (ADR 0009, ADR 0010,
//! ADR 0028).
use super::{Api, Image, Path, PathBuf, cli, media_type};
use base64::engine::general_purpose::STANDARD;
use chrono::{DateTime, Local};
use std::fs;

/// What a request to the light model asks for: the request of the API, not a question of the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LightAsk {
    /// The name of agent session `n`, whose Claude session is `id` (NAMES-1).
    Name { n: usize, id: String },
    /// The name of the pasted image at this path (CLAUDE-37).
    Image(PathBuf),
    /// The title of the note of the float that opened at `opened`; `old` is the title of the agent
    /// that the answer replaces (FLOAT-18, FLOAT-19).
    Title {
        opened: DateTime<Local>,
        old: Option<String>,
    },
    /// Free keys for the key float, for the question with this number (REKEY-6, REKEY-5).
    Keys(u64),
    /// The explanation of the changes that a choice of a version loses, for the question of a
    /// backup with this ticket (WRITE-20).
    Lost(u64),
}

/// The system prompt of the questions that want a name or a few words.
const NAMES: &str =
    "You name things. Answer with the few words that the user asks for, and nothing else.";
/// The system prompt of the explanation of lost changes (WRITE-20).
const EXPLAIN: &str = "You explain the differences between two versions of a note to its author. Answer in at most three short sentences of plain text, and nothing else.";

impl LightAsk {
    /// The system prompt of the question, in place of the one of Claude Code.
    pub fn system(&self) -> &'static str {
        match self {
            Self::Lost(_) => EXPLAIN,
            Self::Name { .. } | Self::Image(_) | Self::Title { .. } | Self::Keys(_) => NAMES,
        }
    }
}

/// A question and the text of its answer, or the error.
pub type Answer = (LightAsk, Result<String, String>);

/// The question `question` to `api` through `claude -p`, with its system prompt: the text of the
/// answer, or the error (NAMES-21).
pub fn ask(
    api: &Api,
    question: &LightAsk,
    prompt: &str,
    image: Option<&Path>,
) -> Result<String, String> {
    let image = image.map(read_image).transpose()?;
    cli::ask(api, question.system(), prompt, image.as_ref())
}

/// The image at `path` in base64.
fn read_image(path: &Path) -> Result<Image, String> {
    use base64::Engine;
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Image {
        media: media_type(path),
        data: STANDARD.encode(bytes),
    })
}
