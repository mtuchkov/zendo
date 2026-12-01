//! The file suggestions of the chat input, joined with the files and the chat of the app.
use super::*;

impl App {
    /// After a key in the chat input: open, update or close the file suggestions.
    pub(crate) fn update_at(&mut self) {
        let named = named_templates(self);
        super::chat::input(self, crate::app::ComposerMsg::UpdateAt(named));
    }

    /// The files of the repository came for the suggestions of agent session `session`.
    pub(crate) fn files_listed(&mut self, session: usize, files: Vec<PathBuf>) {
        let named = named_templates(self);
        super::chat::input_of(self, session, crate::app::ComposerMsg::FilesListed { files, named });
    }

    /// While a question about a file is open, the model asks for the folders that the typed
    /// path can go on with; they are forgotten when the question closes.
    pub(crate) fn ask_folders(&mut self) {
        if let Some(parent) = self.docs.files.folders_wanted() {
            self.out.push(Cmd::ListFolders { root: self.cfg.root.clone(), parent });
        }
    }

    /// A key of the open file suggestions. A file that the user takes goes into the chat as an
    /// attachment; a template brings how to use it. True when the key was used.
    pub(crate) fn key_at(&mut self, k: KeyEvent) -> bool {
        use crate::keys::ChatAct;
        // An arrow with a modifier moves the choice as the plain arrow (TEXT-1).
        let act = self.keys.get_or_plain(&k, |a: &ChatAct| matches!(a, ChatAct::Up | ChatAct::Down));
        let take = self.keys.get(&k) == Some(crate::keys::GlobalAct::NextPane);
        let at = super::chat::input(self, crate::app::ComposerMsg::KeyAt { key: k, act, take }).into_iter().find_map(|o| if let crate::app::ComposerOut::At(v) = o { Some(v) } else { None });
        let (rel, templates) = match at.unwrap_or(AtKey::Unused) {
            AtKey::Unused => return false,
            AtKey::Used => return true,
            AtKey::Taken(rel, templates) => (rel, templates),
        };
        if !templates {
            self.attach(Attachment::of(self.cfg.root.join(rel)));
            return true;
        }
        let ctx = template_context(self, &rel);
        let file = Attachment::of(self.cfg.root.join(&rel));
        let label = super::chat::label_of(super::chat::input(self, crate::app::ComposerMsg::AddChip { base: chips::file_label(&rel), context: Some(ctx), attach: Some(file), at_end: false }));
        self.flash(format!("template {}", label.trim_matches([chips::OPEN, chips::CLOSE])));
        true
    }

    /// `ctrl-t` in the chat: the suggestions show only templates.
    pub(crate) fn pick_template(&mut self) {
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::PickTemplate });
        self.update_at();
    }
}

/// The templates that project-structure.toml names.
fn named_templates(app: &App) -> Vec<PathBuf> {
    app.docs.files.structure().map(|st| st.templates().map(|(t, _)| PathBuf::from(t)).collect()).unwrap_or_default()
}

/// What the agent gets with a template: where it is used, and how to use it.
fn template_context(app: &App, rel: &Path) -> String {
    let t = rel.display().to_string();
    let used: Vec<&str> = app.docs.files.structure().map(|st| st.templates().filter(|(x, _)| *x == t).map(|(_, at)| at).collect()).unwrap_or_default();
    let place = if used.is_empty() { String::new() } else { format!(" project-structure.toml uses it for new documents in: {}.", used.join(", ")) };
    format!("Template: {t}.{place} Write the new document from this template: keep its front matter, its headings and their order, and fill them from what the user gives (notes, files, the chat). Put the new file where project-structure.toml says, and propose it as an edit.")
}
