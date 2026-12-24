//! Visits, delta and recaps through the app, with the mock agent and no terminal.

use crate::common;

use common::until;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs, process};
use zendo::core::app::query;
use zendo::core::app::{Config, Mode, work};
use zendo::core::docs::work::ENGAGED;
use zendo::core::docs::{PlainMsg, WorkPlain};
use zendo::keys;

use zendo::core::agent;
use zendo::core::agent::reviews::Reviews;
use zendo::core::agent::{jobs, recaps};
use zendo::core::docs::editor;
use zendo::docs::delta;
use zendo::runtime::platform::Driver as App;
use zendo_test_support::test_folder;

fn repo(name: &str) -> PathBuf {
    let d =
        test_folder::own(env::temp_dir().join(format!("zendo-work-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("docs/notes")).unwrap();
    fs::write(
        d.join("docs/notes/2026-11-11-log.md"),
        "# Event log\n\n- a\n",
    )
    .unwrap();
    d
}

fn app(root: &Path) -> App {
    App::new(Config {
        root: root.to_path_buf(),
        notes_dir: root.join("docs/notes"),
        agent: env!("CARGO_BIN_EXE_zendo-mock-agent").to_string(),
        agent_env: Default::default(),
        offline: false,
        notes_repo: None,
        notes_off: None,
        user_config: root.join("zendo-config.toml"),
        programs: Default::default(),
    })
    .unwrap()
}

const REL: &str = "docs/notes/2026-11-11-log.md";

/// `n` scrolls and clicks on the note on screen: its visit starts, and counts them (WORK-1).
fn interact(a: &mut App, n: u32) {
    a.sync_visit();
    a.docs_msg(PlainMsg::Work(WorkPlain::Interact(n)));
}

#[tokio::test]
async fn brief_open_does_not_count_but_work_does() {
    let root = repo("visit");
    let mut a = app(&root);
    a.sync_visit();
    interact(&mut a, 3);
    a.open_find();
    a.sync_visit();
    assert!(
        !query::state(&a).files.contains_key(REL),
        "a brief open must not count"
    );

    a.on_key(keys::KeyEvent::new(
        keys::KeyCode::Esc,
        keys::KeyModifiers::NONE,
    ));
    interact(&mut a, ENGAGED);
    a.open_find();
    a.sync_visit();
    let f = &query::state(&a).files[REL];
    assert_eq!(f.visits, 1);
    assert!(f.seen.as_ref().unwrap().text.contains("- a"));
    // The database is on disk.
    assert!(
        fs::read_to_string(root.join(".zendo/db.json"))
            .unwrap()
            .contains(REL)
    );

    // A change after the visit shows in the delta since the last visit.
    fs::write(root.join(REL), "# Event log\n\n- a\n- b\n").unwrap();
    a.reload();
    a.editor(editor::Msg::Mode(Mode::Read));
    // WORK-6: the last visit is the base after the base of the worktree.
    a.docs_msg(PlainMsg::Work(WorkPlain::SwitchBase));
    let (label, old) = work::delta_base(&a, editor::Pass::Front);
    assert!(label.starts_with("since your last visit"), "{label}");
    let d = delta::compute(&old, &work::note_text(&a, editor::Pass::Front).unwrap(), 2);
    assert_eq!((d.added, d.removed), (1, 0));
}

/// Run git in the repository, as a test user.
fn git(root: &Path, args: &[&str]) {
    let ok = process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

// WORK-12: the recap says what the file is about, and the changes against git HEAD, or else the
// last commit of the file; no open question.
#[tokio::test]
async fn recaps_on_request_and_when_idle() {
    let root = repo("recap");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "add the event log"]);
    let mut a = app(&root);
    common::start_agent(&mut a);
    until(&mut a, "the agent is ready", |a| {
        query::agent(a).agent_ready()
    })
    .await;

    // On request.
    // `r`: recap now.
    a.on_key(keys::KeyEvent::from(keys::KeyCode::Char('r')));
    until(&mut a, "the recap of the note", |a| {
        query::state(a)
            .files
            .get(REL)
            .and_then(|f| f.recap.as_ref())
            .is_some()
    })
    .await;
    let r = query::state(&a).files[REL].recap.clone().unwrap();
    assert!(!r.auto);
    assert!(r.text.contains("Decides: Event log"), "{}", r.text);
    assert!(
        r.text.contains("Last commit: add the event log"),
        "no changes: the last commit: {}",
        r.text
    );
    assert!(!r.text.contains("Open"), "{}", r.text);
    // Recaps never show up as chat threads.
    assert!(
        query::agent(&a)
            .threads()
            .values()
            .all(|t| t.items.is_empty())
    );

    // Work on the note, change it, then go idle: Claude writes a new recap by itself.
    interact(&mut a, ENGAGED);
    fs::write(
        root.join(REL),
        "# Event log\n\n- a\n- WHEN x, the log shall y.\n",
    )
    .unwrap();
    a.reload();
    a.agent_msg(agent::Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Input)));
    a.pass(Duration::from_secs(120));
    until(&mut a, "the automatic recap", |a| {
        query::state(a).files[REL]
            .recap
            .as_ref()
            .is_some_and(|r| r.auto)
    })
    .await;
    let r = query::state(&a).files[REL].recap.clone().unwrap();
    assert!(r.text.contains("Changes against git HEAD"), "{}", r.text);

    // Nothing changed: no new automatic recap. A recap starts in the step of a tick, and the
    // commands of each step are done at once: the test counts the steps.
    let at = r.at;
    for _ in 0..10 {
        a.tick();
    }
    assert!(query::agent(&a).jobs().has_no_job());
    assert_eq!(query::state(&a).files[REL].recap.as_ref().unwrap().at, at);
}

