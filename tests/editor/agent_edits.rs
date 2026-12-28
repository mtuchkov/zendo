//! Seam 2 of the flows between the subsystems: the mock agent changes a file that is open in write
//! mode with text that is not saved. The change goes the way of the program: the turn of the
//! agent, its tool call, the reload of the documents, and the merge of the editor; the test writes
//! no file in place of the agent.
use crate::common;
use crate::common::docs_mode;
use common::{ctrl, draw, key, repo, select_open_document, typ, until};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use zendo::core::app::query;
use zendo::core::app::{CHAT_KEY, Focus, Item, Mode, note_tabs};
use zendo::core::docs;
use zendo::core::shared::library_io;
use zendo::keys::KeyCode;
use zendo::runtime::Driver as App;
use zendo::setup::state::load as load_state;

const NOTE: &str = "docs/notes/2026-12-23-flow.md";
/// The name that the mock agent gives the note on "rename the note".
const RENAMED: &str = "docs/notes/2026-12-23-flow-renamed.md";
/// An older note: the newest other document after a delete or a rename of the open one.
const OTHER: &str = "docs/notes/2026-12-01-other.md";
/// The line that the mock agent puts after the last bullet of the note.
const AGENT_LINE: &str = "- WHEN the mock agent proposes a change";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![(NOTE, "# Flow\n\n- first\n\nThe paragraph.\n")]
}

fn text(a: &App) -> String {
    query::docs(a).edit_text()
}

fn disk(root: &Path) -> String {
    fs::read_to_string(root.join(NOTE)).unwrap()
}

/// A note open in a repository of its own, the chat with the tool `open document`; a change of
/// the mock agent waits until the test makes the file of the second value.
fn gated(name: &str) -> (PathBuf, PathBuf, App) {
    let root = repo(name, &files());
    let go = root.join("go");
    let mut cfg = common::config(&root);
    cfg.agent_env
        .vars
        .insert("ZENDO_MOCK_EDIT_UNTIL".into(), go.display().to_string());
    let mut a = App::new(cfg).unwrap();
    // The clock of the driver stands: no autosave writes the unsaved text while the agent works.
    a.freeze();
    a.open_file(root.join(NOTE));
    a.open_panel();
    select_open_document(&mut a);
    (root, go, a)
}

/// The user asks `question` from the chat about the open note, goes back to the note in write
/// mode and types ` unsaved` at the end of its last paragraph, which is not saved; then the agent
/// may change the note, and the turn ends.
async fn asks_and_types(a: &mut App, go: &Path, question: &str) {
    a.focus_on(Focus::Claude);
    typ(a, question);
    key(a, KeyCode::Enter);
    a.focus_on(Focus::Note);
    draw(a, 160, 40);
    key(a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(a)), Mode::Write);
    a.editor(docs::Msg::editor_cursor(4, 14));
    typ(a, " unsaved");
    assert_eq!(text(a), "# Flow\n\n- first\n\nThe paragraph. unsaved");
    fs::write(go, "").unwrap();
    until(a, "the end of the turn of the agent", |a| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy().is_none() && !t.items().is_empty())
    })
    .await;
}

// UNDO-13, WRITE-12, UNDO-12: a real edit of the agent in a note with unsaved text merges with no
// question; the save keeps both, and the undo of the edit of the agent asks first.
#[tokio::test]
async fn an_agent_edit_merges_with_unsaved_text_and_its_undo_asks() {
    let (root, go, mut a) = gated("flow-agent-merge");
    asks_and_types(&mut a, &go, "add a requirement").await;
    assert!(
        disk(&root).contains(AGENT_LINE) && !disk(&root).contains("unsaved"),
        "the mock agent wrote its line into the file without the unsaved text: {}",
        disk(&root)
    );
    until(&mut a, "the edit of the agent reaches the editor", |a| {
        text(a).contains(AGENT_LINE)
    })
    .await;
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write, "write mode");
    assert!(
        text(&a).ends_with("The paragraph. unsaved"),
        "the unsaved text stays: {}",
        text(&a)
    );
    let screen = draw(&mut a, 160, 40).join("\n");
    assert!(!screen.contains("two versions"), "no question: {screen}");
    a.save();
    let saved = disk(&root);
    assert!(
        saved.contains(AGENT_LINE) && saved.trim_end().ends_with("The paragraph. unsaved"),
        "the save keeps both: {saved}"
    );
    // The save of the user is the last operation; its undo comes first, then the change of the
    // agent, which asks.
    ctrl(&mut a, 'z');
    assert!(!text(&a).contains("unsaved"), "{}", text(&a));
    assert!(!query::docs(&a).asks_external());
    ctrl(&mut a, 'z');
    assert!(
        query::docs(&a).asks_external(),
        "the undo of the change of the agent asks"
    );
    assert!(text(&a).contains(AGENT_LINE), "nothing changes before");
    key(&mut a, KeyCode::Char('y'));
    assert!(!text(&a).contains(AGENT_LINE), "{}", text(&a));
    assert!(!disk(&root).contains(AGENT_LINE), "the file follows");
    let _ = fs::remove_dir_all(&root);
}

