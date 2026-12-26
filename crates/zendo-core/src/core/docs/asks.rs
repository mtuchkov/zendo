//! The asks of the jobs of the agent that need the documents (D-R1-1; plan part 8.3): the root
//! forwards an ask of the agent group, the docs group decides what it gets (which document, whether
//! there is one, its name in the repository and its text) and tells it in `Out::Asked`, and the
//! root builds the message of the agent group from that out, never from a query.
use super::{Docs, Out};
use crate::core::shared::TitleJob;
use chrono::{DateTime, Local};
use std::path::{Path, PathBuf};

/// An ask of the jobs of the agent that needs the facts of the documents.
#[derive(Debug)]
pub enum Ask {
    /// The agent can take the question of the file `0`, from the repository root: its text, and
    /// whether it is a note (NOTE-22, NOTE-23).
    MetaStart(String),
    /// The answer for the file `0` came: its text now (NOTE-22).
    MetaDone(String),
    /// The question for the title of the note of the open float: its name and its text
    /// (FLOAT-18).
    TitleFloat(TitleJob),
    /// The question for the title of the note of a closed float in `path`: none when its text is
    /// gone (FLOAT-19).
    TitleFile { job: TitleJob, path: PathBuf },
    /// The recap of the note on the screen: none with no open document (WORK-12).
    Recap,
    /// The float that is open: when it opened and its text (FLOAT-18, FLOAT-19).
    Float,
}

/// What the docs group gives an ask of the jobs of the agent.
#[derive(Debug, PartialEq, Eq)]
pub enum Asked {
    /// The file `rel` of a question that starts, its text, and whether it is a note.
    MetaStart {
        rel: String,
        text: Option<String>,
        note: bool,
    },
    /// The text of the file `rel` now.
    MetaDone { rel: String, text: Option<String> },
    /// The note of the question for a title: its name and its text.
    Title {
        job: TitleJob,
        rel: String,
        text: String,
    },
    /// The note on the screen whose recap is asked.
    Recap(String),
    /// The float that is open, when it opened and its text; none with no float.
    Float(Option<(DateTime<Local>, String)>),
}

impl Docs {
    /// The ask of the jobs of the agent: the group decides what it gets.
    pub(super) fn asked(&self, ask: Ask) -> Vec<Out> {
        let asked = match ask {
            Ask::MetaStart(rel) => {
                let path = self.library_view().root.join(&rel);
                let text = self.body_of(&path).map(str::to_string);
                let note = self.in_notes(&path);
                Some(Asked::MetaStart { rel, text, note })
            }
            Ask::MetaDone(rel) => {
                let path = self.library_view().root.join(&rel);
                let text = self.body_of(&path).map(str::to_string);
                Some(Asked::MetaDone { rel, text })
            }
            Ask::TitleFloat(job) => {
                let rel = self.edit_path().map(|p| self.rel_of(p));
                let rel = rel.unwrap_or_else(|| "new note".to_string());
                let text = self.edit_text();
                Some(Asked::Title { job, rel, text })
            }
            Ask::TitleFile { job, path } => self.body_of(&path).map(|text| Asked::Title {
                job,
                rel: self.rel_of(&path),
                text: text.to_string(),
            }),
            Ask::Recap => self
                .library_view()
                .current
                .map(|p| Asked::Recap(self.rel_of(p))),
            Ask::Float => {
                let float = self.float_opened().map(|at| (at, self.edit_text()));
                Some(Asked::Float(float))
            }
        };
        asked.map(Out::Asked).into_iter().collect()
    }

    /// The path of `path` from the repository root.
    pub(super) fn rel_of(&self, path: &Path) -> String {
        let root = self.library_view().root;
        path.strip_prefix(root)
            .unwrap_or(path)
            .display()
            .to_string()
    }

    /// `path` is a note: in the notes folder.
    fn in_notes(&self, path: &Path) -> bool {
        path.starts_with(self.library_view().notes_dir)
    }
}

#[cfg(test)]
#[path = "asks_tests.rs"]
mod tests;
