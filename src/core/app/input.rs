//! Key input: the dispatch to the pane in focus.
use super::*;
use crate::keys::GlobalAct;

/// The draw: the focus stays on a pane that is on the screen, left to right in `panes`.
pub(crate) fn keep_focus_in(app: &mut App, panes: &[Focus]) {
    if !panes.contains(&app.focus) {
        app.focus = panes[0];
    }
}

/// The focus goes to `pane`, as a click moves it: in the chat the keys go to the input (PANES-46).
pub(crate) fn focus_on(app: &mut App, cmds: &mut Commands, pane: Focus) {
    app.focus = pane;
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Focus(false)));
}

/// The quit key: the text of write mode is saved, and the loop ends.
pub(crate) fn quit(app: &mut App, cmds: &mut Commands) {
    crate::core::app::conflict::quit(app, cmds);
}

/// Tab: the next pane on screen.
pub(crate) fn next_pane(app: &mut App) {
    let visible = crate::core::app::fit::visible(app);
    if visible.len() < 2 {
        return;
    }
    let i = visible.iter().position(|f| *f == app.focus).unwrap_or(0);
    app.focus = visible[(i + 1) % visible.len()];
}

/// A key, before the commit of the changes of the editors (`undo.rs`). The active panel takes
/// it: the top overlay, else the screen of the panes (ACTIVE-1, OVERLAY-2, KEYMAP-2).
pub(super) fn key_in(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    if key_comes(app, cmds, &k) {
        return;
    }
    match overlays::active(app) {
        overlays::Panel::Overlay(top) => key_overlay(app, cmds, top, k),
        overlays::Panel::Pane(_) => key_screen(app, cmds, k),
    }
}

/// A key of no pane: quit, the tree, the text width, help, the next pane, the pane edges. True
/// when it did something; then the action counts (USAGE-1).
pub(super) fn global_key(app: &mut App, cmds: &mut Commands, act: GlobalAct, pane: crate::keys::Pane) -> bool {
    let ran = run_global(app, cmds, act, pane);
    if ran {
        crate::core::app::count::did(app, cmds, crate::keys::Pane::Global, act.name());
    }
    ran
}

pub fn open_help(app: &mut App, pane: crate::keys::Pane) {
    app.key_help.update(crate::core::help::Msg::Show(pane));
    app.overlays.update(overlays::Msg::Open(Overlay::Help));
}

/// The pane that gets the keys.
pub fn key_pane(app: &App) -> crate::keys::Pane {
    use crate::keys::Pane;
    // The float is an editor in write mode over the panes (ACTIVE-2).
    if app.docs.writer().float().is_some() {
        Pane::Write
    } else if app.agent.view().shown() && app.focus == Focus::Claude && app.agent.view().transcript().on() {
        Pane::Transcript
    } else if app.agent.view().shown() && app.focus == Focus::Claude && crate::core::app::chip_keys::tools::cursor(app).is_some() {
        Pane::Tools
    } else if app.agent.view().shown() && app.focus == Focus::Claude {
        Pane::Chat
    } else if app.docs.work().delta_open() && app.focus == Focus::Delta {
        Pane::Delta
    } else if app.state.tree && app.focus == Focus::Tree {
        Pane::Tree
    } else if app.docs.writer().mode() == Mode::Write || crate::core::app::write_large::writes(app) {
        Pane::Write
    } else {
        Pane::Read
    }
}

