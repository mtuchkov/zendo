//! The action "explain the lost changes" of the question of a backup (WRITE-20): a button of the
//! question asks the light model of Claude, off the loop, with a ticket (TICKET-1).
use super::*;
use crate::agent::api::{Api, Question};
use crate::core::app::conflicts::{Version, Versions};
use crate::core::app::Under;
use ratatui::crossterm::event::{KeyEvent, KeyModifiers, MouseButton, MouseEventKind};

const FILE: &str = "# A theirs\n\nfirst\n";
const BACKUP: &str = "# A mine\n\nfirst\n";

fn api() -> Api {
    Api { path: "claude".into(), model: "haiku".into(), effort: None, env: Default::default() }
}

/// A model of `width` × `height` whose question of a backup shows, with the light model `api`.
fn asking(api: Option<Api>, file: &str, backup: &str, width: u16, height: u16) -> (App, At, PathBuf) {
    let at = crate::testing::now();
    let mut app = App { keys: crate::keys::Keymap::defaults(), ..crate::core::app::new::tests::app() };
    // The words name the agent of the config (CODEXCLI-4).
    app.cfg.agent = "claude".into();
    crate::core::app::step::update(&mut app, Msg::Resize { width, height }, at);
    crate::core::app::step::update(&mut app, Msg::ApiChecked(api), at);
    let path = app.cfg.root.join("docs/notes/2026-11-20-a.md");
    let versions = Versions { file: Version::Text(file.into()), backup: Version::Text(backup.into()) };
    crate::core::app::step::update(&mut app, Msg::Backup { path: path.clone(), found: Found::Both(versions) }, at);
    crate::core::app::step::update(&mut app, Msg::Tick, at);
    (app, at, path)
}

/// The screen of `app` as rows of text, and the hit map of the frame: the elements for the mouse,
/// the last one on top.
fn draw(app: &App, at: At) -> (Vec<String>, Vec<(ratatui::layout::Rect, Target)>) {
    let (w, h) = (app.screen.width, app.screen.height);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).expect("a terminal");
    let mut hits = Vec::new();
    terminal.draw(|f| hits = crate::core::ui::draw(f, app, at, crate::core::editor::Pass::Screen, crate::text::decor::Decor::none()).hits()).expect("a draw");
    let buf = terminal.backend().buffer().clone();
    ((0..h).map(|y| (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>()).collect(), hits)
}

/// Where the frame of `app` shows `target`, if it does.
fn place_of(app: &App, at: At, target: &Target) -> Option<ratatui::layout::Rect> {
    draw(app, at).1.into_iter().rev().find(|(_, shown)| shown == target).map(|(area, _)| area)
}

