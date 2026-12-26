//! The copy of the facts that choose a receiver (D-R1-2): it follows each change that a pillar
//! tells, and the functions of the root that pick a receiver read it, not the pillar.
use super::Shown;
use crate::core::agent;
use crate::core::app::new::tests;
use crate::core::app::target::Under;
use crate::core::app::{
    App, Commands, Focus, Pointed, Target, chat, delta, events, files, find, float, jumps, modes,
    mouse, note_tabs, selection, sound,
};
use crate::core::media;
use crate::core::screen::look;
use crate::keys::{KeyModifiers, MouseButton, MouseEventKind};

/// A press of the left button over `target`.
fn press_on(target: Target) -> Pointed {
    Pointed {
        kind: MouseEventKind::Down(MouseButton::Left),
        mods: KeyModifiers::NONE,
        under: vec![Under {
            target,
            x: 1,
            y: 1,
            width: 30,
            height: 8,
        }],
        moved: (0, 0),
    }
}

/// The copy as the pillars hold their facts now.
fn held_by_the_pillars(app: &App) -> (bool, Option<usize>, bool, bool, bool, bool) {
    (
        app.agent.chat_shown(),
        app.agent.full_screen(),
        app.docs.writing(),
        app.docs.float_open(),
        app.look.open(),
        app.sound.focused(),
    )
}

/// The facts of the copy, in the order of `held_by_the_pillars`.
fn kept(app: &App) -> (bool, Option<usize>, bool, bool, bool, bool) {
    let s = app.shown;
    let (a, d) = (s.agent, s.docs);
    (
        a.chat,
        a.full_screen,
        d.writing,
        d.float_open,
        s.look.open,
        s.sound.focused,
    )
}

// D-R1-2: the copy starts as the pillars start, and keeps each change that a pillar tells: the
// chat pane, write mode, the float, the theme picker and the focus of the terminal.
#[test]
fn the_copy_follows_each_change_that_a_pillar_tells() {
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    assert_eq!(app.shown, Shown::default());
    assert_eq!(kept(&app), held_by_the_pillars(&app), "at the start");
    events::agent_msg(&mut app, cmds, agent::Msg::view_show());
    assert!(app.shown.agent.chat, "the chat pane");
    files::start_write(&mut app, cmds, true);
    assert!(app.shown.docs.writing, "write mode");
    assert_eq!(kept(&app), held_by_the_pillars(&app), "after write mode");
    float::open_float(&mut app, cmds);
    assert!(app.shown.docs.float_open, "the float");
    modes::look_msg(&mut app, cmds, look::Msg::open());
    assert!(app.shown.look.open, "the theme picker");
    for msg in media::Msg::focus(false) {
        sound::sound_msg(&mut app, cmds, msg);
    }
    assert!(!app.shown.sound.focused, "the focus");
    assert_eq!(kept(&app), held_by_the_pillars(&app), "after each change");
    events::agent_msg(&mut app, cmds, agent::Msg::view_hide());
    assert_eq!(kept(&app), held_by_the_pillars(&app), "after the hide");
}

// D-R1-2, `chat::paste_in`: a session view that holds takes no paste, as the copy says; else write
// mode takes it.
#[test]
fn a_paste_goes_where_the_copy_says() {
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    files::start_write(&mut app, cmds, true);
    app.shown.agent.held = true;
    chat::paste_in(&mut app, cmds, "pasted".into());
    assert!(!app.docs.edit_lines().concat().contains("pasted"), "held");
    app.shown.agent.held = false;
    chat::paste_in(&mut app, cmds, "pasted".into());
    assert!(
        app.docs.edit_lines().concat().contains("pasted"),
        "write mode"
    );
}

// D-R1-2, `find::open_find_with` and `find::find_said`: the find panel keeps the full screen of the
// copy for the way back.
#[test]
fn the_find_panel_keeps_the_full_screen_of_the_copy() {
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    app.shown.agent.full_screen = Some(1);
    find::open_find_with(&mut app, cmds, None);
    assert_eq!(app.find_back, Some((app.focus, Some(1))));
}

// D-R1-2, `jumps::click_back` and `note_tabs::click_tab`: the float of the copy takes the press.
#[test]
fn the_float_of_the_copy_takes_the_press() {
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    app.shown.docs.float_open = true;
    assert!(!jumps::click_back(
        &mut app,
        cmds,
        &press_on(Target::JumpBack)
    ));
    assert!(!note_tabs::click_tab(
        &mut app,
        cmds,
        &press_on(Target::Tab(0))
    ));
}

