//! The commands of one step (COMMAND-6): `update` collects them here while it handles its
//! message and returns them at its end. The model holds none of them (MODEL-2). Each part
//! collects the commands of one source; the runtime does the parts in their order, so that a
//! prompt to the agent never goes before the write of the note that the same step saves.
use super::Cmd;

/// The commands of the step that runs, in the parts of their sources.
#[derive(Debug, Default)]
pub struct Commands {
    /// The commands of the root: the writes, the reads, the clipboard, the config.
    pub root: Vec<Cmd>,
    /// The loads of the documents and the scans of the tree that the library asks for.
    pub files: Vec<Cmd>,
    /// The commands for the agent process and the light model.
    pub link: Vec<Cmd>,
    /// The commands for the terminals.
    pub terms: Vec<Cmd>,
    /// The asks of the music player.
    pub music: Vec<Cmd>,
    /// The text for the clipboard: the last one of the step; the end of the step makes it a
    /// command (ADR 0008).
    pub clip: Option<String>,
}

impl Commands {
    /// A command of the root.
    pub fn push(&mut self, cmd: Cmd) {
        self.root.push(cmd);
    }

    /// Text for the clipboard.
    pub fn copy(&mut self, text: String) {
        self.clip = Some(text);
    }

    /// A command of the step is a change in order (`Cmd::in_order`).
    pub fn in_order(&self) -> bool {
        [
            &self.root,
            &self.files,
            &self.link,
            &self.terms,
            &self.music,
        ]
        .into_iter()
        .flatten()
        .any(Cmd::in_order)
    }

    /// The commands in the order in which the runtime does them: the root, the library, the
    /// link, the terminals, the music.
    pub fn into_vec(self) -> Vec<Cmd> {
        let Commands {
            mut root,
            files,
            link,
            terms,
            music,
            ..
        } = self;
        root.extend(files.into_iter().chain(link).chain(terms).chain(music));
        root
    }
}

#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;
