//! The messages of the core (docs/zendo/internals/messages.md).
use crate::common;
use crate::common::session_key;
use zendo::core::app::query;

use common::waits::wait_for;
use common::{app, draw, key, repo, typ};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Color;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{env, fs, slice};
use tokio::sync::mpsc;
use tokio::sync::mpsc::UnboundedReceiver;
use zendo::core::agent::{background, link, terms_io};
use zendo::core::app::{Msg, Refusal, fit, info, new, step, sub, wake};
use zendo::core::docs::{LibraryPlain, PlainMsg, TreePlain};
use zendo::core::docs::{editor, library, tree as core_tree, writes};
use zendo::core::screen::status;
use zendo::core::shared::agent as zendo_agent;
use zendo::core::shared::note::Note;
use zendo::core::shared::session;
use zendo::core::shared::session::Snap;
use zendo::core::shared::settings::Settings;
use zendo::core::shared::state;
use zendo::core::shared::tree as docs_tree;
use zendo::core::{agent as core_agent, app as core_app, docs};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime;
use zendo::runtime::platform::clock;
use zendo::runtime::platform::sources::Ptys;
use zendo::runtime::platform::{Driver as App, disk_look, sources, terminal};
use zendo::runtime::screen::pointer::Mouse;
use zendo::setup::state::load as load_state;
use zendo::text::decor::Decor;
use zendo::text::terminal as text_terminal;
use zendo_test_support::test_folder;

fn screen(app: &mut App, at: core_app::At) -> Buffer {
    let mut term = Terminal::new(TestBackend::new(140, 40)).unwrap();
    term.draw(|f| app.draw_at(f, at)).unwrap();
    term.backend().buffer().clone()
}

/// The keys of a short visit: move in the note, and start a selection.
fn keys() -> Vec<KeyEvent> {
    "jjkvj"
        .chars()
        .map(|c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
        .collect()
}

// MSG-3, MSG-4: the same first state and the same messages with the same times give the same
// screen; the core takes the time only from its messages.
#[test]
fn the_same_messages_give_the_same_screen() {
    let files = [(
        "docs/notes/2026-11-18-a.md",
        "# A\n\nfirst line\n\nsecond line\n\nthird line\n",
    )];
    let start = clock::now();
    let run = |name: &str, keys: Vec<KeyEvent>| {
        let root = repo(name, &files);
        let mut app = app(&root);
        let mut at = start;
        for key in keys {
            at.instant += Duration::from_millis(40);
            app.send_at(Msg::Key(key), at);
        }
        at.instant += Duration::from_secs(1);
        app.send_at(Msg::Tick, at);
        let frame = screen(&mut app, at);
        let _ = fs::remove_dir_all(root);
        frame
    };
    let (first, second) = (run("messages-one", keys()), run("messages-two", keys()));
    assert_eq!(first, second);
    assert_ne!(
        first,
        run("messages-none", Vec::new()),
        "the keys changed nothing, so the test shows nothing"
    );
}

// MSG-3, VIEW-11: time is data of the messages. A message of the status bar shows for four
// seconds of message time, with times that are ten days away from the clock of the machine: a
// core that read a clock would keep it, or drop it at once.
#[test]
fn the_time_of_the_core_is_the_time_of_its_messages() {
    // With a structure file, the status bar has room for the message.
    let root = repo(
        "messages-time",
        &[
            ("docs/notes/2026-11-18-a.md", "# A\n\ntext\n"),
            ("project-structure.toml", ""),
        ],
    );
    let mut app = app(&root);
    let mut at = clock::now();
    at.instant += Duration::from_secs(10 * 24 * 3600);
    at.local += chrono::Duration::days(10);
    app.send_at(Msg::Tick, at);
    app.status_msg(status::Msg::Say("the time is data".into()));
    let shows = |app: &mut App, at| {
        screen(app, at)
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>()
            .contains("the time is data")
    };
    at.instant += Duration::from_secs(3);
    app.send_at(Msg::Tick, at);
    assert!(
        shows(&mut app, at),
        "three seconds of message time: the message still shows"
    );
    at.instant += Duration::from_secs(2);
    app.send_at(Msg::Tick, at);
    assert!(
        !shows(&mut app, at),
        "five seconds of message time: the message is gone"
    );
    let _ = fs::remove_dir_all(root);
}

// COMMAND-1, TEXT-2, TEXT-3: the paste key asks for the clipboard with a command, and the text
// comes as a message: into the editor, into the field that has the keys, into the chat input.
// The test gives the clipboard itself: no clipboard of the system is read.
#[tokio::test]
async fn the_clipboard_comes_as_a_message() {
    use zendo::core::app::{Cmd, PasteInto};
    let root = repo(
        "messages-clipboard",
        &[("docs/notes/2026-11-18-a.md", "# A\n\ntext\n")],
    );
    let mut app = app(&root);
    let at = clock::now();
    let pasted = |into, text: &str| Msg::Clipboard {
        into,
        image: None,
        text: Some(text.to_string()),
        files: None,
    };
    app.editor(editor::Msg::WriteNew);
    let commands = app.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL)),
        at,
    );
    assert!(
        commands.iter().any(|c| matches!(
            c,
            Cmd::ReadClipboard {
                into: PasteInto::Editor
            }
        )),
        "{commands:?}"
    );
    app.send_at(pasted(PasteInto::Editor, "from the clipboard"), at);
    assert!(
        query::docs(&app)
            .writer()
            .editor()
            .text()
            .contains("from the clipboard")
    );
    app.open_find();
    app.send_at(pasted(PasteInto::Field, "two\nlines"), at);
    assert_eq!(
        query::docs(&app).find_view().query.text(),
        "two lines",
        "each new line is a space in a field"
    );
    app.send_at(
        Msg::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        at,
    );
    app.open_panel();
    app.send_at(pasted(PasteInto::Chat, "a question"), at);
    assert!(common::input::text(&app).contains("a question"));
    let _ = fs::remove_dir_all(root);
}

// TEXT-18, TEXT-2: the answer of the clipboard takes time, and the user goes on. The keys that
// come after the paste key act after the paste, as they were typed.
#[tokio::test]
async fn the_keys_after_the_paste_key_come_after_the_paste() {
    use zendo::core::app::{Cmd, Focus, PasteInto};
    let root = repo(
        "messages-paste-order",
        &[("docs/notes/2026-11-18-a.md", "# A\n\nfirst\n")],
    );
    let mut app = app(&root);
    let paste_key = || Msg::Key(KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL));
    let pasted = |into| Msg::Clipboard {
        into,
        image: None,
        text: Some("PASTED".to_string()),
        files: None,
    };
    app.open_panel();
    app.focus_on(Focus::Claude);
    typ(&mut app, "look at ");
    let commands = app.commands_of(paste_key(), app.now());
    assert!(
        commands.iter().any(|c| matches!(
            c,
            Cmd::ReadClipboard {
                into: PasteInto::Chat
            }
        )),
        "{commands:?}"
    );
    typ(&mut app, "x");
    assert_eq!(
        common::input::text(&app),
        "look at ",
        "the key waits for the paste"
    );
    app.send_at(pasted(PasteInto::Chat), app.now());
    assert_eq!(common::input::text(&app), "look at PASTEDx");
    let _ = fs::remove_dir_all(root);
}

