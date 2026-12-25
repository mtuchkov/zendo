//! The attention of the user (docs/zendo/attention.md): the bell and the blinking button when the turn
//! of an agent session or the command of a terminal ends, and the sound button.
use crate::common;
use crate::common::fork_key;
use crate::common::session_key;
use common::waits::tick_until;
use common::{ask_slow, config, ctrl, key, on_branch, repo, typ};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zendo::core::agent::{side_chats, transcript};
use zendo::core::app::query;
use zendo::core::app::{Focus, ViewMsg, attention as app_attention, info};
use zendo::core::media::attention as core_attention;
use zendo::core::shared::agent::Event;
use zendo::core::shared::session::{Command, State};
use zendo::core::{agent, app};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::platform::{Driver as App, clock};
use zendo::text::session_ids as ids;
use zendo::text::terminal::shell;

fn mock() -> Command {
    Command {
        program: env!("CARGO_BIN_EXE_zendo-mock-cli").into(),
        args: vec!["--resume".into()],
        claude: true,
        codex: None,
    }
}

/// An app with the mock command line, `/bin/sh` for the terminals, the chat open, and a config file
/// in the repository, not in the home folder.
fn app_here(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-11-12-a.md", "# A\n\n- one\n")]);
    let programs = app::Programs {
        handoff: Some(mock()),
        shell: Some("/bin/sh".into()),
        ..Default::default()
    };
    let mut a = App::new(app::Config {
        user_config: root.join("config.toml"),
        programs,
        ..config(&root)
    })
    .unwrap();
    a.transcript(transcript::Msg::Session {
        key: session_key(0),
        id: "s1".into(),
        resumed: false,
    });
    a.open_panel();
    (root, a)
}

fn done(root: &Path, a: &mut App) {
    a.stop_all();
    let _ = fs::remove_dir_all(root);
}

/// Tick until `done` holds, at most `WITHIN`; the failure names `what`.
fn wait(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    tick_until(a, what, done);
}

/// The hook of the mock command line reports the state of the key `key`, and zendo has it.
fn report(a: &mut App, key: &[u8], state: State) {
    a.term_write(0, key);
    wait(a, &format!("the state {state:?}"), |a| {
        query::agent(a).slot_state(0) == Some(state)
    });
}

fn chat_on(a: &mut App, n: usize) {
    a.switch_session(n);
    a.focus_on(Focus::Claude);
}

fn leave(a: &mut App) {
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT));
}

/// Start the Claude Code session of agent session 1 and wait for its first output.
fn start_cli(a: &mut App) {
    chat_on(a, 0);
    ctrl(a, 'o');
    wait(a, "the first output", |a| {
        a.terminal_text(0).contains("tick ")
    });
}

/// One turn of the mock command line: the hooks report *works*, then *idle*. The session is idle
/// first, at its prompt: a session that prints is already *works* by its output, so a *works*
/// report would show no change.
fn turn(a: &mut App) {
    report(a, b"i", State::Idle);
    report(a, b"r", State::Works);
    report(a, b"i", State::Idle);
}

/// Draw one frame; the buffer, with the styles.
fn frame(a: &mut App, w: u16, h: u16) -> Buffer {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    term.backend().buffer().clone()
}