#[tokio::test]
async fn no_auto_recap_while_the_user_is_active() {
    let root = repo("active");
    let mut a = app(&root);
    common::start_agent(&mut a);
    until(&mut a, "the agent is ready", |a| {
        query::agent(a).agent_ready()
    })
    .await;
    interact(&mut a, ENGAGED);
    a.agent_msg(agent::Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Input)));
    // A recap starts in the step of a tick: the test counts the steps.
    for _ in 0..10 {
        a.tick();
    }
    assert!(query::agent(&a).jobs().has_no_job());
}

// WORK-18, WORK-2, WORK-9: with `auto_recap = false` in the settings, a file that the user worked
// on and changed gets no recap while Claude and the user are idle, and still gets one on request.
#[tokio::test]
async fn auto_recap_off_keeps_the_recap_on_request() {
    let root = repo("auto-off");
    fs::write(
        root.join("zendo-config.toml"),
        "music = false\nauto_recap = false\n",
    )
    .unwrap();
    let mut a = app(&root);
    common::start_agent(&mut a);
    until(&mut a, "the agent is ready", |a| {
        query::agent(a).agent_ready()
    })
    .await;
    interact(&mut a, ENGAGED);
    fs::write(
        root.join(REL),
        "# Event log\n\n- a\n- WHEN x, the log shall y.\n",
    )
    .unwrap();
    a.reload();
    a.agent_msg(agent::Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Input)));
    a.pass(Duration::from_secs(120));
    // A recap starts in the step of a tick, and the commands of each step are done at once: the
    // test counts the steps.
    for _ in 0..10 {
        a.tick();
    }
    assert!(query::agent(&a).jobs().has_no_job());
    assert!(
        query::state(&a)
            .files
            .get(REL)
            .and_then(|f| f.recap.as_ref())
            .is_none(),
        "no recap while idle"
    );

    // `r`: recap now.
    a.on_key(keys::KeyEvent::from(keys::KeyCode::Char('r')));
    until(&mut a, "the recap on request", |a| {
        query::state(a)
            .files
            .get(REL)
            .and_then(|f| f.recap.as_ref())
            .is_some()
    })
    .await;
    assert!(
        !query::state(&a).files[REL].recap.as_ref().unwrap().auto,
        "the recap on request"
    );
}