/// The words of the screen of `app` as one line: the rows without the borders of the question,
/// so that a sentence that wraps reads whole.
fn words(app: &App, at: At) -> String {
    let rows = draw(app, at).0;
    let text: Vec<&str> = rows.iter().map(|row| row.trim().trim_matches('│').trim()).collect();
    text.join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A click on `target` on the screen as it is now, through the hit map of the frame: the commands
/// that it gives.
fn click(app: &mut App, at: At, target: &Target) -> Vec<Cmd> {
    let hits = draw(app, at).1;
    let place = place_of(app, at, target).expect("the button is on the screen");
    let point = ratatui::layout::Position::new(place.x, place.y);
    let inside = |(area, target): &(ratatui::layout::Rect, Target)| Under { target: target.clone(), x: point.x - area.x, y: point.y - area.y, width: area.width, height: area.height };
    let under: Vec<Under> = hits.iter().rev().filter(|(area, _)| area.contains(point)).map(inside).collect();
    let mut cmds = Vec::new();
    for kind in [MouseEventKind::Down(MouseButton::Left), MouseEventKind::Up(MouseButton::Left)] {
        let pointed = Pointed { kind, mods: KeyModifiers::NONE, under: under.clone(), moved: (0, 0) };
        cmds.extend(crate::core::app::step::update(app, Msg::Pointer(pointed), at));
    }
    cmds
}

/// The question to the light model of the commands, with its ticket and its prompt.
fn asked(cmds: &[Cmd]) -> Vec<(u64, String)> {
    cmds.iter().filter_map(|c| if let Cmd::AskApi { question: Question::Lost(ticket), prompt, .. } = c { Some((*ticket, prompt.clone())) } else { None }).collect()
}

// WRITE-20, MOUSE-4, ASYNC-4, OVERLAY-2: the question shows the button "explain" on a screen of
// 80 by 24; a click asks the light model, as a command, with the lost changes and both versions,
// and the question says that Claude explains; a second click asks no second time.
#[test]
fn a_click_on_explain_asks_claude_with_the_lost_changes_and_both_versions() {
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let cmds = click(&mut app, at, &Target::ConflictExplain);
    let asks = asked(&cmds);
    assert_eq!(asks.len(), 1, "{cmds:?}");
    let prompt = &asks[0].1;
    assert!(prompt.contains("− # A mine") && prompt.contains("+ # A theirs"), "the lost changes: {prompt}");
    assert!(prompt.contains(FILE) && prompt.contains(BACKUP), "both versions: {prompt}");
    let shown = words(&app, at);
    assert!(shown.contains("Claude explains") && shown.contains("keep the file"), "{shown}");
    assert!(place_of(&app, at, &Target::ConflictExplain).is_none(), "no button while Claude explains");
    assert!(app.docs.conflicts().shown().is_some(), "the question stays");
}

// WRITE-20, TICKET-1: the answer of the question shows in the box of the question.
#[test]
fn the_answer_of_claude_shows_in_the_question() {
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    crate::core::app::step::update(&mut app, Msg::ApiAnswer { question: Question::Lost(ticket), result: Ok("The heading loses the word mine.".into()) }, at);
    let shown = words(&app, at);
    assert!(shown.contains("The heading loses the word mine.") && !shown.contains("Claude explains"), "{shown}");
    assert!(shown.contains("Which version") && shown.contains("keep the file"), "{shown}");
}

// WRITE-20, TICKET-1: an answer after the choice of a version is old: it shows nowhere, also not
// in a later question of the same file.
#[test]
fn a_late_answer_after_the_choice_is_dropped() {
    let (mut app, at, path) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    crate::core::app::step::update(&mut app, Msg::Key(KeyEvent::new(ratatui::crossterm::event::KeyCode::Char('n'), KeyModifiers::NONE)), at);
    crate::core::app::step::update(&mut app, Msg::ApiAnswer { question: Question::Lost(ticket), result: Ok("old words".into()) }, at);
    crate::core::app::step::update(&mut app, Msg::Backup { path: path.clone(), found: Found::Chosen(Side::File) }, at);
    let versions = Versions { file: Version::Text("# A third\n".into()), backup: Version::Text(BACKUP.into()) };
    crate::core::app::step::update(&mut app, Msg::Backup { path, found: Found::Both(versions) }, at);
    crate::core::app::step::update(&mut app, Msg::Tick, at);
    let shown = words(&app, at);
    assert!(shown.contains("two versions") && !shown.contains("old words") && !shown.contains("Claude explains"), "{shown}");
    assert!(place_of(&app, at, &Target::ConflictExplain).is_some(), "the new question can ask again");
}

// WRITE-20, TICKET-1: new versions of the two files make the question new: an answer about the
// old ones is old.
#[test]
fn an_answer_about_older_versions_is_dropped() {
    let (mut app, at, path) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    let versions = Versions { file: Version::Text("# A third\n".into()), backup: Version::Text(BACKUP.into()) };
    crate::core::app::step::update(&mut app, Msg::Backup { path, found: Found::Both(versions) }, at);
    crate::core::app::step::update(&mut app, Msg::ApiAnswer { question: Question::Lost(ticket), result: Ok("old words".into()) }, at);
    let shown = words(&app, at);
    assert!(!shown.contains("old words") && !shown.contains("Claude explains"), "{shown}");
}

// WRITE-20, FAIL-1, FAIL-6: with no light model, a click asks nothing, and the question says
// that no model can explain and what to do; a failed answer says why.
#[test]
fn with_no_light_model_the_question_says_so() {
    let (mut app, at, _) = asking(None, FILE, BACKUP, 80, 24);
    let cmds = click(&mut app, at, &Target::ConflictExplain);
    assert!(asked(&cmds).is_empty(), "{cmds:?}");
    let shown = words(&app, at);
    assert!(shown.contains("no light model") && shown.contains("zendo doctor"), "{shown}");
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    crate::core::app::step::update(&mut app, Msg::ApiAnswer { question: Question::Lost(ticket), result: Err("claude: no answer in 60 s".into()) }, at);
    let shown = words(&app, at);
    assert!(shown.contains("could not explain") && shown.contains("no answer in 60 s"), "{shown}");
}

// WRITE-20, OVERLAY-2 (S74-9): long lost lines and a long answer leave the words, the button and
// the answers of the question on a screen of 80 by 24.
#[test]
fn the_question_with_its_button_and_answer_fits_80_by_24() {
    let long = "a long paragraph of the note ".repeat(12);
    let backup = format!("# A mine\n\n{long}1\n\n{long}2\n\n{long}3\n");
    let (mut app, at, _) = asking(Some(api()), "# A theirs\n", &backup, 80, 24);
    let shown = words(&app, at);
    assert!(shown.contains("Which version") && shown.contains("keep the file") && shown.contains("explain"), "{shown}");
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    let answer = "The note loses three long paragraphs. ".repeat(30);
    crate::core::app::step::update(&mut app, Msg::ApiAnswer { question: Question::Lost(ticket), result: Ok(answer) }, at);
    let shown = words(&app, at);
    assert!(shown.contains("The note loses three") && shown.contains("Which version") && shown.contains("keep the file"), "{shown}");
}

// WRITE-20, TICKET-1: a choice ends the question to Claude; when the choice fails and the
// question comes again, it waits for no old answer: its button asks again.
#[test]
fn a_question_back_after_a_failed_choice_can_ask_again() {
    let (mut app, at, path) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    crate::core::app::step::update(&mut app, Msg::Key(KeyEvent::new(ratatui::crossterm::event::KeyCode::Char('n'), KeyModifiers::NONE)), at);
    crate::core::app::step::update(&mut app, Msg::ApiAnswer { question: Question::Lost(ticket), result: Ok("old words".into()) }, at);
    crate::core::app::step::update(&mut app, Msg::Backup { path, found: Found::Failed("the disk is full".into()) }, at);
    crate::core::app::step::update(&mut app, Msg::Tick, at);
    let shown = words(&app, at);
    assert!(shown.contains("Which version") && !shown.contains("old words") && !shown.contains("Claude explains"), "{shown}");
    assert!(asked(&click(&mut app, at, &Target::ConflictExplain)).len() == 1, "the button asks again");
}
