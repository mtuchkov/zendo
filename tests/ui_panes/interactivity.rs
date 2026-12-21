//! What the user can do on the steps of a turn (docs/zendo/interactivity.md): open a step, open
//! its file, add its result to the question; and the output of a command (docs/zendo/activity.md).
use crate::common;
use crate::common::session_key;
use common::{app, ask_slow, draw, key, repo};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;
use zendo::core::app::query;
use zendo::core::app::{Focus, Task, ToolUse, ViewMsg, fit, info, new, overlays, step};
use zendo::core::docs::{EditorPlain, LibraryPlain, PlainMsg, WorkPlain};
use zendo::core::pointer as core_pointer;
use zendo::core::shared::FileRequest;
use zendo::core::shared::agent::{Event, ToolInfo, ToolState};
use zendo::core::terms_io;
use zendo::core::tree as core_tree;

use zendo::core::shared::settings::Settings;
use zendo::core::shared::tree as docs_tree;
use zendo::core::{agent, app as core_app, editor, transcript};
use zendo::runtime;
use zendo::runtime::{Driver as App, clock};

fn chat(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/a.md", "# A\n\none\n\ntwo\n\nthree\n")]);
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    ask_slow(&mut a);
    (root, a)
}

fn tool(id: &str, title: &str, kind: &str, state: ToolState, info: ToolInfo) -> Event {
    Event::Tool {
        key: session_key(0),
        id: id.into(),
        title: title.into(),
        kind: kind.into(),
        state,
        info,
    }
}

fn screen(a: &mut App) -> String {
    draw(a, 400, 50).join("\n")
}

/// Put the transcript cursor on the row that holds `text`.
fn cursor_on(a: &mut App, text: &str) -> usize {
    screen(a);
    let row = query::agent(a)
        .view()
        .rows(query::agent(a).threads())
        .texts()
        .iter()
        .position(|r| r.contains(text))
        .expect("the row is on screen");
    a.agent_msg(agent::Msg::View(ViewMsg::Focus(true)));
    a.agent_msg(agent::Msg::View(ViewMsg::Place { row, col: 0 }));
    row
}

// INTER-2: `o` on a step opens it with its output, and `o` again closes it.
#[tokio::test]
async fn a_step_opens_and_closes() {
    let (root, mut a) = chat("inter-open");
    let out = vec![
        "line one".to_string(),
        "line two".into(),
        "line three".into(),
    ];
    a.on_agent(tool(
        "g1",
        "grep three",
        "search",
        ToolState::Done,
        ToolInfo {
            output: out,
            ..Default::default()
        },
    ));
    a.on_agent(tool(
        "r1",
        "Read docs/a.md",
        "read",
        ToolState::Done,
        ToolInfo::default(),
    ));
    cursor_on(&mut a, "search · read");
    key(&mut a, KeyCode::Char('o'));
    let s = screen(&mut a);
    assert!(
        s.contains("▾ grep three") && s.contains("│ line one") && s.contains("│ line three"),
        "{s}"
    );
    cursor_on(&mut a, "▾ grep three");
    key(&mut a, KeyCode::Char('o'));
    let s = screen(&mut a);
    assert!(
        !s.contains("line one") && !s.contains("▾ grep three"),
        "{s}"
    );
    let _ = fs::remove_dir_all(&root);
}

