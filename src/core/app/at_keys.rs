//! The file suggestions of the chat input, joined with the files and the chat of the app.
use super::{App, AtKey, Attachment, Commands, KeyEvent, Path, PathBuf, chips};
use crate::core::agent;
use crate::core::app::{ComposerMsg, ComposerOut, chat, events, info, library, side_info};
use crate::keys::GlobalAct;

/// After a key in the chat input: open, update or close the file suggestions.
pub(crate) fn update_at(app: &mut App, cmds: &mut Commands) {
    let named = named_templates(app);
    super::chat::input(app, cmds, ComposerMsg::UpdateAt(named));
}

/// The files of the repository came for the suggestions of agent session `session`.
pub(crate) fn files_listed(
    app: &mut App,
    cmds: &mut Commands,
    session: usize,
    files: Vec<PathBuf>,
) {
    let named = named_templates(app);
    super::chat::input_of(
        app,
        cmds,
        session,
        ComposerMsg::FilesListed { files, named },
    );
}

/// While a question about a file is open, the model asks for the folders that the typed
/// path can go on with; they are forgotten when the question closes.
pub(crate) fn ask_folders(app: &mut App, cmds: &mut Commands) {
    library::want_folders(app, cmds);
}

/// A key of the open file suggestions. A file that the user takes goes into the chat as an
/// attachment; a template brings how to use it. True when the key was used.
pub(crate) fn key_at(app: &mut App, cmds: &mut Commands, k: KeyEvent) -> bool {
    use crate::keys::ChatAct;
    // An arrow with a modifier moves the choice as the plain arrow (TEXT-1).
    let act = app
        .keys
        .get_or_plain(&k, |a: &ChatAct| matches!(a, ChatAct::Up | ChatAct::Down));
    let take = app.keys.get(&k) == Some(GlobalAct::NextPane);
    let at = super::chat::input(app, cmds, ComposerMsg::KeyAt { key: k, act, take })
        .into_iter()
        .find_map(|o| {
            if let ComposerOut::At(v) = o {
                Some(v)
            } else {
                None
            }
        });
    let (rel, templates) = match at.unwrap_or(AtKey::Unused) {
        AtKey::Unused => return false,
        AtKey::Used => return true,
        AtKey::Taken(rel, templates) => (rel, templates),
    };
    if !templates {
        chat::attach(app, cmds, Attachment::of(app.cfg.root.join(rel)));
        return true;
    }
    let ctx = template_context(app, &rel);
    let file = Attachment::of(app.cfg.root.join(&rel));
    let label = super::chat::label_of(super::chat::input(
        app,
        cmds,
        ComposerMsg::AddChip {
            base: chips::file_label(&rel),
            context: Some(ctx),
            attach: Some(file),
            at_end: false,
        },
    ));
    info::flash(
        app,
        format!(
            "template {}",
            label.trim_matches([chips::OPEN, chips::CLOSE])
        ),
    );
    true
}

/// `ctrl-t` in the chat: the suggestions show only templates.
pub(crate) fn pick_template(app: &mut App, cmds: &mut Commands) {
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Input {
            session: side_info::input_slot(app),
            msg: ComposerMsg::PickTemplate,
        },
    );
    update_at(app, cmds);
}

/// The templates that project-structure.toml names.
fn named_templates(app: &App) -> Vec<PathBuf> {
    app.docs
        .templates()
        .into_iter()
        .map(|(t, _)| PathBuf::from(t))
        .collect()
}

/// What the agent gets with a template: where it is used, and how to use it.
fn template_context(app: &App, rel: &Path) -> String {
    let t = rel.display().to_string();
    let used: Vec<String> = app
        .docs
        .templates()
        .into_iter()
        .filter(|(x, _)| *x == t)
        .map(|(_, at)| at)
        .collect();
    let place = if used.is_empty() {
        String::new()
    } else {
        format!(
            " project-structure.toml uses it for new documents in: {}.",
            used.join(", ")
        )
    };
    format!(
        "Template: {t}.{place} Write the new document from this template: keep its front matter, its headings and their order, and fill them from what the user gives (notes, files, the chat). Put the new file where project-structure.toml says, and propose it as an edit."
    )
}
