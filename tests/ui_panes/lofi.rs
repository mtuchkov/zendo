//! The lofi music in the app (docs/zendo/lofi.md): the music button, the key, the question at the
//! first start, the pause without focus, and the chime of a turn. A test output plays nothing.
use crate::common;
use crate::common::session_key;
use common::{on_branch, repo};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::app;
use zendo::core::app::info;
use zendo::core::app::query;
use zendo::core::media::music;
use zendo::core::media::music::Output;
use zendo::core::media::music::State;
use zendo::core::shared::agent::Event;
use zendo::runtime::platform::Driver as App;
use zendo::setup::config::UserConfig;

/// An app with its config file in the repository, not in the home folder, and the music of that
/// config on `output`.
fn app_with(name: &str, music: Option<bool>, output: Output) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-11-14-a.md", "# A\n\n- one\n")]);
    let config = root.join("config.toml");
    UserConfig {
        music,
        ..Default::default()
    }
    .save_to(&root.join(".zendo/locks"), &config)
    .unwrap();
    let mut a = App::new(app::Config {
        user_config: config.clone(),
        ..common::config(&root)
    })
    .unwrap();
    a.music_msg(music::Msg::Start(output));
    on_branch(&mut a, "main");
    (root, a)
}

fn frame(a: &mut App) -> Buffer {
    let mut term = Terminal::new(TestBackend::new(160, 40)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    term.backend().buffer().clone()
}

/// The first cell of `text` in the buffer: column and row.
fn find(buf: &Buffer, text: &str) -> Option<(u16, u16)> {
    (0..buf.area.height).find_map(|y| {
        let row: String = (0..buf.area.width)
            .map(|x| buf[(x, y)].symbol().to_string())
            .collect();
        row.find(text).map(|i| (row[..i].chars().count() as u16, y))
    })
}

fn screen(buf: &Buffer) -> String {
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect::<String>()
                + "\n"
        })
        .collect()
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

fn saved(root: &Path) -> String {
    fs::read_to_string(root.join("config.toml")).unwrap()
}

// LOFI-8, LOFI-10: the music button between the branch and the sound button stops and starts the
// music, blue while it plays and gray while it is stopped, and saves the setting.
#[test]
fn lofi_toggles() {
    let (root, mut a) = app_with("lofi-toggles", Some(true), Output::Test);
    let (blue, gray) = (info::theme(&a).ext.doc, info::theme(&a).dim);
    let buf = frame(&mut a);
    let at = find(&buf, "[music]").expect("the music button");
    let sound = find(&buf, "[sound]").expect("the sound button");
    assert!(
        at.1 == sound.1 && at.0 < sound.0,
        "left of the sound button"
    );
    let branch = find(&buf, "main").expect("the branch");
    assert!(branch.1 == at.1 && branch.0 < at.0, "right of the branch");
    assert_eq!(buf[at].fg, blue);
    let mut seen = vec![];
    for _ in 0..3 {
        click(&mut a, at);
        seen.push((query::sound(&a).music().state(), frame(&mut a)[at].fg));
    }
    assert_eq!(
        seen,
        [
            (State::Stopped, gray),
            (State::Plays, blue),
            (State::Stopped, gray)
        ]
    );
    assert!(saved(&root).contains("music = false"), "{}", saved(&root));
    let _ = fs::remove_dir_all(&root);
}

// LOFI-8: the music key, `alt-m` by default, does what the button does.
#[test]
fn alt_m_stops_and_starts_the_music() {
    let (root, mut a) = app_with("lofi-key", Some(true), Output::Test);
    a.on_key(KeyEvent::new(KeyCode::Char('m'), KeyModifiers::ALT));
    assert_eq!(query::sound(&a).music().state(), State::Stopped);
    a.on_key(KeyEvent::new(KeyCode::Char('m'), KeyModifiers::ALT));
    assert_eq!(query::sound(&a).music().state(), State::Plays);
    assert!(saved(&root).contains("music = true"));
    let _ = fs::remove_dir_all(&root);
}

// LOFI-3: without an audio output zendo opens as usual; the button is gray and says why.
#[test]
fn lofi_without_audio() {
    let (root, mut a) = app_with("lofi-no-audio", Some(true), Output::Missing);
    let buf = frame(&mut a);
    let at = find(&buf, "[music]").expect("the music button");
    assert_eq!(buf[at].fg, info::theme(&a).dim);
    click(&mut a, at);
    assert_eq!(query::sound(&a).music().state(), State::Unavailable);
    let text = screen(&frame(&mut a));
    assert!(text.contains("no audio output"), "{text}");
    let _ = fs::remove_dir_all(&root);
}

