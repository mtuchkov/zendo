//! The chat pane alone (COMP-4).
use super::{ChatPane, Cmd, ComposerMsg, EditMsg, Msg, News, Out};
use crate::core::agent::conversation::chat_input::composer::window;
use crate::core::shared::agent as crate_agent;
use crate::core::shared::agent::Attachment;
use crate::core::shared::disk::Opened;
use crate::core::shared::state::InputDraft;
use crate::core::times;
use crate::text::editor::DateFormat;
use std::path::PathBuf;
use std::time::Duration;
use zendo_test_support::testing;

/// The update of the pane at the time now, for the tests that do not look at the time.
trait UpNow {
    fn up(&mut self, msg: Msg) -> Vec<Out>;
}

impl UpNow for ChatPane {
    fn up(&mut self, msg: Msg) -> Vec<Out> {
        self.update(msg, times::now())
    }
}

// CLAUDE-45: the drafts of the sessions go into the state and come back from it, with the chips,
// their contexts and their files.
#[test]
fn drafts_go_to_the_state_and_come_back() {
    let mut p = ChatPane::default();
    p.composer_mut(2)
        .update(ComposerMsg::TypeStr("why ".into()));
    p.composer_mut(2).update(ComposerMsg::AddChip {
        base: "sel".into(),
        context: Some("> text".into()),
        attach: None,
        at_end: false,
    });
    p.composer_mut(2).update(ComposerMsg::AddChip {
        base: "otes/b.md".into(),
        context: None,
        attach: Some(Attachment::File("/r/notes/b.md".into())),
        at_end: false,
    });
    p.composer_mut(2)
        .update(ComposerMsg::Context("Changes".into()));
    let drafts = p.drafts();
    assert_eq!(
        drafts.keys().copied().collect::<Vec<_>>(),
        [2],
        "only a session with something in it"
    );
    let mut q = ChatPane::default();
    q.load(&drafts);
    let c = q.composer(2);
    assert_eq!(c.input().text(), "why ⟦sel⟧ ⟦otes/b.md⟧ ");
    assert_eq!(c.chips()[0].context.as_deref(), Some("> text"));
    assert!(matches!(&c.chips()[1].attach, Some(Attachment::File(f)) if f.ends_with("b.md")));
    assert!(c.has_context());
    assert_eq!(q.drafts(), drafts, "a load and a save give the same drafts");
}

// ADR 0011: the drafts go to the state 2 s after the last change, so a crash loses at most 2 s.
#[test]
fn the_drafts_are_due_two_seconds_after_the_last_change() {
    let mut p = ChatPane::default();
    let t0 = testing::now();
    assert!(!p.due(t0), "nothing changed");
    p.composer_mut(0).update(ComposerMsg::TypeStr("a".into()));
    assert!(!p.due(t0));
    p.composer_mut(0).update(ComposerMsg::TypeStr("b".into()));
    assert!(
        !p.due(t0 + Duration::from_secs(1)),
        "a change starts the 2 s again"
    );
    assert!(p.due(t0 + Duration::from_secs(3)));
    p.mark_saved();
    assert!(!p.due(t0 + Duration::from_secs(9)), "saved");
}

// CLAUDE-45, COMP-3: `Save` gives the drafts for the state, and they count as saved: no save is
// due after it.
#[test]
fn save_gives_the_drafts_for_the_state() {
    let mut p = ChatPane::default();
    let t0 = testing::now();
    p.composer_mut(1).update(ComposerMsg::TypeStr("a".into()));
    assert!(!p.due(t0), "the change starts the pause");
    assert!(p.due_at().is_some());
    let outs = p.up(Msg::Save);
    let [Out::Drafts(drafts)] = &outs[..] else {
        panic!("the drafts: {outs:?}");
    };
    assert_eq!(drafts.keys().copied().collect::<Vec<_>>(), [1]);
    assert_eq!(drafts[&1].text, "a");
    assert_eq!(p.due_at(), None, "saved");
}

// CLAUDE-45: a draft that comes back at the start is the text that the user left, and opens no
// suggestion of the slash commands: `enter` sends it as it is (the review of S12 step 5, P14-7).
#[test]
fn a_draft_comes_back_without_suggestions() {
    let mut p = ChatPane::default();
    p.set_commands(vec![crate_agent::Command {
        name: "new".into(),
        description: "a new thread".into(),
        hint: None,
    }]);
    let draft = InputDraft {
        text: "/ne".into(),
        ..Default::default()
    };
    p.load(&[(0, draft)].into());
    assert_eq!(p.composer(0).input().text(), "/ne");
    assert!(!p.composer(0).slash().open, "no suggestion opens by itself");
}

