//! Key input: the dispatch to the pane in focus.
use super::{App, Commands, Focus, KeyEvent, KeyModifiers, Mode, Overlay, Pass, PointerMsg, TabMsg, overlays};
use crate::core::key_seq::{Msg as KeySeqMsg, Seq};
use crate::keys::GlobalAct;

/// The first key of the sequence that waits in the pane that gets the keys, and the keys that can
/// follow it with their actions: the status bar shows them (NAV-19).
pub fn seq_follows(app: &App) -> Option<(crate::keys::Key, Vec<(crate::keys::Key, &'static str)>)> {
    let pane = key_pane(app);
    app.key_seq.follows(&app.keys, pane, crate::core::app::code_nav::layer(app, pane))
}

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
    // The sequence that waits goes on only with a key of the pane where it waits; any other key
    // drops it (NAV-19).
    app.key_seq.update(KeySeqMsg::Came, &app.keys);
    // A key closes the hover in code; `esc` does nothing else then (NAV-14).
    if super::code_nav::hover::key(app, cmds, &k) || key_comes(app, cmds, &k) {
        return;
    }
    match overlays::active(app) {
        overlays::Panel::Overlay(top) => overlay_keys::key_overlay(app, cmds, top, k),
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
    } else if app.docs.work_view().open && app.focus == Focus::Delta {
        Pane::Delta
    } else if app.state.tree && app.focus == Focus::Tree {
        Pane::Tree
    } else if app.docs.writer().mode() == Mode::Write || crate::core::app::write_large::writes(app) {
        Pane::Write
    } else {
        Pane::Read
    }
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
    crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::Clear);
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
    if app.docs.tree_view().filter.is_some() && key_pane(app) == Pane::Tree {
        return crate::core::app::tree::key_tree_find(app, cmds, k);
    }
    let pane = key_pane(app);
    // A sequence of two keys comes before the keys alone of the pane (NAV-19).
    let (served, takes) = (super::code_nav::layer(app, pane), super::code_nav::layer_takes(app, pane, &k));
    match app.key_seq.update(KeySeqMsg::Key { pane, served, takes, key: k }, &app.keys) {
        Seq::None => {}
        Seq::Act(Pane::Code, name) => return crate::keys::CodeAct::of(name).into_iter().for_each(|act| super::code_nav::run(app, cmds, pane, act)),
        Seq::Act(_, name) => return dispatch(app, cmds, pane, k, Some(name)),
        Seq::Waits | Seq::Dropped => return,
    }
    if crate::core::app::date_keys::date_key(app, cmds, pane, &k) || crate::core::app::selection::selection_key(app, cmds, pane, &k) || super::code_nav::code_key(app, cmds, pane, &k) {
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
    dispatch(app, cmds, pane, k, local.map(crate::keys::Act::name));
}

/// The key `k` goes to the panel `pane` with the action of the name `name` of the pane, or none.
fn dispatch(app: &mut App, cmds: &mut Commands, pane: crate::keys::Pane, k: KeyEvent, name: Option<&'static str>) {
    use crate::keys::Pane;
    crate::core::app::count::did_some(app, cmds, pane, name);
    match pane {
        Pane::Chat => crate::core::app::chat_keys::key_panel(app, cmds, k, name.and_then(crate::keys::ChatAct::of)),
        Pane::Tools => crate::core::app::chip_keys::tools::key_tools(app, cmds, name.and_then(crate::keys::ToolsAct::of)),
        Pane::Transcript => crate::core::app::transcript_keys::key_transcript(app, cmds, name.and_then(crate::keys::TranscriptAct::of)),
        Pane::Delta => crate::core::app::delta::key(app, cmds, name.and_then(crate::keys::DeltaAct::of)),
        Pane::Tree => crate::core::app::tree::key_tree(app, cmds, name.and_then(crate::keys::TreeAct::of)),
        Pane::Write => crate::core::app::write::key_write(app, cmds, k, name.and_then(crate::keys::WriteAct::of)),
        _ => crate::core::app::read::key_read(app, cmds, name.and_then(crate::keys::ReadAct::of)),
    }
}

/// The global action of a key; not `find` for a `/` that types (FIND-22, FIND-23).
pub(super) fn global_of(app: &App, k: &KeyEvent) -> Option<GlobalAct> {
    app.keys.get::<crate::keys::GlobalAct>(k).filter(|a| *a != GlobalAct::Find || !slash_types(app, k))
}

/// A `/` without alt where the focus takes text: write mode, the chat input, a session or a
/// terminal, the float, a question field, the filter of the tree (FIND-23).
fn slash_types(app: &App, k: &KeyEvent) -> bool {
    use crate::keys::Pane;
    let slash = crate::keys::typed(k) == Some('/') && !k.modifiers.contains(KeyModifiers::ALT);
    let field = app.docs.library_view().prompt.is_some() || app.docs.library_view().confirm || app.docs.writer().float().is_some() || app.agent.hold().is_some();
    let pane = key_pane(app);
    let typing = matches!(pane, Pane::Write | Pane::Chat) || app.docs.tree_view().filter.is_some() && pane == Pane::Tree;
    slash && (field || typing || app.music.asking || app.agent.cli().view().is_some() || crate::core::app::terminal::pane_terminal(app, Pass::Front).is_some())
}

fn run_global(app: &mut App, cmds: &mut Commands, act: GlobalAct, pane: crate::keys::Pane) -> bool {
    match act {
        GlobalAct::Quit => quit(app, cmds),
        GlobalAct::ToggleTree => crate::core::app::modes::toggle_tree(app, cmds),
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
pub(super) fn help_pane_now(app: &App) -> crate::keys::Pane {
    if app.overlays.has(Overlay::Find) || app.picker.open() {
        return crate::keys::Pane::Global;
    }
    key_pane(app)
}

#[path = "overlay_keys.rs"]
mod overlay_keys;
