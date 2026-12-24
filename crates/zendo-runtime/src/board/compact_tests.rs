use super::now_ms;
use super::tests::fresh;
use crate::core::shared::board::{Event, Kind, Msg, Post};
use std::{fs, thread};

fn post(id: &str) -> Event {
    Event::Post(Post {
        id: id.into(),
        repo: "/r".into(),
        session: 2,
        resource: id.into(),
        text: "x".into(),
        pid: None,
        start: None,
    })
}

// ADR 0021: a journal over its limit compacts itself after a write, and no write of another
// writer is lost.
#[test]
fn writes_during_compactions_are_not_lost() {
    let c = fresh("compact-race", 3);
    let j = c.journal.clone().with_limit(4_000);
    thread::scope(|s| {
        for t in 0..4 {
            let j = j.clone();
            s.spawn(move || {
                for i in 0..40 {
                    let m = Msg {
                        id: format!("m{t}-{i}"),
                        repo: "/r".into(),
                        from: t,
                        to: Some("session:4".into()),
                        kind: Kind::Task,
                        status: None,
                        in_reply_to: None,
                        reply_to: None,
                        text: "x".repeat(40),
                    };
                    j.append(&[Event::Msg(m)]).unwrap();
                }
            });
        }
    });
    assert_eq!(j.state().msgs.len(), 160, "every message is there");
    let _ = fs::remove_dir_all(c.journal.dir());
}

// ADR 0021: a compaction makes a new file, and the stamp shows it.
#[test]
fn a_compaction_makes_a_new_file() {
    let c = fresh("compact-stamp", 3);
    c.journal.append(&[post("p")]).unwrap();
    let before = c.journal.stamp();
    c.journal.compact(now_ms()).unwrap();
    assert_ne!(c.journal.stamp().0, before.0);
    assert_eq!(c.journal.state().live_posts().count(), 1);
    let _ = fs::remove_dir_all(c.journal.dir());
}