// TEXT-18: the paste key in write mode, then `esc`, then the clipboard comes: the text
// is in the document and in its file, not in an editor that no file has.
#[tokio::test]
async fn a_paste_whose_answer_comes_after_esc_is_in_the_file() {
    use zendo::core::app::{Focus, Mode, PasteInto};
    const A: &str = "docs/notes/2026-11-18-a.md";
    let root = repo("messages-paste-esc", &[(A, "# A\n\nfirst\n")]);
    let mut app = app(&root);
    app.focus_on(Focus::Note);
    key(&mut app, KeyCode::Char('i'));

    let _ = app.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL)),
        app.now(),
    );
    key(&mut app, KeyCode::Esc);
    assert_eq!(
        query::docs(&app).writer().mode(),
        Mode::Write,
        "esc waits for the paste"
    );
    app.send_at(
        Msg::Clipboard {
            into: PasteInto::Editor,
            image: None,
            text: Some("PASTED".into()),
            files: None,
        },
        app.now(),
    );
    assert_eq!(query::docs(&app).writer().mode(), Mode::Read);
    app.tick();
    assert!(
        fs::read_to_string(root.join(A)).unwrap().contains("PASTED"),
        "the pasted text is in the file"
    );
    let _ = fs::remove_dir_all(root);
}

// TEXT-18: the clipboard gives no answer: after two seconds the keys go on without it.
#[tokio::test]
async fn the_keys_do_not_wait_for_a_clipboard_that_gives_no_answer() {
    use zendo::core::app::Focus;
    let root = repo(
        "messages-paste-late",
        &[("docs/notes/2026-11-18-a.md", "# A\n\nfirst\n")],
    );
    let mut app = app(&root);
    let at = clock::now();
    app.open_panel();
    app.focus_on(Focus::Claude);
    let _ = app.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL)),
        at,
    );
    app.send_at(
        Msg::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        later(at, 10),
    );
    assert_eq!(common::input::text(&app), "");
    assert!(
        wake::next_wake(&app).is_some_and(|wake| wake <= later(at, 2000).instant),
        "the core asks for a wake at the limit"
    );
    app.send_at(Msg::Tick, later(at, 2100));
    assert_eq!(common::input::text(&app), "x");
    let _ = fs::remove_dir_all(root);
}

// CORE-6, CORE-7, ZENDO-2, NOTE-36: `init` gives the first model and the first commands with no IO: the
// first frame draws while no command is done, here for a repository that is not on the disk.
// The commands bring the saved state, the documents and the agent; when the agent has not
// answered after its time limit, the status bar says so.
#[test]
fn the_first_frame_does_not_wait() {
    use zendo::core::app::Config;
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-no-such-repository-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&root);
    let config = Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "no-such-agent".into(),
        user_config: root.join("config.toml"),
        ..Config::default()
    };
    let at = clock::now();
    let (mut core, first) = new::init(
        config,
        &Settings::default(),
        core_app::Machine::default(),
        at,
        runtime::platform::app_identity(),
        true,
    );
    the_first_commands_bring_the_state_the_documents_and_the_agent(&first);
    let first_frame = frame_text(&mut core, at);
    assert!(
        !first_frame.contains("does not answer"),
        "the first frame, with no answer of a command"
    );
    // The documents have not come: the frame says that zendo reads them, not that there is none,
    // in the note pane and in the notes view of the tree.
    assert!(
        first_frame.contains("Reading the notes") && !first_frame.contains("No notes yet"),
        "{first_frame}"
    );
    tree_msg(&mut core, core_tree::Msg::Toggle);
    tree_msg(&mut core, core_tree::Msg::ShowView(docs_tree::View::Notes));
    let with_tree = frame_text(&mut core, at);
    assert_eq!(
        with_tree.matches("Reading the notes").count(),
        2,
        "the note pane and the tree: {with_tree}"
    );
    let ticket = load_ticket(&first);
    step::update(
        &mut core,
        Msg::docs(library::News::Loaded {
            ticket: ticket.expect("a load of the documents"),
            notes: Vec::new(),
            gone: Vec::new(),
            busy: Vec::new(),
        }),
        at,
    );
    assert!(
        frame_text(&mut core, at).contains("No notes yet"),
        "the documents came, and there is none"
    );
    assert!(!root.exists(), "no step of the core made a file");
    the_agent_does_not_answer_after_its_time_limit(&mut core, at);
}

/// The first commands bring the saved state, the documents and the agent.
fn the_first_commands_bring_the_state_the_documents_and_the_agent(first: &[core_app::Cmd]) {
    use zendo::core::app::Cmd;
    let asks = |want: fn(&Cmd) -> bool| first.iter().any(want);
    assert!(
        asks(|c| matches!(c, Cmd::LoadState { .. })),
        "the saved state: {first:?}"
    );
    assert!(
        asks(|c| matches!(
            c,
            Cmd::Docs(docs::Cmd::Library(library::Cmd::LoadNotes { .. }))
        )),
        "the documents: {first:?}"
    );
    assert!(
        asks(|c| matches!(
            c,
            Cmd::Agent(core_agent::Cmd::Link(link::Cmd::StartAgent { .. }))
        )),
        "the agent: {first:?}"
    );
}

/// The text of a frame of 140 x 30 cells of `core` at `at`, after the size of the terminal.
fn frame_text(core: &mut core_app::App, at: core_app::At) -> String {
    let mut term = Terminal::new(TestBackend::new(140, 30)).unwrap();
    step::update(
        core,
        Msg::Resize {
            width: 140,
            height: 30,
        },
        at,
    );
    term.draw(|f| drop(fit::draw(core, f, at, Decor::none())))
        .unwrap();
    term.backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>()
}

/// When the agent has not answered 61 s after `at`, past its time limit, the status bar says so.
fn the_agent_does_not_answer_after_its_time_limit(core: &mut core_app::App, at: core_app::At) {
    let mut late = at;
    late.instant += Duration::from_secs(61);
    late.local += chrono::Duration::seconds(61);
    step::update(core, Msg::Tick, late);
    assert!(
        frame_text(core, late).contains("does not answer"),
        "after the time limit, the status bar says that the agent does not answer"
    );
    // FAIL-4: the failure of the agent is a warning, in the color of a warning.
    let mut term = Terminal::new(TestBackend::new(140, 30)).unwrap();
    term.draw(|f| drop(fit::draw(core, f, late, Decor::none())))
        .unwrap();
    let (_, color) = status_text(term.backend().buffer(), "this agent does not answer");
    assert_eq!(
        color,
        Some(info::theme(core).danger),
        "the color of a warning"
    );
}

/// The ticket of the load of the documents that `commands` ask for.
fn load_ticket(commands: &[core_app::Cmd]) -> Option<core_app::Ticket> {
    commands.iter().find_map(|c| {
        if let core_app::Cmd::Docs(docs::Cmd::Library(library::Cmd::LoadNotes { ticket, .. })) = c {
            Some(*ticket)
        } else {
            None
        }
    })
}

