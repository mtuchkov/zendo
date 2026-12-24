//! Key input: the dispatch to the pane in focus.
use super::{
    App, Commands, Focus, KeyEvent, KeyModifiers, Overlay, Pass, PointerMsg, TabMsg, overlays,
};
use crate::core::agent;
use crate::core::agent::terms_io;
use crate::core::agent::{jobs, recaps};
use crate::core::app::chip_keys::tools;
use crate::core::app::{
    ComposerMsg, at_keys, chat, chat_keys, cli, code_nav, conflict, count, date_keys, delta,
    events, find, float, info, modes, mouse, note_tabs, pointer, read, selection, side_info,
    sound as app_sound, tab, terminal, transcript_keys, tree, version, write, write_large,
};
use crate::core::media;
use crate::core::screen::help;
use crate::core::screen::key_seq::{Msg as KeySeqMsg, Seq};
use crate::keys;
use crate::keys::{
    Act, ChatAct, CodeAct, DeltaAct, GlobalAct, ReadAct, ToolsAct, TranscriptAct, TreeAct, WriteAct,
};

/// The first key of the sequence that waits in the pane that gets the keys, and the keys that can
/// follow it with their actions: the status bar shows them (NAV-19).
pub fn seq_follows(app: &App) -> Option<(keys::Key, Vec<(keys::Key, &'static str)>)> {
    let pane = key_pane(app);
    app.key_seq
        .follows(&app.keys, pane, code_nav::layer(app, pane))
}

/// The quit key: the text of write mode is saved, and the loop ends.
pub(in crate::core) fn quit(app: &mut App, cmds: &mut Commands) {
    conflict::quit(app, cmds);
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
pub(super) fn global_key(
    app: &mut App,
    cmds: &mut Commands,
    act: GlobalAct,
    pane: keys::Pane,
) -> bool {
    let ran = run_global(app, cmds, act, pane);
    if ran {
        count::did(app, cmds, keys::Pane::Global, act.name());
    }
    ran
}

pub fn open_help(app: &mut App, pane: keys::Pane) {
    app.key_help.update(help::Msg::Show(pane));
    app.overlays.update(overlays::Msg::Open(Overlay::Help));
}

/// The pane that gets the keys.
pub fn key_pane(app: &App) -> keys::Pane {
    use crate::keys::Pane;
    // The float is an editor in write mode over the panes (ACTIVE-2).
    if app.docs.float_open() {
        Pane::Write
    } else if app.agent.view().shown()
        && app.focus == Focus::Claude
        && app.agent.view().transcript().on()
    {
        Pane::Transcript
    } else if app.agent.view().shown() && app.focus == Focus::Claude && tools::cursor(app).is_some()
    {
        Pane::Tools
    } else if app.agent.view().shown() && app.focus == Focus::Claude {
        Pane::Chat
    } else if app.docs.delta_open() && app.focus == Focus::Delta {
        Pane::Delta
    } else if app.state.tree && app.focus == Focus::Tree {
        Pane::Tree
    } else if app.docs.writing() || write_large::writes(app) {
        Pane::Write
    } else {
        Pane::Read
    }
}

/// What any key ends: `m` or `u` held in read mode, a run of `alt-o` or `tab`, a mouse
/// selection. True when the key went up: then it is done (FILES-45, FILES-47).
fn key_comes(app: &mut App, cmds: &mut Commands, k: &KeyEvent) -> bool {
    if version::peek_key_fit(app, cmds, k) {
        return true;
    }
    find::track_recent(app, cmds);
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Input)),
    );
    app.tab_run.update(TabMsg::Key);
    // Only `alt-o` right after `alt-o` takes the next terminal (TERM-28).
    if app.keys.get::<ChatAct>(k) != Some(ChatAct::InsertOutput) {
        events::agent_msg(
            app,
            cmds,
            agent::Msg::input(side_info::input_slot(app), ComposerMsg::DropPick),
        );
    }
    // Any key ends a mouse selection; the text is already copied.
    pointer::pointer_msg(app, cmds, PointerMsg::Clear);
    false
}