// UNDO-13, WRITE-12: the agent of the second agent session edits the note that the
// first session shows in write mode with unsaved text; the editor of the first session merges the
// edit with no question, and the save keeps both.
#[tokio::test]
async fn an_edit_of_another_session_merges_with_unsaved_text() {
    let (root, go, mut a) = gated("flow-agent-other-session");
    a.switch_session(1);
    select_open_document(&mut a);
    a.focus_on(Focus::Claude);
    typ(&mut a, "add a requirement");
    key(&mut a, KeyCode::Enter);
    a.switch_session(0);
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 40);
    key(&mut a, KeyCode::Char('i'));
    a.editor(docs::Msg::editor_cursor(4, 14));
    typ(&mut a, " unsaved");
    fs::write(&go, "").unwrap();
    until(
        &mut a,
        "the edit of the second session in the editor",
        |a| text(a).contains(AGENT_LINE),
    )
    .await;
    assert_eq!(query::state(&a).session, 0, "the first session shows");
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write, "write mode");
    assert!(
        text(&a).ends_with("The paragraph. unsaved"),
        "the unsaved text stays: {}",
        text(&a)
    );
    a.save();
    let saved = disk(&root);
    assert!(
        saved.contains(AGENT_LINE) && saved.trim_end().ends_with("The paragraph. unsaved"),
        "the save keeps both: {saved}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The names of the files of the notes folder, with their texts.
fn notes(root: &Path) -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = fs::read_dir(root.join("docs/notes"))
        .unwrap()
        .flatten()
        .map(|e| {
            let text = fs::read_to_string(e.path()).unwrap_or_default();
            (e.file_name().to_string_lossy().into_owned(), text)
        })
        .collect();
    all.sort();
    all
}

// UNDO-6, UNDO-13: the edit of the agent reaches write mode when its tool call ends, while the
// turn still runs: the end of the turn waits until the test makes the file `end`. A reload at the
// end of the turn alone does not pass this test.
#[tokio::test]
async fn the_edit_reaches_write_mode_before_the_turn_ends() {
    let root = repo("flow-agent-mid-turn", &files());
    let (go, end) = (root.join("go"), root.join("end"));
    let mut cfg = common::config(&root);
    for (var, file) in [
        ("ZENDO_MOCK_EDIT_UNTIL", &go),
        ("ZENDO_MOCK_END_UNTIL", &end),
    ] {
        cfg.agent_env
            .vars
            .insert(var.into(), file.display().to_string());
    }
    let mut a = App::new(cfg).unwrap();
    a.freeze();
    a.open_file(root.join(NOTE));
    a.open_panel();
    select_open_document(&mut a);
    a.focus_on(Focus::Claude);
    typ(&mut a, "add a requirement");
    key(&mut a, KeyCode::Enter);
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 40);
    key(&mut a, KeyCode::Char('i'));
    a.editor(docs::Msg::editor_cursor(4, 14));
    typ(&mut a, " unsaved");
    fs::write(&go, "").unwrap();
    until(&mut a, "the edit of the agent in write mode", |a| {
        text(a).contains(AGENT_LINE)
    })
    .await;
    assert!(
        query::agent(&a).threads()[CHAT_KEY].busy().is_some(),
        "the turn still runs"
    );
    assert!(text(&a).ends_with("The paragraph. unsaved"), "{}", text(&a));
    fs::write(&end, "").unwrap();
    until(&mut a, "the end of the turn", |a| {
        query::agent(a).threads()[CHAT_KEY].busy().is_none()
    })
    .await;
    let _ = fs::remove_dir_all(&root);
}

