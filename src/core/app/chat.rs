//! The chat: the agent, threads, questions, answers to proposals, attachments.
use super::{ALL_KEY, App, AtKey, Attachment, ChatMsg, Chip, Commands, Focus, KeyEvent, Mode, NEW_KEY, Outgoing, Pass, Path, PathBuf, Question, SESSIONS, TabMsg, Thread, chips, fresh, held};
use crate::core::{agent, board_link, docs, editor, picker, side_chats, transcript};
use crate::core::app::{ComposerMsg, ViewMsg, cli, cmd, events, field_keys, files, files_apply, find, float, forks, info, library, modes, side_chat, side_info, steps, terminal, undo, work};
use crate::core::app::chip_keys::tools;
use crate::core::terms_io;
use crate::keys::{ChatAct, Pane};
use crate::text::editor::DateKey;
use crate::text::zendo_dir;
use std::collections::BTreeMap;

/// The agent starts when it does not run: each call goes through `update`, also while it runs, and
/// the link drops the start then (ZENDO-2).
pub fn ensure_agent(app: &mut App, cmds: &mut Commands) {
    start_with(app, cmds, agent::Msg::start_agent);
}

/// The agent starts where no light model answers (NAMES-16).
pub(crate) fn ensure_agent_without_api(app: &mut App, cmds: &mut Commands) {
    start_with(app, cmds, agent::Msg::start_agent_without_api);
}

/// The agent starts for a title (FLOAT-18, FLOAT-19, NAMES-16).
pub(crate) fn ensure_agent_for_titles(app: &mut App, cmds: &mut Commands) {
    start_with(app, cmds, agent::Msg::start_agent_for_titles);
}

type StartMsg = fn(String, BTreeMap<String, String>, PathBuf, PathBuf) -> agent::Msg;

fn start_with(app: &mut App, cmds: &mut Commands, start: StartMsg) {
    if app.cfg.offline {
        return;
    }
    let log = zendo_dir::dir(&app.cfg.root).join("agent.log");
    events::agent_msg(app, cmds, start(app.cfg.agent.clone(), app.cfg.agent_env.vars.clone(), app.cfg.root.clone(), log));
}

pub fn open_panel(app: &mut App, cmds: &mut Commands) {
    if app.cfg.offline {
        return info::say_offline(app);
    }
    ensure_agent(app, cmds);
    if app.docs.writer().mode() != Mode::Write { files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Mode(Mode::Read))) }
    if app.docs.writer().float().is_none() { modes::picker_msg(app, cmds, picker::Msg::Close) } // the chat takes the screen (PANES-15)
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Show));
    // The float keeps the keys, and the screen behind its focus (FLOAT-3, FLOAT-10).
    if app.docs.writer().float().is_none() {
        app.focus = Focus::Claude;
        events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Focus(false)));
    }
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::ToEnd));
    open_session(app, cmds);
}

/// F6 to F10, alt-] and alt-[: the chat goes to agent session `n`, after the last one the first. The
/// chat opens on it.
pub fn switch_session(app: &mut App, cmds: &mut Commands, n: usize) {
    // The place in the document of the session that the user leaves (FILES-54).
    find::track_recent(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::Terms(terms_io::Msg::Pane(None)));
    app.state.session = n % SESSIONS;
    steps::drop_step_read(app, cmds);
    // The checkout of the session and its last document can be new or gone: the look tells,
    // and the screen follows the session with its answer (`disk_seen`).
    library::follow_at_look(app, cmds);
    files::look_now(app, cmds);
    save_drafts(app, cmds);
    // The tree lists the checkout of the session at once, as the model knows it (FILES-32).
    if app.state.tree {
        info::scan_tree(app, cmds);
    }
    events::agent_msg(app, cmds, agent::Msg::input(side_info::input_slot(app), ComposerMsg::ClosePicks));
    open_panel(app, cmds);
    let f = app.keys.hint(Pane::Global, &format!("session_{}", app.state.session), "");
    info::flash(app, format!("agent session {}{}", app.state.session + 1, if f.is_empty() { f } else { format!(" · {f}") }));
}