/// The first cell of `text` in the buffer: column and row.
fn find(buf: &Buffer, text: &str) -> Option<(u16, u16)> {
    let (w, h) = (buf.area.width, buf.area.height);
    (0..h).find_map(|y| {
        let row: String = (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect();
        row.find(text).map(|i| (row[..i].chars().count() as u16, y))
    })
}

fn click(a: &mut App, (column, row): (u16, u16)) {
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
}

/// The background of the button `label` in a frame drawn at the time `at`: the shade of a blink
/// does not depend on the time that the frame takes.
fn button_bg_at(a: &mut App, label: &str, at: Instant) -> Color {
    let mut term = Terminal::new(TestBackend::new(160, 40)).unwrap();
    term.draw(|f| drop(a.draw_alone(f, clock::at(at)))).unwrap();
    let buf = term.backend().buffer().clone();
    let (x, y) = find(&buf, label).unwrap_or_else(|| panic!("no button {label}"));
    buf[(x, y)].bg
}

/// The background of the button `label` on the right edge of the chat.
fn button_bg(a: &mut App, label: &str) -> Color {
    let buf = frame(a, 160, 40);
    let (x, y) = find(&buf, label).unwrap_or_else(|| panic!("no button {label}"));
    buf[(x, y)].bg
}

// ATTN-1, ATTN-2, ATTN-4, ATTN-6: the start of a Claude Code session rings nothing; the end of a turn
// that the user does not see rings once and blinks the button; the chat of the session stops it.
#[tokio::test(flavor = "multi_thread")]
async fn a_claude_code_turn_rings_and_blinks_while_the_user_is_away() {
    let (root, mut a) = app_here("attn-cli");
    start_cli(&mut a);
    leave(&mut a);
    chat_on(&mut a, 1);
    // ATTN-6: zendo has the first word of a hook: the start rang nothing until then.
    report(&mut a, b"i", State::Idle);
    assert_eq!(
        (
            query::sound(&a).attention().bells(),
            app_attention::blink(&a, 0)
        ),
        (0, None),
        "no hook reported a turn: no bell"
    );
    turn(&mut a);
    assert_eq!(
        query::sound(&a).attention().bells(),
        1,
        "one bell for one turn"
    );
    assert!(
        app_attention::blink(&a, 0).is_some(),
        "the F6 button blinks"
    );
    chat_on(&mut a, 0);
    // The blinks of the slots that the user sees end at the next tick.
    a.tick();
    assert_eq!(
        app_attention::blink(&a, 0),
        None,
        "the chat of the session stops the blink"
    );
    done(&root, &mut a);
}

// ATTN-1, ATTN-2, ATTN-4, ATTN-11: a turn on the screen rings nothing while the terminal has the
// focus; without the focus it rings and blinks, and the focus stops the blink.
#[tokio::test(flavor = "multi_thread")]
async fn a_turn_on_the_screen_rings_only_without_the_focus() {
    let (root, mut a) = app_here("attn-seen");
    start_cli(&mut a);
    turn(&mut a);
    assert_eq!(
        (
            query::sound(&a).attention().bells(),
            app_attention::blink(&a, 0)
        ),
        (0, None),
        "the user sees the session"
    );
    a.on_focus(false);
    turn(&mut a);
    assert_eq!(query::sound(&a).attention().bells(), 1);
    assert!(app_attention::blink(&a, 0).is_some());
    a.on_focus(true);
    a.tick();
    assert_eq!(app_attention::blink(&a, 0), None, "the user is back");
    done(&root, &mut a);
}

// ATTN-1, ATTN-2: the end of a command in a terminal that the user left rings and blinks.
#[tokio::test(flavor = "multi_thread")]
async fn the_end_of_a_terminal_command_rings_and_blinks() {
    let (root, mut a) = app_here("attn-term");
    key(&mut a, KeyCode::F(5));
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(0)),
        "F5 shows the F5 terminal"
    );
    wait(&mut a, "the prompt of the shell", |a| {
        a.terminal_text(shell(0)).contains('$') || a.terminal_text(shell(0)).contains('#')
    });
    // The command runs until the test ends its input.
    a.term_write(shell(0), b"cat >/dev/null\r");
    wait(&mut a, "the command runs", |a| {
        query::agent(a).terminal_busy(0)
    });
    leave(&mut a);
    a.term_write(shell(0), b"\x04");
    // The end of the command comes with the fact that the shell is free, and rings at that tick.
    wait(&mut a, "the command ends", |a| {
        !query::agent(a).terminal_busy(0)
    });
    assert_eq!(query::sound(&a).attention().bells(), 1);
    assert!(
        app_attention::blink(&a, shell(0)).is_some(),
        "the F5 button blinks"
    );
    done(&root, &mut a);
}

// ATTN-1, ATTN-2, ATTN-5: the end of an answer in the chat of another agent session rings and blinks;
// an answer that the user stopped does not.
#[tokio::test(flavor = "multi_thread")]
async fn the_end_of_a_chat_answer_rings_and_blinks() {
    let (root, mut a) = app_here("attn-chat");
    chat_on(&mut a, 0);
    a.on_agent(Event::TurnEnd {
        key: session_key(2),
        stop: "cancelled".into(),
    });
    assert_eq!(
        (
            query::sound(&a).attention().bells(),
            app_attention::blink(&a, 2)
        ),
        (0, None),
        "the user stopped it"
    );
    a.on_agent(Event::TurnEnd {
        key: session_key(2),
        stop: "end_turn".into(),
    });
    assert_eq!(query::sound(&a).attention().bells(), 1);
    assert!(
        app_attention::blink(&a, 2).is_some(),
        "the F8 button blinks"
    );
    a.on_agent(Event::TurnEnd {
        key: session_key(0),
        stop: "end_turn".into(),
    });
    assert_eq!(
        (
            query::sound(&a).attention().bells(),
            app_attention::blink(&a, 0)
        ),
        (1, None),
        "the user sees the chat of session 1"
    );
    done(&root, &mut a);
}

