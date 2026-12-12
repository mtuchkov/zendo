//! One step of the core (chapter 2 of the zendo book): a message changes the state, and the
//! commands that the state asks for go back to the runtime (MSG-2, COMMAND-6). The messages are
//! in three groups: the input and the clock, the answers of the disk, the answers of the
//! services.
use super::*;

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
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Today(at.today())));
    // A key that comes while the model waits for the clipboard plays after the paste.
    let held::Told::Back(msg) = app.held.update(held::Ask::Input(Box::new(msg), at)) else { return };
    let msg = *msg;
    // The stack follows the overlays that a step without a message opened or closed.
    let open = overlays::open_now(app);
    app.overlays.update(overlays::Msg::Follow(open.to_vec()));
    app.side.update(crate::core::side::Msg::Follow(overlays::sides_now(app)));
    let (timer, drawn, frame) = (matches!(msg, Msg::Tick), matches!(msg, Msg::Drawn { .. }), matches!(msg, Msg::Frame));
    // The events of the agent come in bursts. One that changes no geometry needs no
    // correction: the transcript keeps its view by itself (PANES-58). The input of the user
    // gets a model that is corrected for all of them.
    if matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_)) && std::mem::take(&mut app.unfit) {
        crate::core::app::fit::fit(app, cmds);
    }
    let before = matches!(msg, Msg::Agent(_)).then(|| crate::core::ui::layout(app, Pass::Front));
    // Each group takes its messages and gives the others back.
    let input = matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_));
    let rest = on_input(app, cmds, msg).and_then(|msg| on_disk(app, cmds, msg)).and_then(|msg| on_service(app, cmds, msg));
    if let Some(msg) = rest {
        crate::core::app::unhandled::unhandled(app, cmds, &msg);
    }
    // The fit and the draw read the rows of the tree as the message left them (BUDGET-1).
    settle_tree(app, cmds);
    crate::core::app::syntax_question::after_step(app, cmds, input);
    // An overlay that the message opened goes on top; one that it closed leaves (OVERLAY-3).
    let open = overlays::open_now(app);
    app.overlays.update(overlays::Msg::Follow(open.to_vec()));
    app.side.update(crate::core::side::Msg::Follow(overlays::sides_now(app)));
    // Before a draw after events that skipped the fit, the thread that shows lays its window
    // (MODEL-7, review W52X-9); the fit waits for the next input.
    if frame && app.unfit {
        crate::core::app::fit::fit_shown(app);
    }
    // The end of a draw changes no state that the steps after a message follow.
    if !drawn && !frame {
        crate::core::app::wake::after(app, cmds, timer);
        // The model is correct for its screen before the draw (LAYOUT-3).
        app.unfit = before.is_some_and(|before| before == crate::core::ui::layout(app, Pass::Front));
        if !app.unfit {
            crate::core::app::fit::fit(app, cmds);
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
/// in the order of the runtime, the send of the board last.
pub fn finish(app: &mut App, mut cmds: Commands) -> Vec<Cmd> {
    crate::core::app::wake::follow_writes(app);
    crate::core::app::selection::clip_out(app, &mut cmds);
    crate::core::app::files::look_for_new_paths(app, &mut cmds);
    crate::core::app::at_keys::ask_folders(app, &mut cmds);
    crate::core::work::ask_delta_head(app, &mut cmds);
    crate::core::app::files_apply::docs_msg(app, &mut cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::AskHashes));
    settle_tree(app, &mut cmds);
    crate::core::app::lsp::follow(app, &mut cmds);
    crate::core::app::note_tabs::colors::follow_whose(app, &mut cmds);
    let mut out = cmds.into_vec();
    let mut board = Commands::default();
    crate::core::app::events::agent_msg(app, &mut board, crate::core::agent::Msg::Board(crate::core::board_link::Msg::Send));
    out.extend(board.into_vec());
    out
}

/// The tree makes what its view needs of the files and its rows, when they changed (BUDGET-1).
fn settle_tree(app: &mut App, cmds: &mut Commands) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Settle));
}