/// Open the session of the chat before the first question: the last session shows its
/// messages, and the agent sends its slash commands.
pub(crate) fn open_session(app: &mut App, cmds: &mut Commands) {
    // A side chat gets its session from a fork at its first question (ASIDE-1).
    let key = side_info::thread_key(app);
    events::agent_msg(app, cmds, agent::Msg::Transcript(transcript::Msg::Open(key)));
}

/// Ask in the one chat thread. `scope` is what the question is about: a file key, the new
/// note, or all notes.
pub fn ask(app: &mut App, cmds: &mut Commands, question: String, scope: String) {
    ask_question(app, cmds, Question { shown: question.clone(), text: question, ..Question::default() }, scope);
}

/// Ask about the file `doc`, where it is: not about the open document or its version in the
/// checkout of the session (SPEC-1).
pub(crate) fn ask_about(app: &mut App, cmds: &mut Commands, question: String, scope: String, doc: PathBuf) {
    ask_question(app, cmds, Question { shown: question.clone(), text: question, doc: Some(doc), with_doc: false }, scope);
}

/// A question as the transcript shows it and as it goes to the agent (CLAUDE-59, CLAUDE-62).
pub(crate) fn ask_question(app: &mut App, cmds: &mut Commands, q: Question, scope: String) {
    let (shown, question) = (q.shown.trim().to_string(), q.text.trim().to_string());
    // `/side`, `/btw` and `/fork` are commands of zendo: a tab of the second row (ASIDE-7, FORK-6).
    if side_chats::strip_side(&question).or(side_chats::strip_fork(&question)).is_some() {
        return forks::open_tab(app, cmds, Question { shown, text: question, ..q }, scope);
    }
    // `/new` is a command of zendo: a new thread, then the text (HISTORY-8, ADR 0027). The
    // queue keeps the command as the user typed it; the new thread shows the text (CLAUDE-34).
    let text_of_new = fresh::strip_new(&question).map(str::to_string);
    let is_new = text_of_new.is_some();
    if !side_chat::may_start_thread(app, cmds, &Question { shown: shown.clone(), text: question.clone(), ..q.clone() }, &scope, is_new) {
        return;
    }
    let question = text_of_new.unwrap_or(question);
    if (question.is_empty() && !is_new) || cli::cli_blocks(app, cmds) {
        return;
    }
    if app.cfg.offline {
        return info::say_offline(app);
    }
    // The note that this action saves is a note that the question reads, also for a slash
    // command and a question about all notes (COMMAND-7, S72-12).
    let saved = (app.docs.writer().mode() == Mode::Write && app.docs.writer().editor().dirty).then(|| files::save(app, cmds));
    let saved = saved.and_then(|()| app.docs.writer().path().cloned());
    ensure_agent(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::Board(board_link::Msg::UserAsked));
    let key = info::key(app);
    // A slash command goes to the agent as the user typed it.
    let command = question.starts_with('/');
    let (text, (file, named)) = if command || question.is_empty() { (question.clone(), (None, None)) } else { prompt_text(app, cmds, &question, &scope, &key, is_new, (q.doc, q.with_doc)) };
    let mut attach = take_attach(app, cmds);
    if let Some(p) = &file {
        attach.push(Attachment::File(p.clone()));
    }
    // The question waits for the writes of the notes that it reads: the files that go with it,
    // and the note that its text names, also when the note does not go again (COMMAND-7, S72-9).
    let files = attach.iter().filter_map(|a| if let Attachment::File(p) = a { Some(p.clone()) } else { None });
    let mut reads: Vec<PathBuf> = named.into_iter().chain(files).chain(saved).collect();
    reads.sort();
    reads.dedup();
    let sent = file.as_ref().map(|p| info::rel(app, p));
    let out = Outgoing { question: shown, text, attach, reads, sent, command, n: 0, fresh: is_new };
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::ToEnd));
    events::agent_msg(app, cmds, agent::Msg::Transcript(transcript::Msg::Ask { key, out }));
}

