//! The chat: the agent, threads, questions, answers to proposals, attachments.
use super::*;

pub fn ensure_agent(app: &mut App, cmds: &mut Commands) {
    if app.agent.link().running() || app.cfg.offline {
        return;
    }
    let log = state::dir(&app.cfg.root).join("agent.log");
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Start { command: app.cfg.agent.clone(), env: app.cfg.agent_env.vars.clone(), root: app.cfg.root.clone(), log, now: app.now.instant }));
}

pub fn open_panel(app: &mut App, cmds: &mut Commands) {
    if app.cfg.offline {
        return crate::core::app::info::say_offline(app);
    }
    ensure_agent(app, cmds);
    if app.docs.writer().mode() != Mode::Write { crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read))) }
    if app.docs.writer().float().is_none() { crate::core::app::modes::picker_msg(app, cmds, crate::core::picker::Msg::Close) } // the chat takes the screen (PANES-15)
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Show));
    // The float keeps the keys, and the screen behind its focus (FLOAT-3, FLOAT-10).
    if app.docs.writer().float().is_none() {
        app.focus = Focus::Claude;
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Focus(false)));
    }
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::ToEnd));
    open_session(app, cmds);
}

/// F6 to F10, alt-] and alt-[: the chat goes to agent session `n`, after the last one the first. The
/// chat opens on it.
pub fn switch_session(app: &mut App, cmds: &mut Commands, n: usize) {
    // The place in the document of the session that the user leaves (FILES-54).
    crate::core::app::find::track_recent(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Pane(None)));
    app.state.session = n % SESSIONS;
    crate::core::app::steps::drop_step_read(app, cmds);
    // The checkout of the session and its last document can be new or gone: the look tells,
    // and the screen follows the session with its answer (`disk_seen`).
    super::tree::tree(app, cmds, crate::core::app::TreeMsg::FollowAtLook);
    crate::core::app::files::look_now(app, cmds);
    save_drafts(app, cmds);
    // The tree lists the checkout of the session at once, as the model knows it (FILES-32).
    if app.state.tree {
        crate::core::app::info::scan_tree(app, cmds);
    }
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: app.state.session, msg: crate::core::app::ComposerMsg::ClosePicks });
    open_panel(app, cmds);
    let f = app.keys.hint(crate::keys::Pane::Global, &format!("session_{}", app.state.session), "");
    crate::core::app::info::flash(app, format!("agent session {}{}", app.state.session + 1, if f.is_empty() { f } else { format!(" · {f}") }));
}

/// Open the session of the chat before the first question: the last session shows its
/// messages, and the agent sends its slash commands.
pub(crate) fn open_session(app: &mut App, cmds: &mut Commands) {
    let key = crate::core::app::info::key(app);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Open(key)));
}

/// Ask in the one chat thread. `scope` is what the question is about: a file key, the new
/// note, or all notes.
pub fn ask(app: &mut App, cmds: &mut Commands, question: String, scope: String) {
    ask_question(app, cmds, Question { shown: question.clone(), text: question, doc: None }, scope);
}

/// Ask about the file `doc`, where it is: not about the open document or its version in the
/// checkout of the session (SPEC-1).
pub(crate) fn ask_about(app: &mut App, cmds: &mut Commands, question: String, scope: String, doc: PathBuf) {
    ask_question(app, cmds, Question { shown: question.clone(), text: question, doc: Some(doc) }, scope);
}