/// The input of the user, the clock, and the events of the agent.
fn on_input(app: &mut App, cmds: &mut Commands, msg: Msg) -> Option<Msg> {
    if matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_) | Msg::Focus(_)) {
        crate::core::app::count::input_read(app);
    }
    match msg {
        Msg::Drawn { frame } => crate::core::app::count::drawn(app, cmds, frame),
        // `step` lays the window of the thread that shows; the code of the documents that show
        // is asked for (DOC-3).
        Msg::Frame => {
            crate::core::app::count::framed(app);
            crate::core::app::decor_ask::ask(app, cmds);
            crate::core::app::delta_ask::ask(app, cmds);
        }
        Msg::Highlighted => {}
        Msg::Diffed(diffed, kept) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Diffed(*diffed, kept))),
        Msg::DiffFailed(key) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::DiffFailed(key))),
        Msg::DeltaTold { label, diff } => crate::core::work::delta_told(app, cmds, &label, &diff),
        Msg::Key(key) => {
            crate::core::app::base_pick::disarm(app);
            crate::core::app::undo::on_key(app, cmds, key);
        }
        Msg::Paste(text) => crate::core::app::undo::on_paste(app, cmds, text),
        Msg::Pointer(pointed) => crate::core::app::undo::on_mouse(app, cmds, pointed),
        Msg::Focus(focused) => {
            crate::core::app::code_nav::hover::focus(app, cmds, focused);
            crate::core::app::attention::on_focus(app, cmds, focused);
        }
        Msg::Resize { width, height } => (app.screen, app.sized) = (ratatui::layout::Size::new(width, height), true),
        Msg::Keyboard { legacy } => app.keys.legacy = legacy,
        Msg::Agent(event) => crate::core::app::events::on_agent(app, cmds, event),
        Msg::QuestionNotSent { key, why } => crate::core::app::events::question_not_sent(app, cmds, key, &why),
        // A timer message: `after` runs what the time changes.
        Msg::Tick => {}
        Msg::Pulse => crate::core::app::transcript_mouse::edge_scroll(app, cmds),
        Msg::Clipboard { into, image, text, files } => crate::core::app::field_keys::clipboard(app, cmds, into, image, text, files),
        Msg::ScreenText { text, chat } => crate::core::app::selection::selected(app, cmds, text, chat, false),
        Msg::Dropped { text, files } => {
            crate::core::app::chat::pasted_into_chat(app, cmds, &text, files);
            crate::core::app::undo::commit_edits(app, cmds);
            if matches!(app.held.update(held::Ask::Answered), held::Told::Play) {
                crate::core::app::held::play_held(app, cmds);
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
        Msg::CommandFailed { command, error } => crate::core::app::info::flash(app, format!("zendo: {command} failed: {error}")),
        Msg::NoteWritten { path, result } => crate::core::app::files::note_written(app, cmds, path, result),
        Msg::SpareMade(room) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Spare(room))),
        Msg::NoteHashed { body, hash } => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Hashed { body, hash })),
        Msg::WritesEnded { path, done } => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Writes(crate::core::app::WritesMsg::Ended { path, done })),
        Msg::NoteOutside { path, disk } => crate::core::app::files::note_outside(app, cmds, path, disk),
        Msg::Backup { path, found } => crate::core::app::conflict::backup_found(app, cmds, path, found),
        Msg::WatchFailed(why) => crate::core::app::info::flash(app, format!("the watch of {why} did not start: changes show within a second")),
        Msg::TreeWatchFailed(why) => crate::core::app::info::flash(app, format!("the watch of the folders of the tree did not start ({why}): changes show within 5 seconds")),
        Msg::TreeWatchLimit { folders, limit } => crate::core::app::watch_limit::watch_limit_msg(app, cmds, crate::core::watch_limit::Msg::Heard { folders, limit, at: app.now.instant }),
        Msg::NotePlaced { asked, at } => crate::core::app::files_apply::note_placed(app, cmds, &asked, &at),
        Msg::NotesLoaded { ticket, notes, gone, busy } => crate::core::app::files::notes_loaded(app, cmds, ticket, notes, &gone, busy),
        Msg::NotesFailed { ticket, error } => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::LoadFailed { ticket, error })),
        Msg::WasRead { why, text } => was_read(app, cmds, why, text),
        Msg::BaseRead { rel, ticket, read } => crate::core::work::head_read(app, cmds, (rel, ticket), *read),
        Msg::DocumentOpened { ticket, path, read, kept, refused } => match refused {
            None => crate::core::app::files_open::document_opened(app, cmds, ticket, path, read, kept),
            Some(why) => crate::core::app::files_open::open_refused(app, cmds, ticket, path, why),
        },
        Msg::LargeOpened { ticket, path, budget } => crate::core::app::read::large::opened(app, cmds, ticket, path, budget),
        Msg::Annotated(answer) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Annotated(answer))),
        Msg::LinkFound { ticket, or, opening } => crate::core::app::link_open::link_found(app, cmds, ticket, or, opening),
        Msg::OpenedOutside { target, failure } => crate::core::app::link_open::opened_outside(app, &target, failure),
        Msg::TabsWhose { session, ticket, files, facts, rules } => crate::core::app::note_tabs::colors::whose_found(app, cmds, session, crate::core::tabs::whose::Msg::Found { ticket, files, facts, rules }),
        Msg::WorktreeDiff { wt, diff, name, base } => crate::core::app::worktree::worktree_diff(app, cmds, wt, (diff, name, base)),
        Msg::FilesListed { session, files } => crate::core::app::at_keys::files_listed(app, cmds, session, files),
        Msg::Syntax(msg) => crate::core::app::syntax_question::syntax_msg(app, cmds, msg),
        // The core loads the syntaxes again; their load draws the new colors (SYNTAX-5).
        Msg::SyntaxesChanged => cmds.push(Cmd::LoadSyntaxes { dir: crate::core::app::syntax_question::plugins(app) }),
        Msg::SyntaxesLoaded => {}
        Msg::Forks(told) => crate::core::app::forks::told(app, cmds, told),
        Msg::Base(answer) => crate::core::app::base_pick::answer(app, cmds, answer),
        Msg::Codex(told) => crate::core::app::cli::codex_hooks::told(app, cmds, told),
        Msg::FoldersListed { parent, names } => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Folders { parent, names })),
        Msg::ChipOpened { session, ticket, label, opened } => crate::core::app::chip_keys::chip_msg(app, cmds, session, crate::core::chat_input::window::Msg::Opened { ticket, label, opened }),
        Msg::RecapInput { auto, input } => crate::core::work::recap_input(app, cmds, auto, input.map(|input| *input)),
        Msg::DiskSeen(seen) => crate::core::app::files::disk_seen(app, cmds, *seen),
        Msg::StructureLoaded(now) => crate::core::app::files::structure_loaded(app, cmds, *now),
        Msg::FilesMarked { ticket, marks } => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Marked { ticket, marks })),
        // A6b draft: the answers of the large documents go to their owners (A6W-26).
        Msg::Large(msg) => crate::core::app::write_large::answer(app, cmds, msg),
        Msg::TreeScanned(answer) => {
            super::tree::tree(app, cmds, crate::core::app::TreeMsg::Scanned { answer, now: app.now.instant });
        }
        Msg::FileDone { op, result } => crate::core::app::files_apply::file_done(app, cmds, op, result),
        Msg::ConfigSet { setting, failure } => config_set(app, setting, failure),
        Msg::KeysWritten { word, result } => crate::core::app::rekey::keys_written(app, word, result),
        Msg::StateLoaded(saved) => crate::core::app::new::state_loaded(app, cmds, saved),
        Msg::BoardStirred { alive } => crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Board(crate::core::board_link::Msg::Stirred(alive))),
        Msg::Board(news) => crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Board(crate::core::board_link::Msg::News(*news))),
        Msg::TipsLoaded(wanted) => crate::core::app::tips::tips_msg(app, cmds, crate::core::tips::Msg::Loaded(wanted)),
        Msg::FontsSeen { missing, works, current } => crate::core::app::fonts::fonts_seen(app, &missing, works, current),
        Msg::FontSet { family, name, result } => crate::core::app::fonts::font_set(app, cmds, family, &name, result),
        other => return Some(other),
    }
    None
}