// ATTN-5, HISTORY-9: `/new` alone in the queue sends nothing, so the end of the answer rings and
// blinks as with an empty queue.
#[tokio::test(flavor = "multi_thread")]
async fn the_end_of_an_answer_rings_when_only_new_waits() {
    let (root, mut a) = app_here("attn-new");
    a.switch_session(2);
    ask_slow(&mut a);
    a.focus_on(Focus::Claude);
    typ(&mut a, "/new");
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        query::agent(&a)
            .threads()
            .get(&session_key(2))
            .map(|t| t.queue.len()),
        Some(1),
        "`/new` waits in the queue"
    );
    chat_on(&mut a, 0);
    a.on_agent(Event::TurnEnd {
        key: session_key(2),
        stop: "end_turn".into(),
    });
    assert_eq!(
        query::sound(&a).attention().bells(),
        1,
        "the answer ended and no question follows"
    );
    assert!(
        app_attention::blink(&a, 2).is_some(),
        "the F8 button blinks"
    );
    done(&root, &mut a);
}

// ATTN-3: the button changes its color smoothly from its normal color to the accent and back.
#[tokio::test(flavor = "multi_thread")]
async fn a_blinking_button_fades_to_the_accent_and_back() {
    let (root, mut a) = app_here("attn-fade");
    chat_on(&mut a, 0);
    let t = *info::theme(&a);
    let normal = button_bg(&mut a, " F7");
    assert_eq!(normal, t.acc2);
    // The blink reads a fixed time, not the clock: a slow frame does not shift the shade.
    let now = Instant::now();
    let colors: Vec<Color> = (0..=10)
        .map(|i| {
            a.attention_msg(core_attention::Msg::Seen(vec![1]));
            a.attention_msg(core_attention::Msg::Blink {
                slot: 1,
                shown: false,
                at: now - Duration::from_millis(100 * i),
            });
            button_bg_at(&mut a, " F7", now)
        })
        .collect();
    assert_eq!(colors[0], t.acc2, "the blink starts at the normal color");
    assert_eq!(
        colors[10], t.acc,
        "after 1 s the button has the accent color"
    );
    assert!(
        colors.windows(2).all(|w| w[0] != w[1]),
        "a new shade each 100 ms: {colors:?}"
    );
    a.attention_msg(core_attention::Msg::Seen(vec![1]));
    a.attention_msg(core_attention::Msg::Blink {
        slot: 1,
        shown: false,
        at: now - Duration::from_millis(2000),
    });
    assert_eq!(
        button_bg_at(&mut a, " F7", now),
        t.acc2,
        "after 2 s the normal color again"
    );
    done(&root, &mut a);
}

// ATTN-13: the end of the answer of a fork that the user does not see blinks the button of its
// parent while the chat of the parent is not on the screen, then the tab of the fork while it is;
// the open tab of the fork ends the blink.
#[tokio::test(flavor = "multi_thread")]
async fn the_end_of_a_fork_blinks_its_parent_and_then_its_tab() {
    let (root, mut a) = app_here("attn-fork");
    let fork = ids::fork(0, 0);
    let key = fork_key(fork);
    let sides = |msg| agent::Msg::Sides(msg);
    a.agent_msg(sides(side_chats::Msg::OpenFork {
        session: 0,
        id: fork,
        show: false,
    }));
    chat_on(&mut a, 1);
    let t = *info::theme(&a);
    // The end comes at a time of the messages, and each frame is drawn 1 s after it: the shade
    // does not depend on the clock.
    let at = a.now();
    a.send_at(
        app::Msg::agent(Event::TurnEnd {
            key: key.clone(),
            stop: "end_turn".into(),
        }),
        at,
    );
    let peak = at.instant + Duration::from_secs(1);
    // A frame of the loop first: the frame at a fixed time draws in the size that it has.
    frame(&mut a, 160, 40);
    assert_ne!(
        button_bg_at(&mut a, " F6", peak),
        t.acc3,
        "the button of the parent blinks"
    );
    chat_on(&mut a, 0);
    a.tick();
    assert_eq!(
        button_bg_at(&mut a, " F6", peak),
        t.acc3,
        "the chat of the parent shows: its button does not blink"
    );
    assert_ne!(
        button_bg_at(&mut a, " 0-0", peak),
        t.acc2,
        "the tab of the fork blinks"
    );
    a.agent_msg(sides(side_chats::Msg::Show {
        session: 0,
        key: Some(key),
    }));
    a.tick();
    assert!(
        !query::sound(&a).attention().blinking(),
        "the user sees the fork"
    );
    assert_eq!(
        button_bg_at(&mut a, " 0-0", peak),
        t.acc,
        "the tab shows, in the accent color"
    );
    done(&root, &mut a);
}

