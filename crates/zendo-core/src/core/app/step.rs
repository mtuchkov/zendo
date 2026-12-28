//! One step of the core (chapter 2 of the zendo book): a message changes the state, and the
//! commands that the state asks for go back to the runtime (MSG-2, COMMAND-6). One `match` gives
//! each message to its owner: the input and the clock, the answers of the disk, the agent, the
//! services.
use super::{App, At, Cmd, Commands, KeyEvent, Msg, Own, Pass, Setting, Why, held, overlays};
use crate::core::app::cli;
use crate::core::app::cli::codex_hooks;
use crate::core::app::code_nav::hover;
use crate::core::app::note_tabs::colors;
use crate::core::app::run_settings;
use crate::core::app::{
    at_keys, attention, base_pick, codenav, count, decor_ask, delta, events, field_keys, files,
    files_apply, fit, info, leaving, library, link_open as app_link_open, lsp, modes, new,
    note_tabs, pointer, quit_wait, rekey, selection, sound, steps, syntax_question, tips, tree,
    undo, upgrade, version, wake, watch_limit, work, write_large,
};
use crate::core::screen::side;
use crate::core::{agent, docs, ui};
use ratatui::layout::Size;
use std::mem;

/// The only way into the state: the message changes it, and the commands that it asks for go
/// back to the runtime (MSG-2, COMMAND-6). The commands of the step wait in `cmds`, not in the
/// model (MODEL-2).
pub fn update(app: &mut App, msg: Msg, at: At) -> Vec<Cmd> {
    update_into(app, Commands::default(), msg, at)
}

/// A step that goes on with the commands that a step before it in the same message made: in each
/// part they keep their place before the commands of this one; the parts keep their order
/// (`held::play_held`).
pub(in crate::core) fn update_into(
    app: &mut App,
    mut cmds: Commands,
    msg: Msg,
    at: At,
) -> Vec<Cmd> {
    step(app, &mut cmds, msg, at);
    finish(app, cmds)
}

fn step(app: &mut App, cmds: &mut Commands, msg: Msg, at: At) {
    app.now = at;
    library::today(app, cmds);
    // A key that comes while the model waits for the clipboard plays after the paste.
    let held::Told::Back(msg) = app.held.update(held::Ask::Input(Box::new(msg), at)) else {
        return;
    };
    let msg = *msg;
    // While the quit waits, the input of the user is dropped (WRITE-7).
    if quit_wait::drops(app, cmds, &msg) {
        return;
    }
    // The stack follows the overlays that a step without a message opened or closed.
    let open = overlays::open_now(app);
    app.overlays.update(overlays::Msg::Follow(open.to_vec()));
    app.side.update(side::Msg::Follow(overlays::sides_now(app)));
    let (timer, drawn, frame) = (
        matches!(msg, Msg::Tick),
        matches!(msg, Msg::Drawn { .. }),
        matches!(msg, Msg::Frame),
    );
    // The events of the agent come in bursts. One that changes no geometry needs no
    // correction: the transcript keeps its view by itself (PANES-58). The input of the user
    // gets a model that is corrected for all of them.
    if matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_)) && mem::take(&mut app.unfit) {
        fit::fit(app, cmds);
    }
    let event = matches!(msg, Msg::Agent(agent::Msg::Event(_)));
    let before = event.then(|| ui::layout(app, Pass::Front));
    let input = matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_));
    on_msg(app, cmds, msg);
    // The fit and the draw read the rows of the tree as the message left them (BUDGET-1).
    settle_tree(app, cmds);
    syntax_question::after_step(app, cmds, input);
    // An overlay that the message opened goes on top; one that it closed leaves (OVERLAY-3).
    let open = overlays::open_now(app);
    app.overlays.update(overlays::Msg::Follow(open.to_vec()));
    app.side.update(side::Msg::Follow(overlays::sides_now(app)));
    // Before a draw after events that skipped the fit, the thread that shows lays its window
    // (MODEL-7, review W52X-9); the fit waits for the next input.
    if frame && app.unfit {
        fit::fit_shown(app);
    }
    // The end of a draw changes no state that the steps after a message follow.
    if !drawn && !frame {
        wake::after(app, cmds, timer);
        // The model is correct for its screen before the draw (LAYOUT-3).
        app.unfit = before.is_some_and(|before| before == ui::layout(app, Pass::Front));
        if !app.unfit {
            fit::fit(app, cmds);
        }
    }
}

