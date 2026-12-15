//! One step of the core (chapter 2 of the zendo book): a message changes the state, and the
//! commands that the state asks for go back to the runtime (MSG-2, COMMAND-6). The messages are
//! in three groups: the input and the clock, the answers of the disk, the answers of the
//! services.
use super::{App, At, Cmd, Commands, Msg, Own, Pass, Setting, Why, held, overlays};
use crate::core::{agent, docs, link_open as core_link_open, side, terms_io, ui};
use crate::core::app::{LinkMsg, at_keys, attention, background, base_pick, chat, chip_keys, cli, conflict, count, decor_ask, delta, events, field_keys, files, files_apply, fit, fonts, info, library, link_open as app_link_open, lsp, music, new, note_tabs, pointer, rekey, selection, steps, syntax_question, tips, tree, undo, unhandled, upgrade, version, wake, watch_limit, work, write_large};
use crate::core::app::cli::codex_hooks;
use crate::core::app::code_nav::hover;
use crate::core::app::note_tabs::colors;
use crate::core::app::work::names;
use crate::core::chat_input::window;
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
pub(crate) fn update_into(app: &mut App, mut cmds: Commands, msg: Msg, at: At) -> Vec<Cmd> {
    step(app, &mut cmds, msg, at);
    finish(app, cmds)
}

fn step(app: &mut App, cmds: &mut Commands, msg: Msg, at: At) {
    app.now = at;
    library::today(app, cmds);
    // A key that comes while the model waits for the clipboard plays after the paste.
    let held::Told::Back(msg) = app.held.update(held::Ask::Input(Box::new(msg), at)) else { return };
    let msg = *msg;
    // The stack follows the overlays that a step without a message opened or closed.
    let open = overlays::open_now(app);
    app.overlays.update(overlays::Msg::Follow(open.to_vec()));
    app.side.update(side::Msg::Follow(overlays::sides_now(app)));
    let (timer, drawn, frame) = (matches!(msg, Msg::Tick), matches!(msg, Msg::Drawn { .. }), matches!(msg, Msg::Frame));
    // The events of the agent come in bursts. One that changes no geometry needs no
    // correction: the transcript keeps its view by itself (PANES-58). The input of the user
    // gets a model that is corrected for all of them.
    if matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_)) && mem::take(&mut app.unfit) {
        fit::fit(app, cmds);
    }
    let before = matches!(msg, Msg::Agent(_)).then(|| ui::layout(app, Pass::Front));
    // Each group takes its messages and gives the others back.
    let input = matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_));
    let rest = on_input(app, cmds, msg).and_then(|msg| on_disk(app, cmds, msg)).and_then(|msg| on_service(app, cmds, msg));
    if let Some(msg) = rest {
        unhandled::unhandled(app, cmds, &msg);
    }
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

/// A step outside a message, of the runtime or of a test: `change` changes the state with the
/// commands of a step, and the step ends as after a message.
pub fn run<R>(app: &mut App, change: impl FnOnce(&mut App, &mut Commands) -> R) -> (R, Vec<Cmd>) {
    let mut cmds = Commands::default();
    let result = change(app, &mut cmds);
    (result, finish(app, cmds))
}

/// The end of a step: the asks that follow the state as it is now, and the commands of the step
/// in the order of the runtime.
pub fn finish(app: &mut App, mut cmds: Commands) -> Vec<Cmd> {
    wake::follow_writes(app);
    selection::clip_out(app, &mut cmds);
    files::look_for_new_paths(app, &mut cmds);
    at_keys::ask_folders(app, &mut cmds);
    work::ask_delta_head(app, &mut cmds);
    library::ask_hashes(app, &mut cmds);
    settle_tree(app, &mut cmds);
    lsp::follow(app, &mut cmds);
    colors::follow_whose(app, &mut cmds);
    cmds.into_vec()
}

/// The tree makes what its view needs of the files and its rows, when they changed (BUDGET-1).
fn settle_tree(app: &mut App, cmds: &mut Commands) {
    tree::settle(app, cmds);
}