// ACT-6: a command shows no output until its step is open, then its last three lines, and its
// exit code after it ends. PANES-51, PANES-54: the cursor in the transcript freezes its rows; `End`
// takes the end of the command in.
#[tokio::test]
async fn a_command_shows_its_output_and_exit_code() {
    let (root, mut a) = chat("act-command");
    let run = ToolInfo {
        input: Some("make test".into()),
        ..Default::default()
    };
    a.on_agent(tool("b1", "make test", "execute", ToolState::Running, run));
    assert!(
        !screen(&mut a).contains("│ $ make test"),
        "no output while closed"
    );
    cursor_on(&mut a, "shell");
    key(&mut a, KeyCode::Char('o'));
    assert!(screen(&mut a).contains("│ $ make test"));
    let out: Vec<String> = (1..=5).map(|n| format!("out {n}")).collect();
    a.on_agent(tool(
        "b1",
        "",
        "",
        ToolState::Failed,
        ToolInfo {
            output: out,
            exit: Some(1),
            ..Default::default()
        },
    ));
    let s = screen(&mut a);
    assert!(
        !s.contains("exit 1") && s.contains("new row"),
        "the frozen rows wait for `End`: {s}"
    );
    key(&mut a, KeyCode::End);
    let s = screen(&mut a);
    assert!(s.contains("▾ make test · exit 1"), "{s}");
    assert!(
        s.contains("│ out 3") && s.contains("│ out 5") && !s.contains("out 2"),
        "the last three lines: {s}"
    );
    let _ = fs::remove_dir_all(&root);
}

// INTER-9: a click on the file of a step opens the file at its line in the note pane.
#[tokio::test]
async fn a_click_on_the_file_of_a_step_opens_it() {
    let (root, mut a) = chat("inter-file");
    let info = ToolInfo {
        place: Some("docs/a.md".into()),
        line: Some(5),
        ..Default::default()
    };
    a.on_agent(tool("r1", "Read docs/a.md", "read", ToolState::Done, info));
    click_the_file(&mut a);
    assert_eq!(
        query::docs(&a)
            .library_view()
            .current
            .map(|p| p.ends_with("docs/a.md")),
        Some(true),
        "the file opened"
    );
    assert_eq!(
        query::docs(&a).writer().reader().row(),
        fit::shown(&a, editor::Pass::Front).rows[4],
        "at the row of its line 5"
    );
    let _ = fs::remove_dir_all(&root);
}

/// Open the step of `docs/a.md` and click its file.
fn click_the_file(a: &mut App) {
    cursor_on(a, "read ·");
    key(a, KeyCode::Char('o'));
    let rows = draw(a, 400, 50);
    let y = rows
        .iter()
        .position(|r| r.contains('▾') && r.contains("docs/a.md"))
        .unwrap();
    let x = rows[y][..rows[y].find("docs/a.md").unwrap()]
        .chars()
        .count()
        + 2;
    let (x, y) = (x as u16, y as u16);
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    });
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    });
}

/// The chat with the done step `Read docs/a.md` at `line`, with `output`, after a click on its file.
fn click_a_step_at(name: &str, line: u32, output: &[&str]) -> (PathBuf, App) {
    click_a_titled_step_at(
        name,
        "Read docs/a.md",
        line,
        output.iter().map(|l| l.to_string()).collect(),
    )
}

/// The chat with the done step `title` of `docs/a.md` at `line`, with `output`, after a click on
/// its file.
fn click_a_titled_step_at(
    name: &str,
    title: &str,
    line: u32,
    output: Vec<String>,
) -> (PathBuf, App) {
    let info = ToolInfo {
        place: Some("docs/a.md".into()),
        line: Some(line),
        output,
        ..Default::default()
    };
    let used = ToolUse {
        id: "r1".into(),
        title: title.into(),
        kind: "read".into(),
        state: ToolState::Done,
        info: info.clone(),
        ..Default::default()
    };
    let (root, mut a) = chat(name);
    // No event of the agent makes a step with no title: the step comes as an item.
    let item = core_app::Item::Tools {
        uses: vec![used],
        started: Instant::now(),
        took: None,
    };
    match title {
        "" => a.transcript(transcript::Msg::Item {
            key: session_key(0),
            item,
        }),
        _ => a.on_agent(tool("r1", title, "read", ToolState::Done, info)),
    }
    click_the_file(&mut a);
    assert_eq!(
        query::docs(&a)
            .library_view()
            .current
            .map(|p| p.ends_with("docs/a.md")),
        Some(true),
        "the file opened"
    );
    (root, a)
}

/// The label of the chip window, when it is open.
fn window_label(a: &App) -> Option<String> {
    info::composer(a).view().map(|v| v.label.clone())
}

