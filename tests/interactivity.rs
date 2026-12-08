//! What the user can do on the steps of a turn (docs/zendo/interactivity.md): open a step, open
//! its file, add its result to the question; and the output of a command (docs/zendo/activity.md).

mod common;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::time::Instant;
use zendo::agent::{Event, ToolInfo, ToolState};
use zendo::core::app::{Focus, session_key};
use zendo::runtime::Driver as App;

fn chat(name: &str) -> (std::path::PathBuf, App) {
    let root = repo(name, &[("docs/a.md", "# A\n\none\n\ntwo\n\nthree\n")]);
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    ask_slow(&mut a);
    (root, a)
}

fn tool(id: &str, title: &str, kind: &str, state: ToolState, info: ToolInfo) -> Event {
    Event::Tool { key: session_key(0), id: id.into(), title: title.into(), kind: kind.into(), state, info }
}

fn screen(a: &mut App) -> String {
    draw(a, 400, 50).join("\n")
}

/// Put the transcript cursor on the row that holds `text`.
fn cursor_on(a: &mut App, text: &str) -> usize {
    screen(a);
    let row = a.agent.view().rows(a.agent.threads()).texts().iter().position(|r| r.contains(text)).expect("the row is on screen");
    a.agent_msg(zendo::core::agent::Msg::View(zendo::core::app::ViewMsg::Focus(true)));
    a.agent_msg(zendo::core::agent::Msg::View(zendo::core::app::ViewMsg::Place { row, col: 0 }));
    row
}

// INTER-2: `o` on a step opens it with its output, and `o` again closes it.
#[tokio::test]
async fn a_step_opens_and_closes() {
    let (root, mut a) = chat("inter-open");
    let out = vec!["line one".to_string(), "line two".into(), "line three".into()];
    a.on_agent(tool("g1", "grep three", "search", ToolState::Done, ToolInfo { output: out, ..Default::default() }));
    a.on_agent(tool("r1", "Read docs/a.md", "read", ToolState::Done, ToolInfo::default()));
    cursor_on(&mut a, "search · read");
    key(&mut a, KeyCode::Char('o'));
    let s = screen(&mut a);
    assert!(s.contains("▾ grep three") && s.contains("│ line one") && s.contains("│ line three"), "{s}");
    cursor_on(&mut a, "▾ grep three");
    key(&mut a, KeyCode::Char('o'));
    let s = screen(&mut a);
    assert!(!s.contains("line one") && !s.contains("▾ grep three"), "{s}");
    let _ = std::fs::remove_dir_all(&root);
}

// ACT-6: a command shows no output until its step is open, then its last three lines, and its
// exit code after it ends. PANES-51, PANES-54: the cursor in the transcript freezes its rows; `End`
// takes the end of the command in.
#[tokio::test]
async fn a_command_shows_its_output_and_exit_code() {
    let (root, mut a) = chat("act-command");
    let input = ToolInfo { input: Some("make test".into()), ..Default::default() };
    a.on_agent(tool("b1", "make test", "execute", ToolState::Running, input));
    assert!(!screen(&mut a).contains("│ $ make test"), "no output while closed");
    cursor_on(&mut a, "shell");
    key(&mut a, KeyCode::Char('o'));
    assert!(screen(&mut a).contains("│ $ make test"));
    let out: Vec<String> = (1..=5).map(|n| format!("out {n}")).collect();
    a.on_agent(tool("b1", "", "", ToolState::Failed, ToolInfo { output: out, exit: Some(1), ..Default::default() }));
    let s = screen(&mut a);
    assert!(!s.contains("exit 1") && s.contains("new row"), "the frozen rows wait for `End`: {s}");
    key(&mut a, KeyCode::End);
    let s = screen(&mut a);
    assert!(s.contains("▾ make test · exit 1"), "{s}");
    assert!(s.contains("│ out 3") && s.contains("│ out 5") && !s.contains("out 2"), "the last three lines: {s}");
    let _ = std::fs::remove_dir_all(&root);
}