/// A question as the transcript shows it and as it goes to the agent (CLAUDE-59, CLAUDE-62).
fn ask_question(app: &mut App, cmds: &mut Commands, q: Question, scope: String) {
    let (shown, question) = (q.shown.trim().to_string(), q.text.trim().to_string());
    // `/new` is a command of zendo: a new thread, then the text (HISTORY-8, ADR 0027). The
    // queue keeps the command as the user typed it; the new thread shows the text (CLAUDE-34).
    let text_of_new = fresh::strip_new(&question).map(str::to_string);
    let is_new = text_of_new.is_some();
    let question = text_of_new.unwrap_or(question);
    if (question.is_empty() && !is_new) || crate::core::app::cli::cli_blocks(app, cmds) {
        return;
    }
    if app.cfg.offline {
        return crate::core::app::info::say_offline(app);
    }
    // The note that this action saves is a note that the question reads, also for a slash
    // command and a question about all notes (COMMAND-7, S72-12).
    let saved = (app.docs.writer().mode() == Mode::Write && app.docs.writer().editor().dirty).then(|| crate::core::app::files::save(app, cmds));
    let saved = saved.and_then(|()| app.docs.writer().path().cloned());
    ensure_agent(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Board(crate::core::board_link::Msg::UserAsked));
    let key = crate::core::app::info::key(app);
    // A slash command goes to the agent as the user typed it.
    let command = question.starts_with('/');
    let (text, (file, named)) = if command || question.is_empty() { (question.clone(), (None, None)) } else { prompt_text(app, cmds, &question, &scope, &key, is_new, q.doc) };
    let mut attach = input(app, cmds, crate::core::app::ComposerMsg::TakeAttach).into_iter().find_map(|o| if let crate::core::app::ComposerOut::Attach(v) = o { Some(v) } else { None }).unwrap_or_default();
    if let Some(p) = &file {
        attach.push(Attachment::File(p.clone()));
    }
    // The question waits for the writes of the notes that it reads: the files that go with it,
    // and the note that its text names, also when the note does not go again (COMMAND-7, S72-9).
    let files = attach.iter().filter_map(|a| if let Attachment::File(p) = a { Some(p.clone()) } else { None });
    let mut reads: Vec<PathBuf> = named.into_iter().chain(files).chain(saved).collect();
    reads.sort();
    reads.dedup();
    let sent = file.as_ref().map(|p| crate::core::app::info::rel(app, p));
    let out = Outgoing { question: shown, text, attach, reads, sent, command, n: 0, fresh: is_new };
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::ToEnd));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Ask { key, out }));
}

/// Send a question to the agent now.
pub(crate) fn dispatch(app: &mut App, cmds: &mut Commands, key: String, out: Outgoing) {
    if out.fresh {
        return crate::core::app::fresh::dispatch_fresh(app, cmds, key, out);
    }
    // The session that the repository kept before this question (CLAUDE-5, CLAUDE-40).
    let known = app.state.session(&app.cfg.threads_key(), &key);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Send { key, out, known, now: app.now.instant }));
}

/// Put a file or an image into the chat input as a chip; it goes with the next prompt.
pub fn attach(app: &mut App, cmds: &mut Commands, a: Attachment) {
    let label = chips::file_label(a.path());
    attach_as(app, cmds, label, a);
}

/// Put an image from the clipboard into the chat input as the chip `Image #n`, with the lowest
/// number that no chip in the input has (CLAUDE-17).
pub fn attach_pasted_image(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    let free = |n: &usize| !crate::core::app::info::composer(app).chips().iter().any(|c| c.label == format!("{}Image #{n}{}", chips::OPEN, chips::CLOSE));
    let n = (1..).find(free).expect("a free number");
    attach_as(app, cmds, format!("Image #{n}"), Attachment::Image(path.clone()));
    crate::core::work::name_image(app, cmds, path);
}

/// Text pasted into the chat: the runtime tells whether it is dropped files, and the input
/// that comes before its answer waits.
pub(crate) fn paste_into_chat(app: &mut App, cmds: &mut Commands, text: String) {
    app.held.update(held::Ask::Hold(app.now.instant));
    cmds.push(Cmd::DroppedFiles { text });
}

