//! Write mode of the app before the fit of a move of the cursor: the view takes no live block of
//! another cursor line and renders no block (DOC-7, DOC-10, VIEW-4, VIEW-7, BUDGET-1).
use crate::core::app::{App, Msg, fit, new, query, step};
use crate::core::docs::editor::{Msg as EditorMsg, Pass};
use crate::core::docs::{self, EditorPlain, PlainMsg};
use crate::core::times;
use crate::core::ui;
use crate::core::ui::read_plan::tests as plan_tests;
use crate::text::decor::Decor;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;

/// The text of the rows of the text column of write mode below its head, as the view draws them
/// now, with no fit before the draw.
fn body_rows(app: &App) -> Vec<String> {
    let area = ui::layout(app, Pass::Front)
        .editor_area()
        .expect("write mode shows");
    let plan = ui::write_plan(app, Pass::Front, area);
    let mut term = Terminal::new(TestBackend::new(80, 50)).expect("a test terminal");
    term.draw(|f| drop(fit::draw(app, f, times::now(), Decor::none())))
        .expect("a draw");
    let buf = term.backend().buffer();
    let top = plan.head.saturating_sub(query::docs(app).read_scroll());
    let col = plan.col;
    (col.y + top as u16..col.bottom())
        .take(12)
        .map(|y| (col.x..col.right()).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

/// The app on a screen of 80 by 50 with the note of `body` open in write mode, the cursor on the
/// line `row`, and the screen drawn.
fn write_mode_on(body: &str, row: usize) -> App {
    let mut app = plan_tests::opened(plan_tests::A, body, (80, 50));
    plan_tests::key(&mut app, KeyCode::Char('i'));
    let cursor = Msg::docs(PlainMsg::Editor(EditorPlain::Cursor { row, col: 0 }));
    drop(step::update(&mut app, cursor, times::now()));
    plan_tests::screen(&mut app, (80, 50));
    app
}

/// The cursor of write mode goes to the line `row` with no message: the fit of the move waits.
fn cursor_alone(app: &mut App, row: usize) {
    let cursor = EditorMsg::Cursor { row, col: 0 };
    let now = query::now(app);
    drop(new::tests::docs_in(app).update(docs::Msg::Editor(cursor), now));
}

// DOC-7, DOC-10, VIEW-7 (D24-2, D24-3): before the fit of a move of the cursor, the view takes no
// live block of another cursor line: it shows a placeholder, with no row of the text; the fit gives
// the rows of the new cursor line. A line of only tags shows its source while the cursor is on it,
// and nothing else.
#[test]
fn the_view_takes_no_live_block_of_another_cursor_line() {
    let paragraphs: String = (0..2_000).map(|i| format!("paragraph {i}\n\n")).collect();
    let mut app = write_mode_on(&format!("# A\n\n#one\n\n#two\n\n{paragraphs}"), 2);
    let shows = |rows: &[String], tag: &str| rows.iter().any(|r| r.trim() == tag);
    let rows = body_rows(&app);
    assert!(
        shows(&rows, "#one") && !shows(&rows, "#two"),
        "the cursor line shows its source: {rows:#?}"
    );
    cursor_alone(&mut app, 4);
    let rows = body_rows(&app);
    assert!(
        rows.iter().all(|r| r.trim().is_empty()),
        "before the fit, a placeholder: no row of the text: {rows:#?}"
    );
    plan_tests::fit_now(&mut app);
    let rows = body_rows(&app);
    assert!(
        shows(&rows, "#two") && !shows(&rows, "#one"),
        "after the fit, the new cursor line shows its source, the old one nothing: {rows:#?}"
    );
}

// VIEW-4, VIEW-7, BUDGET-1 (D24-2, D24-5): before the fit of a jump of the cursor far down, the view
// of write mode renders no block and builds no text of the whole note: it shows a placeholder,
// the head over an empty text; the fit renders the blocks around the cursor line.
#[test]
fn before_the_fit_the_view_renders_no_block() {
    let words = "words that wrap ".repeat(14);
    let paragraphs: String = (0..1_000)
        .map(|i| format!("paragraph {i} {words}\n\n"))
        .collect();
    let mut app = write_mode_on(&format!("# A\n\n{paragraphs}"), 2);
    let pass = Pass::Front;
    let area = ui::layout(&app, pass)
        .editor_area()
        .expect("write mode shows");
    cursor_alone(&mut app, 1_000);
    let renders = query::docs(&app).writer().renders();
    let plan = ui::write_plan(&app, pass, area);
    assert_eq!(
        query::docs(&app).writer().renders(),
        renders,
        "the view renders no block"
    );
    assert_eq!(
        plan.rows.total, plan.head,
        "a placeholder: the head over an empty text"
    );
    plan_tests::fit_now(&mut app);
    let shown = plan_tests::screen(&mut app, (80, 50));
    assert!(
        shown.iter().any(|r| r.contains("paragraph 499")),
        "the fit shows the rows of the cursor line: {shown:#?}"
    );
}
