//! Key input: the dispatch to the pane in focus.
use super::*;
use crate::keys::GlobalAct;

pub fn switch_base(app: &mut App) {
    crate::app::files_apply::docs_msg(app, crate::core::docs::Msg::Work(crate::app::WorkMsg::SwitchBase));
}

/// The draw: the focus stays on a pane that is on the screen, left to right in `panes`.
pub(crate) fn keep_focus_in(app: &mut App, panes: &[Focus]) {
    if !panes.contains(&app.focus) {
        app.focus = panes[0];
    }
}

/// Tab: the next pane on screen.
pub(crate) fn next_pane(app: &mut App) {
    let visible = crate::app::fit::visible(app);
    if visible.len() < 2 {
        return;
    }
    let i = visible.iter().position(|f| *f == app.focus).unwrap_or(0);
    app.focus = visible[(i + 1) % visible.len()];
}

/// A key, before the commit of the changes of the editors (`undo.rs`). The active panel takes
/// it: the top overlay, else the screen of the panes (ACTIVE-1, OVERLAY-2, KEYMAP-2).
pub(super) fn key_in(app: &mut App, k: KeyEvent) {
    if key_comes(app, &k) {
        return;
    }
    match overlays::active(app) {
        overlays::Panel::Overlay(top) => key_overlay(app, top, k),
        overlays::Panel::Pane(_) => key_screen(app, k),
    }
}

/// A key of no pane: quit, the tree, the text width, help, the next pane, the pane edges. True
/// when it did something; then the action counts (USAGE-1).
pub(super) fn global_key(app: &mut App, act: GlobalAct, pane: crate::keys::Pane) -> bool {
    let ran = run_global(app, act, pane);
    if ran {
        crate::app::count::did(app, crate::keys::Pane::Global, act.name());
    }
    ran
}

pub fn open_help(app: &mut App, pane: crate::keys::Pane) {
    app.key_help.update(crate::core::help::Msg::Show(pane));
    app.overlays.open(Overlay::Help);
}

/// The pane that gets the keys.
pub fn key_pane(app: &App) -> crate::keys::Pane {
    use crate::keys::Pane;
    // The float is an editor in write mode over the panes (ACTIVE-2).
    if app.docs.writer.float().is_some() {
        Pane::Write
    } else if app.agent.view.shown() && app.focus == Focus::Claude && app.agent.view.transcript().on() {
        Pane::Transcript
    } else if app.agent.view.shown() && app.focus == Focus::Claude {
        Pane::Chat
    } else if app.docs.work.delta_open() && app.focus == Focus::Delta {
        Pane::Delta
    } else if app.state.tree && app.focus == Focus::Tree {
        Pane::Tree
    } else if app.docs.writer.mode() == Mode::Write {
        Pane::Write
    } else {
        Pane::Read
    }
}

/// A key for the top overlay, which takes every key (OVERLAY-2): the music question until it has
/// an answer (LOFI-12), the tips (TIPS-3), the key float with the next key as the new key (REKEY-2,
/// REKEY-14), the question before the undo of an external change (UNDO-12), the help (any key
/// closes it), the float (FLOAT-10), the chip window (CLAUDE-50), and the find panel and the
/// questions of a file action after a few global keys.
fn key_overlay(app: &mut App, top: Overlay, k: KeyEvent) {
    if global_over(app, top, &k) {
        return;
    }
    match top {
        Overlay::MusicQuestion => super::music::key_music(app, &k),
        Overlay::Tips => super::tips::key_tips(app, &k),
        Overlay::KeyFloat => crate::app::rekey::key_key_float(app, k),
        Overlay::ExternalQuestion => crate::app::undo::key_external_question(app, k),
        Overlay::Help => app.overlays.close(Overlay::Help),
        Overlay::Float => crate::app::float::key_float(app, k),
        Overlay::ChipView => super::composer::chip_view::key_chip_view(app, k),
        Overlay::Find | Overlay::WorktreeConfirm | Overlay::FilePrompt => key_question(app, top, k),
    }
}

/// A key for the find panel or a question of a file action: the float, the music and the find
/// panel open over them, and the help shows the keys (FLOAT-14, FIND-15); `quit` quits from the
/// find panel; the other keys are theirs.
fn key_question(app: &mut App, top: Overlay, k: KeyEvent) {
    use crate::keys::Pane;
    let opens = |act: GlobalAct| matches!(act, GlobalAct::NewNote | GlobalAct::Music) || act == GlobalAct::Find && !app.overlays.has(Overlay::Find);
    if let Some(act) = global_of(app, &k).filter(|act| opens(*act)) {
        global_key(app, act, Pane::Global);
        return;
    }
    let global = app.keys.get::<GlobalAct>(&k);
    if global == Some(GlobalAct::Help) {
        crate::app::count::did(app, Pane::Global, "help");
        return open_help(app, help_pane_now(app));
    }
    match top {
        Overlay::WorktreeConfirm => crate::app::worktree::key_confirm(app, k),
        Overlay::FilePrompt => crate::app::files_apply::key_file_prompt(app, k),
        _ if global == Some(GlobalAct::Quit) => {
            crate::app::count::did(app, Pane::Global, "quit");
            app.quit = true;
        }
        _ => crate::app::find::key_find(app, k),
    }
}