/// The load of the documents has the note `rel` no more, or has it (`there`).
async fn until_listed(a: &mut App, root: &Path, rel: &str, there: bool) {
    let path = root.join(rel);
    until(a, &format!("the documents list {rel}: {there}"), |a| {
        query::docs(a).titles().iter().any(|(p, _)| *p == path) == there
    })
    .await;
}

// FAIL-1, UNDO-13, TOOLS-16: the agent deletes the note open in write mode with unsaved text; the
// note stays the open document of the note pane, the editor keeps the text, and the end of write
// mode writes it, so that no text of the user is lost.
#[tokio::test]
async fn an_agent_delete_keeps_the_unsaved_text() {
    let (root, go, mut a) = gated("flow-agent-delete");
    fs::write(root.join(OTHER), "# Other\n").unwrap();
    asks_and_types(&mut a, &go, "delete the note").await;
    assert!(!root.join(NOTE).exists(), "the mock agent deleted the note");
    until_listed(&mut a, &root, NOTE, false).await;
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write, "write mode");
    assert_eq!(text(&a), "# Flow\n\n- first\n\nThe paragraph. unsaved");
    assert_eq!(
        query::docs(&a).library_view().current,
        query::docs(&a).edit_path(),
        "the open document is the one of write mode, not the other note"
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(docs_mode(query::docs(&a)), Mode::Read);
    assert_eq!(
        notes(&root),
        [
            ("2026-12-01-other.md".to_string(), "# Other\n".to_string()),
            (
                "2026-12-23-flow.md".to_string(),
                "# Flow\n\n- first\n\nThe paragraph. unsaved\n".to_string()
            )
        ],
        "the text of the user is in the file"
    );
    let _ = fs::remove_dir_all(&root);
}

// FAIL-1, FAIL-3, TOOLS-5, TOOLS-16, FILES-87: the agent renames the note open in write mode with
// unsaved text; write mode follows the rename: the renamed file is the open document, the tool
// `open document` stays selected, no tab keeps the old name, and the save writes the text into the
// renamed file and makes no second file. The rename is no move of zendo: no flash says that zendo
// renamed it, and the state keeps no move of zendo. The mock renames by a new file and a delete of
// the old one; a rename event of the file system is not tested here.
#[tokio::test]
async fn an_agent_rename_keeps_one_document() {
    let (root, go, mut a) = gated("flow-agent-rename");
    fs::write(root.join(OTHER), "# Other\n").unwrap();
    asks_and_types(&mut a, &go, "rename the note").await;
    let renamed = root.join(RENAMED);
    assert!(renamed.exists(), "the mock agent renamed the note");
    until_listed(&mut a, &root, RENAMED, true).await;
    assert_eq!(text(&a), "# Flow\n\n- first\n\nThe paragraph. unsaved");
    assert_eq!(
        query::docs(&a).edit_path(),
        Some(&renamed),
        "write mode follows"
    );
    assert_eq!(
        query::docs(&a).library_view().current,
        Some(&renamed),
        "the renamed file is the open document"
    );
    assert!(
        draw(&mut a, 160, 40)
            .iter()
            .any(|r| r.contains("[x] open document")),
        "the tool stays selected"
    );
    let tabs: Vec<String> = note_tabs::tabs_view(&a).map_or(Vec::new(), |t| t.paths);
    assert!(
        !tabs.is_empty() && !tabs.iter().any(|t| t == NOTE),
        "no tab of the old name: {tabs:?}"
    );
    let said = query::status(&a).view().said.unwrap_or_default();
    assert!(!said.contains("renamed"), "zendo did not rename it: {said}");
    a.save();
    a.quit();
    assert!(a.settle_quit(), "the quit");
    assert!(
        load_state(&root).moves.is_empty(),
        "no move that zendo made (FILES-87)"
    );
    assert_eq!(
        notes(&root),
        [
            ("2026-12-01-other.md".to_string(), "# Other\n".to_string()),
            (
                "2026-12-23-flow-renamed.md".to_string(),
                "# Flow\n\n- first\n\nThe paragraph. unsaved\n".to_string()
            )
        ],
        "one file, with the text of the user"
    );
    let _ = fs::remove_dir_all(&root);
}

