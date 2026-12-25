//! The action "explain the lost changes" of the question of a backup (WRITE-20): a button of the
//! question asks the light model of Claude, off the loop, with a ticket (TICKET-1).
use super::{App, PathBuf, Pointed, Side, Target};
use crate::core::app::msg::Msg;
use crate::core::app::new::tests;
use crate::core::app::{Cmd, Under, conflict, step};
use crate::core::shared::At;
use crate::core::shared::agent::api::Api;
use crate::core::shared::backup::Found;
use crate::core::shared::backup::{Version, Versions};
use crate::core::shared::read_place;
use crate::core::times;
use crate::core::{agent, docs, ui};
use crate::keys;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEventKind};
use crate::text::decor::Decor;
use ratatui::layout::{Position, Rect};
use zendo_test_support::testing::screen::test_terminal;

const FILE: &str = "# A theirs\n\nfirst\n";
const BACKUP: &str = "# A mine\n\nfirst\n";

fn api() -> Api {
    Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    }
}

/// A model of `width` × `height` whose question of a backup shows, with the light model `api`.
fn asking(
    api: Option<Api>,
    file: &str,
    backup: &str,
    width: u16,
    height: u16,
) -> (App, At, PathBuf) {
    asking_at("2026-11-20-a.md", api, file, backup, width, height)
}

/// A model whose question of the backup of the note `note` shows.
fn asking_at(
    note: &str,
    api: Option<Api>,
    file: &str,
    backup: &str,
    width: u16,
    height: u16,
) -> (App, At, PathBuf) {
    let at = times::now();
    let mut app = App {
        keys: keys::Keymap::defaults(),
        ..tests::app()
    };
    // The words name the agent of the config (CODEXCLI-4).
    app.cfg.agent = "claude".into();
    step::update(&mut app, Msg::Resize { width, height }, at);
    step::update(&mut app, Msg::agent(agent::Msg::light_checked(api)), at);
    let path = app.cfg.root.join("docs/notes").join(note);
    let versions = Versions {
        file: Version::Text(file.into()),
        backup: Version::Text(backup.into()),
    };
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Found {
            path: path.clone(),
            found: Found::Both(versions),
        }),
        at,
    );
    step::update(&mut app, Msg::Tick, at);
    (app, at, path)
}

/// The screen of `app` as rows of text, and the hit map of the frame: the elements for the mouse,
/// the last one on top.
fn draw(app: &App, at: At) -> (Vec<String>, Vec<(Rect, Target)>) {
    let (w, h) = (app.screen.width, app.screen.height);
    let mut terminal = test_terminal(w, h);
    let mut hits = Vec::new();
    terminal
        .draw(|f| hits = ui::draw(f, app, at, read_place::Pass::Screen, Decor::none()).hits())
        .expect("a draw");
    let buf = terminal.backend().buffer().clone();
    (
        (0..h)
            .map(|y| {
                (0..w)
                    .map(|x| buf[(x, y)].symbol().to_string())
                    .collect::<String>()
            })
            .collect(),
        hits,
    )
}

/// Where the frame of `app` shows `target`, if it does.
fn place_of(app: &App, at: At, target: &Target) -> Option<Rect> {
    draw(app, at)
        .1
        .into_iter()
        .rev()
        .find(|(_, shown)| shown == target)
        .map(|(area, _)| area)
}

