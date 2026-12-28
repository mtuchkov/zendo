//! The diff of the delta pane is a command (ASYNC-4, VIEW-4): the runtime makes it away from the
//! loop of the UI into the cache of the view, and the pane shows the old diff until the new one
//! comes (VIEW-7). docs/zendo/work.md (WORK-5, WORK-7).
use crate::common;
use common::{app, draw, key, repo, saved};
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::{Terminal, buffer};
use std::fs;
use std::path::PathBuf;
use zendo::core::app::query;
use zendo::core::app::{Cmd, DELTA_QUESTION, Focus, Msg};
use zendo::core::docs::Cmd::Work as WorkAsk;
use zendo::core::docs::{PlainMsg, WorkPlain};
use zendo::core::shared::read_place;
use zendo::core::shared::work_io::{Cmd as WorkCmd, Diffed, News};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use zendo::core::shared::state;
use zendo::core::shared::tree::base::AtBase;
use zendo::core::{app as core_app, ui};
use zendo::docs::delta;
use zendo::runtime::Driver as App;
use zendo::runtime::platform::clock;
use zendo::setup::state::load as load_state;
use zendo::text::decor::DiffAsk;
use zendo::text::fnv;

const NOTE: &str = "docs/notes/2026-11-20-delta.md";

/// WORK-6: the delta compares with the last visit, the base after the base of the worktree.
fn since_last_visit(a: &mut App) {
    a.docs_msg(PlainMsg::Work(WorkPlain::SwitchBase));
}
const W: u16 = 150;
const H: u16 = 50;

/// A line of prose of the note.
fn prose(i: usize) -> String {
    format!("Line {i} of the note says something about the work of the day, with words that wrap.")
}

/// The text of the last visit: `n` lines of prose.
fn base(n: usize) -> String {
    (0..n).map(|i| format!("{}\n", prose(i))).collect()
}

/// The text now: every fifth line changed, every seventh gone.
fn changed(n: usize) -> String {
    (0..n)
        .filter(|i| i % 7 != 3)
        .map(|i| {
            format!(
                "{}\n",
                if i % 5 == 1 {
                    prose(i).replace("work", "play")
                } else {
                    prose(i)
                }
            )
        })
        .collect()
}

/// The app of a repository with the note `now`, whose last visit kept `before`, open in read mode
/// with the delta pane open and drawn.
fn opened(name: &str, before: &str, now: &str) -> (PathBuf, App) {
    let root = repo(name, &[(NOTE, now)]);
    saved(&root, |s| {
        let at =
            chrono::TimeZone::with_ymd_and_hms(&chrono::Local, 2026, 11, 20, 10, 30, 0).unwrap();
        s.file(NOTE).seen = Some(state::Snapshot {
            hash: fnv::hash(before),
            text: before.to_string(),
            at,
        });
    });
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: W,
        height: H,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    since_last_visit(&mut a);
    key(&mut a, KeyCode::Char('d'));
    draw(&mut a, W, H);
    (root, a)
}

/// The cells of a draw of the view alone, with the cache of the view as the runtime has it.
fn cells(a: &App) -> Buffer {
    let mut term = Terminal::new(TestBackend::new(W, H)).unwrap();
    term.draw(|f| {
        drop(ui::draw_screen(
            f,
            a,
            clock::now(),
            &a.decor().lock().unwrap(),
        ))
    })
    .unwrap();
    term.backend().buffer().clone()
}

/// The area of the delta pane.
fn pane(a: &App) -> Rect {
    ui::layout(a, read_place::Pass::Front)
        .pane(Focus::Delta)
        .expect("the delta pane shows")
}

/// The cells of the area `r` of `buf`, row by row.
fn part(buf: &Buffer, r: Rect) -> Vec<Vec<buffer::Cell>> {
    (r.y..r.bottom())
        .map(|y| (r.x..r.right()).map(|x| buf[(x, y)].clone()).collect())
        .collect()
}

/// The text of the area `r` of `buf`, row by row.
fn text(buf: &Buffer, r: Rect) -> Vec<String> {
    part(buf, r)
        .into_iter()
        .map(|row| row.iter().map(|c| c.symbol().to_string()).collect())
        .collect()
}