/// The text of a paste into the chat, with the files that it names: dropped files become
/// chips, a long text is a chip (CLAUDE-42), the rest is text.
pub(crate) fn pasted_into_chat(app: &mut App, cmds: &mut Commands, s: &str, files: Option<Vec<PathBuf>>) {
    match files {
        Some(paths) => paths.into_iter().for_each(|p| attach(app, cmds, Attachment::of(p))),
        None if chips::paste_is_chip(s) => {
            input(app, cmds, crate::core::app::ComposerMsg::PasteChip(s.to_string()));
        }
        // The marks in a pasted text are text, not chips (CLAUDE-61).
        None => drop(input(app, cmds, crate::core::app::ComposerMsg::TypeStr(chips::escape_marks(s)))),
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
        Panel::Overlay(Overlay::Float) if crate::core::app::float::notes_off(app) => return,
        Panel::Overlay(Overlay::Float) => true,
        Panel::Overlay(_) | Panel::Pane(_) if crate::core::app::field_keys::paste_into_field(app, cmds, &s) => return,
        Panel::Overlay(_) => return,
        Panel::Pane(_) => false,
    };
    if let Some(n) = app.agent.cli().view().or_else(|| crate::core::app::terminal::pane_terminal(app, Pass::Front)).filter(|_| !float) {
        crate::core::app::cli::paste_cli(app, cmds, n, &s);
    } else if !float && app.agent.view().shown() && app.focus == Focus::Claude {
        paste_into_chat(app, cmds, s);
    } else if app.docs.writer().mode() == Mode::Write {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::TypeStr(s.to_string())));
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Touch(app.now.instant)));
    }
}

/// `c` and `[ chat ]`: open the chat, or close it when it is open.
pub fn toggle_chat(app: &mut App, cmds: &mut Commands) {
    if app.agent.view().shown() {
        crate::core::app::steps::drop_step_read(app, cmds);
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Hide));
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Unpin));
        if app.focus == Focus::Claude {
            app.focus = Focus::Note;
        }
    } else {
        open_panel(app, cmds);
    }
}

/// Send the chat input: the chips in it bring their text as context.
pub(crate) fn send_input(app: &mut App, cmds: &mut Commands) {
    let absent = app.docs.files().absent().clone();
    let Some(q) = input(app, cmds, crate::core::app::ComposerMsg::TakeQuestion(absent)).into_iter().find_map(|o| if let crate::core::app::ComposerOut::Question(v) = o { Some(v) } else { None }) else { return };
    if !app.agent.link().images() && crate::core::app::info::composer(app).sends_image() {
        crate::core::app::info::flash(app, format!("{} takes no images here: they go as file links", crate::core::app::info::agent_label(app)));
    }
    let scope = crate::core::app::info::scope(app, Pass::Front);
    ask_question(app, cmds, q, scope);
    save_drafts(app, cmds);
}

/// The chat inputs of the sessions go to the state with the rest of it (CLAUDE-45).
pub(crate) fn save_drafts(app: &mut App, cmds: &mut Commands) {
    app.state.drafts = app.agent.chat().drafts();
    crate::core::app::cmd::save_state(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Chat(ChatMsg::Saved));
}

/// The text of a question with its context, and the file to attach: the file on screen when
/// it did not go with one of the last ATTACH_EVERY questions. `fresh`: for a new thread (`/new`).
/// `doc`: the file that the question is about, in place of the file on screen. A question in
/// the queue goes to the thread as the questions before it leave it (HISTORY-10).
fn prompt_text(app: &mut App, cmds: &mut Commands, question: &str, scope: &str, key: &str, fresh: bool, doc: Option<PathBuf>) -> (String, (Option<PathBuf>, Option<PathBuf>)) {
    let mut text = String::new();
    if fresh || !app.agent.threads().get(key).is_some_and(Thread::primed_for_next) {
        text.push_str(app.docs.files().prompt_text());
        text.push_str("\n\n");
    }
    let mut file = (None, None);
    if let Some(p) = doc {
        file = (file_lines(app, &p, key, fresh, &mut text), Some(p));
    } else if scope == ALL_KEY {
        text.push_str(&format!("Notes folder: {}\nSearch across all notes in that folder.\n", app.cfg.notes_dir.display()));
    } else if crate::core::app::chip_keys::doc_line(app, Pass::Front) == Some(false) {
        // The user unselected the open document: nothing of it goes (CLAUDE-55).
    } else if app.docs.files().open_missing() {
        // No version of the document in this session: no note file (FILES-40).
    } else if let Some(p) = app.docs.files().current().map(|p| crate::core::app::version::session_path(app, p)).filter(|_| scope != NEW_KEY) {
        file = (file_lines(app, &p, key, fresh, &mut text), Some(p));
        if app.docs.writer().mode() == Mode::Write
            && let Some(line) = app.docs.writer().editor().lines.get(app.docs.writer().editor().row).filter(|l| !l.trim().is_empty()) {
                text.push_str(&format!("Current line: {line}\n"));
            }
    } else {
        text.push_str(&format!("The note is not saved yet. Its text:\n{}\n", app.docs.writer().editor().text()));
    }
    if let Some(c) = input(app, cmds, crate::core::app::ComposerMsg::TakeContext).into_iter().find_map(|o| if let crate::core::app::ComposerOut::Context(v) = o { Some(v) } else { None }).flatten() {
        text.push_str(&c);
        text.push('\n');
    }
    if let Some(n) = (0..SESSIONS).find(|n| session_key(*n) == key) {
        text.push_str(&crate::core::app::board::board_posts_context(app, n));
    }
    text.push_str(&format!("Question: {question}"));
    (text, file)
}