// CLAUDE-22, CLAUDE-49, CLAUDE-16, TICKET-6: the pane asks the runtime for what the input of a
// slot needs, with the slot: the files of the `@` suggestions, the file of a chip after a
// double-click, with the cancel of the older open first, and the files that a paste names.
#[test]
fn the_pane_asks_the_runtime_for_what_an_input_needs() {
    let mut p = ChatPane::default();
    let typed = p.up(Msg::Input {
        session: 2,
        msg: ComposerMsg::TypeStr("@a".into()),
    });
    assert!(typed.is_empty(), "{typed:?}");
    let at = p.up(Msg::Input {
        session: 2,
        msg: ComposerMsg::UpdateAt(Vec::new()),
    });
    assert!(
        matches!(&at[..], [Out::Do(Cmd::ListFiles { session: 2 })]),
        "{at:?}"
    );
    let at = testing::now();
    let click = |content: &str| Msg::Window {
        session: 3,
        msg: window::Msg::ClickMessage {
            content: content.into(),
        },
    };
    p.update(click("@/repo/a.md"), times::at(at));
    let first = p.update(click("@/repo/a.md"), times::at(at));
    let [
        Out::Do(Cmd::OpenChip {
            session: 3,
            ticket,
            path,
            image: false,
            ..
        }),
    ] = &first[..]
    else {
        panic!("the chip asks for its file: {first:?}")
    };
    assert_eq!(path, &PathBuf::from("/repo/a.md"));
    let ticket = *ticket;
    p.update(click("@/repo/b.md"), times::at(at));
    let second = p.update(click("@/repo/b.md"), times::at(at));
    assert!(
        matches!(&second[..], [Out::Cancel { session: 3, ticket: old }, Out::Do(Cmd::OpenChip { session: 3, .. })] if *old == ticket),
        "{second:?}"
    );
    let pasted = p.up(Msg::Pasted("/repo/a.md".into()));
    assert!(
        matches!(&pasted[..], [Out::Do(Cmd::DroppedFiles { text })] if text == "/repo/a.md"),
        "{pasted:?}"
    );
}

/// A click on the image chip of a message in the chat of slot 1.
fn image_click() -> Msg {
    Msg::Window {
        session: 1,
        msg: window::Msg::ClickMessage {
            content: "@/repo/a.png".into(),
        },
    }
}

// CLAUDE-53, CLAUDE-52, CLAUDE-22, CLAUDE-16: the answers of the runtime come back as the news of the pane:
// the text of a chip goes into the window of its slot, an open in the program of the system
// says so in the status bar, and the files of the repository and of a paste go up to the root,
// which adds the templates and the input that waited.
#[test]
fn the_answers_of_the_runtime_go_to_the_input_or_up() {
    let mut p = ChatPane::default();
    let at = testing::now();
    p.update(image_click(), times::at(at));
    let asked = p.update(image_click(), times::at(at));
    let [Out::Do(Cmd::OpenChip { ticket, label, .. })] = &asked[..] else {
        panic!("the chip asks for its file: {asked:?}")
    };
    let (ticket, label) = (*ticket, label.clone());
    let failed = p.up(Msg::News(News::ChipOpened {
        session: 1,
        ticket,
        label: label.clone(),
        opened: Opened::Failed("gone".into()),
    }));
    assert!(failed.is_empty(), "{failed:?}");
    let view = p
        .composer(1)
        .chip_view()
        .expect("the window shows the error");
    assert_eq!(view.lines, [("gone".to_string(), false)]);
    assert!(
        p.composer(0).chip_view().is_none(),
        "only the window of its slot"
    );
    p.up(Msg::Window {
        session: 1,
        msg: window::Msg::Close,
    });
    p.update(image_click(), times::at(at));
    let again = p.update(image_click(), times::at(at));
    let [Out::Do(Cmd::OpenChip { ticket, label, .. })] = &again[..] else {
        panic!("the chip asks for its file again: {again:?}")
    };
    let outside = p.up(Msg::News(News::ChipOpened {
        session: 1,
        ticket: *ticket,
        label: label.clone(),
        opened: Opened::Outside,
    }));
    assert!(
        matches!(&outside[..], [Out::Flash(text)] if text.contains("opens in the program of the system")),
        "{outside:?}"
    );
    let files = vec![PathBuf::from("a.md")];
    let listed = p.up(Msg::News(News::FilesListed {
        session: 4,
        files: files.clone(),
    }));
    assert!(
        matches!(&listed[..], [Out::FilesListed { session: 4, files: f }] if *f == files),
        "{listed:?}"
    );
    let dropped = p.up(Msg::News(News::Dropped {
        text: "a.md".into(),
        files: Some(files.clone()),
    }));
    assert!(
        matches!(&dropped[..], [Out::Dropped { text, files: Some(f) }] if text == "a.md" && *f == files),
        "{dropped:?}"
    );
}