/// The words of the screen of `app` as one line: the rows without the borders of the question,
/// so that a sentence that wraps reads whole.
fn words(app: &App, at: At) -> String {
    let rows = draw(app, at).0;
    // Inside the borders of the question only: the screen beside it holds other words.
    let inside = |row: &String| match (row.find('│'), row.rfind('│')) {
        (Some(first), Some(last)) if first < last => {
            row[first + '│'.len_utf8()..last].trim().to_string()
        }
        _ => row.trim().to_string(),
    };
    let text: Vec<String> = rows.iter().map(inside).collect();
    text.join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A click on `target` on the screen as it is now, through the hit map of the frame: the commands
/// that it gives.
fn click(app: &mut App, at: At, target: &Target) -> Vec<Cmd> {
    let hits = draw(app, at).1;
    let place = place_of(app, at, target).expect("the button is on the screen");
    let point = Position::new(place.x, place.y);
    let inside = |(area, target): &(Rect, Target)| Under {
        target: target.clone(),
        x: point.x - area.x,
        y: point.y - area.y,
        width: area.width,
        height: area.height,
    };
    let under: Vec<Under> = hits
        .iter()
        .rev()
        .filter(|(area, _)| area.contains(point))
        .map(inside)
        .collect();
    let mut cmds = Vec::new();
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        let pointed = Pointed {
            kind,
            mods: KeyModifiers::NONE,
            under: under.clone(),
            moved: (0, 0),
        };
        cmds.extend(step::update(app, Msg::Pointer(pointed), at));
    }
    cmds
}

/// The question to the light model of the commands, with its ticket and its prompt.
fn asked(cmds: &[Cmd]) -> Vec<(u64, String)> {
    cmds.iter()
        .filter_map(|c| {
            if let Cmd::Docs(docs::Cmd::Conflicts(docs::ConflictsCmd::Explain {
                ticket,
                prompt,
                ..
            })) = c
            {
                Some((*ticket, prompt.clone()))
            } else {
                None
            }
        })
        .collect()
}

// WRITE-20, WRITE-36, WRITE-37, MOUSE-4, ASYNC-4, OVERLAY-2: the question shows the button "explain" on a screen of
// 80 by 24; a click asks the light model, as a command, with the lost changes and both versions,
// and the question says that Claude explains; a second click asks no second time.
#[test]
fn a_click_on_explain_asks_claude_with_the_lost_changes_and_both_versions() {
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let cmds = click(&mut app, at, &Target::ConflictExplain);
    let asks = asked(&cmds);
    assert_eq!(asks.len(), 1, "{cmds:?}");
    let prompt = &asks[0].1;
    assert!(
        prompt.contains("− # A mine") && prompt.contains("+ # A theirs"),
        "the lost changes: {prompt}"
    );
    assert!(
        prompt.contains(FILE) && prompt.contains(BACKUP),
        "both versions: {prompt}"
    );
    let shown = words(&app, at);
    assert!(
        shown.contains("Claude explains") && shown.contains("keep the file"),
        "{shown}"
    );
    assert!(
        place_of(&app, at, &Target::ConflictExplain).is_none(),
        "no button while Claude explains"
    );
    assert!(app.docs.conflicts_view().shows, "the question stays");
}

// WRITE-20, WRITE-37, TICKET-1: the answer of the question shows in the box of the question.
#[test]
fn the_answer_of_claude_shows_in_the_question() {
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Explained {
            ticket,
            answer: Ok("The heading loses the word mine.".into()),
        }),
        at,
    );
    let shown = words(&app, at);
    assert!(
        shown.contains("The heading loses the word mine.") && !shown.contains("Claude explains"),
        "{shown}"
    );
    assert!(
        shown.contains("Which version") && shown.contains("keep the file"),
        "{shown}"
    );
}

// WRITE-20, WRITE-38, TICKET-1: an answer after the choice of a version is old: it shows nowhere, also not
// in a later question of the same file.
#[test]
fn a_late_answer_after_the_choice_is_dropped() {
    let (mut app, at, path) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    step::update(
        &mut app,
        Msg::Key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE)),
        at,
    );
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Explained {
            ticket,
            answer: Ok("old words".into()),
        }),
        at,
    );
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Found {
            path: path.clone(),
            found: Found::Chosen(Side::File),
        }),
        at,
    );
    let versions = Versions {
        file: Version::Text("# A third\n".into()),
        backup: Version::Text(BACKUP.into()),
    };
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Found {
            path,
            found: Found::Both(versions),
        }),
        at,
    );
    step::update(&mut app, Msg::Tick, at);
    let shown = words(&app, at);
    assert!(
        shown.contains("two versions")
            && !shown.contains("old words")
            && !shown.contains("Claude explains"),
        "{shown}"
    );
    assert!(
        place_of(&app, at, &Target::ConflictExplain).is_some(),
        "the new question can ask again"
    );
}

