//! The model of the comments of documentation of a code file (docs/zendo/files/files-code-comments.md,
//! FILES-119, FILES-120): the text of the file whose semantic tokens the server was asked for, so
//! that one text is asked once, and that its answer goes only to that text. The root reads the note
//! pane and gives the places to the document (`code_comments.rs`); the code group asks the server
//! (`core::codenav`).
use std::ops::Range;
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
    /// The answer of the server for the text that it was asked for: the lines of its comments, or
    /// none for an error; `held`: the text that the note pane holds now.
    Answer {
        lines: Option<Vec<Range<usize>>>,
        held: Option<Text>,
    },
}

/// What the comments ask of the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    Done,
    /// Ask the server for the semantic tokens of this text (FILES-120).
    Ask(Text),
    /// The server of the file does not run: its comments show as they are (FILES-120).
    Clear(PathBuf),
    /// The lines of the comments of this text go to the document (FILES-119).
    Give(Text, Vec<Range<usize>>),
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
            Msg::Answer { lines, held } => self.answer(lines, held),
        }
    }

    /// The answer is of the text whose tokens the server was asked for last: its lines go to that
    /// text while the note pane holds it. A text is asked again once after an error, as
    /// `ContentModified` while the server reads the code; a server that always fails is not asked
    /// in a loop.
    fn answer(&mut self, lines: Option<Vec<Range<usize>>>, held: Option<Text>) -> Out {
        let Some(asked) = self.asked.clone() else {
            return Out::Done;
        };
        match lines {
            Some(lines) if held.as_ref() == Some(&asked) => Out::Give(asked, lines),
            Some(_) => Out::Done,
            None => {
                if self.failed != self.asked {
                    self.failed = self.asked.take();
                }
                Out::Done
            }
        }
    }

    /// A text whose places the document lacks is asked for once, while its server reads no code;
    /// while its server does not run, the comments clear, and the next start asks again.
    fn follow(&mut self, seen: Seen) -> Out {
        let Some(doc) = seen.doc else {
            return Out::Done;
        };
        if self.asked.as_ref().is_some_and(|(path, _)| *path != doc.0) || !seen.served {
            self.asked = None;
        }
        if !seen.served {
            return if seen.shows {
                Out::Clear(doc.0)
            } else {
                Out::Done
            };
        }
        let known = seen.has == Some(doc.1) || self.asked.as_ref() == Some(&doc);
        if seen.ready && !known {
            Out::Ask(doc)
        } else {
            Out::Done
        }
    }
}

#[cfg(test)]
#[path = "comments_tests.rs"]
mod tests;