// UNDO-4, TOOLS-16: the undo history of the note goes with an outside rename: the save from before
// the rename is undone under the new name, and after the quit no loglet has the old name.
#[tokio::test]
async fn an_agent_rename_takes_the_undo_history_along() {
    let (root, go, mut a) = gated("flow-agent-rename-undo");
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 40);
    key(&mut a, KeyCode::Char('i'));
    a.editor(docs::Msg::editor_cursor(4, 14));
    typ(&mut a, " X");
    a.save();
    a.focus_on(Focus::Claude);
    typ(&mut a, "rename the note");
    key(&mut a, KeyCode::Enter);
    a.focus_on(Focus::Note);
    fs::write(&go, "").unwrap();
    until_listed(&mut a, &root, RENAMED, true).await;
    assert_eq!(query::docs(&a).edit_path(), Some(&root.join(RENAMED)));
    ctrl(&mut a, 'z');
    assert_eq!(
        text(&a),
        "# Flow\n\n- first\n\nThe paragraph.",
        "the save is undone"
    );
    a.quit();
    assert!(a.settle_quit(), "the quit");
    let logs = fs::read_to_string(root.join(".zendo/db.log.json")).unwrap_or_default();
    assert!(
        logs.contains(RENAMED) && !logs.contains(&format!("\"{NOTE}\"")),
        "the loglet has the new name only: {logs}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// What a test waits for after it lets the rename of the mock agent go.
const RENAME_DONE: &str = "the mock agent renamed the note: the new file is there, the old is gone";

/// The rename of the mock agent is done, as the `mv` of an agent is one step. The mock writes the
/// new file first and deletes the old one after it; with the new file alone a look of zendo sees
/// two notes and no rename.
fn rename_done(root: &Path) -> bool {
    root.join(RENAMED).exists() && !root.join(NOTE).exists()
}

/// The mock agent got the question `question` about the open note and waits at its gate: the
/// tool call that reads the note is in the chat. Then the note is in write mode, with ` unsaved`
/// typed at the end of its last paragraph and not saved.
async fn at_the_gate(a: &mut App, question: &str) {
    a.focus_on(Focus::Claude);
    typ(a, question);
    key(a, KeyCode::Enter);
    // The question of the user is an item at once; the tool call that reads the note comes when
    // the mock agent has the question, and its reload is done before the change.
    until(a, "the mock agent reads the note", |a| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.items().iter().any(|i| matches!(i, Item::Tools { .. })))
    })
    .await;
    a.focus_on(Focus::Note);
    draw(a, 160, 40);
    key(a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(a)), Mode::Write);
    a.editor(docs::Msg::editor_cursor(4, 14));
    typ(a, " unsaved");
}

/// The test lets the change of the mock agent go and waits on the disk, not on the app, until
/// `done` holds: the core has heard nothing of the change yet.
async fn released(go: &Path, what: &str, done: impl Fn() -> bool) {
    fs::write(go, "").unwrap();
    common::waits::wait_for_async(what, || if done() { Ok(()) } else { Err(String::new()) }).await;
}

// SUB-3, UNDO-13, WRITE-12: a change that no tool call of the agent reports, such as a shell
// command of the agent or another program, reaches write mode by the watch of the disk: the look
// sees the notes changed, the documents load again, and the editor merges the change with the
// unsaved text with no question.
#[tokio::test]
async fn the_watch_brings_a_change_from_outside_into_unsaved_text() {
    let (root, _go, mut a) = gated("flow-agent-watch");
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 40);
    key(&mut a, KeyCode::Char('i'));
    a.editor(docs::Msg::editor_cursor(4, 14));
    typ(&mut a, " unsaved");
    fs::write(
        root.join(NOTE),
        "# Flow\n\n- first\n- theirs\n\nThe paragraph.\n",
    )
    .unwrap();
    a.look();
    until(&mut a, "the change in the editor", |a| {
        text(a).contains("- theirs")
    })
    .await;
    assert_eq!(
        text(&a),
        "# Flow\n\n- first\n- theirs\n\nThe paragraph. unsaved"
    );
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write, "write mode");
    let screen = draw(&mut a, 160, 40).join("\n");
    assert!(!screen.contains("two versions"), "no question: {screen}");
    let _ = fs::remove_dir_all(&root);
}