// LOFI-11, LOFI-12: at the first start the music plays and a float asks; the answer goes into the
// config, and the next start does not ask.
#[test]
fn lofi_asks_at_the_first_start() {
    let (root, mut a) = app_with("lofi-ask", None, Output::Test);
    assert!(
        query::sound(&a).music().sounds(),
        "the music plays while the float asks"
    );
    let text = screen(&frame(&mut a));
    assert!(
        text.contains("lofi music") && text.contains("turn off"),
        "{text}"
    );
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE));
    assert!(
        !query::sound(&a).music().sounds()
            && !query::overlays(&a).has(app::overlays::Overlay::MusicQuestion)
    );
    assert!(saved(&root).contains("music = false"), "{}", saved(&root));
    // The next start reads the config again.
    let mut a = App::new(app::Config {
        user_config: root.join("config.toml"),
        ..common::config(&root)
    })
    .unwrap();
    a.music_msg(music::Msg::Start(Output::Test));
    assert!(
        !query::overlays(&a).has(app::overlays::Overlay::MusicQuestion)
            && !screen(&frame(&mut a)).contains("lofi music"),
        "the next start does not ask"
    );
    let _ = fs::remove_dir_all(&root);
}

// LOFI-12: a click on the answer to keep the music saves `music = true`.
#[test]
fn a_click_keeps_the_music_on() {
    let (root, mut a) = app_with("lofi-ask-click", None, Output::Test);
    let buf = frame(&mut a);
    let keep = find(&buf, "keep on").expect("the answer to keep it on");
    click(&mut a, keep);
    assert!(
        query::sound(&a).music().sounds()
            && !query::overlays(&a).has(app::overlays::Overlay::MusicQuestion)
    );
    assert!(saved(&root).contains("music = true"), "{}", saved(&root));
    let _ = fs::remove_dir_all(&root);
}

// LOFI-15: the music pauses while the terminal has no focus, and plays again with it.
#[test]
fn lofi_pauses_without_focus() {
    let (root, mut a) = app_with("lofi-focus", Some(true), Output::Test);
    a.on_focus(false);
    assert!(!query::sound(&a).music().sounds());
    assert_eq!(
        query::sound(&a).music().state(),
        State::Plays,
        "the button stays blue: the music is on"
    );
    a.on_focus(true);
    assert!(query::sound(&a).music().sounds());
    let _ = fs::remove_dir_all(&root);
}

// LOFI-13, ATTN-1: while the music plays, the end of a turn is a chime in the music, not the
// system sound; without the music, the system sound rings.
#[test]
fn lofi_chime_in_place_of_the_bell() {
    let (root, mut a) = app_with("lofi-chime", Some(true), Output::Test);
    a.on_agent(Event::TurnEnd {
        key: session_key(3),
        stop: "end_turn".into(),
    });
    assert_eq!(
        (
            query::sound(&a).attention().bells(),
            query::sound(&a).music().chimes()
        ),
        (0, 1)
    );
    a.music_msg(music::Msg::Toggle);
    a.on_agent(Event::TurnEnd {
        key: session_key(2),
        stop: "end_turn".into(),
    });
    assert_eq!(
        (
            query::sound(&a).attention().bells(),
            query::sound(&a).music().chimes()
        ),
        (1, 1)
    );
    let _ = fs::remove_dir_all(&root);
}

// LOFI-3, ATTN-1, LOFI-13: when the audio output dies, as a sound server that restarts, the button
// turns gray and the end of a turn rings the system sound again.
#[test]
fn a_dead_output_rings_the_bell_again() {
    let (root, mut a) = app_with("lofi-dead", Some(true), Output::Test);
    // The player tells that its output died: the root gives it to the music (COMP-5).
    a.send(app::Msg::sound(music::Msg::Output(false)));
    assert_eq!(query::sound(&a).music().state(), State::Unavailable);
    a.on_agent(Event::TurnEnd {
        key: session_key(3),
        stop: "end_turn".into(),
    });
    assert_eq!(
        (
            query::sound(&a).attention().bells(),
            query::sound(&a).music().chimes()
        ),
        (1, 0)
    );
    let _ = fs::remove_dir_all(&root);
}

// LOFI-8, CMD-17, CMD-19: a config with a line with an error: zendo asks as at each first start,
// and the answer adds one line; the line with the error stays.
#[test]
fn a_line_with_an_error_stays_when_the_music_is_saved() {
    let (root, a) = app_with("lofi-broken", Some(true), Output::Test);
    let config = root.join("config.toml");
    fs::write(&config, "width = \"wide\"\nsound = true\n").unwrap();
    drop(a);
    let mut a = App::new(app::Config {
        user_config: config.clone(),
        ..common::config(&root)
    })
    .unwrap();
    a.music_msg(music::Msg::Start(Output::Test));
    assert!(
        query::overlays(&a).has(app::overlays::Overlay::MusicQuestion),
        "no setting `music`: the first start"
    );
    a.music_msg(music::Msg::Answer(false));
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "width = \"wide\"\nsound = true\nmusic = false\n"
    );
    let _ = fs::remove_dir_all(&root);
}