// INTER-9: a click on the file of a step opens the file at its line in the note pane.
#[tokio::test]
async fn a_click_on_the_file_of_a_step_opens_it() {
    let (root, mut a) = chat("inter-file");
    let info = ToolInfo { place: Some("docs/a.md".into()), line: Some(5), ..Default::default() };
    a.on_agent(tool("r1", "Read docs/a.md", "read", ToolState::Done, info));
    click_the_file(&mut a);
    assert_eq!(a.docs.files().current().map(|p| p.ends_with("docs/a.md")), Some(true), "the file opened");
    assert_eq!(a.docs.writer().view().row(), zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).rows[4], "at the row of its line 5");
    let _ = std::fs::remove_dir_all(&root);
}

/// Open the step of `docs/a.md` and click its file.
fn click_the_file(a: &mut App) {
    cursor_on(a, "read ·");
    key(a, KeyCode::Char('o'));
    let rows = draw(a, 400, 50);
    let y = rows.iter().position(|r| r.contains('▾') && r.contains("docs/a.md")).unwrap();
    let x = rows[y][..rows[y].find("docs/a.md").unwrap()].chars().count() + 2;
    let (x, y) = (x as u16, y as u16);
    a.on_mouse(MouseEvent { kind: MouseEventKind::Down(MouseButton::Left), column: x, row: y, modifiers: KeyModifiers::NONE });
    a.on_mouse(MouseEvent { kind: MouseEventKind::Up(MouseButton::Left), column: x, row: y, modifiers: KeyModifiers::NONE });
}

/// The chat with the done step `Read docs/a.md` at `line`, with `output`, after a click on its file.
fn click_a_step_at(name: &str, line: u32, output: &[&str]) -> (std::path::PathBuf, App) {
    click_a_titled_step_at(name, "Read docs/a.md", line, output.iter().map(|l| l.to_string()).collect())
}

/// The chat with the done step `title` of `docs/a.md` at `line`, with `output`, after a click on
/// its file.
fn click_a_titled_step_at(name: &str, title: &str, line: u32, output: Vec<String>) -> (std::path::PathBuf, App) {
    let info = ToolInfo { place: Some("docs/a.md".into()), line: Some(line), output, ..Default::default() };
    let step = zendo::core::app::ToolUse { id: "r1".into(), title: title.into(), kind: "read".into(), state: ToolState::Done, info: info.clone(), ..Default::default() };
    let (root, mut a) = chat(name);
    // No event of the agent makes a step with no title: the step comes as an item.
    let item = zendo::core::app::Item::Tools { uses: vec![step], started: Instant::now(), took: None };
    match title {
        "" => a.transcript(zendo::core::transcript::Msg::Item { key: session_key(0), item, now: Instant::now() }),
        _ => a.on_agent(tool("r1", title, "read", ToolState::Done, info)),
    }
    click_the_file(&mut a);
    assert_eq!(a.docs.files().current().map(|p| p.ends_with("docs/a.md")), Some(true), "the file opened");
    (root, a)
}

/// The label of the chip window, when it is open.
fn window_label(a: &App) -> Option<String> {
    zendo::core::app::info::composer(a).view().map(|v| v.label.clone())
}

/// The lines of the chip window, when it is open.
fn window_lines(a: &App) -> Option<Vec<String>> {
    zendo::core::app::info::composer(a).view().map(|v| v.lines.iter().map(|(l, _)| l.clone()).collect())
}

