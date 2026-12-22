//! The names of pasted images as a component (COMP-1, COMP-4; docs/zendo/chat-attachments.md): the
//! chip of an image says `Image #n` until the name model names the image, through the API of the
//! agent or in a throwaway session; then it says `Image: <name>` (CLAUDE-37 to CLAUDE-39,
//! NAMES-15). The question is in no thread. The parent sends the questions and labels the chip
//! (COMP-7).
use std::collections::HashMap;
use std::iter;
use std::path::PathBuf;

/// The key of a throwaway session that names an image starts with this.
pub const IMAGE_PREFIX: &str = "(image) ";
/// The longest name, in chars.
const LONGEST: usize = 24;

pub const IMAGE_PROMPT: &str = "Name this image with one to three short lowercase words that tell what it \
shows, such as `login form` or `error dialog`. Answer with the name alone on one line.";

/// The throwaway sessions that name images: by session key, the file and the answer so far.
#[derive(Clone, Debug, Default)]
pub struct ImageNames {
    naming: HashMap<String, (PathBuf, String)>,
}

/// A message of the image names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The user pasted the image at `path`. `api`: the API of the agent answers; `sessions`: the
    /// agent runs and takes images in a prompt.
    Pasted {
        path: PathBuf,
        api: bool,
        sessions: bool,
    },
    /// A part of the answer in the throwaway session `key`.
    Text { key: String, text: String },
    /// The turn of `key` ended; `ok`: without an error.
    Ended { key: String, ok: bool },
    /// The API answered for the image at `path`.
    Answer { path: PathBuf, answer: String },
}

/// What the image names tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Ask the API for the name of the image at `path`.
    AskApi(PathBuf),
    /// Ask in the throwaway session `key` for the name of the image at `path`.
    Ask { key: String, path: PathBuf },
    /// The throwaway session `key` is over.
    Forget(String),
    /// `name` names the image at `path` (CLAUDE-38).
    Named { path: PathBuf, name: String },
}

impl ImageNames {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Pasted {
                path, api: true, ..
            } => vec![Out::AskApi(path)],
            Msg::Pasted {
                path,
                sessions: true,
                ..
            } => {
                let key = format!("{IMAGE_PREFIX}{}", path.display());
                self.naming
                    .insert(key.clone(), (path.clone(), String::new()));
                vec![Out::Ask { key, path }]
            }
            Msg::Pasted { .. } => vec![],
            Msg::Text { key, text } => {
                if let Some((_, buf)) = self.naming.get_mut(&key) {
                    buf.push_str(&text);
                }
                vec![]
            }
            Msg::Ended { key, ok } => {
                let Some((path, answer)) = self.naming.remove(&key) else {
                    return vec![];
                };
                let named = image_name(&answer)
                    .filter(|_| ok)
                    .map(|name| Out::Named { path, name });
                iter::once(Out::Forget(key)).chain(named).collect()
            }
            Msg::Answer { path, answer } => image_name(&answer)
                .map(|name| Out::Named { path, name })
                .into_iter()
                .collect(),
        }
    }

    /// No image waits for a name in a throwaway session.
    pub fn idle(&self) -> bool {
        self.naming.is_empty()
    }
}

/// The name in the answer: the last line that has letters, in lowercase words, cut at a word to
/// `LONGEST` chars.
fn image_name(answer: &str) -> Option<String> {
    let line = answer
        .lines()
        .rev()
        .find(|l| l.chars().any(char::is_alphanumeric))?;
    let words = line
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase);
    let name = words.fold(String::new(), |acc, w| match acc.is_empty() {
        true => w.chars().take(LONGEST).collect(),
        false if acc.chars().count() + 1 + w.chars().count() <= LONGEST => format!("{acc} {w}"),
        false => acc,
    });
    (!name.is_empty()).then_some(name)
}

#[cfg(test)]
#[path = "images_tests.rs"]
mod tests;