/// A key for the top overlay, which takes every key (OVERLAY-2): the music question (LOFI-12), the
/// tips (TIPS-3), the key float (REKEY-2, REKEY-14), the questions of an external change (UNDO-12)
/// and of a backup (WRITE-29), the help (any key closes it), the float (FLOAT-10), the chip window
/// (CLAUDE-50), the base window (FILES-91), the questions of the trust of Codex (CODEXCLI-6) and of
/// the font recipe (CMD-31), and the find panel and the questions of a file action after a few global keys.
fn key_overlay(app: &mut App, cmds: &mut Commands, top: Overlay, k: KeyEvent) {
    if global_over(app, cmds, top, &k) {
        return;
    }
    match top {
        Overlay::MusicQuestion => super::music::key_music(app, cmds, &k),
        Overlay::WatchLimit => super::watch_limit::key_watch_limit(app, cmds, &k),
        Overlay::CodexTrust | Overlay::RecipeQuestion | Overlay::SyntaxQuestion => crate::core::app::cli::codex_keys::key(app, cmds, top, &k),
        Overlay::Tips => super::tips::key_tips(app, cmds, &k),
        Overlay::KeyFloat => crate::core::app::rekey::key_key_float(app, cmds, k),
        Overlay::ExternalQuestion => crate::core::app::undo::key_external_question(app, cmds, k),
        Overlay::Conflict => crate::core::app::conflict::key_conflict(app, cmds, k),
        Overlay::Help => app.overlays.update(overlays::Msg::Close(Overlay::Help)),
        Overlay::Float => crate::core::app::float::key_float(app, cmds, k),
        Overlay::ChipView => crate::core::app::chip_keys::key_chip_view(app, cmds, k),
        Overlay::Find | Overlay::WorktreeConfirm | Overlay::FilePrompt => key_question(app, cmds, top, k),
        Overlay::BasePick => super::base_pick::key(app, cmds, k),
    }
}

/// A key for the find panel or a question of a file action: the float, the music and the find
/// panel open over them, and the help shows the keys (FLOAT-14, FIND-15); `quit` quits from the
/// find panel; the other keys are theirs.
fn key_question(app: &mut App, cmds: &mut Commands, top: Overlay, k: KeyEvent) {
    use crate::keys::Pane;
    let opens = |act: GlobalAct| matches!(act, GlobalAct::NewNote | GlobalAct::Music) || act == GlobalAct::Find && !app.overlays.has(Overlay::Find);
    if let Some(act) = global_of(app, &k).filter(|act| opens(*act)) {
        global_key(app, cmds, act, Pane::Global);
        return;
    }
    let global = app.keys.get::<GlobalAct>(&k);
    if global == Some(GlobalAct::Help) {
        crate::core::app::count::did(app, cmds, Pane::Global, "help");
        return open_help(app, help_pane_now(app));
    }
    match top {
        Overlay::WorktreeConfirm => crate::core::app::worktree::key_confirm(app, cmds, k),
        Overlay::FilePrompt => crate::core::app::files_apply::key_file_prompt(app, cmds, k),
        _ if global == Some(GlobalAct::Quit) => {
            crate::core::app::count::did(app, cmds, Pane::Global, "quit");
            quit(app, cmds);
        }
        _ => crate::core::app::find::key_find(app, cmds, k),
    }
}

/// KEYMAP-3: a global action whose key has `ctrl` or `alt` works over an overlay that has no
/// action of its own for the key (KEYMAP-2); the key float (REKEY-2) and the float (FLOAT-10,
/// `key_float`) keep their keys. The help closes as with any key. True when it ran.
fn global_over(app: &mut App, cmds: &mut Commands, top: Overlay, k: &KeyEvent) -> bool {
    use crate::keys::Pane;
    let own: &[Pane] = match top {
        Overlay::KeyFloat | Overlay::Float => return false,
        Overlay::Find => &[Pane::List, Pane::Field],
        Overlay::FilePrompt => &[Pane::Question, Pane::Field],
        Overlay::BasePick => &[Pane::Question, Pane::Field, Pane::List],
        Overlay::ChipView => &[Pane::List],
        _ => &[Pane::Question],
    };
    let modified = k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
    let Some(act) = global_of(app, k).filter(|_| modified && !own.iter().any(|pane| app.keys.act(*pane, k).is_some())) else { return false };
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

/// What any key ends: `m` or `u` held in read mode, a run of `alt-o` or `tab`, a mouse
/// selection. True when the key went up: then it is done (FILES-45, FILES-47).
fn key_comes(app: &mut App, cmds: &mut Commands, k: &KeyEvent) -> bool {
    if crate::core::app::version::peek_key_fit(app, cmds, k) {
        return true;
    }
    crate::core::app::find::track_recent(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Input(app.now.instant))));
    app.tab_run.update(TabMsg::Key);
    // Only `alt-o` right after `alt-o` takes the next terminal (TERM-28).
    if app.keys.get::<crate::keys::ChatAct>(k) != Some(crate::keys::ChatAct::InsertOutput) {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: crate::core::app::side_info::input_slot(app), msg: crate::core::app::ComposerMsg::DropPick });
    }
    // Any key ends a mouse selection; the text is already copied.
    app.pointer.update(PointerMsg::Clear);
    false
}

