//! The terminals of zendo (docs/zendo/terminal/shell-blocks.md): `F5` puts the shell block under the cursor of
//! the transcript into a terminal, `alt-F5` also runs it, and `F5` elsewhere shows the `F5`
//! terminal.
use super::{App, Cmd, Commands, Focus, KeyEvent, Mode, Pass, SESSIONS, count};
use crate::core::app::{
    ComposerMsg, ViewMsg, chat, events, files_apply, info, input, modes, side_info,
};
use crate::core::terms_io::choice;
use crate::core::ui::cli;
use crate::core::{agent, docs, editor, picker, terms_io};
use crate::keys::{ChatAct, GlobalAct, SessionAct};
use crate::session::{TERMINALS, keys, output, shell};

/// The slots of the sessions and the terminals, without the forks after them.
pub(crate) fn slots() -> usize {
    SESSIONS + TERMINALS
}

/// `F5` (`run`: `alt-F5`): the shell block under the cursor of the transcript goes to the first
/// terminal that does not run a command; without a block, the `F5` terminal shows (TERM-1,
/// TERM-4, TERM-11, TERM-21).
pub(crate) fn terminal_key(app: &mut App, cmds: &mut Commands, run: bool) {
    let on_block = app.agent.view().shown()
        && app.focus == Focus::Claude
        && app.agent.cli().pane().is_none()
        && app.agent.view().transcript().on();
    match app
        .agent
        .view()
        .transcript()
        .block(&app.agent.view().rows(app.agent.threads()))
        .filter(|_| on_block)
    {
        Some(command) => events::agent_msg(
            app,
            cmds,
            agent::Msg::Terms(choice::Msg::Put { command, run }),
        ),
        None => events::agent_msg(app, cmds, agent::Msg::Terms(choice::Msg::Next)),
    }
}

/// Show terminal `i` in the chat pane; start its shell first if it does not run (TERM-12,
/// TERM-37, TERM-42). Offline there is no chat pane: the terminal takes the full screen.
pub(crate) fn open_terminal(app: &mut App, cmds: &mut Commands, i: usize) {
    events::agent_msg(
        app,
        cmds,
        agent::Msg::TermIo(terms_io::Msg::OpenShell {
            i,
            root: app.cfg.root.clone(),
        }),
    );
    events::agent_msg(app, cmds, agent::Msg::Terms(choice::Msg::View(None)));
    if app.cfg.offline {
        events::agent_msg(
            app,
            cmds,
            agent::Msg::Terms(choice::Msg::View(Some(shell(i)))),
        );
        return;
    }
    if app.docs.writer().mode() != Mode::Write {
        files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Mode(Mode::Read)));
    }
    // The chat takes the screen: the theme picker closes, its theme stays (PANES-15); behind
    // a float the screen stays as it is.
    if app.docs.writer().float().is_none() {
        modes::picker_msg(app, cmds, picker::Msg::Close);
    }
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Show));
    app.focus = Focus::Claude;
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Terms(choice::Msg::Pane(Some(shell(i)))),
    );
    events::agent_msg(
        app,
        cmds,
        agent::Msg::TermIo(terms_io::Msg::Touch(shell(i))),
    );
}

/// `alt-o` in the input of a chat: the result of the terminal viewed last goes into the input;
/// `alt-o` again takes the next terminal instead (TERM-24, TERM-28, TERM-31).
pub(crate) fn insert_output(app: &mut App, cmds: &mut Commands) {
    let order = app.agent.cli().results();
    if order.is_empty() {
        events::agent_msg(
            app,
            cmds,
            agent::Msg::Input {
                session: side_info::input_slot(app),
                msg: ComposerMsg::DropPick,
            },
        );
        return info::flash(app, "no terminal has the result of a command yet");
    }
    let next = super::chat::next_pick(app, cmds, order.len());
    let Some(o) = app.agent.cli().result(order[next]) else {
        return;
    };
    let name = cli::name(app, order[next]);
    let text = output_text(&name, &o);
    super::chat::input(app, cmds, ComposerMsg::TypeStr(text));
}

/// The terminal in the chat pane has the keys: the chat pane is on the screen and has the focus.
pub(crate) fn pane_terminal(app: &App, pass: Pass) -> Option<usize> {
    let shown = app.agent.view().shown()
        && app.focus == Focus::Claude
        && app.docs.writer().seen(pass).float().is_none()
        && !app.picker.open();
    app.agent
        .cli()
        .pane()
        .filter(|_| shown && app.agent.cli().view().is_none())
}

/// A key for the terminal in the chat pane: leave, the full screen, another session or
/// terminal, or a key for the shell (TERM-13, TERM-22, TERM-38).
pub(crate) fn key_pane_terminal(app: &mut App, cmds: &mut Commands, n: usize, k: KeyEvent) {
    use crate::keys::Pane;
    if app.keys.get::<SessionAct>(&k) == Some(SessionAct::Leave) {
        count::did(app, cmds, Pane::Session, "leave");
        events::agent_msg(app, cmds, agent::Msg::Terms(choice::Msg::Pane(None)));
        return;
    }
    if app.keys.get::<ChatAct>(&k) == Some(ChatAct::Handoff) {
        count::did(app, cmds, Pane::Chat, "handoff");
        events::agent_msg(app, cmds, agent::Msg::Terms(choice::Msg::View(Some(n))));
        return;
    }
    match app.keys.get::<GlobalAct>(&k) {
        Some(a) if count::session_action(a) => drop(input::global_key(app, cmds, a, Pane::Chat)),
        _ => {
            let app_cursor = app
                .agent
                .cli()
                .with_screen(n, |s| s.application_cursor())
                .unwrap_or(false);
            events::agent_msg(
                app,
                cmds,
                agent::Msg::TermIo(terms_io::Msg::Write {
                    n,
                    bytes: keys::encode(&k, app_cursor),
                }),
            );
        }
    }
}

/// A result as text for the input: the terminal, the command, the exit code, the output
/// (TERM-27, TERM-30, TERM-32, TERM-33).
fn output_text(name: &str, o: &output::Output) -> String {
    let state = match (o.done, o.exit) {
        (false, _) => "runs, not complete: the output so far".to_string(),
        (true, Some(code)) => format!("exit {code}"),
        (true, None) => "exit code unknown".to_string(),
    };
    let dropped = if o.dropped > 0 {
        format!("\n({} earlier lines dropped)", o.dropped)
    } else {
        String::new()
    };
    format!(
        "Terminal {name}: `{}` · {state}{dropped}\n```text\n{}\n```\n",
        o.command, o.text
    )
}

/// What the choice of a terminal tells the root: show the terminal, switch the session (COMP-3).
pub(crate) fn terms_said(app: &mut App, cmds: &mut Commands, out: choice::Out) {
    use crate::core::terms_io::choice::Out;
    match out {
        Out::Open(i) => open_terminal(app, cmds, i),
        Out::Session(n) => chat::switch_session(app, cmds, n),
        Out::Flash(text) => info::flash(app, text),
        // After the open: the command goes into the terminal that runs now.
        Out::Then { i, command, run } => events::agent_msg(
            app,
            cmds,
            agent::Msg::Terms(choice::Msg::PutInto { i, command, run }),
        ),
        Out::ThenFull(n) => events::agent_msg(app, cmds, agent::Msg::Terms(choice::Msg::Full(n))),
        Out::Cmd(cmd) => cmds.terms.push(Cmd::agent(cmd)),
    }
}