/// The lines of a question for the file `p`: its rules, when the file did not go with one of
/// the last questions, and its path. The file to attach, when it has to go.
fn file_lines(app: &App, p: &Path, key: &str, fresh: bool, text: &mut String) -> Option<PathBuf> {
    let rel = crate::core::app::info::rel(app, p);
    let goes = fresh || !app.agent.threads().get(key).is_some_and(|t| t.sent_lately_for_next(&rel));
    if goes {
        text.push_str(&rules_for(app, p));
    }
    text.push_str(&format!("Note file: {}\n", p.display()));
    goes.then(|| p.to_path_buf())
}

/// The rules of project-structure.toml for a file: project rules first, then each folder.
fn rules_for(app: &App, p: &Path) -> String {
    let Some(st) = app.docs.files().structure() else { return String::new() };
    let rules = st.rules_for(app.docs.files().store().rel(p));
    if rules.is_empty() { rules } else { rules + "\n" }
}

fn attach_as(app: &mut App, cmds: &mut Commands, label: String, a: Attachment) {
    let label = super::chat::label_of(super::chat::input(app, cmds, crate::core::app::ComposerMsg::AddChip { base: label, context: None, attach: Some(a), at_end: false }));
    crate::core::app::info::flash(app, format!("attached {}", label.trim_matches([chips::OPEN, chips::CLOSE])));
}

/// A message of the chat input of the active agent session; its outs come back to the caller.
pub(crate) fn input(app: &mut App, cmds: &mut Commands, msg: crate::core::app::ComposerMsg) -> Vec<crate::core::app::ComposerOut> {
    let session = app.state.session;
    input_of(app, cmds, session, msg)
}

/// A message of the chat input of agent session `session`; its outs come back to the caller, but
/// the list of the files for the suggestions, which the runtime gives.
pub(crate) fn input_of(app: &mut App, cmds: &mut Commands, session: usize, msg: crate::core::app::ComposerMsg) -> Vec<crate::core::app::ComposerOut> {
    let outs = crate::core::app::events::agent_update(app, cmds, crate::core::agent::Msg::Input { session, msg });
    let mine: Vec<crate::core::app::ComposerOut> = outs.into_iter().filter_map(|o| if let crate::core::agent::Out::Input { out, .. } = o { Some(out) } else { None }).collect();
    if mine.iter().any(|o| matches!(o, crate::core::app::ComposerOut::ListFiles)) {
        cmds.push(Cmd::ListFiles { root: app.cfg.root.clone(), session });
    }
    mine
}

/// The label that a chip got, from the outs of the chat input.
pub(crate) fn label_of(outs: Vec<crate::core::app::ComposerOut>) -> String {
    outs.into_iter().find_map(|o| if let crate::core::app::ComposerOut::Label(l) = o { Some(l) } else { None }).unwrap_or_default()
}