// WRITE-20, WRITE-38, TICKET-1: new versions of the two files make the question new: an answer about the
// old ones is old.
#[test]
fn an_answer_about_older_versions_is_dropped() {
    let (mut app, at, path) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    let versions = Versions {
        file: Version::Text("# A third\n".into()),
        backup: Version::Text(BACKUP.into()),
    };
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Found {
            path,
            found: Found::Both(versions),
        }),
        at,
    );
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Explained {
            ticket,
            answer: Ok("old words".into()),
        }),
        at,
    );
    let shown = words(&app, at);
    assert!(
        !shown.contains("old words") && !shown.contains("Claude explains"),
        "{shown}"
    );
}

// WRITE-20, WRITE-39, FAIL-1, FAIL-6: with no light model, a click asks nothing, and the question says
// that no model can explain and what to do; a failed answer says why.
#[test]
fn with_no_light_model_the_question_says_so() {
    let (mut app, at, _) = asking(None, FILE, BACKUP, 80, 24);
    let cmds = click(&mut app, at, &Target::ConflictExplain);
    assert!(asked(&cmds).is_empty(), "{cmds:?}");
    let shown = words(&app, at);
    assert!(
        shown.contains("no light model") && shown.contains("zendo doctor"),
        "{shown}"
    );
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Explained {
            ticket,
            answer: Err("claude: no answer in 60 s".into()),
        }),
        at,
    );
    let shown = words(&app, at);
    assert!(
        shown.contains("could not explain") && shown.contains("no answer in 60 s"),
        "{shown}"
    );
}

// WRITE-20, OVERLAY-2 (S74-9): long lost lines and a long answer leave the words, the button and
// the answers of the question on a screen of 80 by 24.
#[test]
fn the_question_with_its_button_and_answer_fits_80_by_24() {
    let long = "a long paragraph of the note ".repeat(12);
    let backup = format!("# A mine\n\n{long}1\n\n{long}2\n\n{long}3\n");
    let (mut app, at, _) = asking(Some(api()), "# A theirs\n", &backup, 80, 24);
    let shown = words(&app, at);
    assert!(
        shown.contains("Which version")
            && shown.contains("keep the file")
            && shown.contains("explain"),
        "{shown}"
    );
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    let answer = "The note loses three long paragraphs. ".repeat(30);
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Explained {
            ticket,
            answer: Ok(answer),
        }),
        at,
    );
    let shown = words(&app, at);
    assert!(
        shown.contains("The note loses three")
            && shown.contains("Which version")
            && shown.contains("keep the file"),
        "{shown}"
    );
}

// WRITE-20, TICKET-1: a choice ends the question to Claude; when the choice fails and the
// question comes again, it waits for no old answer: its button asks again.
#[test]
fn a_question_back_after_a_failed_choice_can_ask_again() {
    let (mut app, at, path) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    step::update(
        &mut app,
        Msg::Key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE)),
        at,
    );
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Explained {
            ticket,
            answer: Ok("old words".into()),
        }),
        at,
    );
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Found {
            path,
            found: Found::Failed("the disk is full".into()),
        }),
        at,
    );
    step::update(&mut app, Msg::Tick, at);
    let shown = words(&app, at);
    assert!(
        shown.contains("Which version")
            && !shown.contains("old words")
            && !shown.contains("Claude explains"),
        "{shown}"
    );
    assert!(
        asked(&click(&mut app, at, &Target::ConflictExplain)).len() == 1,
        "the button asks again"
    );
}