/// A core that no runtime serves, for a repository that is not on the disk, and its first time.
fn bare(name: &str) -> (core_app::App, core_app::At, PathBuf) {
    let root =
        test_folder::own(env::temp_dir().join(format!("zendo-bare-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&root);
    let config = core_app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "no-such-agent".into(),
        user_config: root.join("config.toml"),
        ..Default::default()
    };
    let at = clock::now();
    let (core, _) = new::init(
        config,
        &Settings::default(),
        core_app::Machine::default(),
        at,
        runtime::platform::app_identity(),
        false,
    );
    (core, at, root)
}

fn note(root: &Path, name: &str, body: &str, at: core_app::At) -> Note {
    Note::of(
        &root.join("docs/notes").join(name),
        body.to_string(),
        at.local,
    )
}

// TICKET-1, TICKET-5: the core applies the result of a command only if the model still waits
// for it: the answer of an older load of the documents does not show after a newer load.
#[test]
fn a_late_answer_of_an_old_request_does_not_show() {
    use zendo::core::app::Cmd;
    let (mut core, at, root) = bare("late");
    let ticket = |commands: Vec<Cmd>| {
        commands.into_iter().find_map(|c| {
            if let Cmd::Docs(docs::Cmd::Library(library::Cmd::LoadNotes { ticket, .. })) = c {
                Some(ticket)
            } else {
                None
            }
        })
    };
    let old = ticket(reload(&mut core)).expect("the first load");
    let new = ticket(reload(&mut core)).expect("the second load");
    step::update(
        &mut core,
        Msg::docs(library::News::Loaded {
            ticket: new,
            notes: vec![note(&root, "2026-11-20-new.md", "# New\n", at)],
            gone: Vec::new(),
            busy: Vec::new(),
        }),
        at,
    );
    step::update(
        &mut core,
        Msg::docs(library::News::Loaded {
            ticket: old,
            notes: vec![note(&root, "2026-11-19-old.md", "# Old\n", at)],
            gone: Vec::new(),
            busy: Vec::new(),
        }),
        at,
    );
    let titles: Vec<String> = query::docs(&core)
        .titles()
        .into_iter()
        .map(|(_, title)| title)
        .collect();
    assert_eq!(titles, ["New"], "the answer of the older load is dropped");
}

/// The messages of a short scenario, made new for each play: the documents come, the user
/// writes into a note and leaves write mode, the agent tells its name and says something, and
/// ticks pass. Each message has its time.
fn scenario(root: &Path, start: core_app::At, notes: core_app::Ticket) -> Vec<(Msg, core_app::At)> {
    use zendo::core::shared::agent::Event;
    let after = |ms: u64| {
        let mut at = start;
        at.instant += Duration::from_millis(ms);
        at.local += chrono::Duration::milliseconds(ms as i64);
        at
    };
    let key = |code| Msg::Key(KeyEvent::new(code, KeyModifiers::NONE));
    let mut log = vec![(
        Msg::docs(library::News::Loaded {
            ticket: notes,
            notes: vec![note(root, "2026-11-20-a.md", "# A\n\nfirst line\n", start)],
            gone: Vec::new(),
            busy: Vec::new(),
        }),
        after(1),
    )];
    log.push((key(KeyCode::Char('i')), after(100)));
    log.extend(
        "more"
            .chars()
            .enumerate()
            .map(|(i, c)| (key(KeyCode::Char(c)), after(200 + 50 * i as u64))),
    );
    log.push((Msg::Tick, after(2500)));
    log.push((key(KeyCode::Esc), after(2600)));
    log.push((
        Msg::agent(Event::Ready {
            agent: "mock".into(),
            can_load: false,
            can_image: false,
            can_fork: false,
        }),
        after(2700),
    ));
    log.push((
        Msg::agent(Event::Text {
            key: session_key(0),
            text: "an answer".into(),
        }),
        after(2800),
    ));
    log.push((Msg::Tick, after(9000)));
    log
}

// MSG-4: the same first model and the same sequence of messages give the same model and the
// same commands: a record of keys, answers of the agent and timers, played two times.
#[test]
fn a_replayed_log_gives_the_same_state() {
    use zendo::core::app::Cmd;
    let play = || {
        let (mut core, at, root) = bare("replay");
        let ticket = reload(&mut core)
            .into_iter()
            .find_map(|c| {
                if let Cmd::Docs(docs::Cmd::Library(library::Cmd::LoadNotes { ticket, .. })) = c {
                    Some(ticket)
                } else {
                    None
                }
            })
            .expect("a load");
        (core, at, root, ticket)
    };
    let (mut one, at, root, ticket) = play();
    let (mut two, _, _, same) = play();
    assert_eq!(ticket, same, "the same first model gives the same ticket");
    let run = |core: &mut core_app::App| {
        let commands: Vec<String> = scenario(&root, at, ticket)
            .into_iter()
            .map(|(msg, at)| format!("{:?}", step::update(core, msg, at)))
            .collect();
        let mut term = Terminal::new(TestBackend::new(140, 40)).unwrap();
        let end = scenario(&root, at, ticket)
            .last()
            .map(|(_, at)| *at)
            .unwrap();
        step::update(
            core,
            Msg::Resize {
                width: 140,
                height: 40,
            },
            end,
        );
        term.draw(|f| drop(fit::draw(core, f, end, Decor::none())))
            .unwrap();
        (commands, term.backend().buffer().clone())
    };
    // The second core starts at the time of the first one: `init` took the time of its own start.
    step::update(&mut two, Msg::Tick, at);
    step::update(&mut one, Msg::Tick, at);
    let (first, second) = (run(&mut one), run(&mut two));
    assert_eq!(first.0, second.0, "the two lists of commands are equal");
    assert!(
        first.0.iter().any(|c| c.contains("Writes(Write {")),
        "the scenario writes a document: {:#?}",
        first.0
    );
    assert_eq!(first.1, second.1, "the two models give the same screen");
}

/// The time `ms` after `at`.
fn later(at: core_app::At, ms: u64) -> core_app::At {
    core_app::At {
        instant: at.instant + Duration::from_millis(ms),
        local: at.local + chrono::Duration::milliseconds(ms as i64),
    }
}

// SUB-3, VIEW-11, KEYMAP-9, SUB-9, SYNTAX-5: a model at rest waits for no time, asks for no frame,
// and listens only to the disk and to the plugin folder of the syntaxes: no message comes while
// nothing changes. A timed change names its
// time, the timer message at that time does it, and then the model is at rest again.
#[test]
fn nothing_runs_while_nothing_changes() {
    use zendo::core::app::Sub;
    let (mut core, at, root) = bare("rest");
    let ticket = load_ticket(&reload(&mut core)).expect("a load");
    step::update(
        &mut core,
        Msg::docs(library::News::Loaded {
            ticket,
            notes: vec![note(&root, "2026-11-20-a.md", "# A\n\nfirst line\n", at)],
            gone: Vec::new(),
            busy: Vec::new(),
        }),
        at,
    );
    let rest = later(at, 1000);
    step::update(&mut core, Msg::Tick, rest);
    assert_eq!(
        (wake::next_wake(&core), wake::frame_wait(&core)),
        (None, None),
        "at rest: no timer and no frame"
    );
    assert!(
        matches!(
            &sub::subscriptions(&core)[..],
            [Sub::Disk(_), Sub::Syntaxes(_)]
        ),
        "the disk and the syntaxes are the only sources"
    );
    a_message_of_the_status_bar_goes_after_its_time(&mut core, rest);
    a_change_in_write_mode_is_saved_after_a_pause(&mut core, rest);
}

/// A message of the status bar at `rest` goes after its time: the timer message ends it.
fn a_message_of_the_status_bar_goes_after_its_time(core: &mut core_app::App, rest: core_app::At) {
    let said = status::Msg::Say("a message".into());
    step::update(core, Msg::Status(said), rest);
    // The step of the message settles the model at its timer, in the same instant: the next wake
    // is the end of the message.
    step::update(core, Msg::Tick, rest);
    let end = wake::next_wake(core).expect("the message has an end");
    let shows = end.duration_since(rest.instant);
    assert!(
        shows > Duration::from_secs(3) && shows < Duration::from_secs(5),
        "{shows:?}"
    );
    step::update(core, Msg::Tick, later(rest, shows.as_millis() as u64 + 1));
    assert!(
        query::status(core).view().said.is_none() && wake::next_wake(core).is_none(),
        "the timer message ended it"
    );
}

/// A change of the text in write mode 10 s after `rest` is saved after a pause, with no key.
fn a_change_in_write_mode_is_saved_after_a_pause(core: &mut core_app::App, rest: core_app::At) {
    let typed = later(rest, 10_000);
    step::update(
        core,
        Msg::Key(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE)),
        typed,
    );
    step::update(
        core,
        Msg::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        typed,
    );
    step::update(core, Msg::Tick, later(typed, 300));
    let save = wake::next_wake(core)
        .expect("the pause before the save has an end")
        .duration_since(typed.instant);
    assert!(
        save > Duration::from_millis(1400) && save < Duration::from_millis(1700),
        "{save:?}"
    );
    let commands = step::update(core, Msg::Tick, later(typed, save.as_millis() as u64 + 1));
    assert!(
        commands.iter().any(|c| matches!(
            c,
            core_app::Cmd::Docs(docs::Cmd::Writes(writes::Cmd::Write { .. }))
        )),
        "the timer message saves: {commands:?}"
    );
}

// SUB-1, SUB-3: the open tree is a subscription: the core asks for one scan when the tree opens,
// and for no timed scan after it. A change of the files comes from the source, as a message.
#[test]
fn the_open_tree_is_a_source_and_not_a_timer() {
    use zendo::core::app::Sub;
    let (mut core, at, _root) = bare("tree-source");
    let closed = sub::subscriptions(&core);
    assert!(
        !closed.iter().any(|sub| matches!(sub, Sub::Tree(_))),
        "the tree is closed: no source"
    );
    let mut asked = scans_of(&tree_msg(&mut core, core_tree::Msg::Toggle));
    asked.extend(scans_of(&step::update(&mut core, Msg::Tick, later(at, 10))));
    let [scan] = &asked[..] else {
        panic!("one scan when the tree opens: {asked:?}")
    };
    let found = |files: &[&str]| scanned(scan, files);
    step::update(
        &mut core,
        Msg::docs(core_tree::News::Scanned(Box::new(found(&[
            "docs/notes/a.md",
        ])))),
        later(at, 20),
    );
    assert!(
        sub::subscriptions(&core)
            .iter()
            .any(|sub| matches!(sub, Sub::Tree(watched) if watched == scan)),
        "the source scans what the tree shows"
    );
    // A minute with no event: no timer of the tree, and no scan.
    let rest = later(at, 1000);
    let commands = step::update(&mut core, Msg::Tick, rest);
    assert!(
        scans_of(&commands).is_empty() && wake::next_wake(&core).is_none(),
        "{commands:?} {:?}",
        wake::next_wake(&core)
    );
    let commands = step::update(&mut core, Msg::Tick, later(at, 60_000));
    assert!(
        scans_of(&commands).is_empty() && wake::next_wake(&core).is_none(),
        "no timed scan: {commands:?}"
    );
    // The source found one more file.
    step::update(
        &mut core,
        Msg::docs(core_tree::News::Scanned(Box::new(found(&[
            "docs/notes/a.md",
            "docs/notes/b.md",
        ])))),
        later(at, 61_000),
    );
    assert_eq!(
        query::docs(&core).tree_view().files.len(),
        2,
        "the answer of the source shows"
    );
    tree_msg(&mut core, core_tree::Msg::Toggle);
    assert!(
        !sub::subscriptions(&core)
            .iter()
            .any(|sub| matches!(sub, Sub::Tree(_))),
        "the tree closed: the source stops"
    );
}

/// The scans of the tree that `commands` ask for.
fn scans_of(commands: &[core_app::Cmd]) -> Vec<docs_tree::Scan> {
    commands
        .iter()
        .filter_map(|c| {
            if let core_app::Cmd::Docs(docs::Cmd::Tree(core_tree::Cmd::ScanTree(scan))) = c {
                Some(scan.clone())
            } else {
                None
            }
        })
        .collect()
}

/// The answer of the `scan` that found the `files`.
fn scanned(scan: &docs_tree::Scan, files: &[&str]) -> docs_tree::Scanned {
    docs_tree::Scanned {
        scan: scan.clone(),
        files: files.iter().map(Into::into).collect(),
        dirs: Vec::new(),
        notes_files: Vec::new(),
        named_files: Vec::new(),
        changes: None,
        made: Default::default(),
        against: None,
    }
}

// LAYOUT-4: the size of the terminal comes into the model in a message.
#[test]
fn the_size_of_the_terminal_comes_as_a_message() {
    let (mut core, at, _root) = bare("resize");
    step::update(
        &mut core,
        Msg::Resize {
            width: 132,
            height: 43,
        },
        at,
    );
    assert_eq!(
        (query::screen(&core).width, query::screen(&core).height),
        (132, 43)
    );
    step::update(
        &mut core,
        Msg::Resize {
            width: 80,
            height: 24,
        },
        later(at, 10),
    );
    assert_eq!(
        (query::screen(&core).width, query::screen(&core).height),
        (80, 24)
    );
}

/// A fake service of the screens: it records each start and each stop of a source.
#[derive(Default)]
struct Screens(Vec<String>);

impl Ptys for Screens {
    fn start(&mut self, n: usize) {
        self.0.push(format!("start {n}"));
    }

    fn stop(&mut self, n: usize) {
        self.0.push(format!("stop {n}"));
    }
}

fn claude() -> session::Command {
    session::Command {
        program: "claude".into(),
        args: Vec::new(),
        claude: true,
        codex: None,
    }
}

// SUB-1, SUB-2: the model alone decides which sources run. The user opens the session of
// agent session 1 on the full screen and a terminal in the chat pane, closes the first and then
// the second: each screen has its source while it shows, and the source of the terminal is not
// started again when the session closes.
#[test]
fn the_model_decides_which_sources_run() {
    use zendo::runtime::platform::sources::PtySubs;
    let (mut core, at, root) = bare("sources");
    let (mut subs, mut service) = (PtySubs::default(), Screens::default());
    let terminal = text_terminal::shell(0);
    let mut step_screens = |core: &mut core_app::App, service: &mut Screens| {
        step::update(core, Msg::Tick, at);
        subs.sync(&sub::subscriptions(core), service);
    };
    step_screens(&mut core, &mut service);
    agent(
        &mut core,
        core_agent::Msg::Terms(terms_io::Msg::Open {
            n: 1,
            command: claude(),
            id: "id-1".into(),
            prompt: None,
            root: root.clone(),
        }),
    );
    agent(
        &mut core,
        core_agent::Msg::Terms(terms_io::Msg::View(Some(1))),
    );
    step_screens(&mut core, &mut service);
    agent(
        &mut core,
        core_agent::Msg::Terms(terms_io::Msg::OpenShell {
            i: 0,
            root: root.clone(),
        }),
    );
    agent(
        &mut core,
        core_agent::Msg::Terms(terms_io::Msg::Pane(Some(terminal))),
    );
    step_screens(&mut core, &mut service);
    agent(&mut core, core_agent::Msg::Terms(terms_io::Msg::View(None)));
    step_screens(&mut core, &mut service);
    agent(&mut core, core_agent::Msg::Terms(terms_io::Msg::Pane(None)));
    step_screens(&mut core, &mut service);
    assert_eq!(
        service.0,
        [
            "start 1".to_string(),
            format!("start {terminal}"),
            "stop 1".to_string(),
            format!("stop {terminal}")
        ]
    );
}

// SUB-3: the core does not poll a source. While the source of an open session is quiet, timers
// and keys give it no call and the core gets no message of the session; when the source sends
// one output, one message comes, and the model has the screen.
#[test]
fn a_source_pushes_its_events() {
    use zendo::runtime::platform::sources::PtySubs;
    let (mut core, at, root) = bare("push");
    let (mut subs, mut service) = (PtySubs::default(), Screens::default());
    agent(
        &mut core,
        core_agent::Msg::Terms(terms_io::Msg::Open {
            n: 1,
            command: claude(),
            id: "id-1".into(),
            prompt: None,
            root: root.clone(),
        }),
    );
    agent(
        &mut core,
        core_agent::Msg::Terms(terms_io::Msg::View(Some(1))),
    );
    subs.sync(&sub::subscriptions(&core), &mut service);
    for ms in [300, 600, 900] {
        step::update(&mut core, Msg::Tick, later(at, ms));
        step::update(
            &mut core,
            Msg::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
            later(at, ms + 10),
        );
        subs.sync(&sub::subscriptions(&core), &mut service);
    }
    assert_eq!(
        service.0,
        ["start 1"],
        "the quiet source got no call after its start"
    );
    assert_eq!(
        query::agent(&core).screen_text(1),
        "",
        "the core got no message of the session"
    );
    let mut printed = vt100::Parser::new(5.try_into().unwrap(), 40.try_into().unwrap(), 0);
    printed.process(b"one output");
    step::update(
        &mut core,
        Msg::agent(terms_io::News::Screens(vec![(
            1,
            Snap::of(printed.screen()),
        )])),
        later(at, 1000),
    );
    assert_eq!(query::agent(&core).screen_text(1), "one output");
}

/// A fake service of the screens: the test has no terminal.
struct NoScreens;

impl Ptys for NoScreens {
    fn start(&mut self, _: usize) {}
    fn stop(&mut self, _: usize) {}
}

/// The next message of `inbox`, at most `WITHIN`; the failure names `what`.
fn next_in(inbox: &mut UnboundedReceiver<Msg>, what: &str) -> Msg {
    wait_for(what, || inbox.try_recv().map_err(|e| e.to_string()))
}

// SUB-3, TICKET-1: the core asks for a look of its own when a new path comes on the screen, and
// its answer tells the core of a note. The note goes before the next look of the disk source:
// the source tells it, so that the core does not keep a note that is gone.
#[test]
fn a_look_of_the_core_does_not_hide_a_change_from_the_source() {
    use zendo::core::app::Cmd;
    let (mut core, root) = core_of_a_repository_with_a_note();
    let (sink, mut inbox) = mpsc::unbounded_channel();
    let mut sources = sources::Sources::new(sink);
    sources.sync(&sub::subscriptions(&core), &mut NoScreens);
    let first = next_in(&mut inbox, "the first look of the source");
    step::update(&mut core, first, clock::now());
    sources.sync(&sub::subscriptions(&core), &mut NoScreens);
    // A note comes, and a path that no look has told about comes on the screen.
    fs::write(root.join("docs/notes/2026-11-20-b.md"), "# B\n").unwrap();
    let watched = |core: &core_app::App| {
        sub::subscriptions(core).into_iter().find_map(|s| {
            if let core_app::Sub::Disk(look) = s {
                Some(look.number)
            } else {
                None
            }
        })
    };
    let before = watched(&core).expect("the disk is a subscription");
    let mut state = load_state(&root);
    state.recent.push(state::Opened {
        path: "docs/other.md".into(),
        at: chrono::Local::now(),
    });
    let saved = core_app::Saved {
        state: Box::new(state),
        logs: Box::default(),
    };
    let commands = step::update(&mut core, Msg::StateLoaded(saved), clock::now());
    let look = commands
        .iter()
        .find_map(|c| {
            if let Cmd::Docs(docs::Cmd::Library(library::Cmd::LookAtDisk(look))) = c {
                Some(look.clone())
            } else {
                None
            }
        })
        .expect("a look of the core");
    assert!(
        look.exist.iter().any(|p| p.ends_with("docs/other.md")),
        "the look names the new path of the screen: {:?}",
        look.exist
    );
    // Each look of the core has a number of its own, and the source looks with it from now on:
    // the next look of the source is new to it, whatever the source told before.
    assert!(
        look.number > before && watched(&core) == Some(look.number),
        "the look of the core {}, the source {before} and then {:?}",
        look.number,
        watched(&core)
    );
    sources.sync(&sub::subscriptions(&core), &mut NoScreens);
    let seen = disk_look::look(&look);
    assert_eq!(seen.notes.0, 2);
    let commands = step::update(
        &mut core,
        Msg::docs(library::News::Seen(Box::new(seen))),
        clock::now(),
    );
    let commands = loads_after(&mut core, commands);
    assert!(
        commands.iter().any(|c| matches!(
            c,
            Cmd::Docs(docs::Cmd::Library(library::Cmd::LoadNotes { .. }))
        )),
        "the core saw the new note: {commands:?}"
    );
    the_core_loads_again_when_the_note_goes(&mut core, &mut inbox, &root);
}

/// A core with no runtime for a repository with one note on the disk, and the folder of the
/// repository.
fn core_of_a_repository_with_a_note() -> (core_app::App, PathBuf) {
    let root =
        test_folder::own(env::temp_dir().join(format!("zendo-core-look-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    fs::write(root.join("docs/notes/2026-11-20-a.md"), "# A\n").unwrap();
    let config = core_app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "no-such-agent".into(),
        user_config: root.join("config.toml"),
        ..core_app::Config::default()
    };
    let (core, _) = new::init(
        config,
        &Settings::default(),
        core_app::Machine::default(),
        clock::now(),
        runtime::platform::app_identity(),
        false,
    );
    (core, root)
}

/// The note `b` goes before the next look of the source: the source tells it in the `inbox`, and
/// the core loads the notes again. The folder `root` goes.
fn the_core_loads_again_when_the_note_goes(
    core: &mut core_app::App,
    inbox: &mut UnboundedReceiver<Msg>,
    root: &Path,
) {
    fs::remove_file(root.join("docs/notes/2026-11-20-b.md")).unwrap();
    let told = wait_for("the source tells the disk with one note", || match next_in(
        inbox,
        "a look of the source",
    ) {
        Msg::Docs(docs::News::Library(library::News::Seen(seen))) if seen.notes.0 == 1 => Ok(seen),
        _ => Err("another message".into()),
    });
    let _ = fs::remove_dir_all(root);
    let commands = step::update(core, Msg::docs(library::News::Seen(told)), clock::now());
    let commands = loads_after(core, commands);
    assert!(
        commands.iter().any(|c| matches!(
            c,
            core_app::Cmd::Docs(docs::Cmd::Library(library::Cmd::LoadNotes { .. }))
        )),
        "the core loads the notes again: {commands:?}"
    );
}

/// The commands of a step that saw a change of the notes: while a load waits, the change asks for
/// the next load at the answer of that load (S75-1), which the test gives.
fn loads_after(core: &mut core_app::App, commands: Vec<core_app::Cmd>) -> Vec<core_app::Cmd> {
    let asked = commands.iter().any(|c| {
        matches!(
            c,
            core_app::Cmd::Docs(docs::Cmd::Library(library::Cmd::LoadNotes { .. }))
        )
    });
    match query::docs(core).waiting_load().filter(|_| !asked) {
        Some(ticket) => step::update(
            core,
            Msg::docs(library::News::Loaded {
                ticket,
                notes: Vec::new(),
                gone: Vec::new(),
                busy: Vec::new(),
            }),
            clock::now(),
        ),
        None => commands,
    }
}

/// A message of the agent group to a bare core, as its parent sends one; the commands that it asks
/// for are not done.
fn agent(core: &mut core_app::App, msg: core_agent::Msg) {
    let at = query::now(core);
    drop(step::update(core, Msg::agent(msg), at));
}

/// A message of the tree to a bare core, at the time of the model, as a key or a click sends it:
/// the commands of the step.
fn tree_msg(core: &mut core_app::App, msg: core_tree::Msg) -> Vec<core_app::Cmd> {
    let at = query::now(core);
    let plain = TreePlain::try_from(msg).expect("a request of a test");
    step::update(core, Msg::docs(PlainMsg::Tree(plain)), at)
}

/// The documents are read again, at the time of the model: the commands of the step.
fn reload(core: &mut core_app::App) -> Vec<core_app::Cmd> {
    let at = query::now(core);
    let msg = Msg::docs(PlainMsg::Library(LibraryPlain::Reload));
    step::update(core, msg, at)
}

/// The message of the status bar, or no text.
fn flash(core: &core_app::App) -> String {
    query::status(core).view().said.unwrap_or_default()
}

// FAIL-1, FAIL-4: a notes folder that the runtime cannot read keeps the documents of the model;
// the failure shows once, until a load passes.
#[test]
fn a_notes_folder_that_cannot_be_read_keeps_the_notes() {
    let (mut core, at, root) = bare("notes-failed");
    let reload = |core: &mut core_app::App| load_ticket(&reload(core)).expect("a load");
    let ticket = reload(&mut core);
    step::update(
        &mut core,
        Msg::docs(library::News::Loaded {
            ticket,
            notes: vec![note(&root, "2026-11-20-a.md", "# A\n", at)],
            gone: Vec::new(),
            busy: Vec::new(),
        }),
        at,
    );
    let ticket = reload(&mut core);
    step::update(
        &mut core,
        Msg::docs(library::News::LoadFailed {
            ticket,
            error: "cannot read docs/notes: Permission denied".into(),
        }),
        at,
    );
    assert_eq!(query::docs(&core).titles().len(), 1, "the note stays");
    assert_eq!(
        flash(&core),
        "the notes stay as they were: cannot read docs/notes: Permission denied"
    );
    let at = later(at, 10_000);
    step::update(&mut core, Msg::Tick, at);
    let ticket = reload(&mut core);
    step::update(
        &mut core,
        Msg::docs(library::News::LoadFailed {
            ticket,
            error: "cannot read docs/notes: Permission denied".into(),
        }),
        at,
    );
    assert_eq!(
        (query::docs(&core).titles().len(), flash(&core)),
        (1, String::new()),
        "the same failure shows once"
    );
    let ticket = reload(&mut core);
    step::update(
        &mut core,
        Msg::docs(library::News::Loaded {
            ticket,
            notes: vec![note(&root, "2026-11-20-a.md", "# A\n", at)],
            gone: Vec::new(),
            busy: Vec::new(),
        }),
        at,
    );
    let ticket = reload(&mut core);
    step::update(
        &mut core,
        Msg::docs(library::News::LoadFailed {
            ticket,
            error: "gone".into(),
        }),
        at,
    );
    assert_eq!(
        flash(&core),
        "the notes stay as they were: gone",
        "a load passed: the next failure shows"
    );
}

// FAIL-1, FAIL-4: a write of a file of zendo that fails shows once, until a write passes.
#[test]
fn a_failed_write_of_a_file_of_zendo_shows_once() {
    use zendo::core::app::Own;
    let (mut core, at, _) = bare("write-failed");
    let wrote = |core: &mut core_app::App, failure: Option<&str>, at| {
        step::update(
            core,
            Msg::Wrote {
                file: Own::State,
                failure: failure.map(str::to_string),
            },
            at,
        );
    };
    wrote(&mut core, Some("disk full"), at);
    assert_eq!(flash(&core), "the state of zendo is not saved: disk full");
    let at = later(at, 10_000);
    step::update(&mut core, Msg::Tick, at);
    assert_eq!(flash(&core), "", "the message is gone after its time");
    wrote(&mut core, Some("disk full"), at);
    assert_eq!(
        flash(&core),
        "",
        "the second failure in a row does not show again"
    );
    wrote(&mut core, None, at);
    wrote(&mut core, Some("disk full"), at);
    assert_eq!(
        flash(&core),
        "the state of zendo is not saved: disk full",
        "a write passed: the next failure shows"
    );
    step::update(
        &mut core,
        Msg::Wrote {
            file: Own::Logs,
            failure: Some("no space".into()),
        },
        at,
    );
    assert_eq!(
        flash(&core),
        "the undo history is not saved: no space",
        "each file has its own failure"
    );
}

// COMMAND-2, FAIL-1, COMP-6: the program of a terminal did not start: the root gives the news to
// the terminals in the agent group, the model has no terminal in its slot, and the status bar says
// why.
#[test]
fn a_program_that_did_not_start_leaves_no_terminal() {
    use zendo::core::agent::terms_io::Msg as Io;
    let (mut core, at, root) = bare("term-failed");
    let slot = text_terminal::shell(0);
    agent(
        &mut core,
        core_agent::Msg::Terms(Io::OpenShell {
            i: 0,
            root: root.clone(),
        }),
    );
    assert!(
        query::agent(&core).slot_runs(slot),
        "the model waits for the shell"
    );
    step::update(
        &mut core,
        Msg::agent(terms_io::News::Failed {
            n: slot,
            error: "No such file or directory".into(),
        }),
        at,
    );
    assert!(
        !query::agent(&core).slot_runs(slot),
        "no terminal in the slot"
    );
    assert_eq!(
        flash(&core),
        "could not start the shell: No such file or directory"
    );
}

// BG-3, COMP-5: the runtime did not signal a group that is not a background process: the root
// gives the answer to the background processes, and the status bar says so.
#[test]
fn a_refused_stop_shows_in_the_status_bar() {
    let (mut core, at, _) = bare("stop-refused");
    step::update(
        &mut core,
        Msg::leaving(background::Msg::Refused {
            pgid: 1,
            label: "npm run dev".into(),
        }),
        at,
    );
    assert_eq!(
        flash(&core),
        "zendo did not stop npm run dev: its group 1 is not a background process"
    );
}

// BG-1, COMP-3, COMP-5: a scan of the runtime goes to the background processes, which ask the
// root to place its new groups; the root gives each to a thread, here the chat that shows, as no
// session runs the group and no command step started before it.
#[test]
fn a_scan_places_its_new_group_in_a_thread() {
    use zendo::core::shared::procs::Proc;
    let (mut core, at, _) = bare("scan-places");
    let proc = |pid, ppid, args: &str| Proc {
        pid,
        ppid,
        pgid: pid,
        secs: 0,
        args: args.into(),
    };
    let procs = vec![proc(10, 1, "agent"), proc(20, 10, "sh -c sleep 9")];
    let scan = background::Msg::Procs {
        me: 1,
        procs,
        exist: Vec::new(),
    };
    step::update(&mut core, Msg::leaving(scan), at);
    let found: Vec<_> = query::leaving(&core)
        .background()
        .list()
        .iter()
        .map(|b| (b.pgid, b.label.clone(), b.key.clone()))
        .collect();
    assert_eq!(found, [(20, "sleep 9".to_string(), session_key(0))]);
}

// MSG-1: each event of the terminal becomes a message, a value that says what occurred.
#[test]
fn each_event_of_the_terminal_becomes_a_message() {
    use ratatui::crossterm::event as term;
    use ratatui::crossterm::event::Event;
    use zendo::keys::{MouseButton, MouseEventKind};
    let mut mouse = Mouse::default();
    let mut message = |event| terminal::message(event, &mut mouse);
    let key = term::KeyEvent::new(term::KeyCode::Char('x'), term::KeyModifiers::NONE);
    let zendo_key = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
    assert!(matches!(message(Event::Key(key)), Msg::Key(k) if k == zendo_key));
    assert!(matches!(message(Event::Paste("text".into())), Msg::Paste(text) if text == "text"));
    assert!(matches!(message(Event::FocusGained), Msg::Focus(true)));
    assert!(matches!(message(Event::FocusLost), Msg::Focus(false)));
    assert!(matches!(
        message(Event::Resize(120, 40)),
        Msg::Resize {
            width: 120,
            height: 40
        }
    ));
    let click = term::MouseEvent {
        kind: term::MouseEventKind::Down(term::MouseButton::Left),
        column: 3,
        row: 4,
        modifiers: term::KeyModifiers::NONE,
    };
    let down = MouseEventKind::Down(MouseButton::Left);
    assert!(matches!(message(Event::Mouse(click)), Msg::Pointer(p) if p.kind == down));
}

// COMMAND-7 (C7-1, S72-6): a question whose note was not written did not go to the agent: its
// thread says so with the failure and the step for the user, ends its turn, and the question goes
// back into the input.
#[tokio::test]
async fn a_question_that_did_not_go_ends_its_turn_with_the_reason() {
    let root = repo(
        "messages-not-sent",
        &[("docs/notes/2026-11-18-a.md", "# A\n\ntext\n")],
    );
    let mut app = app(&root);
    app.open_panel();
    app.focus_on(core_app::Focus::Claude);
    typ(&mut app, "a question");
    key(&mut app, KeyCode::Enter);
    let key = info::key(&app);
    assert!(
        query::agent(&app).threads()[key.as_str()].busy.is_some(),
        "the question is on its way"
    );
    app.send(Msg::agent(core_agent::Msg::QuestionNotSent {
        key: key.clone(),
        why: "2026-11-18-a.md: no room".into(),
    }));
    let thread = &query::agent(&app).threads()[key.as_str()];
    assert!(thread.busy.is_none(), "the turn ended");
    let error = thread
        .items
        .iter()
        .map(|i| format!("{i:?}"))
        .rfind(|i| i.contains("Error"))
        .unwrap_or_default();
    assert!(
        error.contains("2026-11-18-a.md: no room") && error.contains("send the question again"),
        "{error}"
    );
    assert_eq!(
        common::input::text(&app),
        "a question",
        "the question is back in the input"
    );
    let _ = fs::remove_dir_all(root);
}

/// The notes that the question of the commands `cmds` reads, which the gate waits for.
fn reads_of(cmds: &[core_app::Cmd]) -> Vec<PathBuf> {
    cmds.iter()
        .find_map(|c| {
            if let core_app::Cmd::Agent(core_agent::Cmd::Link(link::Cmd::Agent(
                zendo_agent::Cmd::Prompt { reads, .. },
            ))) = c
            {
                Some(reads.clone())
            } else {
                None
            }
        })
        .expect("a question goes")
}

// COMMAND-7 (S72-9): a follow-up question about the same note, after an edit, names the note that
// it reads also when the note does not go with it as an attachment: the gate waits for its write.
#[tokio::test]
async fn a_follow_up_question_names_the_note_that_it_reads() {
    let root = repo(
        "messages-follow-up",
        &[("docs/notes/2026-11-18-a.md", "# A\n\ntext\n")],
    );
    let note = root.join("docs/notes/2026-11-18-a.md");
    let mut app = app(&root);
    app.open_file(note.clone());
    app.tick();
    app.open_panel();
    for question in ["first question", "second question"] {
        app.focus_on(core_app::Focus::Note);
        key(&mut app, KeyCode::Char('i'));
        typ(&mut app, "x");
        app.focus_on(core_app::Focus::Claude);
        typ(&mut app, question);
        let cmds = app.commands_of(
            Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            clock::now(),
        );
        assert!(
            cmds.iter().any(|c| matches!(
                c,
                core_app::Cmd::Docs(docs::Cmd::Writes(writes::Cmd::Write { .. }))
            )),
            "the question saves the note"
        );
        assert_eq!(reads_of(&cmds), slice::from_ref(&note), "{question}");
        let key = info::key(&app);
        app.on_agent(zendo_agent::Event::TurnEnd {
            key,
            stop: "end_turn".into(),
        });
    }
    let _ = fs::remove_dir_all(root);
}

// COMMAND-7 (C7-1, S72-10): after a question that did not go, the next question of the queue of
// its thread does not go either: the note is not saved. Both go back into the input, in order,
// and the thread says so.
#[tokio::test]
async fn the_queue_after_a_question_that_did_not_go_waits_in_the_input() {
    let root = repo(
        "messages-not-sent-queue",
        &[("docs/notes/2026-11-18-a.md", "# A\n\ntext\n")],
    );
    let mut app = app(&root);
    app.open_panel();
    app.focus_on(core_app::Focus::Claude);
    for question in ["first question", "second question"] {
        typ(&mut app, question);
        key(&mut app, KeyCode::Enter);
    }
    let key = info::key(&app);
    assert_eq!(
        query::agent(&app).threads()[key.as_str()].queue.len(),
        1,
        "the second question waits in the queue"
    );
    let cmds = app.commands_of(
        Msg::agent(core_agent::Msg::QuestionNotSent {
            key: key.clone(),
            why: "2026-11-18-a.md: no room".into(),
        }),
        clock::now(),
    );
    assert!(
        !cmds.iter().any(|c| matches!(
            c,
            core_app::Cmd::Agent(core_agent::Cmd::Link(link::Cmd::Agent(
                zendo_agent::Cmd::Prompt { .. }
            )))
        )),
        "{cmds:?}"
    );
    assert_eq!(common::input::text(&app), "first question\nsecond question");
    let error = query::agent(&app).threads()[key.as_str()]
        .items
        .iter()
        .map(|i| format!("{i:?}"))
        .rfind(|i| i.contains("Error"))
        .unwrap_or_default();
    assert!(error.contains("the questions after it"), "{error}");
    let _ = fs::remove_dir_all(root);
}

// COMMAND-7 (C7-1, S72-11, G14): a question of agent session 2 that did not go comes back into the
// input of session 2.
#[tokio::test]
async fn a_question_that_did_not_go_comes_back_into_its_session() {
    let root = repo(
        "messages-not-sent-session",
        &[("docs/notes/2026-11-18-a.md", "# A\n\ntext\n")],
    );
    let mut app = app(&root);
    app.switch_session(2);
    app.open_panel();
    app.focus_on(core_app::Focus::Claude);
    typ(&mut app, "a question");
    key(&mut app, KeyCode::Enter);
    let key = info::key(&app);
    assert_eq!(key, session_key(2));
    app.send(Msg::agent(core_agent::Msg::QuestionNotSent {
        key,
        why: "2026-11-18-a.md: no room".into(),
    }));
    assert_eq!(
        common::input::text(&app),
        "a question",
        "the input of session 2"
    );
    app.switch_session(0);
    assert_eq!(common::input::text(&app), "", "the input of session 0");
    let _ = fs::remove_dir_all(root);
}

// COMMAND-7 (S72-12): a slash command saves the note in write mode and names it in the notes that
// it reads, so that it waits for the write.
#[tokio::test]
async fn a_slash_command_names_the_note_that_it_saves() {
    let root = repo(
        "messages-slash-reads",
        &[("docs/notes/2026-11-18-a.md", "# A\n\ntext\n")],
    );
    let note = root.join("docs/notes/2026-11-18-a.md");
    let mut app = app(&root);
    app.open_file(note.clone());
    app.tick();
    app.open_panel();
    app.focus_on(core_app::Focus::Note);
    key(&mut app, KeyCode::Char('i'));
    typ(&mut app, "x");
    app.focus_on(core_app::Focus::Claude);
    typ(&mut app, "/compact");
    let cmds = app.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        clock::now(),
    );
    assert!(
        cmds.iter().any(|c| matches!(
            c,
            core_app::Cmd::Docs(docs::Cmd::Writes(writes::Cmd::Write { .. }))
        )),
        "the command saves the note"
    );
    assert_eq!(reads_of(&cmds), slice::from_ref(&note));
    let _ = fs::remove_dir_all(root);
}

/// A repository with a note and `docs/locked/b.md`, the file tree open with the keys, and `rel`
/// selected in it.
fn tree_on(name: &str, rel: &str) -> (PathBuf, App) {
    let root = repo(
        name,
        &[
            ("docs/notes/2026-11-20-a.md", "# A\n"),
            ("docs/locked/b.md", "# B\n"),
        ],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 140,
        height: 30,
    });
    a.toggle_tree();
    a.focus_on(core_app::Focus::Tree);
    select(&mut a, rel);
    (root, a)
}

fn select(a: &mut App, rel: &str) {
    a.tree(core_tree::Msg::Reveal(PathBuf::from(rel)));
}

/// The notes of the library hold the note `rel`, and the status bar says no delete of it.
fn has_note(a: &App, root: &Path, rel: &str) -> bool {
    let said = query::status(a)
        .view()
        .said
        .is_some_and(|text| text.contains("deleted"));
    query::docs(a)
        .titles()
        .iter()
        .any(|(path, _)| *path == root.join(rel))
        && !said
}

/// The tree shows the file `rel`.
fn shows(a: &App, rel: &str) -> bool {
    query::docs(a)
        .tree_view()
        .rows
        .iter()
        .any(|row| row.rel == Path::new(rel))
}

/// The delete key and the question of the delete.
fn delete_asked(a: &mut App) {
    a.on_key(KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE));
    assert!(
        query::docs(a).library_view().prompt.is_some(),
        "the question of the delete"
    );
}