/// KEYMAP-3: a global action whose key has `ctrl` or `alt` works over an overlay that has no
/// action of its own for the key (KEYMAP-2); the key float (REKEY-2) and the float (FLOAT-10,
/// `key_float`) keep their keys. The help closes as with any key. True when it ran.
fn global_over(app: &mut App, top: Overlay, k: &KeyEvent) -> bool {
    use crate::keys::Pane;
    let own: &[Pane] = match top {
        Overlay::KeyFloat | Overlay::Float => return false,
        Overlay::Find => &[Pane::List, Pane::Field],
        Overlay::FilePrompt => &[Pane::Question, Pane::Field],
        Overlay::ChipView => &[Pane::List],
        _ => &[Pane::Question],
    };
    let modified = k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
    let Some(act) = global_of(app, k).filter(|_| modified && !own.iter().any(|pane| app.keys.act(*pane, k).is_some())) else { return false };
    if top == Overlay::Help {
        app.overlays.close(Overlay::Help);
        // The key of the help closes it, as any key does (PANES-47).
        if act == GlobalAct::Help {
            return true;
        }
    }
    let pane = help_pane_now(app);
    global_key(app, act, pane)
}

/// What any key ends: `m` or `u` held in read mode, a run of `alt-o` or `tab`, a mouse
/// selection. True when the key went up: then it is done (FILES-45, FILES-47).
fn key_comes(app: &mut App, k: &KeyEvent) -> bool {
    if crate::app::version::peek_key(app, k) {
        return true;
    }
    crate::app::find::track_recent(app);
    crate::app::events::agent_msg(app, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Input(app.now.instant))));
    app.tab_run.key();
    // Only `alt-o` right after `alt-o` takes the next terminal (TERM-28).
    if app.keys.get::<crate::keys::ChatAct>(k) != Some(crate::keys::ChatAct::InsertOutput) {
        crate::app::events::agent_msg(app, crate::core::agent::Msg::Input { session: app.state.session, msg: crate::app::ComposerMsg::DropPick });
    }
    // Any key ends a mouse selection; the text is already copied.
    app.pointer.clear();
    false
}

/// A key with no overlay open: a global key that opens a view, the waiting view, a session on
/// the full screen or a terminal in the chat pane, the help, the theme picker, and the panes.
fn key_screen(app: &mut App, k: KeyEvent) {
    use crate::keys::Pane;
    // The float and find open over every pane and view, also a session on the full screen
    // (FLOAT-14, FIND-15).
    if let Some(act @ (GlobalAct::NewNote | GlobalAct::Music | GlobalAct::Find)) = global_of(app, &k) {
        global_key(app, act, Pane::Global);
        return;
    }
    match (app.agent.cli.view, crate::app::terminal::pane_terminal(app)) {
        _ if app.agent.hold.is_some() => return super::hold::key_hold(app, k),
        (Some(n), _) => return crate::app::cli::key_cli(app, n, k),
        (None, Some(n)) => return crate::app::terminal::key_pane_terminal(app, n, k),
        (None, None) => {}
    }
    // f1 shows the keys of the pane or the mode, from everywhere.
    if app.keys.get::<crate::keys::GlobalAct>(&k) == Some(crate::keys::GlobalAct::Help) {
        crate::app::count::did(app, Pane::Global, "help");
        return open_help(app, help_pane_now(app));
    }
    if app.picker.open {
        // KEYMAP-3: a global key with ctrl or alt that the theme picker does not take.
        let modified = k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
        if let Some(act) = global_of(app, &k).filter(|_| modified && app.keys.act(Pane::Theme, &k).is_none()) {
            global_key(app, act, Pane::Global);
            return;
        }
        if app.keys.get::<crate::keys::GlobalAct>(&k) == Some(crate::keys::GlobalAct::Quit) {
            crate::app::count::did(app, Pane::Global, "quit");
            app.quit = true;
            return;
        }
        return super::modes::key_theme(app, k);
    }
    if crate::app::info::composer(app).at().is_some() && key_pane(app) == Pane::Chat && crate::app::at_keys::key_at(app, k) {
        return;
    }
    let (chat, take) = (app.keys.get_or_plain(&k, |a: &crate::keys::ChatAct| matches!(a, crate::keys::ChatAct::Up | crate::keys::ChatAct::Down)), app.keys.get(&k) == Some(GlobalAct::NextPane));
    let slash = crate::app::info::composer(app).slash().open && key_pane(app) == Pane::Chat;
    if slash && super::chat::input(app, crate::app::ComposerMsg::KeySlash { key: k, act: chat, take }).iter().any(|o| matches!(o, crate::app::ComposerOut::Slash)) {
        return;
    }
    if app.docs.files.filtering() && key_pane(app) == Pane::Tree {
        return crate::app::tree::key_tree_find(app, k);
    }
    let pane = key_pane(app);
    if crate::app::date_keys::date_key(app, pane, &k) || crate::app::selection::selection_key(app, pane, &k) {
        return;
    }
    // The action of the panel comes first, then the global one (KEYMAP-2).
    let local = app.keys.act(pane, &k);
    if local.is_none()
        && let Some(act) = global_of(app, &k)
        && global_key(app, act, pane)
    {
        return;
    }
    crate::app::count::did_some(app, pane, local.map(crate::keys::Act::name));
    let keys = &app.keys;
    match pane {
        Pane::Chat => crate::app::chat_keys::key_panel(app, k, keys.get(&k)),
        Pane::Transcript => crate::app::transcript_keys::key_transcript(app, keys.get(&k)),
        Pane::Delta => crate::app::modes::key_delta(app, keys.get(&k)),
        Pane::Tree => crate::app::tree::key_tree(app, keys.get(&k)),
        Pane::Write => crate::app::write::key_write(app, k, keys.get(&k)),
        _ => crate::app::read::key_read(app, keys.get(&k)),
    }
}