/// The answer `result` of the question to the light model with `ticket`.
fn answer(app: &mut App, at: At, ticket: u64, result: Result<String, String>) {
    step::update(
        app,
        Msg::docs(docs::ConflictsNews::Explained {
            ticket,
            answer: result,
        }),
        at,
    );
}

/// The words of the question that shows and of its explanation, as the core gives them.
fn question_words(app: &App) -> String {
    let explanation = conflict::explanation(app).unwrap_or_default();
    format!("{} {explanation}", conflict::question(app).1)
}

// WRITE-20, WRITE-38, TICKET-1 (A7R-5): only the answer with the ticket of the question that runs counts:
// after new versions and a second click, the answer of the first ticket changes nothing.
#[test]
fn the_answer_of_an_old_ticket_is_dropped() {
    let (mut app, at, path) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let first = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    let versions = Versions {
        file: Version::Text("# A third\n".into()),
        backup: Version::Text(BACKUP.into()),
    };
    step::update(
        &mut app,
        Msg::docs(docs::ConflictsNews::Found {
            path,
            found: Found::Both(versions),
        }),
        at,
    );
    let second = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    assert_ne!(first, second);
    answer(&mut app, at, first, Ok("old words".into()));
    let shown = question_words(&app);
    assert!(
        shown.contains("Claude explains") && !shown.contains("old words"),
        "{shown}"
    );
    answer(&mut app, at, second, Ok("new words".into()));
    assert!(
        question_words(&app).contains("Claude: new words"),
        "{}",
        question_words(&app)
    );
}

// WRITE-20, WRITE-37 (A7R-1, A7R-6): the prompt has a bound: each version and the list of the lost changes
// is cut at 20,000 chars, on a char, and the prompt says so; a version of 20,000 chars is whole.
#[test]
fn the_prompt_is_cut_at_its_limits() {
    let whole = "ж".repeat(20_000);
    let (mut app, at, _) = asking(Some(api()), &whole, "# A mine\n", 80, 24);
    let prompt = asked(&click(&mut app, at, &Target::ConflictExplain))[0]
        .1
        .clone();
    assert!(
        prompt.contains(&whole) && !prompt.contains("the rest of the version is not shown"),
        "a version at the limit is whole"
    );
    let over = "漢".repeat(20_001);
    let (mut app, at, _) = asking(Some(api()), &over, &over.replace('漢', "ж"), 80, 24);
    let prompt = asked(&click(&mut app, at, &Target::ConflictExplain))[0]
        .1
        .clone();
    assert!(
        prompt.contains(&"漢".repeat(20_000)) && !prompt.contains(&over),
        "the version is cut"
    );
    assert_eq!(
        prompt
            .matches("the rest of the version is not shown")
            .count(),
        2,
        "{}",
        &prompt[..200]
    );
    let many: String = (0..5_000)
        .map(|n| format!("paragraph {n} of the text of zendo\n\n"))
        .collect();
    let (mut app, at, _) = asking(
        Some(api()),
        "# A theirs\n",
        &format!("# A mine\n\n{many}"),
        80,
        24,
    );
    let prompt = asked(&click(&mut app, at, &Target::ConflictExplain))[0]
        .1
        .clone();
    assert!(
        prompt.contains("the rest of the list of the lost changes is not shown"),
        "the list is cut"
    );
    assert!(
        prompt.chars().count() < 62_000,
        "the prompt has a bound: {}",
        prompt.chars().count()
    );
}