/// What the services of the runtime tell: the find worker, the terminals, the light model,
/// the scanner of the processes, the check for a newer zendo.
fn on_service(app: &mut App, cmds: &mut Commands, msg: Msg) -> Option<Msg> {
    match msg {
        Msg::Found(out) => crate::core::app::find::find_list::found(app, cmds, out),
        Msg::FindMeta(metas) => crate::core::app::find::find_list::find_meta_read(app, cmds, metas),
        Msg::FindPreview { ticket, note, kept } => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(crate::core::app::FindMsg::PreviewRead { ticket, note: note.map(|note| *note), kept })),
        // CMD-11: the message names no commit and no key; the top line has the button.
        Msg::UpdateFound(found) => crate::core::app::upgrade::version_msg(app, cmds, crate::core::version::Msg::Found(found)),
        Msg::SyncLabel(label) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Sync(label))),
        Msg::MusicOutput(open) => crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Output(open)),
        Msg::Procs { me, procs, exist } => crate::core::app::background::on_procs(app, cmds, me, &procs, &exist),
        Msg::StopRefused { pgid, label } => {
            crate::core::app::background::background_msg(app, cmds, crate::core::background::Msg::Refused { pgid, label });
        }
        Msg::Terms(news) => {
            crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::News(news)));
            crate::core::app::cli::cli_tick(app, cmds);
        }
        Msg::Screens(snaps) => crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Screens(snaps))),
        Msg::TermFailed { n, error } => crate::core::app::cli::term_failed(app, cmds, n, &error),
        Msg::ApiFound { names, hints } => crate::core::app::new::api_found(app, cmds, names, hints),
        Msg::ApiChecked(api) => crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Api(api))),
        Msg::ApiAnswer { question, result } => crate::core::work::names::api_answer(app, cmds, question, result),
        Msg::Lsp(news) => crate::core::app::lsp::lsp_news(app, cmds, news),
        other => return Some(other),
    }
    None
}

/// The text of a read, to what it was read for. The runtime answers the read of the head of the
/// delta with `BaseRead`; a plain text of it is the head with no word about its base (WORK-15).
fn was_read(app: &mut App, cmds: &mut Commands, why: Why, text: Option<String>) {
    match why {
        Why::Peek(other, ticket) => crate::core::app::version::peeked(app, cmds, other, ticket, text),
        Why::Tab(path) => crate::core::app::note_tabs::tab_read(app, cmds, &path, text.is_some()),
        Why::Step { place, line, output, ticket } => crate::core::app::steps::step_read(app, cmds, (place, line, output, ticket), text.is_some()),
        Why::DeltaHead(rel, ticket) => crate::core::work::head_read(app, cmds, (rel, ticket), crate::docs::tree::base::AtBase { text, said: Default::default() }),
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
        crate::core::app::info::flash(app, format!("{name} is not saved: {error}"));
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
            Some(error) => return crate::core::app::info::flash(app, format!("{}: not saved: {error}", setting.key())),
            None => return,
        },
    };
    match failure {
        None => crate::core::app::info::flash(app, word),
        Some(error) => crate::core::app::info::flash(app, format!("{word}; not saved: {error}")),
    }
}
