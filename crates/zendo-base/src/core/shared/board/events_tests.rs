use super::{End, Event, How, Kind, Line, Msg, Post, Status};

/// The line of a journal that an earlier version wrote, read back: the type keeps the format of
/// the file (BOARD-1, ADR 0021).
fn read(text: &str) -> Line {
    serde_json::from_str(text).expect("a line of the journal")
}

// BOARD-1: a line of the journal is one JSON object with the time, the tag `t` of the event and
// its fields; a message with no optional field reads, and writes back the same line.
#[test]
fn a_line_of_the_journal_keeps_its_format() {
    let text = r#"{"at":5,"t":"msg","id":"m1","repo":"/r","from":3,"to":"session:2","kind":"task","status":"accepted","in_reply_to":"m0","reply_to":"3/oci","text":"x"}"#;
    let line = read(text);
    let msg = Msg {
        id: "m1".into(),
        repo: "/r".into(),
        from: 3,
        to: Some("session:2".into()),
        kind: Kind::Task,
        status: Some(Status::Accepted),
        in_reply_to: Some("m0".into()),
        reply_to: Some("3/oci".into()),
        text: "x".into(),
    };
    assert_eq!(
        line,
        Line {
            at: 5,
            ev: Event::Msg(msg)
        }
    );
    assert_eq!(serde_json::to_string(&line).unwrap(), text);
    let bare =
        read(r#"{"at":1,"t":"msg","id":"m","repo":"/r","from":0,"kind":"question","text":"q"}"#);
    assert!(
        matches!(&bare.ev, Event::Msg(m) if m.to.is_none() && m.status.is_none() && m.kind == Kind::Question)
    );
}

// BOARD-1, BOARD-13, BOARD-15: the claim of a delivery, a post, and the end of a post that a
// compaction wrote read with their tags.
#[test]
fn the_other_events_of_the_journal_keep_their_tags() {
    let claim = read(r#"{"at":2,"t":"claim","msg":"m1","to":2,"how":"watched"}"#);
    assert_eq!(
        claim.ev,
        Event::Claim {
            msg: "m1".into(),
            to: 2,
            how: How::Watched
        }
    );
    let post = read(
        r#"{"at":3,"t":"post","id":"p","repo":"/r","session":2,"resource":"port:1","text":"x","pid":7,"start":9}"#,
    );
    let want = Post {
        id: "p".into(),
        repo: "/r".into(),
        session: 2,
        resource: "port:1".into(),
        text: "x".into(),
        pid: Some(7),
        start: Some(9),
    };
    assert_eq!(post.ev, Event::Post(want));
    let ended = read(
        r#"{"at":9,"t":"ended","post":"p","end":{"why":"tombstone","repo":"/r","session":1}}"#,
    );
    assert_eq!(
        ended.ev,
        Event::Ended {
            post: "p".into(),
            end: End::Tombstone {
                repo: "/r".into(),
                session: 1
            }
        }
    );
    let choice = read(r#"{"at":4,"t":"choice","msg":"m1","to":null}"#);
    assert_eq!(
        choice.ev,
        Event::Choice {
            msg: "m1".into(),
            to: None
        }
    );
}