// WRITE-20, OVERLAY-2 (A7R-2, A7R-6): the answer and the error show on one line, the answer cut
// at 600 chars and the error at 200; an answer of 600 chars shows whole; a long error leaves the
// lost changes on 80 by 24.
#[test]
fn the_answer_and_the_error_are_cut_to_one_line() {
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    answer(&mut app, at, ticket, Ok("ё".repeat(600)));
    let shown = question_words(&app);
    assert!(
        shown.contains(&"ё".repeat(600)) && !shown.contains('…'),
        "an answer at the limit is whole"
    );
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    answer(&mut app, at, ticket, Ok("ё".repeat(601)));
    let shown = question_words(&app);
    assert!(
        shown.contains(&format!("{}…", "ё".repeat(600))) && !shown.contains(&"ё".repeat(601)),
        "the answer is cut"
    );
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    answer(
        &mut app,
        at,
        ticket,
        Err(format!(
            "claude: {}",
            "{\"error\": \"overloaded\"}\n".repeat(80)
        )),
    );
    let shown = question_words(&app);
    assert!(
        !shown.contains('\n') && shown.contains("could not explain") && shown.chars().count() < 700,
        "{shown}"
    );
    let screen = draw(&app, at).0.join("\n");
    assert!(
        screen.contains("− # A mine")
            && screen.contains("+ # A theirs")
            && screen.contains("keep the file"),
        "{screen}"
    );
}

// CODEXCLI-4 (A7R-3): the name of the agent fills only the words of zendo: a note and an answer
// that hold `{agent}` or `{cli}` show as they are.
#[test]
fn the_name_of_the_agent_fills_only_the_words_of_zendo() {
    let (mut app, at, _) = asking_at("{cli} {agent}.md", Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    answer(&mut app, at, ticket, Ok("the {agent} heading".into()));
    let shown = question_words(&app);
    assert!(
        shown.contains("{cli} {agent}.md~~") && shown.contains("Claude: the {agent} heading"),
        "{shown}"
    );
}

// WRITE-20, NAMES-21 (A7R-4): while zendo checks the login of the light model, a click asks
// nothing, the question says that zendo still checks, and the button stays; after the check, the
// click asks.
#[test]
fn while_the_light_model_is_checked_the_button_waits() {
    let (mut app, at, _) = asking(None, FILE, BACKUP, 80, 24);
    step::update(
        &mut app,
        Msg::agent(agent::Msg::light_found(Some(api()), None)),
        at,
    );
    assert!(app.agent.light_pending());
    assert!(asked(&click(&mut app, at, &Target::ConflictExplain)).is_empty());
    let shown = question_words(&app);
    assert!(
        shown.contains("still checks") && !shown.contains("no light model"),
        "{shown}"
    );
    assert!(
        place_of(&app, at, &Target::ConflictExplain).is_some(),
        "the button stays"
    );
    step::update(
        &mut app,
        Msg::agent(agent::Msg::light_checked(Some(api()))),
        at,
    );
    assert_eq!(
        asked(&click(&mut app, at, &Target::ConflictExplain)).len(),
        1
    );
}

// WRITE-20, OVERLAY-2 (A7R-11): the answer is cut by its width on the screen: an answer of wide
// chars leaves the lost changes and the answers of the question on 80 by 24.
#[test]
fn a_wide_answer_leaves_the_list_on_the_screen() {
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    answer(&mut app, at, ticket, Ok("漢".repeat(700)));
    let shown = question_words(&app);
    assert!(
        shown.contains(&format!("{}…", "漢".repeat(300))) && !shown.contains(&"漢".repeat(301)),
        "{shown}"
    );
    let screen = draw(&app, at).0.join("\n");
    assert!(
        screen.contains("− # A mine")
            && screen.contains("+ # A theirs")
            && screen.contains("keep the file"),
        "{screen}"
    );
}

// WRITE-20 (A7R-1): the bound of the prompt holds also with a long file name: a name of 255
// chars and each part past its limit give at most 62,000 chars.
#[test]
fn the_prompt_has_a_bound_also_with_a_long_name() {
    let name = format!("{}.md", "a".repeat(252));
    let over = "ж".repeat(30_000);
    let lost: String = (0..5_000)
        .map(|n| format!("paragraph {n} of zendo\n\n"))
        .collect();
    let (mut app, at, _) = asking_at(
        &name,
        Some(api()),
        &over,
        &format!("{over}\n\n{lost}"),
        200,
        60,
    );
    let prompt = asked(&click(&mut app, at, &Target::ConflictExplain))[0]
        .1
        .clone();
    assert!(
        prompt.chars().count() <= 62_000,
        "{}",
        prompt.chars().count()
    );
    assert!(
        prompt.contains("three short sentences"),
        "the instruction stays"
    );
}

// WRITE-20, OVERLAY-2, S77-2 (A7R-20): the answer gets the rows that the screen has left: on 60 by
// 20 a long answer leaves the first lost change of the list and the answers on the screen.
#[test]
fn a_long_answer_leaves_the_first_lost_change_on_a_small_screen() {
    for long in ["word ".repeat(140), "漢".repeat(700)] {
        let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 60, 20);
        let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
        answer(&mut app, at, ticket, Ok(long.clone()));
        let screen = draw(&app, at).0.join("\n");
        assert!(
            screen.contains("− # A mine")
                && screen.contains("+ # A theirs")
                && screen.contains("keep the file"),
            "{screen}"
        );
        assert!(
            screen.contains("Claude: ") && screen.contains("Which version"),
            "{screen}"
        );
        // A7R-31: the last row of the explanation that shows ends with "…": the rest is cut.
        let mark = &long[..3];
        let last = draw(&app, at)
            .0
            .into_iter()
            .rfind(|row| row.contains(mark))
            .expect("a row of the answer");
        assert!(
            last.trim_end()
                .trim_end_matches('│')
                .trim_end()
                .ends_with('…'),
            "{last}"
        );
    }
}

