//! The geometry of the screen is a pure function of the model: `update` and the view take it
//! from the same function (chapter 6 of the zendo book).
use crate::common;
use zendo::core::shared::read_place;

use common::{app, app_with_keys, draw, key, open_step, read_view_is, repo, saved, typ};
use ratatui::layout::Rect;
use std::fs;
use std::rc::Rc;
use zendo::core::app::query;
use zendo::core::app::{App, Focus, Msg, overlays};
use zendo::core::docs::editor::read;
use zendo::core::shared::state::Recap;
use zendo::core::ui::{Base, Body, layout, read_plan};
use zendo::keys::KeyCode;
use zendo::runtime::platform::Driver;

const A: &str = "docs/notes/2026-11-20-a.md";

/// The panes of the layout of `app`, left to right.
fn panes(app: &App) -> Vec<(Focus, Rect)> {
    match layout(app, read_place::Pass::Front).base {
        Base::Rows(rows) => {
            let Body::Panes(panes) = rows.body;
            panes
        }
        other => panic!("not the rows: {other:?}"),
    }
}

// LAYOUT-1, LAYOUT-2, LAYOUT-6: three open panes and the help over them, on a small and on a
// large screen: `layout` gives the same result each time, the view draws each pane in the
// rectangle of `layout`, and the overlay does not move the panes under it.
#[tokio::test]
async fn update_and_view_have_the_same_sizes() {
    let root = repo("layout-sizes", &[(A, "# A\n\nfirst line\n")]);
    let mut a = app(&root);
    a.toggle_tree();
    a.open_panel();
    for (width, height) in [(80, 24), (200, 50)] {
        a.send(Msg::Resize { width, height });
        let first = layout(&a, read_place::Pass::Front);
        assert_eq!(
            first,
            layout(&a, read_place::Pass::Front),
            "the same model gives the same layout"
        );
        assert_eq!((first.area.width, first.area.height), (width, height));
        let shown = panes(&a);
        let screen = draw(&mut a, width, height);
        assert_eq!(shown, panes(&a), "the draw changes no size");
        // Each pane after the first starts with the edge that the view draws at its left side.
        for (pane, rect) in shown.iter().skip(1) {
            let edge = screen[usize::from(rect.y)].chars().nth(usize::from(rect.x));
            assert_eq!(
                edge,
                Some('│'),
                "{pane:?} is drawn at {rect:?} ({width} by {height})"
            );
        }
        // The panes stand side by side on the screen, with no gap and no overlap.
        assert!(
            shown
                .windows(2)
                .all(|pair| pair[0].1.right() == pair[1].1.x),
            "{shown:?}"
        );
        assert!(
            shown.last().is_some_and(|(_, rect)| rect.right() <= width),
            "{shown:?}"
        );
        key(&mut a, KeyCode::F(1));
        a.send(Msg::Tick);
        assert_eq!(
            shown,
            panes(&a),
            "the help does not move the panes under it"
        );
        key(&mut a, KeyCode::Esc);
        a.send(Msg::Tick);
    }
    let _ = fs::remove_dir_all(&root);
}