/// A step outside a message, of a unit test of the core: `change` changes the state with the
/// commands of a step, and the step ends as after a message. The program runs none.
#[cfg(test)]
pub(in crate::core) fn run<R>(
    app: &mut App,
    change: impl FnOnce(&mut App, &mut Commands) -> R,
) -> (R, Vec<Cmd>) {
    let mut cmds = Commands::default();
    let result = change(app, &mut cmds);
    (result, finish(app, cmds))
}

/// The end of a step: the asks that follow the state as it is now, and the commands of the step
/// in the order of the runtime.
pub(in crate::core) fn finish(app: &mut App, mut cmds: Commands) -> Vec<Cmd> {
    wake::follow_writes(app);
    selection::clip_out(app, &mut cmds);
    files::look_for_new_paths(app, &mut cmds);
    at_keys::ask_folders(app, &mut cmds);
    work::ask_delta_head(app, &mut cmds);
    library::ask_hashes(app, &mut cmds);
    settle_tree(app, &mut cmds);
    lsp::follow(app, &mut cmds);
    colors::follow_whose(app, &mut cmds);
    cli::quit_off(app, &mut cmds);
    quit_wait::follow(app, &mut cmds);
    cmds.into_vec()
}

/// The tree makes what its view needs of the files and its rows, when they changed (BUDGET-1).
fn settle_tree(app: &mut App, cmds: &mut Commands) {
    tree::settle(app, cmds);
}

/// Each message to its owner, in one arm for each variant: the compiler refuses a message
/// without a handler, and the forbid refuses an arm that takes the rest (`_ =>`, `other =>`), so
/// that a new message gets its own arm (issue #186, ADR 0050). An input marks its time before its
/// actions run (RESP-1).
#[forbid(
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants
)]
fn on_msg(app: &mut App, cmds: &mut Commands, msg: Msg) {
    if matches!(
        msg,
        Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_) | Msg::Focus(_)
    ) {
        count::input_read(app);
    }
    match msg {
        // The input of the user, the clock, and the events of the agent.
        Msg::Drawn { frame } => count::drawn(app, cmds, frame),
        Msg::Frame => framed(app, cmds),
        Msg::Highlighted => {}
        Msg::Key(key) => on_key(app, cmds, key),
        Msg::Paste(text) => undo::on_paste(app, cmds, text),
        Msg::Pointer(pointed) => undo::on_mouse(app, cmds, pointed),
        Msg::Focus(focused) => on_focus(app, cmds, focused),
        Msg::Resize { width, height } => (app.screen, app.sized) = (Size::new(width, height), true),
        Msg::Keyboard { legacy } => app.keys.legacy = legacy,
        // A timer message: `after` runs what the time changes.
        Msg::Tick => {}
        Msg::Clipboard {
            into,
            image,
            text,
            files,
        } => field_keys::clipboard(app, cmds, into, image, text, files),
        Msg::Mouse(msg) => pointer::outside_msg(app, cmds, msg),
        Msg::Agent(msg) => events::agent_msg(app, cmds, msg),
        // The answers to the commands that read or write the disk and git.
        Msg::Wrote { file, failure } => wrote(app, cmds, file, failure),
        Msg::Status(msg) => app.status.update(msg, app.now.instant),
        Msg::WatchLimit(msg) => watch_limit::watch_limit_msg(app, cmds, msg),
        Msg::WasRead { why, text } => was_read(app, cmds, why, text),
        Msg::Syntax(msg) => syntax_question::syntax_msg(app, cmds, msg),
        Msg::Codex(msg) => codex_hooks::trust_msg(app, cmds, msg),
        Msg::Docs(news) => docs_news(app, cmds, news),
        Msg::FileDone { op, result } => files_apply::file_done(app, cmds, op, result),
        Msg::ConfigSet { setting, failure } => config_set(app, cmds, setting, failure),
        Msg::Rekey(msg) => rekey::rekey_msg(app, cmds, msg),
        Msg::StateLoaded(saved) => new::state_loaded(app, cmds, saved),
        Msg::Tips(msg) => tips::tips_msg(app, cmds, msg),
        Msg::Sound(msg) => sound::sound_msg(app, cmds, msg),
        Msg::Look(msg) => {
            modes::look_msg(app, cmds, msg);
        }
        // What the services of the runtime tell: the check for a newer zendo (CMD-11: the
        // message names no commit and no key; the top line has the button), the scanner of the
        // processes, the language servers.
        Msg::Version(msg) => upgrade::version_msg(app, cmds, msg),
        Msg::Leaving(msg) => leaving::leaving_msg(app, cmds, msg),
        Msg::Copies(msg) => selection::copies_msg(app, cmds, msg),
        Msg::Code(msg) => {
            codenav::code_msg(app, cmds, msg);
        }
        Msg::RunSettings(msg) => run_settings::run_msg(app, cmds, msg),
    }
}

