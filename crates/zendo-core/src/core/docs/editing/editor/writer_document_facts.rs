//! What the parent asks of the editor about the document of its read view (COMP-2, DOC-3, LINK-5):
//! plain answers from the blocks of the model, so that the parent reads no document of the editor.
use super::{Pass, Writer};
use crate::core::docs::editing::editor::Mode;
use crate::core::shared::doc_facts::CodeRun;
use crate::text::decor::{Ask, asks, near};
use std::path::Path;

impl Writer {
    /// The asks for the highlight of the code of the window of the editor of the pass: the rows of
    /// its document, written in write mode, a screen of `height` rows above and below its first
    /// row on the screen (DOC-3, ASYNC-4).
    pub fn highlight_asks_in(&self, pass: Pass, height: usize) -> Vec<Ask> {
        let seen = self.seen(pass);
        let document = if seen.mode() == Mode::Write {
            seen.written_document()
        } else {
            seen.document()
        };
        let row = seen.reader().scroll();
        document.map_or_else(Vec::new, |d| asks(d.kept(), near(row, height)))
    }

    /// The run of code of the source line `line` of the code file `path` as the highlight keeps
    /// it, while the document of the note pane is that file with the text `text` at that line
    /// (LINK-5): its language, whether it highlights each line, the line in the run and the hashes
    /// of the chunks of the run.
    pub fn code_line_run(&self, (path, line): (&Path, usize), text: &str) -> Option<CodeRun> {
        let kept = self
            .document()
            .filter(|d| d.path() == path && d.kept().is_code())?
            .kept();
        let (run, line, hashes) = kept
            .line_run(line)
            .filter(|_| kept.source().get(line).is_some_and(|(l, _)| l == text))?;
        Some(CodeRun {
            lang: run.lang,
            every: run.every,
            line,
            hashes,
        })
    }
}

#[cfg(test)]
#[path = "writer_document_facts_tests.rs"]
mod tests;