/// The key that confirms the delete.
fn yes() -> Msg {
    Msg::Key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE))
}

// COMMAND-1: the delete of a file is a decision of the core: the confirmation gives one command,
// the delete of `notes/a.md`, and the tree still shows the file until its answer comes.
#[test]
fn a_decision_is_a_command() {
    let (root, mut a) = tree_on("core-decision", "docs/notes/2026-11-20-a.md");
    delete_asked(&mut a);
    let commands = a.commands_of(yes(), clock::now());
    let deletes: Vec<&core_app::Cmd> = commands
        .iter()
        .filter(|c| matches!(c, core_app::Cmd::File(core_app::FileOp::Delete { .. })))
        .collect();
    assert!(
        matches!(&deletes[..], [core_app::Cmd::File(core_app::FileOp::Delete { path })] if *path == root.join("docs/notes/2026-11-20-a.md")),
        "{commands:?}"
    );
    assert!(
        shows(&a, "docs/notes/2026-11-20-a.md"),
        "the tree still shows the file"
    );
    assert!(
        has_note(&a, &root, "docs/notes/2026-11-20-a.md"),
        "the model keeps the note until the answer comes"
    );
    let _ = fs::remove_dir_all(&root);
}

// CORE-2, CORE-4: a key gives a new model and an order: the core returns the delete of
// `notes/a.md`, its question has its answer, and the test touched no file.
#[test]
fn a_key_gives_a_new_model_and_an_order() {
    let (root, mut a) = tree_on("core-order", "docs/notes/2026-11-20-a.md");
    delete_asked(&mut a);
    let commands = a.commands_of(yes(), clock::now());
    assert!(commands.iter().any(|c| matches!(c, core_app::Cmd::File(core_app::FileOp::Delete { path }) if *path == root.join("docs/notes/2026-11-20-a.md"))), "{commands:?}");
    assert!(
        query::docs(&a).library_view().prompt.is_none(),
        "the model changed: the question has its answer"
    );
    assert!(
        root.join("docs/notes/2026-11-20-a.md").exists(),
        "the core touched no file"
    );
    assert!(
        has_note(&a, &root, "docs/notes/2026-11-20-a.md"),
        "the delete is not done before its answer"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The delete that the core asks for at the confirmation of the delete of the selected file.
fn delete_of_selected(a: &mut App) -> core_app::FileOp {
    use zendo::core::app::{Cmd, FileOp};
    delete_asked(a);
    a.commands_of(yes(), clock::now())
        .into_iter()
        .find_map(|c| {
            if let Cmd::File(op @ FileOp::Delete { .. }) = c {
                Some(op)
            } else {
                None
            }
        })
        .expect("the delete")
}

// COMMAND-2: the result of a command comes back as a message. The test is the fake disk: it
// takes each delete that the core asks for and gives its answer. The first delete is done, and
// the tree no longer shows the file; the second fails, the tree still shows it, and the screen
// shows the failure once.
#[test]
fn the_result_of_a_command_comes_back_as_a_message() {
    let (root, mut a) = tree_on("core-result", "docs/notes/2026-11-20-a.md");
    let first = delete_of_selected(&mut a);
    assert!(
        has_note(&a, &root, "docs/notes/2026-11-20-a.md"),
        "the delete waits for its answer"
    );
    fs::remove_file(root.join("docs/notes/2026-11-20-a.md")).unwrap();
    a.send(Msg::FileDone {
        op: first,
        result: Ok(None),
    });
    assert!(
        !shows(&a, "docs/notes/2026-11-20-a.md")
            && !has_note(&a, &root, "docs/notes/2026-11-20-a.md"),
        "the answer of the first delete came"
    );
    select(&mut a, "docs/locked/b.md");
    let second = delete_of_selected(&mut a);
    a.send(Msg::FileDone {
        op: second,
        result: Err(Refusal::Failed("permission denied".into())),
    });
    assert!(shows(&a, "docs/locked/b.md"), "the second delete failed");
    let said = query::status(&a).view().said.unwrap_or_default();
    assert!(
        said.starts_with("delete failed"),
        "the failure shows: {said}"
    );
    let screen = draw(&mut a, 140, 30).join("\n");
    assert_eq!(
        screen.matches("delete failed").count(),
        1,
        "the failure shows once: {screen}"
    );
    let _ = fs::remove_dir_all(&root);
}

// MSG-3 (S81-84): the clock of the tests only moves forward: a message with a time before the last
// one is a fault of the test, which the driver finds.
#[test]
#[should_panic(expected = "goes before the last one")]
fn a_message_before_the_last_one_is_refused() {
    let root = repo("messages-backwards", &[("README.txt", "x\n")]);
    let mut app = app(&root);
    let now = app.now();
    app.send_at(Msg::Tick, clock::at(now.instant + Duration::from_secs(10)));
    let _ = fs::remove_dir_all(&root);
    app.send_at(Msg::Tick, now);
}

/// The status bar of `buf`: its text, and the color of the cell where `text` starts.
fn status_text(buf: &Buffer, text: &str) -> (String, Option<Color>) {
    let row = |y: u16| {
        (0..buf.area.width)
            .map(|x| buf[(x, y)].symbol().to_string())
            .collect::<String>()
    };
    let y = (0..buf.area.height)
        .rev()
        .find(|y| row(*y).starts_with("────"))
        .expect("the rule")
        + 1;
    let bar = row(y);
    let color = bar
        .find(text)
        .map(|i| buf[(bar[..i].chars().count() as u16, y)].fg);
    (bar, color)
}

/// `project-structure.toml` of `root` gets `text`, with a time of change of its own.
fn structure_gets(root: &Path, text: &str, secs: u64) {
    let path = root.join("project-structure.toml");
    fs::write(&path, text).unwrap();
    let file = fs::File::options().write(true).open(&path).unwrap();
    file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(secs))
        .unwrap();
}

// FAIL-4, FAIL-1, FAIL-6: a failure that holds is a warning. It stays in the status bar after the
// time of a message, in the color of a warning, and it goes when the dependency works again.
#[test]
fn a_warning_stays_while_its_cause_holds() {
    let root = repo(
        "messages-warning",
        &[
            ("docs/notes/2026-11-18-a.md", "# A\n\ntext\n"),
            ("project-structure.toml", ""),
        ],
    );
    let mut app = app(&root);
    structure_gets(&root, "[[[\n", 1_000);
    app.look();
    let said = "project-structure.toml does not parse · zendo doctor --fix";
    assert_eq!(
        query::status(&app).view().said.as_deref(),
        Some(said),
        "the failure shows"
    );
    let mut at = clock::now();
    at.instant += Duration::from_secs(60);
    app.send_at(Msg::Tick, at);
    let (bar, color) = status_text(&screen(&mut app, at), said);
    assert!(
        bar.contains(said),
        "a minute after the failure, the warning stays: {bar}"
    );
    assert_eq!(
        color,
        Some(info::theme(&app).danger),
        "the color of a warning"
    );
    structure_gets(&root, "", 2_000);
    app.look();
    at.instant += Duration::from_secs(60);
    app.send_at(Msg::Tick, at);
    let (bar, _) = status_text(&screen(&mut app, at), said);
    assert!(
        !bar.contains("does not parse"),
        "the file parses again: the warning goes: {bar}"
    );
    let _ = fs::remove_dir_all(root);
}