// WORK-13, WORK-4, seam 3 (steps 4 and 5 of the review): in write mode with typed text, the
// second ctrl-r saves the text first, and the review of the agent is of the saved text.
#[tokio::test]
async fn a_review_in_write_mode_saves_the_typed_text_first() {
    use zendo::core::app::Focus;
    use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
    let root = repo("review-write");
    fs::write(root.join(REL), "# Event log\n\n- a\n").unwrap();
    let mut a = app(&root);
    a.reload();
    a.open_file(root.join(REL));
    common::start_agent(&mut a);
    until(&mut a, "the agent is ready", |a| {
        query::agent(a).agent_ready()
    })
    .await;
    a.focus_on(Focus::Note);
    a.on_key(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE));
    assert_eq!(query::docs(&a).writer().mode(), Mode::Write);
    a.editor(editor::Msg::Cursor { row: 2, col: 3 });
    "- The log goes away soon.".chars().for_each(|c| {
        a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    });
    a.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    let before = fs::read_to_string(root.join(REL)).unwrap();
    assert!(!before.contains("goes away"), "not saved yet: {before}");
    let ctrl_r = KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL);
    a.on_key(ctrl_r);
    a.on_key(ctrl_r);
    let saved = fs::read_to_string(root.join(REL)).unwrap();
    assert!(saved.contains("The log goes away soon."), "{saved}");
    until(&mut a, "the review", |a| reviews(a).shown().is_some()).await;
    let r = reviews(&a).shown().clone().unwrap();
    assert_eq!(r.rel, REL);
    let _ = fs::remove_dir_all(&root);
}

// WORK-13: ctrl-r twice asks for a review; the summary shows at the top and the confusing line is
// marked until another file opens; zendo does not keep it.
#[tokio::test]
async fn ctrl_r_twice_marks_the_confusing_lines() {
    use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
    let root = repo("review");
    fs::write(
        root.join(REL),
        "# Event log\n\n- a\n- The log goes away soon.\n",
    )
    .unwrap();
    let mut a = app(&root);
    a.reload();
    a.open_file(root.join(REL));
    common::start_agent(&mut a);
    until(&mut a, "the agent is ready", |a| {
        query::agent(a).agent_ready()
    })
    .await;
    let ctrl_r = KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL);
    a.on_key(ctrl_r);
    assert!(!reviews(&a).waits(REL), "one ctrl-r waits for the second");
    a.on_key(ctrl_r);
    until(&mut a, "the review", |a| reviews(a).shown().is_some()).await;
    let r = reviews(&a).shown().clone().unwrap();
    assert_eq!(r.lines, vec![(3, "\"soon\" says no time.".to_string())]);
    let mut term = ratatui::Terminal::new(TestBackend::new(120, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let rows = rows_of(&buf);
    assert!(
        rows.iter()
            .any(|r| r.contains("REVIEW") && r.contains("1 confusing line")),
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|r| r.contains("The mock agent read the file.")),
        "the summary at the top: {rows:#?}"
    );
    let y = rows
        .iter()
        .position(|r| r.contains("The log goes away soon"))
        .unwrap() as u16;
    let x = rows[y as usize].find("The log").unwrap() as u16;
    assert_ne!(
        buf[(x, y)].bg,
        buf[(x, y - 1)].bg,
        "the confusing line is marked"
    );
    let other = root.join("docs/notes/2026-11-12-other.md");
    fs::write(&other, "# Other\n").unwrap();
    a.open_file(other);
    term.draw(|f| a.draw(f)).unwrap();
    assert!(
        reviews(&a).shown().is_none(),
        "the review goes when another file opens"
    );
    a.open_file(root.join(REL));
    term.draw(|f| a.draw(f)).unwrap();
    let rows = rows_of(term.backend().buffer());
    assert!(
        !rows.iter().any(|r| r.contains("REVIEW")),
        "zendo does not keep it: {rows:#?}"
    );
}

/// The reviews of the jobs of the agent group.
fn reviews(a: &App) -> &Reviews {
    query::agent(a).jobs().reviews()
}

/// The rows of a screen of 120 x 30 cells.
fn rows_of(buf: &Buffer) -> Vec<String> {
    (0..30)
        .map(|y| (0..120).map(|x| buf[(x, y)].symbol().to_string()).collect())
        .collect()
}