// WRITE-20 (A7R-21): the answer is cut by its grapheme clusters: a flood of chars of no width has
// a bound, and a cut keeps no part of a cluster.
#[test]
fn the_cut_of_the_answer_keeps_whole_clusters_and_bounds_chars_of_no_width() {
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    answer(
        &mut app,
        at,
        ticket,
        Ok(format!("a{}", "\u{200b}".repeat(100_000))),
    );
    // A char of no width counts as a cell: 600 cells hold the letter and 599 of them.
    assert_eq!(question_words(&app).matches('\u{200b}').count(), 599);
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    answer(
        &mut app,
        at,
        ticket,
        Ok(format!("a{}", "\u{301}".repeat(100_000))),
    );
    assert!(
        question_words(&app).len() < 4_000,
        "{}",
        question_words(&app).len()
    );
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    answer(
        &mut app,
        at,
        ticket,
        Ok(format!("{}{}", "a".repeat(599), "🇩🇪🇩🇪")),
    );
    let shown = question_words(&app);
    assert!(
        shown.contains(&format!("{}…", "a".repeat(599))) && !shown.contains('🇩'),
        "{shown}"
    );
}

// WRITE-20 (A7R-22): an answer with no visible text says that the agent gave no answer, and the
// button asks again: white space, control chars (ESC, BEL), and chars of no width, also a flood of
// `U+FE0F` that the cut makes "…".
#[test]
fn an_empty_answer_says_so_and_the_button_comes_back() {
    let flood = "\u{fe0f}".repeat(3_000);
    for empty in [
        "",
        "  \n\t ",
        "\u{200b}",
        "\u{1b}\u{7}",
        &flood,
        "\u{200d}\u{2060}\u{fe0f}",
    ] {
        let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
        let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
        answer(&mut app, at, ticket, Ok(empty.into()));
        assert!(
            question_words(&app).contains("gave no answer"),
            "{empty:?}: {}",
            question_words(&app)
        );
        assert_eq!(
            asked(&click(&mut app, at, &Target::ConflictExplain)).len(),
            1,
            "the button asks again"
        );
    }
}

