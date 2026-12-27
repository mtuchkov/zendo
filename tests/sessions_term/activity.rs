//! The activity of the agent in the chat (docs/zendo/activity.md): the status line with the step
//! that runs, the time since the last news, and the failed steps.
use crate::common;
use crate::common::session_key;
use common::{app, ask_slow, config, draw, key, repo, typ, until};
use ratatui::backend::TestBackend;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use zendo::core::app as core_app;
use zendo::core::app::query;
use zendo::core::app::{Focus, Item, attention, wake};
use zendo::core::shared::agent;
use zendo::core::shared::agent::{Event, ToolInfo, ToolState};
use zendo::runtime::Driver as App;
use zendo::runtime::platform::clock;

/// The chat of session 1 with a turn that runs since now. The events of the mock agent reach the
/// app only when the test takes them, so the turn runs on.
fn busy_chat(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/a.md", "# A\n")]);
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    ask_slow(&mut a);
    (root, a)
}

fn tool(
    id: &str,
    title: &str,
    kind: &str,
    state: ToolState,
    place: Option<&str>,
    error: Option<&str>,
) -> Event {
    Event::Tool {
        key: session_key(0),
        id: id.into(),
        title: title.into(),
        kind: kind.into(),
        state,
        info: ToolInfo {
            place: place.map(Into::into),
            error: error.map(Into::into),
            ..Default::default()
        },
    }
}

fn screen(a: &mut App) -> String {
    draw(a, 400, 40).join("\n")
}

// ACT-1, ACT-7: the status line names the step that runs now from the tool call of the agent, and
// says `thinking` when no step runs.
#[tokio::test]
async fn the_status_line_names_the_step_that_runs() {
    let (root, mut a) = busy_chat("act-step");
    a.on_agent(tool(
        "r1",
        "Read docs/a.md",
        "read",
        ToolState::Running,
        Some("docs/a.md"),
        None,
    ));
    let s = screen(&mut a);
    assert!(s.contains("reading docs/a.md · 0 s"), "{s}");

    a.on_agent(tool("r1", "", "", ToolState::Done, None, None));
    let s = screen(&mut a);
    assert!(!s.contains("reading docs/a.md ·"), "{s}");
    assert!(s.contains("thinking · 0 s"), "{s}");
    let _ = fs::remove_dir_all(&root);
}

// ACT-1: a step without a file names its tool title.
#[tokio::test]
async fn a_step_without_a_file_names_its_title() {
    let (root, mut a) = busy_chat("act-title");
    a.on_agent(tool(
        "s1",
        "grep parse",
        "search",
        ToolState::Pending,
        None,
        None,
    ));
    let s = screen(&mut a);
    assert!(s.contains("searching grep parse · 0 s"), "{s}");
    let _ = fs::remove_dir_all(&root);
}

// ACT-2: after 1 min without news the status line says so and counts up; the next news removes it.
#[tokio::test]
async fn a_quiet_turn_shows_the_time_since_the_last_update() {
    let (root, mut a) = busy_chat("act-quiet");
    // The turn runs, and no news comes: the time of the test passes (S81-60).
    a.pass(Duration::from_secs(61));
    let s = screen(&mut a);
    assert!(s.contains("thinking · 61 s · no news for 1 min"), "{s}");
    a.pass(Duration::from_secs(89));
    assert!(screen(&mut a).contains("no news for 2 min"));

    a.on_agent(Event::Text {
        key: session_key(0),
        text: "Still here.".into(),
    });
    let s = screen(&mut a);
    assert!(!s.contains("no news"), "{s}");
    let _ = fs::remove_dir_all(&root);
}

// ACT-8: a failed step is marked, with the first line of its error.
#[tokio::test]
async fn a_failed_step_shows_its_error() {
    let (root, mut a) = busy_chat("act-failed");
    a.on_agent(tool(
        "e1",
        "Edit docs/a.md",
        "edit",
        ToolState::Running,
        Some("docs/a.md"),
        None,
    ));
    a.on_agent(tool(
        "e1",
        "",
        "",
        ToolState::Failed,
        None,
        Some("old_string not found\nmore details"),
    ));
    let s = screen(&mut a);
    assert!(s.contains("✗ Edit docs/a.md: old_string not found"), "{s}");
    assert!(!s.contains("more details"), "{s}");
    let _ = fs::remove_dir_all(&root);
}