/// Send a question to the agent now.
pub(crate) fn dispatch(app: &mut App, cmds: &mut Commands, key: String, out: Outgoing) {
    if out.fresh {
        return fresh::dispatch_fresh(app, cmds, key, out);
    }
    // The session that the repository kept before this question (CLAUDE-5, CLAUDE-40).
    let known = app.state.session(&app.cfg.threads_key(), &key);
    // The first question of a tab forks the session of its thread first (ASIDE-1, FORK-1).
    if side_chats::is_tab(&key) && known.is_none() && app.agent.threads().get(&key).is_none_or(|t| t.session.is_none()) {
        return side_chat::fork_side(app, cmds, key, out);
    }
    let out = Outgoing { text: side_chat::bounded(app, cmds, &key, out.text), ..out };
    send_now(app, cmds, key, out, known);
}

/// Send `out` to the agent in the thread `key` now, as it is: a message of the board takes no
/// boundary and no notice of a fork.
pub(crate) fn send_now(app: &mut App, cmds: &mut Commands, key: String, out: Outgoing, known: Option<String>) {
    events::agent_msg(app, cmds, agent::Msg::Transcript(transcript::Msg::Send { key, out, known }));
}

/// Put a file or an image into the chat input as a chip; it goes with the next prompt.
pub fn attach(app: &mut App, cmds: &mut Commands, a: Attachment) {
    let label = chips::file_label(a.path());
    attach_as(app, cmds, label, a);
}

/// Put an image from the clipboard into the chat input as the chip `Image #n`, with the lowest
/// number that no chip in the input has (CLAUDE-17).
pub fn attach_pasted_image(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    let free = |n: &usize| !info::composer(app).chips().iter().any(|c| c.label == format!("{}Image #{n}{}", chips::OPEN, chips::CLOSE));
    let n = (1..).find(free).expect("a free number");
    attach_as(app, cmds, format!("Image #{n}"), Attachment::Image(path.clone()));
    work::name_image(app, cmds, path);
}

/// Text pasted into the chat: the chat input asks the runtime whether it is dropped files, and
/// the input that comes before its answer waits.
pub(crate) fn paste_into_chat(app: &mut App, cmds: &mut Commands, text: String) {
    app.held.update(held::Ask::Hold(app.now.instant));
    events::agent_msg(app, cmds, agent::Msg::Chat(ChatMsg::Pasted(text)));
}

/// The answer to a paste into the chat: the text or its files go into the input, the edits
/// become one step of the history, and the input that waited for the answer plays (TEXT-18).
pub(crate) fn dropped(app: &mut App, cmds: &mut Commands, text: &str, files: Option<Vec<PathBuf>>) {
    pasted_into_chat(app, cmds, text, files);
    undo::commit_edits(app, cmds);
    if matches!(app.held.update(held::Ask::Answered), held::Told::Play) {
        held::play_held(app, cmds);
    }
}

/// The text of a paste into the chat, with the files that it names: dropped files become
/// chips, a long text is a chip (CLAUDE-42), the rest is text.
pub(crate) fn pasted_into_chat(app: &mut App, cmds: &mut Commands, s: &str, files: Option<Vec<PathBuf>>) {
    match files {
        Some(paths) => paths.into_iter().for_each(|p| attach(app, cmds, Attachment::of(p))),
        None if chips::paste_is_chip(s) => {
            input(app, cmds, ComposerMsg::PasteChip(s.to_string()));
        }
        // The marks in a pasted text are text, not chips (CLAUDE-61).
        None => drop(input(app, cmds, ComposerMsg::TypeStr(chips::escape_marks(s)))),
    }
}

