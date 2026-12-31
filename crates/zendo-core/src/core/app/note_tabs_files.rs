//! What the root shows and saves after a change of the files of the tabs: two paths of one file
//! (TABS-29) and a delete in zendo (TABS-33). The docs group decides which tabs stay.
use super::{active_tab, colors, keep_tabs, show_active_tab, sync_active_tab};
use crate::core::app::{App, Commands, Path, cmd, files, files_apply};
use crate::core::docs;
use crate::core::shared::state::LastDoc;

/// A delete in zendo of the file or the folder `path`: each session whose checkout holds it closes
/// its tabs of the deleted files, and the screen shows the active tab that stays (TABS-33).
pub(in crate::core) fn delete_tabs(app: &mut App, cmds: &mut Commands, path: &Path) {
    let before = active_tab(app).map(|d| d.path.clone());
    let msg = docs::Msg::tabs_deleted(path.to_path_buf());
    files_apply::docs_msg(app, cmds, msg);
    keep_tabs(app);
    if active_tab(app).map(|d| &d.path) != before.as_ref() {
        show_active_tab(app, cmds);
    }
}

/// The runtime told the tabs of a session about their files (`news`): the state keeps the tabs that
/// stay, and the screen shows the active tab when another path of its file took its place
/// (TABS-29).
pub(in crate::core) fn tabs_news(app: &mut App, cmds: &mut Commands, news: docs::News) {
    // The place of the open that waits, or of the document that shows, goes with the tab (TABS-2).
    let files = app.docs.library_view();
    let waits = files.place.cloned().filter(|_| files.opening.is_some());
    sync_active_tab(app, cmds);
    let before = active_tab(app).map(|d| d.path.clone());
    if !colors::whose_found(app, cmds, news) {
        return;
    }
    keep_tabs(app);
    cmd::save_state(app, cmds);
    if active_tab(app).map(|d| &d.path) != before.as_ref() {
        show_active_tab(app, cmds);
        let named = waits.filter(|place| *place != LastDoc::default().place());
        named
            .into_iter()
            .for_each(|place| files::when_open(app, cmds, place));
    }
}