// INTER-15, CLAUDE-49, CLAUDE-51: a click on a step past the end of its file opens the file at its
// last line, says so once, and shows the output that the step kept in the chip window over the
// file; `esc` closes the window, and the file stays.
#[tokio::test]
async fn a_step_past_the_end_shows_its_output_in_the_chip_window() {
    let (root, mut a) = click_a_step_at("inter-past-end", 40, &["kept one", "kept two"]);
    let last = *zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).rows.last().expect("rows");
    assert_eq!(a.docs.writer().view().row(), last, "at the row of the last line");
    let flash = a.status.flash().as_ref().map(|(text, _)| text.clone()).unwrap_or_default();
    assert_eq!(flash, "the file has no line 40 anymore: ¯\\_(ツ)_/¯");
    assert_eq!(window_lines(&a), Some(vec!["kept one".to_string(), "kept two".into()]), "the output of the step");
    assert_eq!(window_label(&a).as_deref(), Some("↩ Read docs/a.md · 2 lines"), "the title of the step and the lines of its output (W2R-5, W2R-7)");
    let s = screen(&mut a);
    assert!(s.contains("kept one") && s.contains("Read docs/a.md"), "the window shows with the title of the step: {s}");
    key(&mut a, KeyCode::Esc);
    assert_eq!(window_lines(&a), None, "esc closes the window");
    assert_eq!(a.docs.files().current().map(|p| p.ends_with("docs/a.md")), Some(true), "the file stays");
    let _ = std::fs::remove_dir_all(&root);
}

// INTER-15 (W2R-5, W2R-7): the window of a step with no title is named by the file of the step,
// with the lines of its output; a long title stays whole.
#[tokio::test]
async fn the_window_of_a_step_names_its_file_or_its_title() {
    let (root, a) = click_a_titled_step_at("inter-past-end-untitled", "", 40, vec!["kept one".into()]);
    assert_eq!(window_label(&a).as_deref(), Some("↩ docs/a.md · 1 line"));
    let _ = std::fs::remove_dir_all(&root);
    let (root, a) = click_a_titled_step_at("inter-past-end-long-title", "Read docs/a.md and more", 40, vec!["kept one".into(), "kept two".into(), "kept three".into()]);
    assert_eq!(window_label(&a).as_deref(), Some("↩ Read docs/a.md and more · 3 lines"));
    let _ = std::fs::remove_dir_all(&root);
}

// CLAUDE-50, INTER-15 (W2R-2): `end` in the window of a step with more than 65,535 lines of output
// shows its last line.
#[tokio::test]
async fn the_end_of_a_long_output_shows_in_the_window() {
    let output: Vec<String> = (0..70_000).map(|i| format!("kept {i}")).collect();
    let (root, mut a) = click_a_titled_step_at("inter-past-end-long", "Read docs/a.md", 40, output);
    assert!(!screen(&mut a).contains("kept 69999"), "the window starts at the top");
    key(&mut a, KeyCode::End);
    assert!(screen(&mut a).contains("kept 69999"), "the last line shows");
    let _ = std::fs::remove_dir_all(&root);
}

// CLAUDE-50, INTER-15 (W2R-9): the keys reach each row of an output of one long line: `end`
// shows its end, and a page moves by the rows that the window shows, so no row is skipped.
#[tokio::test]
async fn the_keys_reach_each_row_of_a_long_line() {
    let words: Vec<String> = (0..20_000).map(|i| format!("w{i:05}")).collect();
    let (root, mut a) = click_a_titled_step_at("inter-past-end-one-line", "Read docs/a.md", 40, vec![words.join(" ")]);
    assert!(!screen(&mut a).contains("w19999"), "the window starts at the top");
    key(&mut a, KeyCode::End);
    assert!(screen(&mut a).contains("w19999"), "the end of the line shows");
    key(&mut a, KeyCode::Home);
    let s = screen(&mut a);
    let first = words.iter().filter(|w| s.contains(w.as_str())).count();
    key(&mut a, KeyCode::PageDown);
    let s = screen(&mut a);
    let last_before = words[first - 1].as_str();
    let next = words[first].as_str();
    assert!(s.contains(next) && !s.contains(last_before), "the page starts with the row after the last one that showed: {next}");
    let _ = std::fs::remove_dir_all(&root);
}