// LAYOUT-3: a document that is longer than its pane, and keys that move the cursor down, with
// no draw between them: after each `update` the scroll of the model shows the row of the cursor
// inside the height that `layout` gives.
#[tokio::test]
async fn the_cursor_is_visible_after_update() {
    let body: String = (0..120).map(|n| format!("line {n}\n\n")).collect();
    let root = repo("layout-cursor", &[(A, &format!("# A\n\n{body}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 20,
    });
    a.focus_on(Focus::Note);
    let height = |a: &App| {
        let area = layout(a, read_place::Pass::Front)
            .note_area()
            .expect("the note pane shows");
        usize::from(read_plan(a, area).col.height)
    };
    let first = height(&a);
    assert!(first > 3 && first < 20, "{first}");
    for step in 0..60 {
        key(&mut a, KeyCode::Down);
        let (row, scroll, h) = (
            query::docs(&a).writer().reader().row(),
            query::docs(&a).writer().reader().scroll(),
            height(&a),
        );
        assert!(
            row >= scroll && row < scroll + h,
            "step {step}: row {row}, scroll {scroll}, height {h}"
        );
    }
    assert!(
        query::docs(&a).writer().reader().scroll() > 0
            && query::docs(&a).writer().reader().row() > first,
        "the view followed the cursor: row {}, scroll {}",
        query::docs(&a).writer().reader().row(),
        query::docs(&a).writer().reader().scroll()
    );
    // A smaller terminal: the same holds after the message of the new size.
    a.send(Msg::Resize {
        width: 100,
        height: 10,
    });
    let (row, scroll, h) = (
        query::docs(&a).writer().reader().row(),
        query::docs(&a).writer().reader().scroll(),
        height(&a),
    );
    assert!(
        row >= scroll && row < scroll + h,
        "after the resize: row {row}, scroll {scroll}, height {h}"
    );
    let _ = fs::remove_dir_all(&root);
}

// LAYOUT-3, LAYOUT-4, FILES-55: before the first message with the size of the terminal, the
// model knows no size: the place where the user left a document stays as it was saved, and is
// not corrected for a screen that the terminal does not have.
#[tokio::test]
async fn no_scroll_is_corrected_before_the_size_is_known() {
    let body: String = (0..120).map(|n| format!("line {n}\n\n")).collect();
    let root = repo("layout-no-size", &[(A, &format!("# A\n\n{body}"))]);
    let left = {
        let mut a = app(&root);
        a.send(Msg::Resize {
            width: 100,
            height: 60,
        });
        a.focus_on(Focus::Note);
        (0..50).for_each(|_| key(&mut a, KeyCode::Down));
        draw(&mut a, 100, 60);
        a.tick();
        a.quit();
        assert!(a.settle_quit());
        (
            query::docs(&a).writer().reader().scroll(),
            query::docs(&a).writer().reader().row(),
        )
    };
    assert!(left.1 >= 50, "{left:?}");
    // The second start: the answers of the first commands come before a size.
    let mut a = app(&root);
    a.tick();
    assert_eq!(
        (
            query::docs(&a).writer().reader().scroll(),
            query::docs(&a).writer().reader().row()
        ),
        left,
        "the place of the last run, with no size yet"
    );
    a.send(Msg::Resize {
        width: 100,
        height: 60,
    });
    assert_eq!(
        (
            query::docs(&a).writer().reader().scroll(),
            query::docs(&a).writer().reader().row()
        ),
        left,
        "the same terminal: the same place"
    );
    let _ = fs::remove_dir_all(&root);
}

// MOUSE-2, MOUSE-7: a model, and no frame drawn. The click message names the text of the note
// and the cell inside it; `update` moves the cursor of the reader to that row and column. The
// message holds no place of the screen.
#[tokio::test]
async fn the_core_handles_a_click_without_a_frame() {
    use zendo::core::app::{Pointed, Target, Under};
    use zendo::keys::{KeyModifiers, MouseButton, MouseEventKind};
    use zendo::text::select::Region;
    let body: String = (0..30)
        .map(|n| format!("line {n} of the note\n\n"))
        .collect();
    let root = repo("layout-click", &[(A, &format!("# A\n\n{body}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 30,
    });
    let rows = common::shown(&a, read_place::Pass::Front).text.clone();
    let row = rows
        .iter()
        .position(|text| text.starts_with("line 3 "))
        .expect("the row of line 3");
    let under = |target: Target, x: u16, y: u16| Under {
        target,
        x,
        y,
        width: 76,
        height: 26,
    };
    let click = Pointed {
        kind: MouseEventKind::Down(MouseButton::Left),
        mods: KeyModifiers::NONE,
        under: vec![
            under(Target::Region(Region::Note), 5, row as u16),
            under(Target::Pane(Focus::Note), 17, row as u16),
        ],
        moved: (0, 0),
    };
    a.send(Msg::Pointer(click));
    assert_eq!(
        (
            query::docs(&a).writer().reader().row(),
            query::docs(&a).writer().reader().col()
        ),
        (row, 5),
        "the cursor is on the cell of the click"
    );
    assert_eq!(query::focus(&a), Focus::Note);
    let _ = fs::remove_dir_all(&root);
}

// LAYOUT-3, LAYOUT-6: a resize while an overlay is open, with no draw. Under the help, the
// reader keeps the row of its cursor inside the height that `layout` gives; in the float with a
// new note, the editor does. After the float closes, the reader behind it is as correct.
#[tokio::test]
async fn a_resize_under_an_overlay_keeps_each_cursor_visible() {
    use zendo::keys::{KeyEvent, KeyModifiers};
    let body: String = (0..120).map(|n| format!("line {n}\n\n")).collect();
    let root = repo("layout-overlay-resize", &[(A, &format!("# A\n\n{body}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 40,
    });
    a.focus_on(Focus::Note);
    (0..70).for_each(|_| key(&mut a, KeyCode::Down));
    reader_shows(&a, "before the help");
    let at = query::docs(&a).writer().reader().row();
    // The help over the panes.
    key(&mut a, KeyCode::F(1));
    assert!(query::overlays(&a).has(overlays::Overlay::Help));
    a.send(Msg::Resize {
        width: 100,
        height: 12,
    });
    assert_eq!(
        query::docs(&a).writer().reader().row(),
        at,
        "the resize moves no cursor"
    );
    reader_shows(&a, "under the help, after the resize");
    key(&mut a, KeyCode::Esc);
    // The float with a new note: an editor of its own over the reader.
    a.send(Msg::Resize {
        width: 100,
        height: 40,
    });
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT));
    assert!(
        query::docs(&a).writer().float().is_some(),
        "the float is open"
    );
    for n in 0..40 {
        typ(&mut a, &format!("row {n}"));
        key(&mut a, KeyCode::Enter);
    }
    editor_shows(&a, "in the float");
    a.send(Msg::Resize {
        width: 100,
        height: 14,
    });
    editor_shows(&a, "in the float, after the resize");
    key(&mut a, KeyCode::Esc);
    assert!(
        query::docs(&a).writer().float().is_none() && query::docs(&a).writer().reader().row() == at,
        "the reader behind the float kept its cursor"
    );
    reader_shows(&a, "behind the float, after the resize");
    let _ = fs::remove_dir_all(&root);
}

/// The reader keeps the row of its cursor inside the height that `layout` gives to the note pane.
fn reader_shows(a: &App, when: &str) {
    let area = layout(a, read_place::Pass::Front)
        .note_area()
        .expect("the note pane shows");
    let (row, scroll, h) = (
        query::docs(a).writer().reader().row(),
        query::docs(a).writer().reader().scroll(),
        usize::from(read_plan(a, area).col.height),
    );
    assert!(
        row >= scroll && row < scroll + h,
        "{when}: row {row}, scroll {scroll}, height {h}"
    );
}

/// The editor of the float keeps the row of its cursor inside the height of its text area.
fn editor_shows(a: &App, when: &str) {
    use zendo::core::ui::write_plan;
    let area = layout(a, read_place::Pass::Front)
        .editor_area()
        .expect("the float has its text area");
    let plan = write_plan(a, read_place::Pass::Front, area);
    let (row, scroll, h) = (
        plan.vrow,
        query::docs(a).writer().reader().scroll(),
        usize::from(plan.col.height),
    );
    assert!(
        row >= scroll && row < scroll + h,
        "{when}: row {row}, scroll {scroll}, height {h}"
    );
}

// DOC-2: `update_moves_the_cursor_by_screen_rows`: with a paragraph that wraps to three rows, the
// cursor on its first row, and no frame drawn, `j` moves the cursor to the second row of the same
// paragraph: `update` knows the rows after the wrap. They are in the model: `update` asks the
// cache of the view for no rows, and the rows are the ones that the view draws.
#[tokio::test]
async fn update_moves_the_cursor_by_screen_rows() {
    let words = "word ".repeat(40);
    let root = repo(
        "layout-doc-rows",
        &[(A, &format!("# A\n\n{}\n\nnext\n", words.trim_end()))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    let rows = common::shown(&a, read_place::Pass::Front).text.to_vec();
    let first = rows
        .iter()
        .position(|text| text.starts_with("word"))
        .expect("the paragraph");
    assert!(
        rows[first + 1].starts_with("word") && rows[first + 2].starts_with("word"),
        "it wraps to three rows: {rows:#?}"
    );
    a.reader(read::Msg::Place { row: first, col: 0 });
    a.focus_on(Focus::Note);
    let work = |a: &Driver| {
        (
            query::docs(a).writer().renders(),
            query::docs(a).writer().geometries(),
        )
    };
    let before = work(&a);
    key(&mut a, KeyCode::Char('j'));
    assert_eq!(
        work(&a),
        before,
        "`update` takes the rows from the model: no render, no geometry"
    );
    assert_eq!(
        query::docs(&a).writer().reader().row(),
        first + 1,
        "the second row of the paragraph"
    );
    read_view_is(
        &mut a,
        &rows,
        "the rows of the model are the rows of the view",
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-11, DOC-2: a match of the find panel opens at its row in the rows of the model: the row of
// the read view at the width of the pane, not at the width that the column would have on a wide
// screen.
#[tokio::test]
async fn a_match_opens_at_its_row_in_a_narrow_pane() {
    let words = "word ".repeat(30);
    let body: String = (0..8)
        .map(|_| format!("{}\n\n", words.trim_end()))
        .collect();
    let root = repo(
        "layout-find-row",
        &[("docs/a.md", &format!("# A\n\n{body}the target line\n"))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 50,
        height: 30,
    });
    a.open_file(root.join("docs/a.md"));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('/'));
    typ(&mut a, "target");
    a.settle_find();
    key(&mut a, KeyCode::Enter);
    let shown = common::shown(&a, read_place::Pass::Front);
    let row = shown
        .text
        .iter()
        .position(|text| text.starts_with("the target"))
        .expect("the row of the match");
    assert_eq!(
        query::docs(&a).writer().reader().row(),
        row,
        "the cursor is on the match"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-2, DOC-3: the rows of the model follow each part of their key: the head (the recap hides),
// the text (a change on disk), and the width (a resize); after each, they are the rows that the view draws.
// A theme changes no row: the model keeps its rows.
#[tokio::test]
async fn the_rows_of_the_model_follow_the_head_the_text_and_the_width() {
    let (rel, body) = (
        "docs/notes/2026-11-20-a.md",
        format!("# A\n\n{}\n", "word ".repeat(40).trim_end()),
    );
    let root = repo("layout-doc-key", &[(rel, &body)]);
    let recap = Recap {
        text: "- Decides: the hall.".into(),
        of_hash: String::new(),
        of_text: String::new(),
        at: chrono::Local::now(),
        auto: true,
    };
    saved(&root, |s| s.file(rel).recap = Some(recap));
    let mut a = app_with_keys(&root, "[read]\nrecap_toggle = [\"f9\"]\n");
    a.send(Msg::Resize {
        width: 100,
        height: 30,
    });
    a.open_file(root.join(rel));
    a.focus_on(Focus::Note);
    let model = |a: &Driver| common::shown(a, read_place::Pass::Front);
    let same_as_view = |a: &mut Driver, when: &str| {
        let kept = model(a);
        read_view_is(
            a,
            &kept.text.to_vec(),
            &format!("{when}: the rows of the model are the rows of the view"),
        );
    };
    same_as_view(&mut a, "at the start");
    assert!(
        model(&a).text.iter().any(|row| row.contains("RECAP")),
        "the head has the recap"
    );
    // `t` opens the theme picker beside the note, and `j` shows the next theme in it.
    key(&mut a, KeyCode::Char('t'));
    let start = model(&a);
    let theme = query::look(&a).view().theme;
    key(&mut a, KeyCode::Char('j'));
    a.send(Msg::Tick);
    assert_ne!(query::look(&a).view().theme, theme, "another theme shows");
    assert!(
        Rc::ptr_eq(&start, &model(&a)),
        "another theme keeps the rows of the model"
    );
    // `enter` keeps the theme, and the picker closes.
    key(&mut a, KeyCode::Enter);

    key(&mut a, KeyCode::F(9));
    assert!(
        !model(&a).text.iter().any(|row| row.contains("RECAP")),
        "the head has no recap"
    );
    same_as_view(&mut a, "after the recap hides");
    // The text of the document changes on disk, and the next look of the library takes it.
    fs::write(root.join(rel), format!("{body}\nnew line\n")).unwrap();
    a.look();
    a.send(Msg::Tick);
    assert!(
        model(&a).text.iter().any(|row| row == "new line"),
        "the rows have the new text"
    );
    same_as_view(&mut a, "after the write");
    let wide = model(&a).text.len();
    a.send(Msg::Resize {
        width: 60,
        height: 30,
    });
    assert!(model(&a).text.len() > wide, "a narrow pane has more rows");
    same_as_view(&mut a, "after the resize");
    let _ = fs::remove_dir_all(&root);
}

// DOC-2, DOC-8: the rows of a code file are in the model too: `j` takes them from the model, and
// they are the rows that the view draws.
#[tokio::test]
async fn the_rows_of_a_code_file_are_in_the_model() {
    let code: String = (0..40)
        .map(|n| format!("\tlet line_{n} = \"a text that wraps at the width of a narrow pane\";\n"))
        .collect();
    let root = repo("layout-code-model", &[("src/main.rs", &code)]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 60,
        height: 30,
    });
    a.open_file(root.join("src/main.rs"));
    a.focus_on(Focus::Note);
    let work = |a: &Driver| {
        (
            query::docs(a).writer().renders(),
            query::docs(a).writer().geometries(),
        )
    };
    let before = work(&a);
    (0..5).for_each(|_| key(&mut a, KeyCode::Char('j')));
    assert_eq!(
        work(&a),
        before,
        "`update` takes the rows of the code from the model: no render, no geometry"
    );
    let model = common::shown(&a, read_place::Pass::Front).text.to_vec();
    read_view_is(
        &mut a,
        &model,
        "the rows of the model are the rows of the view",
    );
    assert!(model.len() > 40, "the lines wrap: {}", model.len());
    let _ = fs::remove_dir_all(&root);
}

// INTER-9, DOC-2: the file of a step opens at its line: at the row of that source line in the
// rows of the model, below the head and after the wrap of the lines before it.
#[tokio::test]
async fn the_file_of_a_step_opens_at_the_row_of_its_line() {
    let words = "word ".repeat(30);
    let body: String = (0..6)
        .map(|_| format!("{}\n\n", words.trim_end()))
        .collect();
    let root = repo(
        "layout-step-line",
        &[(A, &format!("# A\n\n{body}the line of the step\n"))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 60,
        height: 30,
    });
    open_step(&mut a, A, Some(15));
    let shown = common::shown(&a, read_place::Pass::Front);
    let row = shown
        .text
        .iter()
        .position(|text| text.starts_with("the line of the step"))
        .expect("the row of line 15");
    assert_eq!(
        query::docs(&a).writer().reader().row(),
        row,
        "the cursor is on line 15"
    );
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert!(
        !flash.contains("has no line"),
        "a line of the file says nothing: {flash}"
    );
    let _ = fs::remove_dir_all(&root);
}

// INTER-15: a step whose line is past the end of the file opens at its last line, and the status
// bar says that the file has no such line.
#[tokio::test]
async fn a_step_past_the_end_opens_at_the_last_row() {
    let root = repo("layout-step-past-end", &[(A, "# A\n\nfirst\n\nlast\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 60,
        height: 30,
    });
    // The file has five lines: line 6 is the first one past its end.
    open_step(&mut a, A, Some(6));
    let last = *common::shown(&a, read_place::Pass::Front)
        .rows
        .last()
        .expect("rows");
    assert_eq!(
        query::docs(&a).writer().reader().row(),
        last,
        "the row of the last line"
    );
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert_eq!(
        flash, "the file has no line 6 anymore: ¯\\_(ツ)_/¯",
        "the status bar says why"
    );
    let _ = fs::remove_dir_all(&root);
}