/// A paste, before the commit of the changes of the editors (`undo.rs`).
pub(super) fn paste_in(app: &mut App, cmds: &mut Commands, s: String) {
    if app.agent.hold().is_some() {
        return;
    }
    app.tab_run.update(TabMsg::End);
    // The active panel takes it (OVERLAY-2); the float before a session behind it (FLOAT-14).
    use super::overlays::{Overlay, Panel};
    let float = match super::overlays::active(app) {
        // PROFILE-16: the float with the notes off takes no text.
        Panel::Overlay(Overlay::Float) if float::notes_off(app) => return,
        Panel::Overlay(Overlay::Float) => true,
        Panel::Overlay(_) | Panel::Pane(_) if field_keys::paste_into_field(app, cmds, &s) => return,
        Panel::Overlay(_) => return,
        Panel::Pane(_) => false,
    };
    if let Some(n) = app.agent.cli().view().or_else(|| terminal::pane_terminal(app, Pass::Front)).filter(|_| !float) {
        cli::paste_cli(app, cmds, n, &s);
    } else if !float && app.agent.view().shown() && app.focus == Focus::Claude {
        paste_into_chat(app, cmds, s);
    } else if app.docs.writer().mode() == Mode::Write {
        files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::TypeStr(s.to_string())));
        files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Touch));
    }
}

/// `c` and `[ chat ]`: open the chat, or close it when it is open.
pub fn toggle_chat(app: &mut App, cmds: &mut Commands) {
    if app.agent.view().shown() {
        steps::drop_step_read(app, cmds);
        events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Hide));
        events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Unpin));
        if app.focus == Focus::Claude {
            app.focus = Focus::Note;
        }
    } else {
        open_panel(app, cmds);
    }
}

/// Send the chat input: the chips in it bring their text as context.
pub(crate) fn send_input(app: &mut App, cmds: &mut Commands) {
    let absent = app.docs.library_view().absent.clone();
    // The choice of the open document in this input goes with the question, also to a side chat or
    // a fork (TOOLS-3).
    let with_doc = tools::chosen(app);
    let Some(q) = input(app, cmds, ComposerMsg::TakeQuestion(absent)).into_iter().find_map(|o| if let agent::Out::Chat(agent::InputOut::Question(v)) = o { Some(Question { with_doc, ..v }) } else { None }) else { return };
    if !app.agent.link_view().images && info::composer(app).sends_image() {
        info::flash(app, format!("{} takes no images here: they go as file links", info::agent_label(app)));
    }
    let scope = info::scope(app, Pass::Front);
    ask_question(app, cmds, q, scope);
    save_drafts(app, cmds);
}

/// The chat inputs of the sessions go to the state with the rest of it (CLAUDE-45).
pub(crate) fn save_drafts(app: &mut App, cmds: &mut Commands) {
    app.state.drafts = app.agent.chat().drafts();
    cmd::save_state(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::Chat(ChatMsg::Saved));
}

fn attach_as(app: &mut App, cmds: &mut Commands, label: String, a: Attachment) {
    let label = super::chat::label_of(super::chat::input(app, cmds, ComposerMsg::AddChip { base: label, context: None, attach: Some(a), at_end: false }));
    info::flash(app, format!("attached {}", label.trim_matches([chips::OPEN, chips::CLOSE])));
}

/// A message of the chat input of the active agent session; its outs come back to the caller.
pub(crate) fn input(app: &mut App, cmds: &mut Commands, msg: ComposerMsg) -> Vec<agent::Out> {
    let session = side_info::input_slot(app);
    input_of(app, cmds, session, msg)
}

/// A message of the chat input of agent session `session`; its outs come back to the caller. The
/// agent group lifts the list of the files for the suggestions, which the runtime gives, as its
/// command (COMP-6).
pub(crate) fn input_of(app: &mut App, cmds: &mut Commands, session: usize, msg: ComposerMsg) -> Vec<agent::Out> {
    events::agent_update(app, cmds, agent::Msg::input(session, msg))
}

/// The label that a chip got, from the outs of the chat input.
pub(crate) fn label_of(outs: Vec<agent::Out>) -> String {
    outs.into_iter().find_map(|o| if let agent::Out::Chat(agent::InputOut::Label(l)) = o { Some(l) } else { None }).unwrap_or_default()
}

// The outs of the chat input that the other modules of the root wait for: only this module reads
// them, each as the plain value that its caller needs.