/// A key with no overlay open: a global key that opens a view, the waiting view, a session on
/// the full screen or a terminal in the chat pane, the help, the theme picker, and the panes.
fn key_screen(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::Pane;
    // The float and find open over every pane and view, also a session on the full screen
    // (FLOAT-14, FIND-15).
    if let Some(act @ (GlobalAct::NewNote | GlobalAct::Music | GlobalAct::Find)) =
        global_of(app, &k)
    {
        global_key(app, cmds, act, Pane::Global);
        return;
    }
    match (
        app.agent.full_screen(),
        terminal::pane_terminal(app, Pass::Front),
    ) {
        _ if app.agent.hold().is_some() => return super::hold::key_hold(app, cmds, k),
        (Some(n), _) => return cli::key_cli(app, cmds, n, k),
        (None, Some(n)) => return terminal::key_pane_terminal(app, cmds, n, k),
        (None, None) => {}
    }
    // f1 shows the keys of the pane or the mode, from everywhere.
    if app.keys.get::<GlobalAct>(&k) == Some(GlobalAct::Help) {
        count::did(app, cmds, Pane::Global, "help");
        return open_help(app, help_pane_now(app));
    }
    // KEYMAP-3: a global key with ctrl or alt that the theme list has no action for, and quit.
    let modified = k
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
    let global = global_of(app, &k).filter(|_| modified && app.keys.act(Pane::Theme, &k).is_none());
    let quits = app.keys.get::<GlobalAct>(&k) == Some(GlobalAct::Quit);
    match modes::theme_key(app, cmds, &k, global.is_some() || quits) {
        modes::Route::Unused => {}
        modes::Route::Passed => {
            match global {
                Some(act) => {
                    global_key(app, cmds, act, Pane::Global);
                }
                None => {
                    count::did(app, cmds, Pane::Global, "quit");
                    quit(app, cmds);
                }
            }
            return;
        }
        modes::Route::Held | modes::Route::Took => return,
    }
    key_panes(app, cmds, k);
}