// ATTN-7, ATTN-8, ATTN-1: the sound button right of the branch name turns the sound off and on, and
// saves the setting; without sound, the end of a turn only blinks.
#[tokio::test(flavor = "multi_thread")]
async fn the_sound_button_turns_the_bell_off_and_saves_it() {
    let (root, mut a) = app_here("attn-sound");
    on_branch(&mut a, "main");
    chat_on(&mut a, 0);
    let buf = frame(&mut a, 160, 40);
    let at = find(&buf, "[sound]").expect("the sound button");
    let branch = find(&buf, "main").expect("the branch");
    assert_eq!(at.1, branch.1, "on the line of the branch");
    assert!(at.0 > branch.0, "right of the branch");
    let (blue, gray) = (info::theme(&a).ext.doc, info::theme(&a).dim);
    assert_eq!(buf[at].fg, blue, "blue while the sound is on");
    assert!(!buf[at].modifier.contains(Modifier::CROSSED_OUT));
    click(&mut a, at);
    assert!(!query::sound(&a).attention().sound());
    let saved = fs::read_to_string(root.join("config.toml")).unwrap();
    assert!(saved.contains("sound = false"), "{saved}");
    let buf = frame(&mut a, 160, 40);
    assert_eq!(
        buf[at].fg, gray,
        "gray while silent: Apple Terminal shows no strike-through"
    );
    assert!(!buf[at].modifier.contains(Modifier::CROSSED_OUT));
    a.on_agent(Event::TurnEnd {
        key: session_key(3),
        stop: "end_turn".into(),
    });
    assert_eq!(
        query::sound(&a).attention().bells(),
        0,
        "no bell while silent"
    );
    assert!(
        app_attention::blink(&a, 3).is_some(),
        "but the button blinks"
    );
    click(&mut a, at);
    assert!(query::sound(&a).attention().sound());
    assert!(
        fs::read_to_string(root.join("config.toml"))
            .unwrap()
            .contains("sound = true")
    );
    done(&root, &mut a);
}

// ATTN-8, CMD-19: in a config with a line with an error, the sound button changes only the line
// of the sound.
#[tokio::test(flavor = "multi_thread")]
async fn the_sound_button_changes_only_its_line() {
    let (root, mut a) = app_here("attn-broken-config");
    let broken = "agent = \"my-agent\"\nwidth = \"wide\"\nsound = true\n[name_models\n";
    fs::write(root.join("config.toml"), broken).unwrap();
    a.attention_msg(core_attention::Msg::ToggleSound);
    assert_eq!(
        fs::read_to_string(root.join("config.toml")).unwrap(),
        broken.replace("sound = true", "sound = false")
    );
    done(&root, &mut a);
}

// ATTN-10: while the chat is closed, a blinking session shows in the top line; a click opens it.
#[tokio::test(flavor = "multi_thread")]
async fn a_blinking_session_shows_in_the_top_line_while_the_chat_is_closed() {
    let (root, mut a) = app_here("attn-top");
    chat_on(&mut a, 0);
    a.agent_msg(agent::Msg::View(ViewMsg::Hide));
    a.on_agent(Event::TurnEnd {
        key: session_key(1),
        stop: "end_turn".into(),
    });
    assert!(app_attention::blink(&a, 1).is_some());
    let buf = frame(&mut a, 160, 40);
    let sound = find(&buf, "[sound]").unwrap();
    let chip = find(&buf, " F7 ").expect("the F7 chip in the top line");
    assert_eq!(chip.1, sound.1);
    click(&mut a, (chip.0 + 1, chip.1));
    assert!(
        query::agent(&a).view().shown() && query::state(&a).session == 1,
        "the click opens the chat of session 2"
    );
    a.tick();
    assert_eq!(app_attention::blink(&a, 1), None);
    done(&root, &mut a);
}