// D-R1-2, `chat::attach_tree_file`: the chat opens for the file, and the focus stays in the tree
// while the copy says that the chat shows.
#[test]
fn a_file_of_the_tree_goes_to_the_chat_and_the_focus_stays() {
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    app.focus = Focus::Tree;
    chat::attach_tree_file(&mut app, cmds, Some("notes/a.md".into()));
    assert!(app.shown.agent.chat, "the chat shows");
    assert_eq!(app.focus, Focus::Tree);
}

// D-R1-2, `delta::key`: with write mode in the copy the key of write mode of the delta starts
// nothing (the chat stays pinned); else write mode starts, which unpins the chat.
#[test]
fn the_write_key_of_the_delta_follows_write_mode_of_the_copy() {
    use crate::keys::DeltaAct;
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    events::agent_msg(&mut app, cmds, agent::Msg::view_pin("all".into()));
    app.shown.docs.writing = true;
    delta::key(&mut app, cmds, Some(DeltaAct::Write));
    assert_eq!(
        app.agent.chat_pinned(),
        Some("all"),
        "write mode in the copy"
    );
    app.shown.docs.writing = false;
    delta::key(&mut app, cmds, Some(DeltaAct::Write));
    assert_eq!(app.agent.chat_pinned(), None, "write mode starts");
}

/// What the status bar says now.
fn said(app: &App) -> String {
    app.status.view().said.unwrap_or_default()
}

/// A turn of the wheel down over `target`.
fn wheel_on(target: Target) -> Pointed {
    Pointed {
        kind: MouseEventKind::ScrollDown,
        ..press_on(target)
    }
}

/// Write mode on a new note of 40 lines, with the cursor on its first line.
fn writing_lines(app: &mut App, cmds: &mut Commands) {
    use crate::core::app::files_apply::docs_msg;
    use crate::core::docs::Msg;
    files::start_write(app, cmds, true);
    let text: Vec<String> = (0..40).map(|n| format!("line {n}")).collect();
    docs_msg(app, cmds, Msg::editor_type_str(text.join("\n")));
    docs_msg(app, cmds, Msg::editor_cursor(0, 0));
}

// D-R1-2, `find::find_said`: the find panel that the user left goes back to the full screen of
// the copy.
#[test]
fn a_left_find_panel_keeps_the_full_screen_of_the_copy() {
    use crate::core::app::docs_told::Find;
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    app.shown.agent.full_screen = Some(2);
    find::find_said(&mut app, cmds, Find::Left);
    assert_eq!(app.agent.full_screen(), Some(2), "the way back");
}

// D-R1-2, `selection::add_line_to_chat`: while the copy says that the chat shows, the focus comes
// back to the pane of the user, and the status bar says where the line went.
#[test]
fn a_line_goes_to_the_chat_and_the_focus_comes_back() {
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    writing_lines(&mut app, cmds);
    app.focus = Focus::Note;
    selection::add_line_to_chat(&mut app, cmds);
    assert!(app.shown.agent.chat, "the chat shows");
    assert_eq!(app.focus, Focus::Note);
    assert!(said(&app).ends_with("is in the chat"), "{}", said(&app));
}

// D-R1-2, `chat::paste_in`: a session on the full screen of the copy takes the paste, not write
// mode.
#[test]
fn a_paste_goes_to_the_full_screen_session_of_the_copy() {
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    files::start_write(&mut app, cmds, true);
    app.shown.agent.full_screen = Some(1);
    chat::paste_in(&mut app, cmds, "pasted".into());
    assert!(
        !app.docs.edit_lines().concat().contains("pasted"),
        "the session takes it"
    );
}

// D-R1-2, `mouse::mouse_in`: a session on the full screen of the copy takes the press: the pane
// under it gets no click.
#[test]
fn the_full_screen_session_of_the_copy_takes_the_press() {
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    app.focus = Focus::Tree;
    app.shown.agent.full_screen = Some(1);
    mouse::mouse_in(&mut app, cmds, press_on(Target::Pane(Focus::Note)));
    assert_eq!(app.focus, Focus::Tree);
}

// D-R1-2, `mouse::wheel`: over the note, write mode of the copy moves the cursor by the rows of
// the screen; without it the read view takes the wheel and the cursor of write mode stays.
#[test]
fn the_wheel_over_the_note_follows_write_mode_of_the_copy() {
    use crate::core::app::Region;
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    writing_lines(&mut app, cmds);
    app.shown.docs.writing = false;
    mouse::mouse_in(&mut app, cmds, wheel_on(Target::Region(Region::Note)));
    assert_eq!(app.docs.edit_cursor().0, 0, "the read view takes it");
    app.shown.docs.writing = true;
    mouse::mouse_in(&mut app, cmds, wheel_on(Target::Region(Region::Note)));
    assert!(app.docs.edit_cursor().0 > 0, "write mode moves the cursor");
}