fn press(code: KeyCode) -> Msg {
    Msg::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

// ASYNC-4, VIEW-4, BUDGET-1, DOC-3: a key in write mode with the delta pane open diffs nothing in
// `update` or in the draw; the frame after it asks the runtime for the diff, which the command
// makes, once.
#[test]
fn a_key_in_write_mode_diffs_nothing_on_the_loop() {
    let (root, mut a) = opened("delta-loop", &base(300), &changed(300));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, W, H);
    for code in [
        KeyCode::Char('x'),
        KeyCode::Char('y'),
        KeyCode::Enter,
        KeyCode::Backspace,
        KeyCode::Down,
    ] {
        let (computed, now) = (delta::computed(), clock::now());
        let mut cmds = a.commands_of(press(code), now);
        let frame = a.commands_of(Msg::Frame, now);
        let _ = cells(&a);
        assert_eq!(
            delta::computed(),
            computed,
            "{code:?}: the loop diffs nothing"
        );
        let asks = frame
            .iter()
            .filter(|c| matches!(c, Cmd::Docs(WorkAsk(WorkCmd::Diff(_)))))
            .count();
        assert_eq!(
            asks,
            usize::from(code != KeyCode::Down),
            "{code:?}: the frame asks for the diff of a new text only"
        );
        cmds.extend(frame);
        a.perform_now(cmds);
        assert_eq!(
            delta::computed(),
            computed + asks,
            "{code:?}: the command makes the diff"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

// VIEW-7, WORK-5: the delta pane shows a placeholder until the first diff comes, and after a key
// the old diff until the new one comes; then the new one, with the changed line.
#[test]
fn the_old_diff_stays_until_the_new_one_comes() {
    let root = repo("delta-old-diff", &[(NOTE, &changed(40))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: W,
        height: H,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    let now = clock::now();
    let mut cmds = a.commands_of(press(KeyCode::Char('d')), now);
    cmds.extend(a.commands_of(Msg::Frame, now));
    let first = text(&cells(&a), pane(&a));
    assert!(
        first.iter().all(|row| !row.contains(" + ")),
        "no diff before its answer: {first:#?}"
    );
    a.perform_now(cmds);
    // The text of git HEAD came with the answers: the next frame asks for its diff.
    let next = a.commands_of(Msg::Frame, clock::now());
    a.perform_now(next);
    let shown = text(&cells(&a), pane(&a));
    assert!(
        shown.iter().any(|row| row.contains(" + ")),
        "the diff after its answer: {shown:#?}"
    );

    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, W, H);
    let before = cells(&a);
    let now = clock::now();
    let mut cmds = a.commands_of(press(KeyCode::Char('Z')), now);
    cmds.extend(a.commands_of(Msg::Frame, now));
    assert!(
        cmds.iter()
            .any(|c| matches!(c, Cmd::Docs(WorkAsk(WorkCmd::Diff(_))))),
        "the key asks for the new diff"
    );
    let waiting = cells(&a);
    assert_eq!(
        part(&waiting, pane(&a)),
        part(&before, pane(&a)),
        "the old diff until the new one comes"
    );
    a.perform_now(cmds);
    let after = text(&cells(&a), pane(&a));
    assert!(
        after.iter().any(|row| row.contains("ZLine 0")),
        "the new diff has the key: {after:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-7, WORK-7, LAYOUT-3: a change of the file outside zendo keeps the scroll and the mouse
// selection of the delta pane while its diff is made, and after the answer the pane starts at the
// same row of the diff.
#[test]
fn the_scroll_and_the_selection_of_the_delta_stay_across_an_answer() {
    let (root, mut a) = opened("delta-scroll", &base(300), &changed(300));
    a.focus_on(Focus::Delta);
    key(&mut a, KeyCode::PageDown);
    key(&mut a, KeyCode::PageDown);
    draw(&mut a, W, H);
    let r = pane(&a);
    let body = Rect {
        y: r.y + 3,
        height: r.height - 3,
        ..r
    };
    drag_over_rows(&mut a, body);
    draw(&mut a, W, H);
    let (scroll, sel, shown) = (
        query::docs(&a).work_view().scroll,
        query::pointer(&a).view(Default::default()).sel,
        text(&cells(&a), body),
    );
    assert!(
        scroll > 0 && sel.is_some(),
        "the pane scrolled and has a selection"
    );
    fs::write(
        root.join(NOTE),
        format!("{}The last line, new.\n", changed(300)),
    )
    .unwrap();
    a.look();
    let frame = a.commands_of(Msg::Frame, clock::now());
    assert!(
        frame
            .iter()
            .any(|c| matches!(c, Cmd::Docs(WorkAsk(WorkCmd::Diff(_))))),
        "the new text asks for its diff"
    );
    assert_eq!(
        (
            query::docs(&a).work_view().scroll,
            query::pointer(&a).view(Default::default()).sel
        ),
        (scroll, sel),
        "before the answer"
    );
    assert_eq!(
        text(&cells(&a), body),
        shown,
        "the old diff at its scroll before the answer"
    );
    a.perform_now(frame);
    draw(&mut a, W, H);
    assert_eq!(
        (
            query::docs(&a).work_view().scroll,
            query::pointer(&a).view(Default::default()).sel
        ),
        (scroll, sel),
        "after the answer"
    );
    assert_eq!(
        text(&cells(&a), body),
        shown,
        "the same rows of the diff after the answer"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A drag of the mouse from the second row of `body` to its fifth: a selection of the delta pane.
fn drag_over_rows(a: &mut App, body: Rect) {
    let mouse = |kind, column, row| MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    };
    a.on_mouse(mouse(
        MouseEventKind::Down(MouseButton::Left),
        body.x + 2,
        body.y + 1,
    ));
    a.on_mouse(mouse(
        MouseEventKind::Drag(MouseButton::Left),
        body.x + 20,
        body.y + 4,
    ));
}

// ASYNC-4, VIEW-7: one diff is asked for at a time: a key while the diff of the one before is made
// asks for nothing, and after the answer the next frame asks for the newest text.
#[test]
fn one_diff_is_asked_for_at_a_time() {
    let (root, mut a) = opened("delta-one-ask", &base(40), &changed(40));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, W, H);
    let now = clock::now();
    let mut first = a.commands_of(press(KeyCode::Char('P')), now);
    first.extend(a.commands_of(Msg::Frame, now));
    assert!(
        first
            .iter()
            .any(|c| matches!(c, Cmd::Docs(WorkAsk(WorkCmd::Diff(_))))),
        "the first key asks"
    );
    let mut second = a.commands_of(press(KeyCode::Char('Q')), now);
    second.extend(a.commands_of(Msg::Frame, now));
    assert!(
        !second
            .iter()
            .any(|c| matches!(c, Cmd::Docs(WorkAsk(WorkCmd::Diff(_))))),
        "no second ask while the first runs"
    );
    a.perform_now(first);
    a.perform_now(second);
    let next = a.commands_of(Msg::Frame, clock::now());
    let ask = next
        .iter()
        .find_map(|c| {
            if let Cmd::Docs(WorkAsk(WorkCmd::Diff(ask))) = c {
                Some(ask)
            } else {
                None
            }
        })
        .expect("the newest text is asked for after the answer");
    assert!(ask.new.contains("PQ"), "the ask has both keys");
    a.perform_now(next);
    let _ = fs::remove_dir_all(&root);
}

/// The asks for the diff of the delta pane among the commands `cmds`.
fn diff_asks(cmds: &[Cmd]) -> Vec<&DiffAsk> {
    cmds.iter()
        .filter_map(|c| {
            if let Cmd::Docs(WorkAsk(WorkCmd::Diff(ask))) = c {
                Some(&**ask)
            } else {
                None
            }
        })
        .collect()
}

/// The commands of a key and of the frame after it.
fn key_and_frame(a: &mut App, code: KeyCode) -> Vec<Cmd> {
    let now = clock::now();
    let mut cmds = a.commands_of(press(code), now);
    cmds.extend(a.commands_of(Msg::Frame, now));
    cmds
}

// FAIL-1, COMMAND-2, VIEW-7 (D26-1): a diff that fails keeps the diff that the pane shows and is
// not asked again for the same text; the next change of the text asks again.
#[test]
fn a_diff_that_fails_lets_the_next_change_ask_again() {
    let (root, mut a) = opened("delta-failed", &base(40), &changed(40));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, W, H);
    let shown = text(&cells(&a), pane(&a));
    let cmds = key_and_frame(&mut a, KeyCode::Char('P'));
    let asked = diff_asks(&cmds)
        .first()
        .map(|ask| ask.key)
        .expect("the key asks for its diff");
    a.send(Msg::docs(News::DiffFailed(asked)));
    assert_eq!(text(&cells(&a), pane(&a)), shown, "the old diff stays");
    assert!(
        diff_asks(&a.commands_of(Msg::Frame, clock::now())).is_empty(),
        "the same text is not asked again"
    );
    let cmds = key_and_frame(&mut a, KeyCode::Char('Q'));
    assert_eq!(diff_asks(&cmds).len(), 1, "the next change asks again");
    a.perform_now(cmds);
    assert!(
        text(&cells(&a), pane(&a))
            .iter()
            .any(|row| row.contains("PQLine 0")),
        "its diff shows"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-6, WORK-5 (D26-2): the text of git HEAD that comes under the same label as before it (the
// note against itself) asks for a new diff, which shows the changes.
#[test]
fn the_text_of_git_head_asks_a_new_diff() {
    let root = repo("delta-head", &[(NOTE, &changed(40))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: W,
        height: H,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    // The runtime of the test reads no git: the read of HEAD is kept, and answered below.
    let head = |c: &Cmd| matches!(c, Cmd::Docs(WorkAsk(WorkCmd::Read { .. })));
    since_last_visit(&mut a);
    let mut cmds = key_and_frame(&mut a, KeyCode::Char('d'));
    let (rel, ticket) = cmds
        .iter()
        .find_map(|c| {
            if let Cmd::Docs(WorkAsk(WorkCmd::Read { rel, ticket, .. })) = c {
                Some((rel.clone(), *ticket))
            } else {
                None
            }
        })
        .expect("the read of git HEAD");
    cmds.retain(|c| !head(c));
    assert_eq!(
        diff_asks(&cmds).len(),
        1,
        "the note against itself while HEAD is read"
    );
    a.perform_now(cmds);
    let before = text(&cells(&a), pane(&a));
    assert!(
        before
            .iter()
            .any(|row| row.contains("No changes vs git HEAD")),
        "{before:#?}"
    );
    // The answer that the runtime sends for the read of the delta (WORK-17).
    a.send(Msg::docs(News::Read {
        rel,
        ticket,
        read: Box::new(AtBase {
            text: Some(base(40)),
            said: Default::default(),
        }),
    }));
    let frame = a.commands_of(Msg::Frame, clock::now());
    assert_eq!(
        diff_asks(&frame).len(),
        1,
        "the text of HEAD asks for its diff"
    );
    a.perform_now(frame);
    let after = text(&cells(&a), pane(&a));
    assert!(
        after.iter().any(|row| row.contains(" + ")) && after[1].contains("vs git HEAD"),
        "{after:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-6, WORK-4 (D26-2): a new visit kept in the same minute, with another text, asks for a new
// diff: its label is the same.
#[test]
fn a_new_visit_with_the_same_label_asks_a_new_diff() {
    let (root, mut a) = opened("delta-visit", &base(40), &changed(40));
    let label = text(&cells(&a), pane(&a))[1].clone();
    let mut state = load_state(&root);
    let seen = state.file(NOTE).seen.as_mut().expect("the saved visit");
    (seen.text, seen.hash) = (changed(40), fnv::hash(&changed(40)));
    a.send(Msg::StateLoaded(core_app::Saved {
        state: Box::new(state),
        logs: Box::default(),
    }));
    let frame = a.commands_of(Msg::Frame, clock::now());
    assert_eq!(
        diff_asks(&frame).len(),
        1,
        "the new visit asks for its diff"
    );
    a.perform_now(frame);
    let after = text(&cells(&a), pane(&a));
    assert!(
        after[1].starts_with(label.split('·').next().unwrap())
            && after.iter().any(|row| row.contains("No changes")),
        "{after:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-6 (D26-2): a wider pane asks for the diff at its width.
#[test]
fn a_wider_pane_asks_a_new_diff() {
    let (root, mut a) = opened("delta-width", &base(40), &changed(40));
    let narrow = pane(&a).width;
    a.send(Msg::Resize {
        width: 240,
        height: H,
    });
    assert!(pane(&a).width > narrow, "the pane is wider");
    let frame = a.commands_of(Msg::Frame, clock::now());
    assert_eq!(
        diff_asks(&frame).len(),
        1,
        "the new width asks for its diff"
    );
    a.perform_now(frame);
    let _ = fs::remove_dir_all(&root);
}

// VIEW-7, BUDGET-1 (D26-3, D26-5): another document shows no row of the diff of the one before
// until its own diff comes; back on the first document, its diff shows at once from the cache,
// with no new diff.
#[test]
fn a_switch_of_documents_shows_the_diff_of_each() {
    const OTHER: &str = "docs/notes/2026-11-21-other.md";
    let root = repo(
        "delta-switch",
        &[
            (NOTE, &changed(40)),
            (OTHER, "Another note.\nWith two lines.\n"),
        ],
    );
    saved(&root, |s| {
        let at =
            chrono::TimeZone::with_ymd_and_hms(&chrono::Local, 2026, 11, 20, 10, 30, 0).unwrap();
        s.file(NOTE).seen = Some(state::Snapshot {
            hash: fnv::hash(&base(40)),
            text: base(40),
            at,
        });
        s.file(OTHER).seen = Some(state::Snapshot {
            hash: fnv::hash("Another note.\n"),
            text: "Another note.\n".into(),
            at,
        });
    });
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: W,
        height: H,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    since_last_visit(&mut a);
    key(&mut a, KeyCode::Char('d'));
    draw(&mut a, W, H);
    let first = text(&cells(&a), pane(&a));
    assert!(first.iter().any(|row| row.contains("play")), "{first:#?}");
    a.open_file(root.join(OTHER));
    let waiting = text(&cells(&a), pane(&a));
    assert!(
        !waiting.iter().any(|row| row.contains("Line ")),
        "no row of the first document: {waiting:#?}"
    );
    a.tick();
    draw(&mut a, W, H);
    assert!(
        text(&cells(&a), pane(&a))
            .iter()
            .any(|row| row.contains("With two lines")),
        "the diff of the other document"
    );
    a.open_file(root.join(NOTE));
    assert_eq!(
        text(&cells(&a), pane(&a)),
        first,
        "the diff of the first document at once"
    );
    let computed = delta::computed();
    a.tick();
    draw(&mut a, W, H);
    assert_eq!(delta::computed(), computed, "no new diff");
    let _ = fs::remove_dir_all(&root);
}

// ASYNC-4, WORK-8 (D26-8), CLAUDE-86: the ask about the changes makes its diff in a command: the
// key asks the runtime, and the chat gets the changes with the answer, and its default question in
// the input as selected text.
#[tokio::test]
async fn the_ask_about_the_changes_diffs_in_a_command() {
    let (root, mut a) = opened("delta-ask", &base(40), &changed(40));
    a.focus_on(Focus::Delta);
    let cmds = a.commands_of(press(KeyCode::Char('a')), clock::now());
    assert!(
        cmds.iter()
            .any(|c| matches!(c, Cmd::Docs(WorkAsk(WorkCmd::DeltaText(_))))),
        "the key asks for the text of the changes: {cmds:?}"
    );
    assert!(
        !query::agent(&a).chat_shown(),
        "the chat waits for the answer"
    );
    a.perform_now(cmds);
    assert!(
        query::agent(&a).chat_shown(),
        "the chat opens with the changes"
    );
    assert_eq!(
        (common::input::text(&a), common::input::selection(&a)),
        (DELTA_QUESTION.to_string(), Some(DELTA_QUESTION.to_string())),
        "the question shows selected in the input"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The app of a repository with the notes `notes`, each with a last visit that kept its first
/// line, open in read mode on the first note with the delta pane open and drawn.
fn notes_open(name: &str, notes: &[(&str, &str)]) -> (PathBuf, App) {
    let root = repo(name, notes);
    saved(&root, |s| {
        let at =
            chrono::TimeZone::with_ymd_and_hms(&chrono::Local, 2026, 11, 20, 10, 30, 0).unwrap();
        for (path, text) in notes {
            let seen = text
                .lines()
                .next()
                .map(|l| format!("{l}\n"))
                .unwrap_or_default();
            s.file(path).seen = Some(state::Snapshot {
                hash: fnv::hash(&seen),
                text: seen,
                at,
            });
        }
    });
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: W,
        height: H,
    });
    a.open_file(root.join(notes[0].0));
    a.tick();
    a.focus_on(Focus::Note);
    since_last_visit(&mut a);
    key(&mut a, KeyCode::Char('d'));
    draw(&mut a, W, H);
    (root, a)
}

// VIEW-7 (D26-11): a diff that the cache dropped is asked for again: after an answer whose cache
// keeps only the new diff, the model no longer names the diff of the other document, and the
// switch back to it asks for its diff.
#[test]
fn a_diff_that_the_cache_dropped_is_asked_for_again() {
    const OTHER: &str = "docs/notes/2026-11-21-other.md";
    let (root, mut a) = notes_open(
        "delta-dropped",
        &[
            (NOTE, &changed(40)),
            (OTHER, "Another note.\nWith two lines.\n"),
        ],
    );
    let first = text(&cells(&a), pane(&a));
    assert!(first.iter().any(|row| row.contains("play")), "{first:#?}");
    a.open_file(root.join(OTHER));
    a.tick();
    let mut frame = a.commands_of(Msg::Frame, clock::now());
    let ask = diff_asks(&frame)
        .first()
        .map(|ask| (*ask).clone())
        .expect("the other document asks for its diff");
    frame.retain(|c| !matches!(c, Cmd::Docs(WorkAsk(WorkCmd::Diff(_)))));
    a.perform_now(frame);
    // The answer of a cache whose bound dropped each diff but the new one.
    a.send(Msg::docs(News::Diffed(
        Box::new(Diffed {
            key: ask.key,
            path: ask.path.clone(),
            rows: None,
        }),
        vec![ask.key],
    )));
    a.open_file(root.join(NOTE));
    a.tick();
    let frame = a.commands_of(Msg::Frame, clock::now());
    assert!(
        diff_asks(&frame).iter().any(|d| d.path.ends_with(NOTE)),
        "the dropped diff is asked for again"
    );
    a.perform_now(frame);
    assert_eq!(text(&cells(&a), pane(&a)), first, "its diff shows again");
    let _ = fs::remove_dir_all(&root);
}

// VIEW-7, BUDGET-1 (D26-5): a diff that the cache keeps and the model no longer names, the one of
// the third document back, comes again from the cache with no new diff.
#[test]
fn a_diff_of_the_cache_comes_again_with_no_new_diff() {
    const OTHER: &str = "docs/notes/2026-11-21-other.md";
    const THIRD: &str = "docs/notes/2026-11-22-third.md";
    let notes = [
        (NOTE, changed(40)),
        (OTHER, "Another note.\nWith two lines.\n".to_string()),
        (THIRD, "A third note.\nWith its own line.\n".to_string()),
    ];
    let notes: Vec<(&str, &str)> = notes.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let (root, mut a) = notes_open("delta-reuse", &notes);
    let first = text(&cells(&a), pane(&a));
    assert!(first.iter().any(|row| row.contains("play")), "{first:#?}");
    for (other, line) in [(OTHER, "With two lines"), (THIRD, "With its own line")] {
        a.open_file(root.join(other));
        a.tick();
        draw(&mut a, W, H);
        assert!(
            text(&cells(&a), pane(&a))
                .iter()
                .any(|row| row.contains(line)),
            "the diff of {other}"
        );
    }
    a.open_file(root.join(NOTE));
    a.tick();
    let frame = a.commands_of(Msg::Frame, clock::now());
    assert!(
        diff_asks(&frame).iter().any(|d| d.path.ends_with(NOTE)),
        "the model no longer names the first diff"
    );
    let computed = delta::computed();
    a.perform_now(frame);
    assert_eq!(delta::computed(), computed, "the diff comes from the cache");
    assert_eq!(
        text(&cells(&a), pane(&a)),
        first,
        "the diff of the first document"
    );
    let _ = fs::remove_dir_all(&root);
}