// WRITE-20, FAIL-1 (A7R-30): on each screen where the button shows, a click gives the words of the
// explanation a row: "explains", the answer and the failure each show. The list gives up its rows
// past the first two before the button goes: at 60 wide the 6 rows of the words, a blank row, the
// first row of the list and the row that counts the rest, a blank row, a row of the explanation,
// the button, a blank row, the answers and the borders take 16 rows, the smallest screen with the
// button; each higher screen shows it too.
#[test]
fn each_screen_with_the_button_has_a_row_for_the_explanation() {
    let mut shown = Vec::new();
    for (width, height) in [60, 80]
        .into_iter()
        .flat_map(|w| (3..=24).map(move |h| (w, h)))
    {
        let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, width, height);
        if place_of(&app, at, &Target::ConflictExplain).is_none() {
            continue;
        }
        shown.push((width, height));
        let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
        assert!(
            words(&app, at).contains("Claude explains"),
            "{width}×{height}: {}",
            words(&app, at)
        );
        answer(
            &mut app,
            at,
            ticket,
            Err("claude: no answer in 60 s".into()),
        );
        assert!(
            words(&app, at).contains("could not explain"),
            "{width}×{height}: {}",
            words(&app, at)
        );
        let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
        answer(&mut app, at, ticket, Ok("The heading loses mine.".into()));
        assert!(
            words(&app, at).contains("Claude: The heading"),
            "{width}×{height}: {}",
            words(&app, at)
        );
    }
    let heights = |width: u16| {
        shown
            .iter()
            .filter(|(w, _)| *w == width)
            .map(|(_, h)| *h)
            .collect::<Vec<u16>>()
    };
    assert_eq!(heights(60), (16..=24).collect::<Vec<u16>>(), "{shown:?}");
    let at_80 = heights(80);
    assert_eq!(
        at_80,
        (at_80.first().copied().unwrap_or(0)..=24).collect::<Vec<u16>>(),
        "{shown:?}"
    );
}

// WRITE-20 (A7R-40): an answer whose visible text comes only after the cut shows no text, so it is
// no answer: the question says so, and the button asks again.
#[test]
fn an_answer_with_its_text_past_the_cut_is_no_answer() {
    let late = [
        format!("{}The heading loses mine.", "\u{200b}".repeat(700)),
        format!("{}a", "\u{fe0f}".repeat(3_000)),
    ];
    for answered in late {
        let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
        let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
        answer(&mut app, at, ticket, Ok(answered));
        assert!(
            question_words(&app).contains("gave no answer"),
            "{}",
            question_words(&app)
        );
        assert_eq!(
            asked(&click(&mut app, at, &Target::ConflictExplain)).len(),
            1,
            "the button asks again"
        );
    }
}

// WRITE-20 (A7R-41): on the smallest screen with the button the explanation has one row; an answer
// of a long token, as Chinese or Japanese text is, starts on the row of the name, so that the row
// shows a part of the answer and not only the name: a token wider than a row, and a sentence of
// 25 chars (50 cells) that fits a row but not the rest of the row of the name.
#[test]
fn a_long_token_of_the_answer_starts_on_the_row_of_the_name() {
    for long in ["漢".repeat(700), format!("{}。", "漢字".repeat(12))] {
        let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 60, 16);
        let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
        answer(&mut app, at, ticket, Ok(long));
        let rows = draw(&app, at).0;
        let named = rows
            .iter()
            .find(|row| row.contains("Claude:"))
            .expect("the row of the name");
        // The test buffer shows the second cell of a wide char as a space.
        assert!(
            named.contains("Claude: 漢") && named.matches('漢').count() > 10,
            "{rows:#?}"
        );
        assert!(
            named
                .trim_end()
                .trim_end_matches('│')
                .trim_end()
                .ends_with('…'),
            "{rows:#?}"
        );
    }
}