// ACT-4, ACT-5: a question of the agent waits with `waits for your answer`; the arrows pick a
// choice, and `enter` sends it to the agent.
#[tokio::test]
async fn a_question_waits_and_the_answer_goes_to_the_agent() {
    use zendo::keys::KeyCode;
    let root = repo("act-question", &[]);
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "ask me");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "a question of the agent", |a| {
        query::agent(a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| t.asking().is_some())
    })
    .await;
    let s = screen(&mut a);
    assert!(
        s.contains("? Shall I go on?") && s.contains("● Yes") && s.contains("○ No"),
        "{s}"
    );
    assert!(s.contains("waits for your answer"), "{s}");
    key(&mut a, KeyCode::Down);
    assert!(screen(&mut a).contains("● No"));
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the end of the turn", |a| {
        query::agent(a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| t.busy().is_none())
    })
    .await;
    let s = screen(&mut a);
    assert!(s.contains(r#"You answered: {"question_0":"no"}"#), "{s}");
    assert!(
        s.contains("→ No") && !s.contains("waits for your answer"),
        "{s}"
    );
    let _ = fs::remove_dir_all(&root);
}

// ACT-4: an own answer goes to the field of the own answer.
#[tokio::test]
async fn an_own_answer_goes_to_the_agent() {
    use zendo::keys::KeyCode;
    let root = repo("act-own-answer", &[]);
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "ask me");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "a question of the agent", |a| {
        query::agent(a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| t.asking().is_some())
    })
    .await;
    typ(&mut a, "maybe later");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the end of the turn", |a| {
        query::agent(a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| t.busy().is_none())
    })
    .await;
    assert!(screen(&mut a).contains(r#"{"question_0_custom":"maybe later"}"#));
    let _ = fs::remove_dir_all(&root);
}

// ACT-4, seam 5 (step 10): the arrows pick a choice only from an empty input; with typed text they
// stay in the input, and the choice does not move.
#[tokio::test]
async fn the_arrows_in_a_typed_input_leave_the_choice() {
    use zendo::keys::KeyCode;
    let root = repo("act-arrows-typed", &[]);
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "ask me");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "a question of the agent", |a| {
        query::agent(a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| t.asking().is_some())
    })
    .await;
    typ(&mut a, "maybe");
    key(&mut a, KeyCode::Down);
    let s = screen(&mut a);
    assert!(s.contains("● Yes") && s.contains("○ No"), "{s}");
    let _ = fs::remove_dir_all(&root);
}

// ACT-4, ACT-5: a question of the agent whose turn ended waits no more: the chat shows it with no
// answer, and the text that the user sends then is a new question, not an answer to it.
#[tokio::test]
async fn a_question_whose_turn_ended_takes_no_answer() {
    use zendo::keys::KeyCode;
    let root = repo("act-question-ended", &[]);
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    let q = agent::Question {
        field: "question_0".into(),
        text: "Shall I go on?".into(),
        choices: vec![("yes".into(), "Yes".into())],
        ..Default::default()
    };
    a.on_agent(Event::Question {
        key: session_key(0),
        request: 1,
        questions: vec![q],
    });
    let asking = |a: &App| {
        query::agent(a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| t.asking().is_some())
    };
    assert!(asking(&a), "the question waits");
    a.on_agent(Event::TurnEnd {
        key: session_key(0),
        stop: "cancelled".into(),
    });
    let s = screen(&mut a);
    assert!(!asking(&a) && s.contains("→ no answer"), "{s}");
    typ(&mut a, "go on");
    key(&mut a, KeyCode::Enter);
    let t = &query::agent(&a).threads()[&session_key(0)];
    assert!(
        t.items()
            .iter()
            .any(|i| matches!(i, Item::User(q) if q == "go on")),
        "a new question"
    );
    let _ = fs::remove_dir_all(&root);
}

// ACT-11: a question of an agent session that the user does not see rings and blinks.
#[tokio::test]
async fn a_question_away_rings_and_blinks() {
    let root = repo("act-question-away", &[]);
    let mut a = App::new(core_app::Config {
        user_config: root.join("config.toml"),
        ..config(&root)
    })
    .unwrap();
    a.switch_session(1);
    let q = agent::Question {
        field: "question_0".into(),
        text: "Go on?".into(),
        choices: vec![("yes".into(), "Yes".into())],
        ..Default::default()
    };
    a.on_agent(Event::Question {
        key: session_key(0),
        request: 1,
        questions: vec![q],
    });
    assert_eq!(query::sound(&a).attention().bells(), 1, "the bell");
    assert!(attention::blink(&a, 0).is_some(), "the blink of its button");
    let _ = fs::remove_dir_all(&root);
}