// MSG-3, TEXT-15 (#360): the pane gives the time of its update to the input of the slot: `//`
// becomes the date of that time.
#[test]
fn the_pane_gives_the_time_of_its_update_to_the_input() {
    let mut p = ChatPane::default();
    let day = times::noon(chrono::NaiveDate::from_ymd_opt(2026, 12, 3).expect("a date"));
    for c in "//".chars() {
        let msg = EditMsg::Type {
            c,
            dates: DateFormat::default(),
        };
        p.update(Msg::Edit { session: 1, msg }, day);
    }
    let text = p.composer(1).input().text();
    assert!(
        text.starts_with("2026-12-03"),
        "the date of the update: {text}"
    );
}

// MSG-3, ADR 0011 (#362): a tick holds no time: the pane takes the time of its update, and the
// drafts are due 2 s after the last change at the times of the updates.
#[test]
fn a_tick_takes_the_time_of_the_update() {
    let mut p = ChatPane::default();
    let t0 = times::now().instant;
    let tick = |p: &mut ChatPane, after: u64| {
        p.update(Msg::Tick, times::at(t0 + Duration::from_secs(after)))
    };
    p.composer_mut(0).update(ComposerMsg::TypeStr("a".into()));
    assert!(tick(&mut p, 0).is_empty(), "the change starts the 2 s");
    assert!(tick(&mut p, 1).is_empty(), "1 s after the change");
    assert!(
        matches!(tick(&mut p, 2)[..], [Out::Due]),
        "2 s after the change"
    );
}

// MSG-3, CLAUDE-63, COMP-4 (#310): a click holds no time: two clicks on a chip of a message are a
// double-click when the updates that carry them come within 500 ms, and are not when they come
// later.
#[test]
fn a_double_click_takes_the_time_of_the_updates() {
    let click = || Msg::Window {
        session: 0,
        msg: window::Msg::ClickMessage {
            content: "@/repo/a.md".into(),
        },
    };
    let t0 = times::now().instant;
    let mut p = ChatPane::default();
    p.update(click(), times::at(t0));
    let slow = p.update(click(), times::at(t0 + Duration::from_secs(10)));
    assert!(slow.is_empty(), "10 s apart are two clicks: {slow:?}");
    let fast = p.update(
        click(),
        times::at(t0 + Duration::from_secs(10) + Duration::from_millis(100)),
    );
    assert!(
        matches!(&fast[..], [Out::Do(Cmd::OpenChip { session: 0, .. })]),
        "100 ms apart are a double-click: {fast:?}"
    );
}

// CLAUDE-38, CLAUDE-47, COMP-1: the name of a pasted image goes to each chat input, and each one
// whose chip has the image labels it, also a second input with the same image; the other inputs
// keep their chips, and the pane reads no chip of an input.
#[test]
fn the_input_with_the_chip_of_an_image_labels_it() {
    let mut p = ChatPane::default();
    let image = PathBuf::from("/tmp/paste-1.png");
    let chip = |attach: Attachment| ComposerMsg::AddChip {
        base: "Image".into(),
        context: None,
        attach: Some(attach),
        at_end: false,
    };
    for (session, attach) in [
        (0, Attachment::Image("/tmp/other.png".into())),
        (2, Attachment::Image(image.clone())),
        (6, Attachment::Image(image.clone())),
    ] {
        p.up(Msg::Input {
            session,
            msg: chip(attach),
        });
    }
    p.up(Msg::LabelImage {
        path: image,
        name: "a cat".into(),
    });
    assert_eq!(p.composer(2).chips()[0].label, "⟦Image: a cat⟧");
    assert_eq!(p.composer(6).chips()[0].label, "⟦Image: a cat⟧");
    assert_eq!(p.composer(0).chips()[0].label, "⟦Image⟧", "another image");
}