// WRITE-20 (A7R-41): an English answer of two rows breaks between its words: the first row ends
// with a whole word.
#[test]
fn an_english_answer_breaks_between_its_words() {
    let told = "The heading of the note loses the word mine, and the first paragraph keeps the text of the version from outside.";
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 80, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    answer(&mut app, at, ticket, Ok(told.into()));
    let rows = draw(&app, at).0;
    let named = rows
        .iter()
        .position(|row| row.contains("Claude:"))
        .expect("the row of the name");
    assert!(
        !rows[named].contains("outside."),
        "the answer takes two rows: {rows:#?}"
    );
    assert!(
        words(&app, at).contains(&format!("Claude: {told}")),
        "{rows:#?}"
    );
}

// WRITE-20 (A7R-60): at 40 by 24 a row of the explanation starts with no closing mark and ends with
// no opening bracket, also inside a token wider than a row.
#[test]
fn no_row_of_the_explanation_starts_with_a_closing_mark() {
    let answers = [
        "The heading 标题被改写了，and two paragraphs 删除了。",
        "The heading changed: 「标」字被改写了，删除了两段，新增了一个列表和三行说明。",
        "The heading changed: a 「标」字被改写了，删除了两段，新增了一个列表和三行说明。",
    ];
    for told in answers {
        let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 40, 24);
        let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
        answer(&mut app, at, ticket, Ok(told.into()));
        let rows = draw(&app, at).0;
        let inside = |row: &String| {
            row.trim_matches(|c: char| c == '│' || c.is_whitespace())
                .to_string()
        };
        assert!(words(&app, at).contains("标"), "{rows:#?}");
        assert!(
            rows.iter()
                .map(inside)
                .all(|row| !row.starts_with(['，', '。', '」']) && !row.ends_with(['「', '（'])),
            "{told}: {rows:#?}"
        );
    }
}

// WRITE-20 (A7R-80): at 40 by 24 a file name inside a Chinese answer stays whole on its row.
#[test]
fn a_file_name_inside_a_chinese_answer_stays_whole() {
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 40, 24);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    answer(
        &mut app,
        at,
        ticket,
        Ok("标题被改写了，删除了README.md中的两段，新增了一个列表和三行说明。".into()),
    );
    let rows = draw(&app, at).0;
    assert!(
        rows.iter().any(|row| row.contains("README.md")),
        "{rows:#?}"
    );
}

// WRITE-20 (A7R-90): on the smallest screen with the button a long path before Chinese text starts
// on the row of the name.
#[test]
fn a_long_path_before_chinese_text_starts_on_the_row_of_the_name() {
    let (mut app, at, _) = asking(Some(api()), FILE, BACKUP, 60, 16);
    let ticket = asked(&click(&mut app, at, &Target::ConflictExplain))[0].0;
    answer(
        &mut app,
        at,
        ticket,
        Ok(
            "src/core/app/conflict/explain/a_very_long_module_name/file_of_it.rs中的函数被改写了。"
                .into(),
        ),
    );
    let rows = draw(&app, at).0;
    assert!(
        rows.iter().any(|row| row.contains("Claude: src/core/app")),
        "{rows:#?}"
    );
}

// COMP-6, WRITE-26, WRITE-23 (S73-1, S73-9): the runtime refuses a delete of a file whose backup
// waits with the path of the backup; the core asks the backups to look at the two files, and the
// status bar says why.
#[test]
fn a_refusal_for_a_backup_that_waits_asks_for_its_look() {
    use crate::core::app::{FileOp, Refusal};
    let mut app = tests::app();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let why = "a.md~~ waits: open a.md to choose".to_string();
    let refused = Msg::FileDone {
        op: FileOp::Delete { path: path.clone() },
        result: Err(Refusal::Waits {
            path: path.clone(),
            why,
        }),
    };
    let commands = step::update(&mut app, refused, times::now());
    assert!(
        commands.iter().any(|c| matches!(
            c,
            Cmd::Docs(docs::Cmd::Conflicts(docs::ConflictsCmd::Look { path: p })) if *p == path
        )),
        "{commands:?}"
    );
    let said = app.status.view().said.unwrap_or_default();
    assert!(
        said.contains("delete failed") && said.contains("a.md~~"),
        "{said}"
    );
}