/// The global action of a key; not `find` for a `/` that types (FIND-22, FIND-23).
fn global_of(app: &App, k: &KeyEvent) -> Option<GlobalAct> {
    app.keys.get::<crate::keys::GlobalAct>(k).filter(|a| *a != GlobalAct::Find || !slash_types(app, k))
}

/// A `/` without alt where the focus takes text: write mode, the chat input, a session or a
/// terminal, the float, a question field, the filter of the tree (FIND-23).
fn slash_types(app: &App, k: &KeyEvent) -> bool {
    use crate::keys::Pane;
    let slash = crate::keys::typed(k) == Some('/') && !k.modifiers.contains(KeyModifiers::ALT);
    let field = app.docs.files.prompt().is_some() || app.docs.files.worktree.confirm.is_some() || app.docs.writer.float().is_some() || app.agent.hold.is_some();
    let pane = key_pane(app);
    let typing = matches!(pane, Pane::Write | Pane::Chat) || app.docs.files.filtering() && pane == Pane::Tree;
    slash && (field || typing || app.music.asking || app.agent.cli.view.is_some() || crate::app::terminal::pane_terminal(app).is_some())
}

fn run_global(app: &mut App, act: GlobalAct, pane: crate::keys::Pane) -> bool {
    match act {
        GlobalAct::Quit => {
            if app.docs.writer.mode() == Mode::Write {
                crate::app::files::save(app);
            }
            app.quit = true;
        }
        GlobalAct::ToggleTree => crate::app::tree::toggle_tree(app),
        GlobalAct::NewNote => crate::app::float::open_float(app),
        GlobalAct::Music => crate::app::music::music_msg(app, crate::core::music::Msg::Toggle),
        GlobalAct::Find => crate::app::find::open_find(app),
        GlobalAct::NextSession | GlobalAct::PrevSession => crate::app::events::agent_msg(app, crate::core::agent::Msg::Terms(crate::core::terms::Msg::StepInChat { forward: act == GlobalAct::NextSession, session: app.state.session })),
        GlobalAct::Terminal => crate::app::terminal::terminal_key(app, false),
        GlobalAct::TerminalRun => crate::app::terminal::terminal_key(app, true),
        GlobalAct::Session0 => crate::app::chat::switch_session(app, 0),
        GlobalAct::Session1 => crate::app::chat::switch_session(app, 1),
        GlobalAct::Session2 => crate::app::chat::switch_session(app, 2),
        GlobalAct::Session3 => crate::app::chat::switch_session(app, 3),
        GlobalAct::Session4 => crate::app::chat::switch_session(app, 4),
        GlobalAct::Wider => crate::app::info::change_width(app, 4),
        GlobalAct::Narrower => crate::app::info::change_width(app, -4),
        GlobalAct::Help => open_help(app, pane),
        GlobalAct::NextPane => crate::app::tab::tab(app, pane),
        e @ (GlobalAct::EdgeLeft | GlobalAct::EdgeRight) if matches!(app.focus, Focus::Tree | Focus::Claude | Focus::Delta) => {
            let left = e == GlobalAct::EdgeLeft;
            // The edge between this pane and the note moves; the tree's edge is on its right.
            let wider = if app.focus == Focus::Tree { !left } else { left };
            crate::app::mouse::resize(app, app.focus, if wider { 4 } else { -4 });
        }
        _ => return false,
    }
    true
}

/// The pane whose keys the help shows: the pane in focus, or only the global keys.
fn help_pane_now(app: &App) -> crate::keys::Pane {
    if app.overlays.has(Overlay::Find) || app.picker.open {
        return crate::keys::Pane::Global;
    }
    key_pane(app)
}