// UNDO-15, TOOLS-5, UNDO-13: back in the terminal, write mode looks at the file at once: a rename
// of the agent reaches write mode before the core hears of the tool call that did it, the editor
// keeps the unsaved text, and the tool `open document` follows the new name.
#[tokio::test]
async fn the_focus_brings_an_agent_rename_before_its_tool_call() {
    let (root, go, mut a) = gated("flow-agent-focus");
    fs::write(root.join(OTHER), "# Other\n").unwrap();
    at_the_gate(&mut a, "rename the note").await;
    let renamed = root.join(RENAMED);
    released(&go, RENAME_DONE, || rename_done(&root)).await;
    a.on_focus(false);
    a.on_focus(true);
    assert_eq!(
        query::docs(&a).edit_path(),
        Some(&renamed),
        "write mode follows the rename"
    );
    assert_eq!(text(&a), "# Flow\n\n- first\n\nThe paragraph. unsaved");
    assert!(
        draw(&mut a, 160, 40)
            .iter()
            .any(|r| r.contains("[x] open document")),
        "the tool stays selected"
    );
    let _ = fs::remove_dir_all(&root);
}

// WRITE-18, WRITE-19: an edit of the agent that meets the unsaved text, a line beside the line
// that the user changes, merges nothing: the file keeps the version of the agent, the text of
// zendo goes into `name~~`, and the question of the two versions shows.
#[tokio::test]
async fn an_agent_edit_that_meets_unsaved_text_keeps_both_and_asks() {
    let (root, go, mut a) = gated("flow-agent-meets");
    a.focus_on(Focus::Claude);
    typ(&mut a, "add a requirement");
    key(&mut a, KeyCode::Enter);
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 40);
    key(&mut a, KeyCode::Char('i'));
    a.editor(docs::Msg::editor_cursor(2, 7));
    typ(&mut a, " mine");
    assert_eq!(text(&a), "# Flow\n\n- first mine\n\nThe paragraph.");
    fs::write(&go, "").unwrap();
    let note = root.join(NOTE);
    until(&mut a, "the question of the two versions", |a| {
        query::docs(a).backup_holds(&note)
    })
    .await;
    assert!(disk(&root).contains(AGENT_LINE), "the file keeps the agent");
    let backup = fs::read_to_string(root.join(format!("{NOTE}~~"))).unwrap_or_default();
    assert!(
        backup.contains("- first mine") && !backup.contains(AGENT_LINE),
        "the backup has the text of zendo: {backup}"
    );
    let screen = draw(&mut a, 160, 40).join("\n");
    assert!(screen.contains("two versions"), "{screen}");
    let _ = fs::remove_dir_all(&root);
}

