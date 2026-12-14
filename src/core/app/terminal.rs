//! The terminals of zendo (docs/zendo/terminal/shell-blocks.md): `F5` puts the shell block under the cursor of
//! the transcript into a terminal, `alt-F5` also runs it, and `F5` elsewhere shows the `F5`
//! terminal.
use super::{App, Cmd, Commands, Focus, KeyEvent, Mode, Pass, SESSIONS, count};
use crate::session::shell;

/// The slots of the sessions and the terminals, without the forks after them.
pub(crate) fn slots() -> usize {
    SESSIONS + crate::session::TERMINALS
}

/// `F5` (`run`: `alt-F5`): the shell block under the cursor of the transcript goes to the first
/// terminal that does not run a command; without a block, the `F5` terminal shows (TERM-1,
/// TERM-4, TERM-11, TERM-21).
pub(crate) fn terminal_key(app: &mut App, cmds: &mut Commands, run: bool) {
    let on_block = app.agent.view().shown() && app.focus == Focus::Claude && app.agent.cli().pane().is_none() && app.agent.view().transcript().on();
    match app.agent.view().transcript().block(&app.agent.view().rows(app.agent.threads())).filter(|_| on_block) {
        Some(command) => crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Put { command, run })),
        None => crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Next)),
    }
}

/// Show terminal `i` in the chat pane; start its shell first if it does not run (TERM-12,
/// TERM-37, TERM-42). Offline there is no chat pane: the terminal takes the full screen.
pub(crate) fn open_terminal(app: &mut App, cmds: &mut Commands, i: usize) {
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::OpenShell { i, root: app.cfg.root.clone() }));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(None)));
    if app.cfg.offline {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(Some(shell(i)))));
        return;
    }
    if app.docs.writer().mode() != Mode::Write {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
    }
    // The chat takes the screen: the theme picker closes, its theme stays (PANES-15); behind
    // a float the screen stays as it is.
    if app.docs.writer().float().is_none() {
        crate::core::app::modes::picker_msg(app, cmds, crate::core::picker::Msg::Close);
    }
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Show));
    app.focus = Focus::Claude;
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Pane(Some(shell(i)))));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Touch(shell(i))));
}

/// `alt-o` in the input of a chat: the result of the terminal viewed last goes into the input;
/// `alt-o` again takes the next terminal instead (TERM-24, TERM-28, TERM-31).
pub(crate) fn insert_output(app: &mut App, cmds: &mut Commands) {
    let order = app.agent.cli().results();
    if order.is_empty() {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: crate::core::app::side_info::input_slot(app), msg: crate::core::app::ComposerMsg::DropPick });
        return crate::core::app::info::flash(app, "no terminal has the result of a command yet");
    }
    let next = super::chat::input(app, cmds, crate::core::app::ComposerMsg::NextPick(order.len())).into_iter().find_map(|o| if let crate::core::app::ComposerOut::Pick(v) = o { Some(v) } else { None }).unwrap_or(0);
    let Some(o) = app.agent.cli().result(order[next]) else { return };
    let name = crate::core::ui::cli::name(app, order[next]);
    let text = output_text(&name, &o);
    super::chat::input(app, cmds, crate::core::app::ComposerMsg::TypeStr(text));
}

/// The terminal in the chat pane has the keys: the chat pane is on the screen and has the focus.
pub(crate) fn pane_terminal(app: &App, pass: Pass) -> Option<usize> {
    let shown = app.agent.view().shown() && app.focus == Focus::Claude && app.docs.writer().seen(pass).float().is_none() && !app.picker.open();
    app.agent.cli().pane().filter(|_| shown && app.agent.cli().view().is_none())
}

/// A key for the terminal in the chat pane: leave, the full screen, another session or
/// terminal, or a key for the shell (TERM-13, TERM-22, TERM-38).
pub(crate) fn key_pane_terminal(app: &mut App, cmds: &mut Commands, n: usize, k: KeyEvent) {
    use crate::keys::Pane;
    if app.keys.get::<crate::keys::SessionAct>(&k) == Some(crate::keys::SessionAct::Leave) {
        crate::core::app::count::did(app, cmds, Pane::Session, "leave");
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Pane(None)));
        return;
    }
    if app.keys.get::<crate::keys::ChatAct>(&k) == Some(crate::keys::ChatAct::Handoff) {
        crate::core::app::count::did(app, cmds, Pane::Chat, "handoff");
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(Some(n))));
        return;
    }
    match app.keys.get::<crate::keys::GlobalAct>(&k) {
        Some(a) if count::session_action(a) => drop(crate::core::app::input::global_key(app, cmds, a, Pane::Chat)),
        _ => {
            let app_cursor = app.agent.cli().with_screen(n, |s| s.application_cursor()).unwrap_or(false);
            crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Write { n, bytes: crate::session::keys::encode(&k, app_cursor) }));
        }
    }
}



/// A result as text for the input: the terminal, the command, the exit code, the output
/// (TERM-27, TERM-30, TERM-32, TERM-33).
fn output_text(name: &str, o: &crate::session::output::Output) -> String {
    let state = match (o.done, o.exit) {
        (false, _) => "runs, not complete: the output so far".to_string(),
        (true, Some(code)) => format!("exit {code}"),
        (true, None) => "exit code unknown".to_string(),
    };
    let dropped = if o.dropped > 0 { format!("\n({} earlier lines dropped)", o.dropped) } else { String::new() };
    format!("Terminal {name}: `{}` · {state}{dropped}\n```text\n{}\n```\n", o.command, o.text)
}

/// What the choice of a terminal tells the root: show the terminal, switch the session (COMP-3).
pub(crate) fn terms_said(app: &mut App, cmds: &mut Commands, out: crate::core::terms_io::choice::Out) {
    use crate::core::terms_io::choice::Out;
    match out {
        Out::Open(i) => open_terminal(app, cmds, i),
        Out::Session(n) => crate::core::app::chat::switch_session(app, cmds, n),
        Out::Flash(text) => crate::core::app::info::flash(app, text),
        // After the open: the command goes into the terminal that runs now.
        Out::Then { i, command, run } => crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::PutInto { i, command, run })),
        Out::ThenFull(n) => crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Full(n))),
        Out::Cmd(cmd) => cmds.terms.push(Cmd::Term(cmd)),
    }
}
