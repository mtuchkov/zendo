//! What the root reads of the code group: what the screen draws, the facts of the servers that
//! decide what applies, and the times of the next timed changes (VIEW-1, COMP-2).
use super::{CodeNav, Sub, View};
use crate::core::codenav::lsp::{Key, State};
use crate::core::shared::lsp::client::Kind;
use crate::core::shared::lsp::shows::Shows;
use std::path::Path;
use std::time::Instant;

impl CodeNav {
    /// What the screen draws, where the note pane shows the text `text`, its document and the
    /// version of its text: the marks of the occurrences show only in the text that they came for
    /// (NAV-31).
    pub fn view(&self, text: Option<(&Path, u64)>) -> View<'_> {
        let shown = self.nav.view(text);
        View {
            hover: shown.hover,
            marks: shown.marks,
        }
    }

    /// The kind of the request of navigation that waits for its answer (NAV-7).
    pub fn waits(&self) -> Option<Kind> {
        self.nav.waits()
    }

    /// The time at which the pause of the pointer on a name is over (NAV-11).
    pub fn hover_due_at(&self) -> Option<Instant> {
        self.nav.hover_due_at()
    }

    /// The time at which the rest of the cursor on a name is over, while the server of `doc` reads
    /// no code (NAV-28).
    pub fn occ_due_at(&self, doc: Option<&Path>) -> Option<Instant> {
        self.nav
            .occ_due_at()
            .filter(|_| doc.is_some_and(|d| self.lsp.ready(d)))
    }

    /// A server runs for the file `path`: Ready or Reading (LSP-3, LSP-4).
    pub fn serves(&self, path: &Path) -> bool {
        self.lsp.serves(path)
    }

    /// The server of the file `path` is ready: it is not in its first indexing (NAV-15, NAV-40).
    pub fn ready(&self, path: &Path) -> bool {
        self.lsp.ready(path)
    }

    /// The servers want the text of the version `version` of the document `path` (LSP-17).
    pub fn wants_text(&self, path: &Path, version: u64) -> bool {
        self.lsp.wants_text(path, version)
    }

    /// The name of the server of the file `file` while it is in its first indexing, without a file
    /// a server of the active checkout (NAV-35, NAV-40).
    pub fn indexing(&self, file: Option<&Path>) -> Option<String> {
        self.lsp.view(file).indexing
    }

    /// What the right end of the tab row shows of the servers (NAV-4, LSP-16).
    pub fn server(&self) -> Option<Shows> {
        self.lsp.view(None).server
    }

    /// The time of the next timed change of the servers after `now`.
    pub fn wake_at(&self, now: Instant) -> Option<Instant> {
        self.lsp.wake_at(now)
    }

    /// The servers that run: the subscriptions of the group (SUB-1).
    pub fn subs(&self) -> Vec<Sub> {
        self.lsp.running().into_iter().map(Sub::Server).collect()
    }

    /// The state of the server of the language `language` in `checkout`.
    pub fn state(&self, checkout: &Path, language: &str) -> &State {
        self.lsp.state(&Key {
            checkout: checkout.to_path_buf(),
            language: language.into(),
        })
    }
}