/// The end of a draw of the runtime: `step` lays the window of the thread that shows; the code of
/// the documents that show is asked for (DOC-3).
fn framed(app: &mut App, cmds: &mut Commands) {
    count::framed(app);
    decor_ask::ask(app, cmds);
    delta::ask_diff(app, cmds);
}

/// A key: it disarms the pick of a base, and goes to the undo of its action.
fn on_key(app: &mut App, cmds: &mut Commands, key: KeyEvent) {
    base_pick::disarm(app);
    undo::on_key(app, cmds, key);
}

/// The focus of the terminal changed: the hover and the attention follow it.
fn on_focus(app: &mut App, cmds: &mut Commands, focused: bool) {
    hover::focus(app, cmds, focused);
    attention::on_focus(app, cmds, focused);
}

/// A6b draft: the answers of the docs group go to their owners (A6W-26).
fn docs_news(app: &mut App, cmds: &mut Commands, news: docs::News) {
    match news {
        news @ docs::News::Large(_) => write_large::answer(app, cmds, news),
        news @ docs::News::Tabs(_) => colors::whose_found(app, cmds, news),
        news @ docs::News::Writes(_) => files::writes_news(app, cmds, news),
        docs::News::Library(news) => files::library_news(app, cmds, news),
        news @ docs::News::Link(_) => app_link_open::link_news(app, cmds, news),
        news @ (docs::News::Work(_)
        | docs::News::Conflicts(_)
        | docs::News::Editor(_)
        | docs::News::Find(_)
        | docs::News::Tree(_)
        | docs::News::Base(_)
        | docs::News::Plain(_)) => files_apply::docs_msg(app, cmds, docs::Msg::News(news)),
    }
}

/// The text of a read, to what it was read for.
fn was_read(app: &mut App, cmds: &mut Commands, why: Why, text: Option<String>) {
    match why {
        Why::Peek(other, ticket) => version::peeked(app, cmds, other, ticket, text),
        Why::Tab(path) => note_tabs::tab_read(app, cmds, &path, text.is_some()),
        Why::Step {
            place,
            line,
            output,
            ticket,
        } => steps::step_read(app, cmds, (place, line, output, ticket), text.is_some()),
    }
}

/// FAIL-1: a write of a file of zendo that fails shows once, until a write passes again; at the
/// quit the terminal after the exit names it too (WRITE-43).
fn wrote(app: &mut App, cmds: &mut Commands, file: Own, failure: Option<String>) {
    let failed = failure.is_some();
    let name = match file {
        Own::State => "the state of zendo",
        Own::Logs => "the undo history",
    };
    if let Some(error) = &failure {
        quit_wait::failed(app, cmds, || format!("{name} is not saved: {error}"));
    }
    if let Some(error) = failure.filter(|_| !app.write_failed.contains(&file)) {
        info::flash(app, format!("{name} is not saved: {error}"));
    }
    app.write_failed.retain(|f| *f != file);
    if failed {
        app.write_failed.push(file);
    }
}

/// The status bar says what the button changed, and whether the config has it (CMD-19); a failure
/// at the quit is named after the exit too (WRITE-43).
fn config_set(app: &mut App, cmds: &mut Commands, setting: Setting, failure: Option<String>) {
    if let Some(error) = &failure {
        let key = setting.key();
        quit_wait::failed(app, cmds, || {
            format!("the config ({key}) is not saved: {error}")
        });
    }
    let word = match &setting {
        Setting::Sound(on) => format!("sound {}", if *on { "on" } else { "off" }),
        Setting::Music { word, .. } => word.clone(),
        // The answer of the question at the quit tells its failures itself (KEEP-9).
        Setting::Width(_) | Setting::CodeWidth(_) => return,
        // A no that did not persist asks again at the next start (SYNTAX-11).
        Setting::TipsOff | Setting::Declined(_) => match failure {
            Some(error) => {
                return info::flash(app, format!("{}: not saved: {error}", setting.key()));
            }
            None => return,
        },
    };
    match failure {
        None => info::flash(app, word),
        Some(error) => info::flash(app, format!("{word}; not saved: {error}")),
    }
}
