//! The questions to the light model. The runtime asks each one away from the UI loop, and the
//! answer comes as a message, so the UI never waits for `claude -p` (ADR 0009, ADR 0010,
//! ADR 0028).
use super::*;
use chrono::{DateTime, Local};

/// What a question asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// The name of agent session `n`, whose Claude session is `id` (NAMES-1).
    Name { n: usize, id: String },
    /// The name of the pasted image at this path (CLAUDE-37).
    Image(PathBuf),
    /// The title of the note of the float that opened at `opened`; `old` is the title of the agent
    /// that the answer replaces (FLOAT-18, FLOAT-19).
    Title { opened: DateTime<Local>, old: Option<String> },
    /// Free keys for the key float, for the question with this number (REKEY-6, REKEY-5).
    Keys(u64),
    /// The explanation of the changes that a choice of a version loses, for the question of a
    /// backup with this ticket (WRITE-20).
    Lost(u64),
}

/// A question and the text of its answer, or the error.
pub type Answer = (Question, Result<String, String>);

/// One question to `api` through `claude -p`: the text of the answer, or the error (NAMES-21).
pub fn ask(api: &Api, prompt: &str, image: Option<&Path>) -> Result<String, String> {
    let image = image.map(read_image).transpose()?;
    cli::ask(api, prompt, image.as_ref())
}

/// The image at `path` in base64.
fn read_image(path: &Path) -> Result<Image, String> {
    use base64::Engine;
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Image { media: media_type(path), data: base64::engine::general_purpose::STANDARD.encode(bytes) })
}
