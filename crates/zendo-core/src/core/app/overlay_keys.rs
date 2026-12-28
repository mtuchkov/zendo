//! The keys of the overlays: the top overlay takes every key, and a few global keys work over it
//! (OVERLAY-2, KEYMAP-3).
use super::{App, Commands, KeyEvent, KeyModifiers, Overlay, overlays};
use super::{global_key, global_of, help_pane_now, open_help, quit};
use crate::core::app::cli::codex_keys;
use crate::core::app::{
    base_pick, chip_keys, conflict, count, files_apply, find, float, library, rekey, sound, tips,
    undo, watch_limit, worktree,
};
use crate::core::shared::file_prompt::FilePrompt;
use crate::keys::GlobalAct;

/// A key for the top overlay, which takes every key (OVERLAY-2): the music question (LOFI-12), the
/// tips (TIPS-3), the key float (REKEY-2, REKEY-14), the questions of an external change (UNDO-12)
/// and of a backup (WRITE-29), the help (any key closes it), the float (FLOAT-10), the chip window
/// (CLAUDE-50), the base window (FILES-91), the questions of the trust of Codex (CODEXCLI-6) and of
/// the font recipe (CMD-31), and the find panel and the questions of a
/// file action after a few global keys.
pub(super) fn key_overlay(app: &mut App, cmds: &mut Commands, top: Overlay, k: KeyEvent) {
    // A key that another overlay takes over the second question of the delete of a folder starts
    // its wait again: a held `y` that closes the help does not answer it (FILES-133).
    let delete_all = matches!(
        app.docs.library_view().prompt,
        Some(FilePrompt::DeleteAll { .. })
    );
    if delete_all && top != Overlay::FilePrompt {
        library::covered(app, cmds);
    }
    if global_over(app, cmds, top, &k) {
        return;
    }
    match top {
        Overlay::MusicQuestion => sound::key_music(app, cmds, &k),
        Overlay::WatchLimit => watch_limit::key_watch_limit(app, cmds, &k),
        Overlay::CodexTrust | Overlay::RecipeQuestion | Overlay::SyntaxQuestion => {
            codex_keys::key(app, cmds, top, &k)
        }
        Overlay::Tips => tips::key_tips(app, cmds, &k),
        Overlay::KeyFloat => rekey::key_key_float(app, cmds, k),
        Overlay::ExternalQuestion => undo::key_external_question(app, cmds, k),
        Overlay::Conflict => conflict::key_conflict(app, cmds, k),
        Overlay::Help => app.overlays.update(overlays::Msg::Close(Overlay::Help)),
        Overlay::Float => float::key_float(app, cmds, k),
        Overlay::ChipView => chip_keys::key_chip_view(app, cmds, k),
        Overlay::Find | Overlay::WorktreeConfirm | Overlay::FilePrompt => {
            key_question(app, cmds, top, k)
        }
        Overlay::BasePick => base_pick::key(app, cmds, k),
    }
}

/// A key for the find panel or a question of a file action: the float, the music and the find
/// panel open over them, and the help shows the keys (FLOAT-14, FIND-15); `quit` quits from the
/// find panel; the other keys are theirs.
fn key_question(app: &mut App, cmds: &mut Commands, top: Overlay, k: KeyEvent) {
    use crate::keys::Pane;
    let opens = |act: GlobalAct| {
        matches!(act, GlobalAct::NewNote | GlobalAct::Music)
            || act == GlobalAct::Find && !app.overlays.has(Overlay::Find)
    };
    if let Some(act) = global_of(app, &k).filter(|act| opens(*act)) {
        global_key(app, cmds, act, Pane::Global);
        return;
    }
    let global = app.keys.get::<GlobalAct>(&k);
    if global == Some(GlobalAct::Help) {
        count::did(app, cmds, Pane::Global, "help");
        return open_help(app, help_pane_now(app));
    }
    match top {
        Overlay::WorktreeConfirm => worktree::key_confirm(app, cmds, k),
        Overlay::FilePrompt => files_apply::key_file_prompt(app, cmds, k),
        _ if global == Some(GlobalAct::Quit) && !find::pages(app, &k) => {
            count::did(app, cmds, Pane::Global, "quit");
            quit(app, cmds);
        }
        _ => find::key_find(app, cmds, k),
    }
}

/// KEYMAP-3: a global action whose key has `ctrl` or `alt` works over an overlay that has no
/// action of its own for the key (KEYMAP-2); the key float (REKEY-2) and the float (FLOAT-10,
/// `key_float`) keep their keys. The help closes as with any key. True when it ran.
fn global_over(app: &mut App, cmds: &mut Commands, top: Overlay, k: &KeyEvent) -> bool {
    use crate::keys::Pane;
    let own: &[Pane] = match top {
        Overlay::KeyFloat | Overlay::Float => return false,
        Overlay::Find if find::pages(app, k) => return false,
        Overlay::Find => &[Pane::List, Pane::Field],
        Overlay::FilePrompt => &[Pane::Question, Pane::Field],
        Overlay::BasePick => &[Pane::Question, Pane::Field, Pane::List],
        Overlay::ChipView => &[Pane::List],
        _ => &[Pane::Question],
    };
    let modified = k
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
    let Some(act) = global_of(app, k)
        .filter(|_| modified && !own.iter().any(|pane| app.keys.act(*pane, k).is_some()))
    else {
        return false;
    };
    if top == Overlay::Help {
        app.overlays.update(overlays::Msg::Close(Overlay::Help));
        // The key of the help closes it, as any key does (PANES-47).
        if act == GlobalAct::Help {
            return true;
        }
    }
    let pane = help_pane_now(app);
    global_key(app, cmds, act, pane)
}