// INTER-15, CLAUDE-49 (W2R-10): a long title is cut with `…` so that the count of the lines shows,
// and the tabs and line breaks of a title show as spaces.
#[tokio::test]
async fn a_long_title_keeps_the_count_of_lines_in_sight() {
    let title = format!("Read\tdocs/a.md\n{}", "very long title ".repeat(30));
    let (root, mut a) = click_a_titled_step_at("inter-past-end-cut-title", &title, 40, vec!["kept one".into()]);
    let s = screen(&mut a);
    let top = s.lines().find(|r| r.contains("[ esc close ]")).expect("the top line of the window");
    assert!(top.contains("↩ Read docs/a.md very long") && top.contains("… · 1 line"), "{top}");
    assert!(top.contains("… · 1 line ─ [ esc close ]"), "a cell between the label and the close button (W2R-14): {top}");
    let _ = std::fs::remove_dir_all(&root);
}

/// The place of the scroll of the chip window: the line and the byte of its top row.
fn window_scroll(a: &App) -> (usize, usize) {
    zendo::core::app::info::composer(a).view().map(|v| (v.scroll, v.at)).expect("the window")
}

// CLAUDE-50 (W2R-14): the wheel over the chip window scrolls its text a row down and a row up,
// and the keys move by the rows of the width that the window has on the screen: a page down
// starts at the row after the last row that showed.
#[tokio::test]
async fn the_wheel_and_the_keys_move_by_the_rows_on_the_screen() {
    let (root, mut a) = click_a_titled_step_at("inter-past-end-wheel", "Read docs/a.md", 40, vec!["0123456789".repeat(5_000)]);
    screen(&mut a);
    let r = a.screen().chip_view_rect().expect("the window");
    let (width, height) = (usize::from(r.width - 4), usize::from(r.height - 2));
    let wheel = |a: &mut App, kind| a.on_mouse(MouseEvent { kind, column: r.x + 2, row: r.y + 2, modifiers: KeyModifiers::NONE });
    (0..3).for_each(|_| wheel(&mut a, MouseEventKind::ScrollDown));
    assert_eq!(window_scroll(&a), (0, 3 * width));
    wheel(&mut a, MouseEventKind::ScrollUp);
    assert_eq!(window_scroll(&a), (0, 2 * width));
    key(&mut a, KeyCode::Home);
    key(&mut a, KeyCode::PageDown);
    assert_eq!(window_scroll(&a), (0, height * width), "{width} x {height}");
    let _ = std::fs::remove_dir_all(&root);
}

// INTER-9, INTER-15: a step at a line of its file opens no chip window, also with an output.
#[tokio::test]
async fn a_step_at_a_line_of_its_file_opens_no_window() {
    let (root, a) = click_a_step_at("inter-at-line", 5, &["kept one"]);
    assert_eq!(a.docs.writer().view().row(), zendo::core::app::fit::shown(&a, zendo::core::editor::Pass::Front).rows[4], "at the row of its line 5");
    assert_eq!(window_lines(&a), None);
    let _ = std::fs::remove_dir_all(&root);
}

// INTER-15: a step past the end of its file that kept no output opens no chip window, and says
// that the file has no such line.
#[tokio::test]
async fn a_step_past_the_end_without_output_opens_no_window() {
    let (root, a) = click_a_step_at("inter-past-end-empty", 40, &[]);
    let flash = a.status.flash().as_ref().map(|(text, _)| text.clone()).unwrap_or_default();
    assert_eq!(flash, "the file has no line 40 anymore: ¯\\_(ツ)_/¯");
    assert_eq!(window_lines(&a), None);
    let _ = std::fs::remove_dir_all(&root);
}