/// A key with no overlay open: a global key that opens a view, the waiting view, a session on
/// the full screen or a terminal in the chat pane, the help, the theme picker, and the panes.
fn key_screen(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::Pane;
    // The float and find open over every pane and view, also a session on the full screen
    // (FLOAT-14, FIND-15).
    if let Some(act @ (GlobalAct::NewNote | GlobalAct::Music | GlobalAct::Find)) = global_of(app, &k) {
        global_key(app, cmds, act, Pane::Global);
        return;
    }
    match (app.agent.cli().view(), crate::core::app::terminal::pane_terminal(app, Pass::Front)) {
        _ if app.agent.hold().is_some() => return super::hold::key_hold(app, cmds, k),
        (Some(n), _) => return crate::core::app::cli::key_cli(app, cmds, n, k),
        (None, Some(n)) => return crate::core::app::terminal::key_pane_terminal(app, cmds, n, k),
        (None, None) => {}
    }
    // f1 shows the keys of the pane or the mode, from everywhere.
    if app.keys.get::<crate::keys::GlobalAct>(&k) == Some(crate::keys::GlobalAct::Help) {
        crate::core::app::count::did(app, cmds, Pane::Global, "help");
        return open_help(app, help_pane_now(app));
    }
    if app.picker.open() {
        // KEYMAP-3: a global key with ctrl or alt that the theme picker does not take.
        let modified = k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
        if let Some(act) = global_of(app, &k).filter(|_| modified && app.keys.act(Pane::Theme, &k).is_none()) {
            global_key(app, cmds, act, Pane::Global);
            return;
        }
        if app.keys.get::<crate::keys::GlobalAct>(&k) == Some(crate::keys::GlobalAct::Quit) {
            crate::core::app::count::did(app, cmds, Pane::Global, "quit");
            return quit(app, cmds);
        }
        return super::modes::key_theme(app, cmds, k);
    }
    if crate::core::app::info::composer(app).at().is_some() && key_pane(app) == Pane::Chat && crate::core::app::at_keys::key_at(app, cmds, k) {
        return;
    }
    let (chat, take) = (app.keys.get_or_plain(&k, |a: &crate::keys::ChatAct| matches!(a, crate::keys::ChatAct::Up | crate::keys::ChatAct::Down)), app.keys.get(&k) == Some(GlobalAct::NextPane));
    let slash = crate::core::app::info::composer(app).slash().open && key_pane(app) == Pane::Chat;
    if slash && super::chat::input(app, cmds, crate::core::app::ComposerMsg::KeySlash { key: k, act: chat, take }).iter().any(|o| matches!(o, crate::core::app::ComposerOut::Slash)) {
        return;
    }
    if app.docs.files().filtering() && key_pane(app) == Pane::Tree {
        return crate::core::app::tree::key_tree_find(app, cmds, k);
    }
    let pane = key_pane(app);
    if crate::core::app::date_keys::date_key(app, cmds, pane, &k) || crate::core::app::selection::selection_key(app, cmds, pane, &k) {
        return;
    }
    // The action of the panel comes first, then the global one (KEYMAP-2).
    let local = app.keys.act(pane, &k);
    if local.is_none()
        && let Some(act) = global_of(app, &k)
        && global_key(app, cmds, act, pane)
    {
        return;
    }
    crate::core::app::count::did_some(app, cmds, pane, local.map(crate::keys::Act::name));
    let keys = &app.keys;
    match pane {
        Pane::Chat => crate::core::app::chat_keys::key_panel(app, cmds, k, keys.get(&k)),
        Pane::Tools => crate::core::app::chip_keys::tools::key_tools(app, cmds, keys.get(&k)),
        Pane::Transcript => crate::core::app::transcript_keys::key_transcript(app, cmds, keys.get(&k)),
        Pane::Delta => crate::core::app::modes::key_delta(app, cmds, keys.get(&k)),
        Pane::Tree => crate::core::app::tree::key_tree(app, cmds, keys.get(&k)),
        Pane::Write => crate::core::app::write::key_write(app, cmds, k, keys.get(&k)),
        _ => crate::core::app::read::key_read(app, cmds, keys.get(&k)),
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
    let field = app.docs.files().prompt().is_some() || app.docs.files().worktree().confirm.is_some() || app.docs.writer().float().is_some() || app.agent.hold().is_some();
    let pane = key_pane(app);
    let typing = matches!(pane, Pane::Write | Pane::Chat) || app.docs.files().filtering() && pane == Pane::Tree;
    slash && (field || typing || app.music.asking || app.agent.cli().view().is_some() || crate::core::app::terminal::pane_terminal(app, Pass::Front).is_some())
}

fn run_global(app: &mut App, cmds: &mut Commands, act: GlobalAct, pane: crate::keys::Pane) -> bool {
    match act {
        GlobalAct::Quit => quit(app, cmds),
        GlobalAct::ToggleTree => crate::core::app::tree::toggle_tree(app, cmds),
        GlobalAct::NewNote => crate::core::app::float::open_float(app, cmds),
        GlobalAct::Music => crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Toggle),
        GlobalAct::Find => crate::core::app::find::open_find(app, cmds),
        GlobalAct::NextSession | GlobalAct::PrevSession => crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::StepInChat { forward: act == GlobalAct::NextSession, session: app.state.session })),
        GlobalAct::Terminal => crate::core::app::terminal::terminal_key(app, cmds, false),
        GlobalAct::TerminalRun => crate::core::app::terminal::terminal_key(app, cmds, true),
        GlobalAct::Session0 => crate::core::app::chat::switch_session(app, cmds, 0),
        GlobalAct::Session1 => crate::core::app::chat::switch_session(app, cmds, 1),
        GlobalAct::Session2 => crate::core::app::chat::switch_session(app, cmds, 2),
        GlobalAct::Session3 => crate::core::app::chat::switch_session(app, cmds, 3),
        GlobalAct::Session4 => crate::core::app::chat::switch_session(app, cmds, 4),
        GlobalAct::Wider | GlobalAct::Narrower => crate::core::app::info::change_width(app, cmds, if act == GlobalAct::Wider { 4 } else { -4 }),
        GlobalAct::Help => open_help(app, pane),
        GlobalAct::NextPane => crate::core::app::tab::tab(app, cmds, pane),
        GlobalAct::NextTab | GlobalAct::PrevTab | GlobalAct::CloseTab => crate::core::app::note_tabs::tab_action(app, cmds, act),
        e @ (GlobalAct::EdgeLeft | GlobalAct::EdgeRight) if matches!(app.focus, Focus::Tree | Focus::Claude | Focus::Delta) => {
            let left = e == GlobalAct::EdgeLeft;
            // The edge between this pane and the note moves; the tree's edge is on its right.
            let wider = if app.focus == Focus::Tree { !left } else { left };
            crate::core::app::mouse::resize(app, cmds, app.focus, if wider { 4 } else { -4 });
        }
        _ => return false,
    }
    true
}

/// The pane whose keys the help shows: the pane in focus, or only the global keys.
fn help_pane_now(app: &App) -> crate::keys::Pane {
    if app.overlays.has(Overlay::Find) || app.picker.open() {
        return crate::keys::Pane::Global;
    }
    key_pane(app)
}