/// The input of the user, the clock, and the events of the agent.
fn on_input(app: &mut App, cmds: &mut Commands, msg: Msg) -> Option<Msg> {
    if matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_) | Msg::Focus(_)) {
        count::input_read(app);
    }
    match msg {
        Msg::Drawn { frame } => count::drawn(app, cmds, frame),
        // `step` lays the window of the thread that shows; the code of the documents that show
        // is asked for (DOC-3).
        Msg::Frame => {
            count::framed(app);
            decor_ask::ask(app, cmds);
            delta::ask_diff(app, cmds);
        }
        Msg::Highlighted => {}
        Msg::Key(key) => {
            base_pick::disarm(app);
            undo::on_key(app, cmds, key);
        }
        Msg::Paste(text) => undo::on_paste(app, cmds, text),
        Msg::Pointer(pointed) => undo::on_mouse(app, cmds, pointed),
        Msg::Focus(focused) => {
            hover::focus(app, cmds, focused);
            attention::on_focus(app, cmds, focused);
        }
        Msg::Resize { width, height } => (app.screen, app.sized) = (Size::new(width, height), true),
        Msg::Keyboard { legacy } => app.keys.legacy = legacy,
        Msg::Agent(event) => events::on_agent(app, cmds, event),
        Msg::QuestionNotSent { key, why } => events::question_not_sent(app, cmds, key, &why),
        // A timer message: `after` runs what the time changes.
        Msg::Tick => {}
        Msg::Clipboard { into, image, text, files } => field_keys::clipboard(app, cmds, into, image, text, files),
        Msg::Mouse(msg) => pointer::outside_msg(app, cmds, msg),
        Msg::Dropped { text, files } => {
            chat::pasted_into_chat(app, cmds, &text, files);
            undo::commit_edits(app, cmds);
            if matches!(app.held.update(held::Ask::Answered), held::Told::Play) {
                held::play_held(app, cmds);
            }
        }
        other => return Some(other),
    }
    None
}

/// The answers to the commands that read or write the disk and git.
fn on_disk(app: &mut App, cmds: &mut Commands, msg: Msg) -> Option<Msg> {
    match msg {
        Msg::Wrote { file, failure } => wrote(app, file, failure),
        Msg::Status(msg) => app.status.update(msg, app.now.instant),
        Msg::WatchLimit(msg) => watch_limit::watch_limit_msg(app, cmds, msg),
        Msg::NotePlaced { asked, at } => files_apply::note_placed(app, cmds, &asked, &at),
        Msg::WasRead { why, text } => was_read(app, cmds, why, text),
        Msg::LinkOpen(news) => {
            app_link_open::link_open_msg(app, cmds, core_link_open::Msg::News(news));
        }
        Msg::FilesListed { session, files } => at_keys::files_listed(app, cmds, session, files),
        Msg::Syntax(msg) => syntax_question::syntax_msg(app, cmds, msg),
        Msg::Base(msg) => base_pick::base_msg(app, cmds, msg),
        Msg::Codex(msg) => codex_hooks::trust_msg(app, cmds, msg),
        Msg::ChipOpened { session, ticket, label, opened } => chip_keys::chip_msg(app, cmds, session, window::Msg::Opened { ticket, label, opened }),
        Msg::RecapInput { auto, input } => work::recap_input(app, cmds, auto, input.map(|input| *input)),
        // A6b draft: the answers of the large documents go to their owners (A6W-26).
        Msg::Docs(news) => match news {
            docs::News::Large(news) => write_large::answer(app, cmds, news),
            docs::News::Backup { path, found } => conflict::backup_found(app, cmds, path, found),
            news @ docs::News::Tabs(_) => colors::whose_found(app, cmds, news),
            news @ docs::News::Writes(_) => files::writes_news(app, cmds, news),
            docs::News::Library(news) => files::library_news(app, cmds, news),
            news @ (docs::News::Work(_) | docs::News::Editor(_) | docs::News::Find(_) | docs::News::Tree(_)) => files_apply::docs_msg(app, cmds, docs::Msg::News(news)),
        },
        Msg::FileDone { op, result } => files_apply::file_done(app, cmds, op, result),
        Msg::ConfigSet { setting, failure } => config_set(app, setting, failure),
        Msg::Rekey(msg) => rekey::rekey_msg(app, cmds, msg),
        Msg::StateLoaded(saved) => new::state_loaded(app, cmds, saved),
        Msg::AgentGroup(msg) => events::agent_msg(app, cmds, msg),
        Msg::Tips(msg) => tips::tips_msg(app, cmds, msg),
        Msg::Attention(msg) => attention::attention_msg(app, cmds, msg),
        Msg::Fonts(msg) => {
            fonts::fonts_msg(app, cmds, msg);
        }
        other => return Some(other),
    }
    None
}