// INTER-10: `a` on a step adds its result to the question as a chip.
#[tokio::test]
async fn a_step_goes_to_the_question() {
    let (root, mut a) = chat("inter-chip");
    let info = ToolInfo { input: Some("cargo test".into()), output: vec!["test result: ok".into()], exit: Some(0), ..Default::default() };
    a.on_agent(tool("b1", "cargo test", "execute", ToolState::Done, info));
    cursor_on(&mut a, "shell ·");
    key(&mut a, KeyCode::Char('o'));
    cursor_on(&mut a, "▾ cargo test");
    key(&mut a, KeyCode::Char('a'));
    let ctx = zendo::core::app::info::composer(&a).chips().iter().filter_map(|c| c.context.clone()).collect::<Vec<_>>().join("\n");
    assert!(ctx.contains("cargo test") && ctx.contains("Exit code: 0") && ctx.contains("> test result: ok"), "{ctx}");
    let _ = std::fs::remove_dir_all(&root);
}

// INTER-10 (W2R-4): `a` on a step with a long output puts the last 200 lines of the output into
// the question, as before ACT-16.
#[tokio::test]
async fn a_step_with_a_long_output_gives_its_last_200_lines_to_the_question() {
    let (root, mut a) = chat("inter-chip-long");
    let output = (0..300).map(|i| format!("out {i}")).collect();
    a.on_agent(tool("b1", "cargo test", "execute", ToolState::Done, ToolInfo { input: Some("cargo test".into()), output, ..Default::default() }));
    cursor_on(&mut a, "shell ·");
    key(&mut a, KeyCode::Char('o'));
    cursor_on(&mut a, "▾ cargo test");
    key(&mut a, KeyCode::Char('a'));
    let ctx = zendo::core::app::info::composer(&a).chips().iter().filter_map(|c| c.context.clone()).collect::<Vec<_>>().join("\n");
    let outs: Vec<&str> = ctx.lines().filter(|l| l.starts_with("> ")).collect();
    assert_eq!((outs.len(), outs.first().copied(), outs.last().copied()), (200, Some("> out 100"), Some("> out 299")), "{ctx}");
    let _ = std::fs::remove_dir_all(&root);
}

// INTER-9, TICKET-1, TICKET-6 (S81-74): two quick clicks on the files of two steps: the file of the
// latest click opens, also when the answer of the earlier click comes last, and the second click
// cancels the read of the first.
#[test]
fn the_latest_click_on_the_file_of_a_step_wins() {
    use zendo::core::app::{Cmd, Msg, step};
    let root = repo("inter-two-clicks", &[("docs/a.md", "# A\n"), ("docs/b.md", "# B\n")]);
    let (mut core, _) = zendo::core::app::new::init(common::config(&root), &zendo::setup::config::UserConfig::default(), zendo::core::app::Machine::default(), zendo::runtime::clock::now(), zendo::runtime::app_identity(), false);
    let mut click = |place: &str| step::run(&mut core, |app, cmds| zendo::core::app::steps::open_step_file(app, cmds, place.into(), Some(1), None)).1;
    let (first, second) = (click("docs/a.md"), click("docs/b.md"));
    let why = |cmds: &[Cmd]| cmds.iter().find_map(|c| if let Cmd::Read { why, .. } = c { Some(why.clone()) } else { None }).expect("a read of the file");
    let now = zendo::runtime::clock::now();
    step::update(&mut core, Msg::WasRead { why: why(&second), text: Some("# B\n".into()) }, now);
    step::update(&mut core, Msg::WasRead { why: why(&first), text: Some("# A\n".into()) }, now);
    let shown = core.docs.files().opening().or(core.docs.files().current()).cloned();
    assert_eq!(shown, Some(root.join("docs/b.md")), "the file of the latest click");
    assert!(second.iter().any(|c| matches!(c, Cmd::Cancel(..))), "the second click cancels the read of the first: {second:?}");
    let _ = std::fs::remove_dir_all(&root);
}