/// A key of the panes: the file suggestions and the slash commands of the chat input, the filter
/// of the tree, a sequence of two keys, then the action of the pane or the global one.
fn key_panes(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::Pane;
    if app.agent.at_open(side_info::input_slot(app))
        && key_pane(app) == Pane::Chat
        && at_keys::key_at(app, cmds, k)
    {
        return;
    }
    let (chat, take) = (
        app.keys
            .get_or_plain(&k, |a: &ChatAct| matches!(a, ChatAct::Up | ChatAct::Down)),
        app.keys.get(&k) == Some(GlobalAct::NextPane),
    );
    let slash = app.agent.slash_open(side_info::input_slot(app)) && key_pane(app) == Pane::Chat;
    if slash && super::chat::slash_key(app, cmds, k, chat, take) {
        return;
    }
    if app.docs.tree_view().filter.is_some() && key_pane(app) == Pane::Tree {
        return tree::key_tree_find(app, cmds, k);
    }
    let pane = key_pane(app);
    // A sequence of two keys comes before the keys alone of the pane (NAV-19).
    let (served, takes) = (
        super::code_nav::layer(app, pane),
        super::code_nav::layer_takes(app, pane, &k),
    );
    match app.key_seq.update(
        KeySeqMsg::Key {
            pane,
            served,
            takes,
            key: k,
        },
        &app.keys,
    ) {
        Seq::None => {}
        Seq::Act(Pane::Code, name) => {
            return CodeAct::of(name)
                .into_iter()
                .for_each(|act| super::code_nav::run(app, cmds, pane, act));
        }
        Seq::Act(_, name) => return dispatch(app, cmds, pane, k, Some(name)),
        Seq::Waits | Seq::Dropped => return,
    }
    if date_keys::date_key(app, cmds, pane, &k)
        || selection::selection_key(app, cmds, pane, &k)
        || super::code_nav::code_key(app, cmds, pane, &k)
    {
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
    dispatch(app, cmds, pane, k, local.map(Act::name));
}

/// The key `k` goes to the panel `pane` with the action of the name `name` of the pane, or none.
fn dispatch(
    app: &mut App,
    cmds: &mut Commands,
    pane: keys::Pane,
    k: KeyEvent,
    name: Option<&'static str>,
) {
    use crate::keys::Pane;
    count::did_some(app, cmds, pane, name);
    match pane {
        Pane::Chat => chat_keys::key_panel(app, cmds, k, name.and_then(ChatAct::of)),
        Pane::Tools => tools::key_tools(app, cmds, name.and_then(ToolsAct::of)),
        Pane::Transcript => {
            let chat = app.keys.get::<ChatAct>(&k);
            transcript_keys::key_transcript(app, cmds, name.and_then(TranscriptAct::of), chat)
        }
        Pane::Delta => delta::key(app, cmds, name.and_then(DeltaAct::of)),
        Pane::Tree => tree::key_tree(app, cmds, name.and_then(TreeAct::of)),
        Pane::Write => write::key_write(app, cmds, k, name.and_then(WriteAct::of)),
        _ => read::key_read(app, cmds, name.and_then(ReadAct::of)),
    }
}

/// The global action of a key; not `find` for a `/` that types (FIND-22, FIND-23).
pub(super) fn global_of(app: &App, k: &KeyEvent) -> Option<GlobalAct> {
    app.keys
        .get::<GlobalAct>(k)
        .filter(|a| *a != GlobalAct::Find || !slash_types(app, k))
}

/// A `/` without alt where the focus takes text: write mode, the chat input, a session or a
/// terminal, the float, a question field, the filter of the tree (FIND-23).
fn slash_types(app: &App, k: &KeyEvent) -> bool {
    use crate::keys::Pane;
    let slash = keys::typed(k) == Some('/') && !k.modifiers.contains(KeyModifiers::ALT);
    let field = app.docs.library_view().prompt.is_some()
        || app.docs.library_view().confirm
        || app.docs.float_open()
        || app.agent.hold().is_some();
    let pane = key_pane(app);
    let typing = matches!(pane, Pane::Write | Pane::Chat)
        || app.docs.tree_view().filter.is_some() && pane == Pane::Tree;
    slash
        && (field
            || typing
            || app.overlays.has(Overlay::MusicQuestion)
            || app.agent.full_screen().is_some()
            || terminal::pane_terminal(app, Pass::Front).is_some())
}

fn run_global(app: &mut App, cmds: &mut Commands, act: GlobalAct, pane: keys::Pane) -> bool {
    match act {
        GlobalAct::Quit => quit(app, cmds),
        GlobalAct::ToggleTree => modes::toggle_tree(app, cmds),
        GlobalAct::NewNote => float::open_float(app, cmds),
        GlobalAct::Music => app_sound::sound_msg(app, cmds, media::Msg::toggle_music()),
        GlobalAct::Find => find::open_find(app, cmds),
        GlobalAct::NextSession | GlobalAct::PrevSession => events::agent_msg(
            app,
            cmds,
            agent::Msg::Terms(terms_io::Msg::StepInChat {
                forward: act == GlobalAct::NextSession,
                session: app.state.session,
            }),
        ),
        GlobalAct::Terminal => terminal::terminal_key(app, cmds, false),
        GlobalAct::TerminalRun => terminal::terminal_key(app, cmds, true),
        GlobalAct::Session0 => chat::switch_session(app, cmds, 0),
        GlobalAct::Session1 => chat::switch_session(app, cmds, 1),
        GlobalAct::Session2 => chat::switch_session(app, cmds, 2),
        GlobalAct::Session3 => chat::switch_session(app, cmds, 3),
        GlobalAct::Session4 => chat::switch_session(app, cmds, 4),
        GlobalAct::Wider | GlobalAct::Narrower => {
            info::change_width(app, cmds, if act == GlobalAct::Wider { 4 } else { -4 })
        }
        GlobalAct::Help => open_help(app, pane),
        GlobalAct::NextPane => tab::tab(app, cmds, pane),
        GlobalAct::NextTab | GlobalAct::PrevTab | GlobalAct::CloseTab => {
            note_tabs::tab_action(app, cmds, act)
        }
        e @ (GlobalAct::EdgeLeft | GlobalAct::EdgeRight)
            if matches!(app.focus, Focus::Tree | Focus::Claude | Focus::Delta) =>
        {
            let left = e == GlobalAct::EdgeLeft;
            // The edge between this pane and the note moves; the tree's edge is on its right.
            let wider = if app.focus == Focus::Tree {
                !left
            } else {
                left
            };
            mouse::resize(app, cmds, app.focus, if wider { 4 } else { -4 });
        }
        _ => return false,
    }
    true
}

/// The pane whose keys the help shows: the pane in focus, or only the global keys. The read of
/// the picker stays: f1 comes before the keys of the picker, so no key has reached it, and the
/// picker is the owner of whether it covers the screen.
pub(super) fn help_pane_now(app: &App) -> keys::Pane {
    if app.overlays.has(Overlay::Find) || app.look.open() {
        return keys::Pane::Global;
    }
    key_pane(app)
}

#[path = "overlay_keys.rs"]
mod overlay_keys;

#[path = "input_focus.rs"]
mod focus;
pub(in crate::core) use focus::{focus_on, keep_focus_in, next_pane};
