//! The title of a new note (docs/zendo/float-title.md) without an app (COMP-4).
use super::{DateTime, Local, Msg, Out, TitleJob, Titles, body_of, ripe, title_of, with_title};
use zendo_test_support::testing;

// FLOAT-19, FLOAT-21: the title of the agent goes in where the note has none, replaces only the
// title of the agent, and leaves the title of the user.
#[test]
fn a_title_goes_in_only_where_the_user_has_none() {
    assert_eq!(
        with_title("# \n\nGreen tea.", "Tea", None).as_deref(),
        Some("# Tea\n\nGreen tea."),
        "the empty title line"
    );
    assert_eq!(
        with_title("Green tea.\nBlack tea.", "Tea", None).as_deref(),
        Some("# Tea\n\nGreen tea.\nBlack tea."),
        "no title line"
    );
    assert_eq!(
        with_title("# Mine\n\nGreen tea.", "Tea", None),
        None,
        "the title of the user"
    );
    assert_eq!(
        with_title("# Tea\n\nGreen tea.", "Teas", Some("Tea")).as_deref(),
        Some("# Teas\n\nGreen tea."),
        "the title of the agent"
    );
    assert_eq!(
        with_title("# Mine\n\nGreen tea.", "Teas", Some("Tea")),
        None,
        "the user changed the title of the agent"
    );
    assert_eq!(
        with_title("# Tea\n\nGreen tea.", "Tea", Some("Tea")),
        None,
        "the same title"
    );
    assert_eq!(
        with_title("\nGreen tea.", "Tea", Some("Old")).as_deref(),
        Some("# Tea\n\n\nGreen tea."),
        "the user took the title away"
    );
}

// FLOAT-18: three lines with text, or 200 chars, are enough for a title; blank lines do not count.
#[test]
fn three_lines_or_200_chars_are_enough_for_a_title() {
    assert!(!ripe("One.\n\nTwo."));
    assert!(!ripe("# \n\nOne.\nTwo."), "the empty title line is no text");
    assert_eq!(
        (title_of("# \n\nOne."), body_of("# \n\nOne.")),
        (None, "One.")
    );
    assert!(ripe("One.\nTwo.\n\nThree."));
    assert!(ripe(&"word ".repeat(41)));
    assert_eq!(title_of("\n# Tea \n\nbody"), Some("Tea"));
    assert_eq!(body_of("# Tea\n\nGreen.\n"), "Green.");
    assert_eq!(body_of("Green.\nBlack.\n"), "Green.\nBlack.");
}

fn closed(t: &mut Titles, opened: DateTime<Local>, path: &str, text: &str) -> Vec<Out> {
    t.update(Msg::Closed {
        opened,
        path: path.into(),
        text: text.into(),
        quiet: false,
    })
}

// SPEC-7, FLOAT-20: the note of a closed float that went to spec keeps the name of its file; the
// mark goes by the file, so it holds for each way to spec.
#[test]
fn a_note_that_went_to_spec_keeps_its_name() {
    let mut t = Titles::default();
    let (first, second) = (
        testing::clock().1,
        testing::clock().1 + chrono::Duration::seconds(1),
    );
    closed(&mut t, first, "/r/docs/notes/a.md", "a");
    closed(&mut t, second, "/r/docs/notes/b.md", "b");
    assert!(!t.keeps_name(first) && !t.keeps_name(second));
    t.update(Msg::KeepName("/r/docs/notes/a.md".into()));
    assert!(
        t.keeps_name(first) && !t.keeps_name(second),
        "only the note that went to spec"
    );
    t.update(Msg::KeepName("/r/docs/notes/none.md".into()));
    assert!(
        !t.keeps_name(second),
        "a file of no closed float marks nothing"
    );
}