// ACT-2, ACT-1 (S81-62): in a narrow chat a long step gives way: the time since the last update
// shows whole, and the step is cut first.
#[tokio::test]
async fn the_time_without_news_shows_whole_beside_a_long_step() {
    let (root, mut a) = busy_chat("act-narrow");
    let title = "Read src/parser/of/the/project/with/a/long/path/to/its/file.rs";
    a.on_agent(tool("r1", title, "read", ToolState::Running, None, None));
    a.pass(Duration::from_secs(230));
    let rows = draw(&mut a, 400, 40);
    let line = rows
        .iter()
        .find(|row| row.contains("230 s ·"))
        .unwrap_or_else(|| panic!("the status line: {rows:#?}"));
    assert!(line.contains("· 230 s · no news for 3 min"), "{line}");
    assert!(
        line.contains("rea") && line.contains('…'),
        "the step gives way: {line}"
    );
    let _ = fs::remove_dir_all(&root);
}

// ACT-2, ACT-1: in a chat too narrow for the step and the times, the step goes first, and the time
// since the last update still shows whole: at 160 columns the chat is about 30 columns wide.
#[tokio::test]
async fn a_very_narrow_chat_drops_the_step_before_the_time_without_news() {
    let (root, mut a) = busy_chat("act-very-narrow");
    a.on_agent(tool(
        "r1",
        "Read src/parser.rs",
        "read",
        ToolState::Running,
        None,
        None,
    ));
    a.pass(Duration::from_secs(230));
    let rows = draw(&mut a, 160, 40);
    let line = rows
        .iter()
        .find(|row| row.contains("230 s ·"))
        .unwrap_or_else(|| panic!("the status line: {rows:#?}"));
    assert!(
        line.contains("· no news for 3 min") || line.contains("· quiet 3 min"),
        "the time since the last update shows whole: {line}"
    );
    let _ = fs::remove_dir_all(&root);
}

// ACT-2 (S81-80): a turn of more than 999 s with no news for 100 min or more still shows the time
// since the last update whole: the room comes from the numbers that the line shows.
#[tokio::test]
async fn a_long_quiet_turn_shows_its_time_whole() {
    let (root, mut a) = busy_chat("act-long-quiet");
    let title = "Read src/parser/of/the/project/with/a/long/path/to/its/file.rs";
    a.on_agent(tool("r1", title, "read", ToolState::Running, None, None));
    a.pass(Duration::from_secs(6100));
    let rows = draw(&mut a, 400, 40);
    let line = rows
        .iter()
        .find(|row| row.contains("6100 s ·"))
        .unwrap_or_else(|| panic!("the status line: {rows:#?}"));
    assert!(line.contains("· 6100 s · no news for 101 min"), "{line}");
    let _ = fs::remove_dir_all(&root);
}

// ACT-2, VIEW-11 (S81-102): a turn that stays quiet for hours wakes when the room of the digits
// of its numbers runs out, so the frames with no message after the last wake still show the time
// since the last update whole, as at 10,161 s.
#[tokio::test]
async fn a_quiet_turn_of_hours_keeps_its_time_whole_by_its_wakes() {
    let (root, mut a) = busy_chat("act-hours");
    let title = "Read src/parser/of/the/project/with/a/long/path/to/its/file.rs";
    a.on_agent(tool("r1", title, "read", ToolState::Running, None, None));
    let start = query::agent(&a)
        .threads()
        .get(&session_key(0))
        .and_then(|t| t.busy())
        .expect("the turn runs");
    a.pass(Duration::from_secs(61));
    let _ = draw(&mut a, 400, 40);
    let end = start + Duration::from_secs(10_161);
    // The loop of the program with no input: a timer message at each wake before the end.
    for _ in 0..200 {
        let Some(wake) = wake::next_wake(&a).filter(|wake| *wake <= end) else {
            break;
        };
        let at = wake.max(query::now(&a).instant);
        a.send_at(core_app::Msg::Tick, clock::at(at));
    }
    let mut term = ratatui::Terminal::new(TestBackend::new(400, 40)).unwrap();
    term.draw(|f| drop(a.draw_alone(f, clock::at(end))))
        .unwrap();
    let buf = term.backend().buffer().clone();
    let rows: Vec<String> = (0..40)
        .map(|y| (0..400).map(|x| buf[(x, y)].symbol().to_string()).collect())
        .collect();
    let line = rows
        .iter()
        .find(|row| row.contains("10161 s ·"))
        .unwrap_or_else(|| panic!("the status line: {rows:#?}"));
    assert!(line.contains("· 10161 s · no news for 169 min"), "{line}");
    let _ = fs::remove_dir_all(&root);
}