/// The lines of the chip window, when it is open.
fn window_lines(a: &App) -> Option<Vec<String>> {
    info::composer(a)
        .view()
        .map(|v| v.lines.iter().map(|(l, _)| l.clone()).collect())
}

// INTER-15, CLAUDE-49, CLAUDE-51: a click on a step past the end of its file opens the file at its
// last line, says so once, and shows the output that the step kept in the chip window over the
// file; `esc` closes the window, and the file stays.
#[tokio::test]
async fn a_step_past_the_end_shows_its_output_in_the_chip_window() {
    let (root, mut a) = click_a_step_at("inter-past-end", 40, &["kept one", "kept two"]);
    let last = *fit::shown(&a, editor::Pass::Front)
        .rows
        .last()
        .expect("rows");
    assert_eq!(
        query::docs(&a).writer().reader().row(),
        last,
        "at the row of the last line"
    );
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert_eq!(flash, "the file has no line 40 anymore: ¯\\_(ツ)_/¯");
    assert_eq!(
        window_lines(&a),
        Some(vec!["kept one".to_string(), "kept two".into()]),
        "the output of the step"
    );
    assert_eq!(
        window_label(&a).as_deref(),
        Some("↩ Read docs/a.md · 2 lines"),
        "the title of the step and the lines of its output (W2R-5, W2R-7)"
    );
    let s = screen(&mut a);
    assert!(
        s.contains("kept one") && s.contains("Read docs/a.md"),
        "the window shows with the title of the step: {s}"
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(window_lines(&a), None, "esc closes the window");
    assert_eq!(
        query::docs(&a)
            .library_view()
            .current
            .map(|p| p.ends_with("docs/a.md")),
        Some(true),
        "the file stays"
    );
    let _ = fs::remove_dir_all(&root);
}

// INTER-15 (W2R-5, W2R-7): the window of a step with no title is named by the file of the step,
// with the lines of its output; a long title stays whole.
#[tokio::test]
async fn the_window_of_a_step_names_its_file_or_its_title() {
    let (root, a) =
        click_a_titled_step_at("inter-past-end-untitled", "", 40, vec!["kept one".into()]);
    assert_eq!(window_label(&a).as_deref(), Some("↩ docs/a.md · 1 line"));
    let _ = fs::remove_dir_all(&root);
    let (root, a) = click_a_titled_step_at(
        "inter-past-end-long-title",
        "Read docs/a.md and more",
        40,
        vec!["kept one".into(), "kept two".into(), "kept three".into()],
    );
    assert_eq!(
        window_label(&a).as_deref(),
        Some("↩ Read docs/a.md and more · 3 lines")
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-50, INTER-15 (W2R-2): `end` in the window of a step with more than 65,535 lines of output
// shows its last line.
#[tokio::test]
async fn the_end_of_a_long_output_shows_in_the_window() {
    let output: Vec<String> = (0..70_000).map(|i| format!("kept {i}")).collect();
    let (root, mut a) = click_a_titled_step_at("inter-past-end-long", "Read docs/a.md", 40, output);
    assert!(
        !screen(&mut a).contains("kept 69999"),
        "the window starts at the top"
    );
    key(&mut a, KeyCode::End);
    assert!(screen(&mut a).contains("kept 69999"), "the last line shows");
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-50, INTER-15 (W2R-9): the keys reach each row of an output of one long line: `end`
// shows its end, and a page moves by the rows that the window shows, so no row is skipped.
#[tokio::test]
async fn the_keys_reach_each_row_of_a_long_line() {
    let words: Vec<String> = (0..20_000).map(|i| format!("w{i:05}")).collect();
    let (root, mut a) = click_a_titled_step_at(
        "inter-past-end-one-line",
        "Read docs/a.md",
        40,
        vec![words.join(" ")],
    );
    assert!(
        !screen(&mut a).contains("w19999"),
        "the window starts at the top"
    );
    key(&mut a, KeyCode::End);
    assert!(
        screen(&mut a).contains("w19999"),
        "the end of the line shows"
    );
    key(&mut a, KeyCode::Home);
    let s = screen(&mut a);
    let first = words.iter().filter(|w| s.contains(w.as_str())).count();
    key(&mut a, KeyCode::PageDown);
    let s = screen(&mut a);
    let last_before = words[first - 1].as_str();
    let next = words[first].as_str();
    assert!(
        s.contains(next) && !s.contains(last_before),
        "the page starts with the row after the last one that showed: {next}"
    );
    let _ = fs::remove_dir_all(&root);
}

// INTER-15, CLAUDE-49 (W2R-10): a long title is cut with `…` so that the count of the lines shows,
// and the tabs and line breaks of a title show as spaces.
#[tokio::test]
async fn a_long_title_keeps_the_count_of_lines_in_sight() {
    let title = format!("Read\tdocs/a.md\n{}", "very long title ".repeat(30));
    let (root, mut a) = click_a_titled_step_at(
        "inter-past-end-cut-title",
        &title,
        40,
        vec!["kept one".into()],
    );
    let s = screen(&mut a);
    let top = s
        .lines()
        .find(|r| r.contains("[ esc close ]"))
        .expect("the top line of the window");
    assert!(
        top.contains("↩ Read docs/a.md very long") && top.contains("… · 1 line"),
        "{top}"
    );
    assert!(
        top.contains("… · 1 line ─ [ esc close ]"),
        "a cell between the label and the close button (W2R-14): {top}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The place of the scroll of the chip window: the line and the byte of its top row.
fn window_scroll(a: &App) -> (usize, usize) {
    info::composer(a)
        .view()
        .map(|v| (v.scroll, v.at))
        .expect("the window")
}

// CLAUDE-50 (W2R-14): the wheel over the chip window scrolls its text a row down and a row up,
// and the keys move by the rows of the width that the window has on the screen: a page down
// starts at the row after the last row that showed.
#[tokio::test]
async fn the_wheel_and_the_keys_move_by_the_rows_on_the_screen() {
    let (root, mut a) = click_a_titled_step_at(
        "inter-past-end-wheel",
        "Read docs/a.md",
        40,
        vec!["0123456789".repeat(5_000)],
    );
    screen(&mut a);
    let r = a.screen().chip_view_rect().expect("the window");
    let (width, height) = (usize::from(r.width - 4), usize::from(r.height - 2));
    let wheel = |a: &mut App, kind| {
        a.on_mouse(MouseEvent {
            kind,
            column: r.x + 2,
            row: r.y + 2,
            modifiers: KeyModifiers::NONE,
        })
    };
    (0..3).for_each(|_| wheel(&mut a, MouseEventKind::ScrollDown));
    assert_eq!(window_scroll(&a), (0, 3 * width));
    wheel(&mut a, MouseEventKind::ScrollUp);
    assert_eq!(window_scroll(&a), (0, 2 * width));
    key(&mut a, KeyCode::Home);
    key(&mut a, KeyCode::PageDown);
    assert_eq!(window_scroll(&a), (0, height * width), "{width} x {height}");
    let _ = fs::remove_dir_all(&root);
}

// INTER-9, INTER-15: a step at a line of its file opens no chip window, also with an output.
#[tokio::test]
async fn a_step_at_a_line_of_its_file_opens_no_window() {
    let (root, a) = click_a_step_at("inter-at-line", 5, &["kept one"]);
    assert_eq!(
        query::docs(&a).writer().reader().row(),
        fit::shown(&a, editor::Pass::Front).rows[4],
        "at the row of its line 5"
    );
    assert_eq!(window_lines(&a), None);
    let _ = fs::remove_dir_all(&root);
}

// INTER-15: a step past the end of its file that kept no output opens no chip window, and says
// that the file has no such line.
#[tokio::test]
async fn a_step_past_the_end_without_output_opens_no_window() {
    let (root, a) = click_a_step_at("inter-past-end-empty", 40, &[]);
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert_eq!(flash, "the file has no line 40 anymore: ¯\\_(ツ)_/¯");
    assert_eq!(window_lines(&a), None);
    let _ = fs::remove_dir_all(&root);
}

// INTER-10: `a` on a step adds its result to the question as a chip.
#[tokio::test]
async fn a_step_goes_to_the_question() {
    let (root, mut a) = chat("inter-chip");
    let info = ToolInfo {
        input: Some("cargo test".into()),
        output: vec!["test result: ok".into()],
        exit: Some(0),
        ..Default::default()
    };
    a.on_agent(tool("b1", "cargo test", "execute", ToolState::Done, info));
    cursor_on(&mut a, "shell ·");
    key(&mut a, KeyCode::Char('o'));
    cursor_on(&mut a, "▾ cargo test");
    key(&mut a, KeyCode::Char('a'));
    let ctx = info::composer(&a)
        .chips()
        .iter()
        .filter_map(|c| c.context.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        ctx.contains("cargo test")
            && ctx.contains("Exit code: 0")
            && ctx.contains("> test result: ok"),
        "{ctx}"
    );
    let _ = fs::remove_dir_all(&root);
}

// INTER-10 (W2R-4): `a` on a step with a long output puts the last 200 lines of the output into
// the question, as before ACT-16.
#[tokio::test]
async fn a_step_with_a_long_output_gives_its_last_200_lines_to_the_question() {
    let (root, mut a) = chat("inter-chip-long");
    let output = (0..300).map(|i| format!("out {i}")).collect();
    a.on_agent(tool(
        "b1",
        "cargo test",
        "execute",
        ToolState::Done,
        ToolInfo {
            input: Some("cargo test".into()),
            output,
            ..Default::default()
        },
    ));
    cursor_on(&mut a, "shell ·");
    key(&mut a, KeyCode::Char('o'));
    cursor_on(&mut a, "▾ cargo test");
    key(&mut a, KeyCode::Char('a'));
    let ctx = info::composer(&a)
        .chips()
        .iter()
        .filter_map(|c| c.context.clone())
        .collect::<Vec<_>>()
        .join("\n");
    let outs: Vec<&str> = ctx.lines().filter(|l| l.starts_with("> ")).collect();
    assert_eq!(
        (outs.len(), outs.first().copied(), outs.last().copied()),
        (200, Some("> out 100"), Some("> out 299")),
        "{ctx}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A core with the files `docs/a.md` and `docs/b.md` in a repository of its own.
fn step_core(name: &str) -> (PathBuf, core_app::App) {
    let root = repo(name, &[("docs/a.md", "# A\n"), ("docs/b.md", "# B\n")]);
    let (core, _) = new::init(
        common::config(&root),
        &Settings::default(),
        core_app::Machine::default(),
        clock::now(),
        runtime::app_identity(),
        false,
    );
    (root, core)
}

/// A click on the file `place` of a step: the commands of the click.
fn click_step_file(core: &mut core_app::App, place: &str) -> Vec<core_app::Cmd> {
    let click = transcript::Msg::OpenStepFile {
        place: place.into(),
        line: Some(1),
    };
    agent_step(core, agent::Msg::Transcript(click))
}

/// A message of the agent group to the core, at the time of the model: the commands of its step.
fn agent_step(core: &mut core_app::App, msg: agent::Msg) -> Vec<core_app::Cmd> {
    let at = query::now(core);
    step::update(core, core_app::Msg::agent(msg), at)
}

/// A message of a child of the docs group to the core, at the time of the model: the commands of
/// its step.
fn docs_step(core: &mut core_app::App, msg: PlainMsg) -> Vec<core_app::Cmd> {
    let at = query::now(core);
    step::update(core, core_app::Msg::docs(msg), at)
}

/// The read of the file of a step among `cmds`, with the field and the ticket of its task.
fn step_read_of(cmds: &[core_app::Cmd]) -> (core_app::Why, (Task, core_app::Ticket)) {
    use zendo::core::app::{Cmd, Why};
    cmds.iter()
        .find_map(|c| {
            if let Cmd::Read {
                why: why @ Why::Step { .. },
                ..
            } = c
            {
                Some((why.clone(), c.task().expect("a read with a ticket")))
            } else {
                None
            }
        })
        .expect("a read of the file")
}

/// The cancels among `cmds`, with their field and ticket.
fn cancels_of(cmds: &[core_app::Cmd]) -> Vec<(Task, core_app::Ticket)> {
    cmds.iter()
        .filter_map(|c| {
            if let core_app::Cmd::Safe(core_app::SafeCmd::Cancel(task, ticket)) = c {
                Some((*task, *ticket))
            } else {
                None
            }
        })
        .collect()
}

/// The answer of the read `why` comes: the file is there.
fn step_answer(core: &mut core_app::App, why: core_app::Why) -> Vec<core_app::Cmd> {
    step::update(
        core,
        core_app::Msg::WasRead {
            why,
            text: Some("# text\n".into()),
        },
        clock::now(),
    )
}

/// The document on the screen, or the one that opens.
fn shown_doc(core: &core_app::App) -> Option<PathBuf> {
    query::docs(core)
        .library_view()
        .opening
        .or(query::docs(core).library_view().current)
        .cloned()
}

// INTER-9, TICKET-1, TICKET-3, TICKET-6 (S81-74, A5R-1): two quick clicks on the files of two
// steps: the second click cancels the read of the first, by its ticket; the runtime gives no
// answer to a cancelled read, and the answer of the first comes all the same, last: the file of
// the latest click opens.
#[test]
fn the_latest_click_on_the_file_of_a_step_wins() {
    let (root, mut core) = step_core("inter-two-clicks");
    let (first, second) = (
        click_step_file(&mut core, "docs/a.md"),
        click_step_file(&mut core, "docs/b.md"),
    );
    let ((first_why, first_task), (second_why, second_task)) =
        (step_read_of(&first), step_read_of(&second));
    assert_eq!(
        cancels_of(&second),
        [first_task],
        "the second click cancels the read of the first: {second:?}"
    );
    // The runtime: a cancelled read gives no answer, and a late answer can still come.
    if !cancels_of(&second).contains(&second_task) {
        step_answer(&mut core, second_why);
    }
    step_answer(&mut core, first_why);
    assert_eq!(
        shown_doc(&core),
        Some(root.join("docs/b.md")),
        "the file of the latest click"
    );
    let _ = fs::remove_dir_all(&root);
}

// INTER-9, TICKET-1, TICKET-7 (A5R-3): the user opens another file before the file of a step
// click is read: the open cancels the read, and its late answer opens nothing.
#[test]
fn an_open_of_another_file_drops_the_click_on_the_file_of_a_step() {
    let (root, mut core) = step_core("inter-click-then-open");
    let (why, task) = step_read_of(&click_step_file(&mut core, "docs/a.md"));
    let request = FileRequest::OpenFile(root.join("docs/b.md"));
    let open = docs_step(&mut core, PlainMsg::Library(LibraryPlain::Request(request)));
    assert_eq!(
        cancels_of(&open),
        [task],
        "the open cancels the read of the click: {open:?}"
    );
    step_answer(&mut core, why);
    assert_eq!(
        shown_doc(&core),
        Some(root.join("docs/b.md")),
        "the file that the user opened last"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The user leaves the chat of a step click with the step `leave`, which gives its commands.
type Leave = fn(&mut core_app::App) -> Vec<core_app::Cmd>;

/// A key of the user to the core: the commands of its step.
fn core_key(core: &mut core_app::App, code: KeyCode) -> Vec<core_app::Cmd> {
    let key = KeyEvent::new(code, KeyModifiers::NONE);
    step::update(core, core_app::Msg::Key(key), clock::now())
}

// INTER-9, TICKET-1, TICKET-7 (A5R-3, A5R-10, A5R-20, A5R-30): the user switches the agent session,
// closes the chat with `c` or with `esc` in the chat or in the note pane, or starts a new note, in
// the note pane or in a float, before the file of a step click is read: the read is cancelled, and
// its late answer opens nothing.
#[test]
fn a_switch_of_the_session_or_a_close_of_the_chat_drops_the_click_on_the_file_of_a_step() {
    let switch: Leave = |core| agent_step(core, agent::Msg::Terms(terms_io::Msg::Session(1)));
    // `c` in the note pane closes the chat.
    let close: Leave = |core| {
        let at = query::now(core);
        let note = core_app::Msg::Mouse(core_pointer::Msg::Focus(Focus::Note));
        drop(step::update(core, note, at));
        core_key(core, KeyCode::Char('c'))
    };
    let esc_in_chat: Leave = |core| core_key(core, KeyCode::Esc);
    // A typed question keeps the chat at `esc`, and the keys go to the note pane.
    let esc_in_note: Leave = |core| {
        core_key(core, KeyCode::Char('x'));
        core_key(core, KeyCode::Esc);
        assert!(
            query::agent(core).view().shown() && query::focus(core) == Focus::Note,
            "the chat shows, the note pane has the keys"
        );
        core_key(core, KeyCode::Esc)
    };
    let write: Leave = |core| docs_step(core, PlainMsg::Editor(EditorPlain::WriteNew));
    // `alt-n` opens a float for a new note.
    let float: Leave = |core| {
        let key = KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT);
        let at = query::now(core);
        step::update(core, core_app::Msg::Key(key), at)
    };
    for (name, leave) in [
        ("switch", switch),
        ("close", close),
        ("esc-chat", esc_in_chat),
        ("esc-note", esc_in_note),
        ("write", write),
        ("float", float),
    ] {
        let (root, mut core) = step_core(&format!("inter-click-then-{name}"));
        agent_step(&mut core, agent::Msg::View(ViewMsg::Open));
        let (why, task) = step_read_of(&click_step_file(&mut core, "docs/a.md"));
        let left = leave(&mut core);
        assert_eq!(
            cancels_of(&left),
            [task],
            "{name}: the read of the click is cancelled: {left:?}"
        );
        assert!(
            !query::agent(&core).view().shown() || ["switch", "write", "float"].contains(&name),
            "{name}: the chat is closed"
        );
        let (before, mode) = (shown_doc(&core), query::docs(&core).writer().mode());
        step_answer(&mut core, why);
        assert_eq!(
            (shown_doc(&core), query::docs(&core).writer().mode()),
            (before, mode),
            "{name}: the late answer opens nothing"
        );
        let _ = fs::remove_dir_all(&root);
    }
}

/// A change of the view of a driver.
type Change = fn(&mut App);

/// The chat of a driver, and a click on the file `docs/a.md` of a step whose read waits until the
/// next step of the driver; the document on the screen before the click.
fn click_waits(name: &str) -> (PathBuf, App, Option<PathBuf>) {
    click_waits_after(name, |_| {})
}

/// As `click_waits`, with the change `before` of the view before the click.
fn click_waits_after(name: &str, before: Change) -> (PathBuf, App, Option<PathBuf>) {
    let (root, mut a) = chat(name);
    before(&mut a);
    let before = query::docs(&a)
        .library_view()
        .opening
        .or(query::docs(&a).library_view().current)
        .cloned();
    let place = "docs/a.md".into();
    a.send_waiting(core_app::Msg::agent(agent::Msg::Transcript(
        transcript::Msg::OpenStepFile {
            place,
            line: Some(1),
        },
    )));
    (root, a, before)
}

/// The document on the screen of a driver, or the one that opens.
fn driver_doc(a: &App) -> Option<PathBuf> {
    query::docs(a)
        .library_view()
        .opening
        .or(query::docs(a).library_view().current)
        .cloned()
}

// INTER-9, TICKET-1 (A5R-40): the user opens the theme picker after a click on the file of a step;
// the answer of the read comes after it: the file does not open, and the picker stays open.
#[tokio::test]
async fn the_theme_picker_after_a_click_on_the_file_of_a_step_stays() {
    // The focus is on the note before the click, so only the picker changes the view after it.
    let (root, mut a, before) =
        click_waits_after("inter-click-then-picker", |a| a.focus_on(Focus::Note));
    assert_eq!(
        query::focus(&a),
        Focus::Note,
        "the click keeps the focus on the note"
    );
    key(&mut a, KeyCode::Char('t'));
    assert!(query::picker(&a).open(), "the picker stays open");
    assert_eq!(driver_doc(&a), before, "the file of the step does not open");
    let _ = fs::remove_dir_all(&root);
}

// INTER-9, TICKET-1, FIND-12 (A5R-40): the user opens find after a click on the file of a step; the
// answer of the read comes after it: the file does not open under the find panel.
#[tokio::test]
async fn find_after_a_click_on_the_file_of_a_step_keeps_the_screen_under_it() {
    let (root, mut a, before) = click_waits("inter-click-then-find");
    a.open_find();
    assert!(
        query::overlays(&a).has(overlays::Overlay::Find),
        "find stays open"
    );
    assert_eq!(
        driver_doc(&a),
        before,
        "the file of the step does not open under find"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The tree opens, and the focus goes back to the chat.
fn open_tree_in_chat(a: &mut App) {
    a.toggle_tree();
    a.focus_on(Focus::Claude);
}

// INTER-9, TICKET-1 (A5R-40, A5R-50, A5R-60): the file of a step click opens only in the view of
// the click: any panel, overlay, side panel or pane that the user opens, closes or focuses before
// the answer of the read keeps the screen as it is. With no change, the same answer opens the file.
#[tokio::test]
async fn a_change_of_the_view_after_a_click_on_the_file_of_a_step_keeps_the_screen() {
    let changes: [(&str, Change, Change); 11] = [
        ("help", |_| {}, |a| key(a, KeyCode::F(1))),
        ("find", |_| {}, |a| a.open_find()),
        // The focus is on the note before the click, whose `t` opens the theme picker after it.
        (
            "picker",
            |a| a.focus_on(Focus::Note),
            |a| key(a, KeyCode::Char('t')),
        ),
        // The focus is on the note before the click, whose `o` opens the Notes view of the tree.
        (
            "notes",
            |a| a.focus_on(Focus::Note),
            |a| key(a, KeyCode::Char('o')),
        ),
        ("tree", |_| {}, |a| a.toggle_tree()),
        (
            "delta",
            |_| {},
            |a| a.docs_msg(PlainMsg::Work(WorkPlain::Toggle)),
        ),
        (
            "float",
            |_| {},
            |a| a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT)),
        ),
        ("focus", |_| {}, |a| a.focus_on(Focus::Note)),
        // The tree is open at the click, and the focus stays in the chat (A5R-50).
        ("tree view", open_tree_in_chat, |a| {
            a.tree(core_tree::Msg::ShowView(docs_tree::View::Text))
        }),
        // Only the tree flag of the side panels changes: the focus stays in the chat (A5R-60).
        ("tree close", open_tree_in_chat, |a| a.toggle_tree()),
        (
            "session view",
            |_| {},
            |a| a.agent_msg(agent::Msg::Terms(terms_io::Msg::View(Some(0)))),
        ),
    ];
    let opened: Vec<&str> = changes
        .into_iter()
        .filter(|(name, setup, change)| {
            let (root, mut a, before) =
                click_waits_after(&format!("inter-click-view-{name}"), *setup);
            change(&mut a);
            let opened = driver_doc(&a) != before;
            let _ = fs::remove_dir_all(&root);
            opened
        })
        .map(|(name, _, _)| name)
        .collect();
    assert!(
        opened.is_empty(),
        "the file of the step opened after: {opened:?}"
    );
    let (root, mut a, _) = click_waits("inter-click-view-none");
    a.tick();
    assert_eq!(
        driver_doc(&a),
        Some(root.join("docs/a.md")),
        "no change: the file opens"
    );
    let _ = fs::remove_dir_all(&root);
}