// COMP-4, FLOAT-19, FLOAT-21: a closed float without a title waits for one; a title of the user
// stays; the answer goes into the file, and a note that went to spec is not renamed.
#[test]
fn a_closed_float_waits_for_its_title() {
    let (mut t, opened) = (Titles::default(), testing::clock().1);
    assert_eq!(
        closed(&mut t, opened, "/r/a.md", "# Mine\n\nGreen tea."),
        []
    );
    assert!(
        !t.waits() && t.closed_note(opened).is_none(),
        "the title of the user stays"
    );
    assert_eq!(
        closed(&mut t, opened, "/r/a.md", "Green tea."),
        [Out::Waits],
        "the agent has to run"
    );
    assert!(t.waits());
    t.update(Msg::Moved {
        old: "/r/a.md".into(),
        new: "/r/b.md".into(),
    });
    assert_eq!(
        t.closed_note(opened),
        Some(&"/r/b.md".into()),
        "the note follows its file"
    );
    t.update(Msg::Moved {
        old: "/r/b.md".into(),
        new: "/r/a.md".into(),
    });
    let job = TitleJob { opened, old: None };
    assert_eq!(
        t.update(Msg::Next),
        [Out::Ask {
            job: job.clone(),
            path: "/r/a.md".into()
        }]
    );
    assert_eq!(t.update(Msg::Next), [], "nothing waits");
    t.update(Msg::KeepName("/r/a.md".into()));
    let answer = |title: Option<&str>, float: Option<&str>| Msg::Answer {
        job: job.clone(),
        title: title.map(str::to_string),
        failed: Some("down".into()),
        float: float.map(str::to_string),
    };
    let into_file = Out::IntoFile {
        path: "/r/a.md".into(),
        title: "Tea".into(),
        old: None,
        rename: false,
    };
    assert_eq!(t.update(answer(Some("Tea"), None)), [into_file]);
    assert_eq!(
        t.update(answer(Some("Tea"), Some("Green tea."))),
        [Out::IntoFloat {
            title: "Tea".into(),
            text: "# Tea\n\nGreen tea.".into()
        }]
    );
    assert_eq!(
        t.update(answer(None, None)),
        [Out::Flash("no title from the agent: down".into())]
    );
}

// COMP-4, FLOAT-18, FLOAT-21, FLOAT-23: the open float asks once, when its body has three lines
// and no title; its title of the agent goes again at the close when the text changed since.
#[test]
fn the_open_float_asks_once_and_the_close_asks_again() {
    let (mut t, opened) = (Titles::default(), testing::clock().1);
    let typed = |text: &str| Msg::Typed {
        opened,
        text: text.into(),
    };
    assert_eq!(t.update(typed("One.\nTwo.")), [], "two lines");
    assert_eq!(
        t.update(typed("One.\nTwo.\nThree.")),
        [Out::AskFloat(TitleJob { opened, old: None })]
    );
    assert_eq!(
        t.update(typed("One.\nTwo.\nThree.\nFour.")),
        [],
        "asked once"
    );
    let answer = Msg::Answer {
        job: TitleJob { opened, old: None },
        title: Some("Count".into()),
        failed: None,
        float: Some("One.\nTwo.\nThree.".into()),
    };
    assert_eq!(
        t.update(answer),
        [Out::IntoFloat {
            title: "Count".into(),
            text: "# Count\n\nOne.\nTwo.\nThree.".into()
        }]
    );
    assert_eq!(
        closed(&mut t, opened, "/r/c.md", "# Count\n\nOne.\nTwo.\nThree."),
        [],
        "the same text: no question"
    );
    let mut t2 = Titles::default();
    t2.update(Msg::Typed {
        opened,
        text: "One.\nTwo.\nThree.".into(),
    });
    t2.update(Msg::Answer {
        job: TitleJob { opened, old: None },
        title: Some("Count".into()),
        failed: None,
        float: Some("One.\nTwo.\nThree.".into()),
    });
    assert_eq!(
        closed(
            &mut t2,
            opened,
            "/r/c.md",
            "# Count\n\nOne.\nTwo.\nThree.\nFour."
        ),
        [Out::Waits],
        "new text"
    );
    assert_eq!(
        t2.update(Msg::Next),
        [Out::Ask {
            job: TitleJob {
                opened,
                old: Some("Count".into())
            },
            path: "/r/c.md".into()
        }]
    );
}