/// What a key did in the file suggestions of the active input; `take`: the key of the next pane.
pub(crate) fn at_key(app: &mut App, cmds: &mut Commands, key: KeyEvent, act: Option<ChatAct>, take: bool) -> AtKey {
    input(app, cmds, ComposerMsg::KeyAt { key, act, take }).into_iter().find_map(|o| if let agent::Out::Chat(agent::InputOut::At(v)) = o { Some(v) } else { None }).unwrap_or(AtKey::Unused)
}

/// Whether the slash commands of the active input took the key; `take`: the key of the next pane.
pub(crate) fn slash_key(app: &mut App, cmds: &mut Commands, key: KeyEvent, act: Option<ChatAct>, take: bool) -> bool {
    input(app, cmds, ComposerMsg::KeySlash { key, act, take }).iter().any(|o| matches!(o, agent::Out::Chat(agent::InputOut::Slash)))
}

/// Whether the date selector of the active input took the key (TEXT-16, TEXT-17).
pub(crate) fn date_key(app: &mut App, cmds: &mut Commands, key: DateKey) -> bool {
    input(app, cmds, ComposerMsg::Date(key)).iter().any(|o| matches!(o, agent::Out::Chat(agent::InputOut::Took)))
}

/// The selected text of the active input, copied, and cut with `cut` (PANES-37).
pub(crate) fn selected(app: &mut App, cmds: &mut Commands, cut: bool) -> Option<String> {
    input(app, cmds, ComposerMsg::Selected { cut }).into_iter().find_map(|o| if let agent::Out::Chat(agent::InputOut::Copied(t)) = o { Some(t) } else { None })
}

/// The next pick of `n` in the active input.
pub(crate) fn next_pick(app: &mut App, cmds: &mut Commands, n: usize) -> usize {
    input(app, cmds, ComposerMsg::NextPick(n)).into_iter().find_map(|o| if let agent::Out::Chat(agent::InputOut::Pick(v)) = o { Some(v) } else { None }).unwrap_or(0)
}

/// The text that leaves the active input.
pub(crate) fn take_text(app: &mut App, cmds: &mut Commands) -> String {
    input(app, cmds, ComposerMsg::TakeText).into_iter().find_map(|o| if let agent::Out::Chat(agent::InputOut::Text(v)) = o { Some(v) } else { None }).unwrap_or_default()
}

/// The context of the next question, which leaves the active input.
pub(crate) fn take_context(app: &mut App, cmds: &mut Commands) -> Option<String> {
    input(app, cmds, ComposerMsg::TakeContext).into_iter().find_map(|o| if let agent::Out::Chat(agent::InputOut::Context(v)) = o { Some(v) } else { None }).flatten()
}

/// The files and images that leave the active input.
pub(crate) fn take_attach(app: &mut App, cmds: &mut Commands) -> Vec<Attachment> {
    input(app, cmds, ComposerMsg::TakeAttach).into_iter().find_map(|o| if let agent::Out::Chat(agent::InputOut::Attach(v)) = o { Some(v) } else { None }).unwrap_or_default()
}

/// The message for Claude Code and its chips, which leave the input of slot `slot`.
pub(crate) fn take_message(app: &mut App, cmds: &mut Commands, slot: usize) -> Option<(String, Vec<Chip>)> {
    input_of(app, cmds, slot, ComposerMsg::TakeMessage).into_iter().find_map(|o| if let agent::Out::Chat(agent::InputOut::Message(q, chips)) = o { Some((q, chips)) } else { None })
}

#[path = "chat_prompt.rs"]
mod prompt;
use prompt::prompt_text;

/// `a` in the tree: the file goes to the chat as an attachment; the focus stays in the tree.
pub(crate) fn attach_tree_file(app: &mut App, cmds: &mut Commands, rel: Option<PathBuf>) {
    let Some(rel) = rel else {
        return info::flash(app, "select a file first");
    };
    attach(app, cmds, Attachment::of(app.cfg.root.join(rel)));
    let back = app.focus;
    open_panel(app, cmds);
    if app.agent.view().shown() {
        app.focus = back;
    }
}

#[cfg(test)]
#[path = "chat_tests.rs"]
mod tests;