/// What the services of the runtime tell: the find worker, the terminals, the light model,
/// the scanner of the processes, the check for a newer zendo.
fn on_service(app: &mut App, cmds: &mut Commands, msg: Msg) -> Option<Msg> {
    match msg {
        // CMD-11: the message names no commit and no key; the top line has the button.
        Msg::Version(msg) => upgrade::version_msg(app, cmds, msg),
        Msg::Music(msg) => music::music_msg(app, cmds, msg),
        Msg::Background(msg) => {
            background::background_msg(app, cmds, msg);
        }
        Msg::Terms(news) => {
            events::agent_msg(app, cmds, agent::Msg::TermIo(terms_io::Msg::News(news)));
            cli::cli_tick(app, cmds);
        }
        Msg::Screens(snaps) => events::agent_msg(app, cmds, agent::Msg::TermIo(terms_io::Msg::Screens(snaps))),
        Msg::TermFailed { n, error } => cli::term_failed(app, cmds, n, &error),
        Msg::ApiFound { names, hints } => new::api_found(app, cmds, names, hints),
        Msg::ApiChecked(api) => events::agent_msg(app, cmds, agent::Msg::Link(LinkMsg::Api(api))),
        Msg::ApiAnswer { question, result } => names::api_answer(app, cmds, question, result),
        Msg::Lsp(news) => lsp::lsp_news(app, cmds, news),
        other => return Some(other),
    }
    None
}

/// The text of a read, to what it was read for.
fn was_read(app: &mut App, cmds: &mut Commands, why: Why, text: Option<String>) {
    match why {
        Why::Peek(other, ticket) => version::peeked(app, cmds, other, ticket, text),
        Why::Tab(path) => note_tabs::tab_read(app, cmds, &path, text.is_some()),
        Why::Step { place, line, output, ticket } => steps::step_read(app, cmds, (place, line, output, ticket), text.is_some()),
    }
}

/// FAIL-1: a write of a file of zendo that fails shows once, until a write passes again.
fn wrote(app: &mut App, file: Own, failure: Option<String>) {
    let failed = failure.is_some();
    let name = match file {
        Own::State => "the state of zendo",
        Own::Logs => "the undo history",
    };
    if let Some(error) = failure.filter(|_| !app.write_failed.contains(&file)) {
        info::flash(app, format!("{name} is not saved: {error}"));
    }
    app.write_failed.retain(|f| *f != file);
    if failed {
        app.write_failed.push(file);
    }
}

/// The status bar says what the button changed, and whether the config has it (CMD-19).
fn config_set(app: &mut App, setting: Setting, failure: Option<String>) {
    let word = match &setting {
        Setting::Sound(on) => format!("sound {}", if *on { "on" } else { "off" }),
        Setting::Music { word, .. } => word.clone(),
        // A no that did not persist asks again at the next start (SYNTAX-11).
        Setting::TipsOff | Setting::Declined(_) => match failure {
            Some(error) => return info::flash(app, format!("{}: not saved: {error}", setting.key())),
            None => return,
        },
    };
    match failure {
        None => info::flash(app, word),
        Some(error) => info::flash(app, format!("{word}; not saved: {error}")),
    }
}
