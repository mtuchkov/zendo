use super::{Meta, Metadata, Msg, Out, needs, parse_meta, with_meta};

// NOTE-22, NOTE-23: the title and the front matter go in only where the file lacks them.
#[test]
fn title_and_front_matter_go_in_only_when_missing() {
    let answer = "TITLE: Retention of audit logs\nFRONT MATTER:\nstatus: draft\ndate: 2026-11-12\nlevel: the retention rules\nEND";
    let (t, f) = parse_meta(answer);
    assert_eq!(t.as_deref(), Some("Retention of audit logs"));
    assert_eq!(
        f.as_deref(),
        Some("status: draft\ndate: 2026-11-12\nlevel: the retention rules")
    );
    let both = Meta {
        title: true,
        front: true,
    };
    assert_eq!(
        with_meta("Keep logs for 90 days.\n", both, t.as_deref(), f.as_deref()).unwrap(),
        "---\nstatus: draft\ndate: 2026-11-12\nlevel: the retention rules\n---\n\n# Retention of audit logs\n\nKeep logs for 90 days.\n"
    );
    let fm = "---\nstatus: approved\n---\nText\n";
    assert_eq!(
        with_meta(fm, both, t.as_deref(), f.as_deref()).unwrap(),
        "---\nstatus: approved\n---\n# Retention of audit logs\n\nText\n",
        "the old front matter stays"
    );
    assert_eq!(
        with_meta("# Has one\n", both, t.as_deref(), None),
        None,
        "nothing to add"
    );
    assert_eq!(parse_meta("I cannot.").0, None);
    let plain = Meta {
        title: true,
        front: false,
    };
    assert_eq!(
        with_meta(
            "Rate limits\n\nThe API shall allow 100.\n",
            plain,
            Some("Rate limits"),
            None
        )
        .unwrap(),
        "# Rate limits\n\nThe API shall allow 100.\n",
        "the first line becomes the title"
    );
}

// COMP-4, NOTE-22, NOTE-23: a file waits once; the next file goes to the agent; the answer goes into the text, and
// an answer without what the file lacks says so only when the turn failed.
#[test]
fn a_file_waits_once_and_takes_the_answer() {
    let mut m = Metadata::default();
    assert_eq!(m.update(Msg::Ask("a.md".into())), [Out::Waits]);
    assert_eq!(m.update(Msg::Ask("a.md".into())), [], "it waits already");
    assert!(m.waits("a.md") && !m.waits("b.md"));
    assert_eq!(
        (m.update(Msg::Next), m.update(Msg::Next)),
        (vec![Out::Ask("a.md".into())], vec![])
    );
    let meta = needs("Rate limits\n\nThe API shall allow 100.\n", true).expect("no title");
    assert_eq!(
        meta,
        Meta {
            title: true,
            front: false
        },
        "a note gets no front matter"
    );
    // The answer waits for the text of the file now, which the root gives (NOTE-23).
    let mut done = |answer: &str, failed: Option<&str>| {
        let answered = m.update(Msg::Answered {
            rel: "a.md".into(),
            meta,
            answer: answer.into(),
            failed: failed.map(str::to_string),
        });
        assert_eq!(answered, [Out::Text("a.md".into())]);
        m.update(Msg::Now {
            rel: "a.md".into(),
            now: Some("Text\n".into()),
        })
    };
    assert_eq!(
        done("TITLE: Limits", None),
        [Out::Write {
            rel: "a.md".into(),
            text: "# Limits\n\nText\n".into(),
            what: "a title"
        }]
    );
    assert_eq!(done("I cannot.", None), []);
    assert_eq!(
        done("", Some("down\nmore")),
        [Out::Flash("no title from the agent: down".into())]
    );
}
