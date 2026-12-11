//! The model of the comments of documentation of a code file (docs/zendo/files/files-code-comments.md,
//! FILES-111, FILES-112): the text of the file whose semantic tokens the server was asked for, so
//! that one text is asked once. The root reads the note pane, asks the server and gives the places
//! to the document (`code_comments.rs`).
use std::path::PathBuf;

/// A code file in read mode, and the version of its text.
pub type Text = (PathBuf, u64);

/// What the note pane shows: the code file in read mode, none in write mode or for another
/// document; whether its server runs and reads no code; and the version of the text whose places
/// the document has, and whether it shows comments.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    pub doc: Option<Text>,
    pub served: bool,
    pub ready: bool,
    pub has: Option<u64>,
    pub shows: bool,
}

/// A message of the comments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// What the note pane shows now.
    Follow(Seen),
    /// The tokens of the text went to the server.
    Asked(Text),
    /// The server answered the text that it was asked for with an error.
    Failed,
}

/// What the comments ask of the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    Done,
    /// Ask the server for the semantic tokens of this text (FILES-112).
    Ask(Text),
    /// The server of the file does not run: its comments show as they are (FILES-112).
    Clear(PathBuf),
}

/// The text whose tokens the server was asked for last, and the last text whose answer was an
/// error.
#[derive(Clone, Debug, Default)]
pub struct Comments {
    asked: Option<Text>,
    failed: Option<Text>,
}

impl Comments {
    pub fn update(&mut self, msg: Msg) -> Out {
        match msg {
            Msg::Follow(seen) => self.follow(seen),
            Msg::Asked(text) => {
                self.asked = Some(text);
                Out::Done
            }
            // A text is asked again once after an error, as `ContentModified` while the server
            // reads the code; a server that always fails is not asked in a loop.
            Msg::Failed => {
                if self.failed != self.asked {
                    self.failed = self.asked.take();
                }
                Out::Done
            }
        }
    }

    /// The text whose tokens the server was asked for last: its answer is of that text.
    pub fn asked(&self) -> Option<&Text> {
        self.asked.as_ref()
    }

    /// A text whose places the document lacks is asked for once, while its server reads no code;
    /// while its server does not run, the comments clear, and the next start asks again.
    fn follow(&mut self, seen: Seen) -> Out {
        let Some(doc) = seen.doc else { return Out::Done };
        if self.asked.as_ref().is_some_and(|(path, _)| *path != doc.0) || !seen.served {
            self.asked = None;
        }
        if !seen.served {
            return if seen.shows { Out::Clear(doc.0) } else { Out::Done };
        }
        let known = seen.has == Some(doc.1) || self.asked.as_ref() == Some(&doc);
        if seen.ready && !known { Out::Ask(doc) } else { Out::Done }
    }
}

#[cfg(test)]
#[path = "code_comments_model_tests.rs"]
mod tests;