// TICKET-1, WRITE-10, FAIL-1, FILES-54: the agent deletes the note open in write mode with
// unsaved text, and the user switches to the agent session that shows another document before the
// core hears of the tool call: the switch saves the text of the user and ends write mode; the tool
// call and the end of the turn come late, and their loads change nothing that the user wrote.
// Back in the first session, the note shows the text of the user, which is in its file.
#[tokio::test]
async fn a_late_tool_call_after_a_switch_of_the_session_loses_no_text() {
    let (root, go, mut a) = gated("flow-agent-late");
    fs::write(root.join(OTHER), "# Other\n").unwrap();
    a.switch_session(1);
    a.open_file(root.join(OTHER));
    a.switch_session(0);
    a.open_file(root.join(NOTE));
    at_the_gate(&mut a, "delete the note").await;
    let note = root.join(NOTE);
    released(&go, "the mock agent deleted the note", || !note.exists()).await;
    a.switch_session(1);
    assert_eq!(docs_mode(query::docs(&a)), Mode::Read, "write mode ends");
    until(&mut a, "the end of the turn of the agent", |a| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy().is_none())
    })
    .await;
    a.switch_session(0);
    a.look();
    let mine = "# Flow\n\n- first\n\nThe paragraph. unsaved\n";
    assert_eq!(
        fs::read_to_string(&note).unwrap_or_default(),
        mine,
        "the text of the user is in the file"
    );
    let shown = draw(&mut a, 160, 40).join("\n");
    assert!(
        shown.contains("The paragraph. unsaved") && !shown.contains("two versions"),
        "{shown}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A markdown file longer than the windows of a large document hold (DOC-27).
const LARGE: &str = "docs/large.md";

// SUB-3, DOC-27: a change of a large document that shows, by the agent or another program, comes
// by the watch of the disk alone: the look sees the open document changed, and its view scans the
// file again and counts the new line.
#[tokio::test]
async fn a_large_document_scans_again_when_the_watch_sees_a_change() {
    let root = repo("flow-agent-large", &files());
    let line = "- a line of a long document, long enough for its bytes to count fast\n";
    let lines = (10 << 20) / line.len() + 100;
    fs::write(root.join(LARGE), line.repeat(lines)).unwrap();
    let mut a = App::new(common::config(&root)).unwrap();
    a.freeze();
    a.open_file(root.join(LARGE));
    draw(&mut a, 160, 40);
    until(
        &mut a,
        "the view counts the lines of the large document",
        |a| query::docs(a).large_lines().is_some(),
    )
    .await;
    let before = query::docs(&a).large_lines();
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(root.join(LARGE))
        .unwrap();
    file.write_all(b"- the line of the agent\n").unwrap();
    drop(file);
    a.look();
    until(&mut a, "the view counts the new line", |a| {
        query::docs(a).large_lines() == before.map(|n| n + 1)
    })
    .await;
    let _ = fs::remove_dir_all(&root);
}

// WRITE-11, UNDO-13: a change of the agent that no tool call reports, such as a command that
// changes a file in the background, reaches write mode at the end of the turn: no look of the disk
// and no focus brings it in this test, so the reload at the end of the turn alone does.
#[tokio::test]
async fn the_end_of_the_turn_brings_a_change_that_no_tool_call_reported() {
    let (root, go, mut a) = gated("flow-agent-quiet");
    at_the_gate(&mut a, "change the note quietly").await;
    released(&go, "the mock agent changed the note", || {
        disk(&root).contains(AGENT_LINE)
    })
    .await;
    until(&mut a, "the end of the turn of the agent", |a| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy().is_none())
    })
    .await;
    assert!(text(&a).contains(AGENT_LINE), "the change: {}", text(&a));
    assert!(text(&a).ends_with("The paragraph. unsaved"), "{}", text(&a));
    let _ = fs::remove_dir_all(&root);
}

// TICKET-1, TICKET-6: a load that the runtime holds back gives way to the load that the tool call
// of the agent asks for: when the held load answers late, with a newer file, its answer changes
// nothing; the next look brings the file.
#[tokio::test]
async fn a_held_load_that_answers_after_the_load_of_the_agent_changes_nothing() {
    use zendo::core::app::{Cmd, Msg};
    use zendo::core::docs::{self};
    let (root, go, mut a) = gated("flow-agent-held");
    fs::write(root.join(OTHER), "# Other\n").unwrap();
    at_the_gate(&mut a, "rename the note").await;
    let renamed = root.join(RENAMED);
    released(&go, RENAME_DONE, || rename_done(&root)).await;
    let at = a.now();
    let held = a.commands_of(Msg::Focus(true), at);
    assert!(
        held.iter().any(|c| matches!(
            c,
            Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
        )),
        "the focus asks for a load in write mode: {held:?}"
    );
    until(&mut a, "the tool call of the agent", |a| {
        query::docs(a).edit_path() == Some(&renamed)
    })
    .await;
    fs::write(&renamed, "# Flow\n\n- first\n- late\n\nThe paragraph.\n").unwrap();
    a.perform_now(held);
    assert!(
        !text(&a).contains("- late"),
        "the held load is old: {}",
        text(&a)
    );
    assert!(text(&a).ends_with("The paragraph. unsaved"), "{}", text(&a));
    a.look();
    until(&mut a, "the next look brings the file", |a| {
        text(a).contains("- late")
    })
    .await;
    let _ = fs::remove_dir_all(&root);
}
