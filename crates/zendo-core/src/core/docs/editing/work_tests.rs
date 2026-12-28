//! The work on a document without an app or another component (COMP-4, ADR 0008).
use super::{Base, Diffed, ENGAGED, Msg, Out, View, Work};
use crate::core::shared::tree::base;
use crate::core::shared::tree::base::{AtBase, Rev};
use crate::core::shared::work_io::{Cmd, News};
use crate::text::decor::{DeltaText, DiffAsk};
use crate::text::highlight;
use std::path::Path;

/// The ask for the text of `rel` at the base, in the repository `/r` with no chosen base.
fn ask_head(rel: &str) -> Msg {
    Msg::AskHead {
        rel: rel.into(),
        root: "/r".into(),
        chosen: None,
    }
}

/// A text of a base, as the runtime reads it.
fn read(text: &str) -> AtBase {
    AtBase {
        text: Some(text.into()),
        said: Default::default(),
    }
}

// ADR 0008: the delta opens at its top; the other base starts at the top too; the draw keeps the
// scroll in the text.
#[test]
fn the_delta_opens_at_the_top_and_stays_in_the_text() {
    let mut w = Work::default();
    assert!(w.toggle_delta() && w.view().open);
    w.scroll_delta(false, 30);
    w.scroll_delta(true, 5);
    assert_eq!(w.view().scroll, 25);
    assert_eq!(w.fit_delta(10), 10, "the last first row");
    w.delta_bottom();
    assert_eq!(w.fit_delta(40), 40);
    assert_eq!(w.base(), Base::Worktree);
    w.switch_base();
    assert_eq!((w.base(), w.view().scroll), (Base::LastVisit, 0));
    w.scroll_delta(true, 3);
    assert_eq!(w.view().scroll, 0);
    w.scroll_delta(false, 3);
    assert!(!w.toggle_delta() && w.view().scroll == 0);
    w.toggle_delta();
    w.close_delta();
    assert!(!w.view().open);
}

// ADR 0008: a visit counts as work after an edit, or after enough scrolls and clicks.
#[test]
fn a_visit_counts_after_an_edit_or_enough_moves() {
    let mut w = Work::default();
    w.interact(100);
    assert!(!w.visit_counts(), "no visit: nothing to count");
    w.start_visit(Some("a.md".into()));
    w.interact(ENGAGED - 1);
    assert!(!w.visit_counts());
    w.interact(1);
    assert!(w.visit_counts());
    w.start_visit(Some("b.md".into()));
    assert!(!w.visit_counts(), "a new visit starts from nothing");
    w.mark_edited();
    assert!(w.visit_counts());
    assert_eq!(w.take_visit().map(|v| v.path), Some("b.md".into()));
    assert!(w.visit_path().is_none());
}

// TICKET-4, TICKET-5: the model asks once for the file of the delta in git HEAD, again after a
// look at the disk, and takes only the answer to its last question.
#[test]
fn the_head_of_the_delta_is_asked_once_and_takes_the_last_answer() {
    let mut w = Work::default();
    let (first, _) = w.ask_head("a.md").expect("asked");
    assert!(
        w.ask_head("a.md").is_none() && w.head_of("a.md").is_none(),
        "one question for a document"
    );
    w.head_again();
    let (second, replaced) = w.ask_head("a.md").expect("asked again after a look");
    assert_eq!(
        replaced,
        Some(first),
        "TICKET-6: the older question is cancelled"
    );
    w.head_read(first, "a.md".into(), read("old"));
    assert!(
        w.head_of("a.md").is_none(),
        "the answer to an older question"
    );
    w.head_read(second, "a.md".into(), read("new"));
    assert_eq!(w.head_of("a.md"), Some(&Some("new".to_string())));
    assert!(w.head_of("b.md").is_none(), "a different document");
    let (third, _) = w.ask_head("b.md").expect("a new document");
    w.head_read(third, "b.md".into(), Default::default());
    assert_eq!(w.head_of("b.md"), Some(&None), "not in git");
}

// TICKET-7 (B4A-2): the delta pane closes while the read of the text in git HEAD waits: the read
// is cancelled, and the pane asks again when it opens.
#[test]
fn the_close_of_the_delta_cancels_the_read_of_the_head() {
    let mut w = Work::default();
    assert!(matches!(&w.update(Msg::Toggle)[..], [Out::Open(true)]));
    let [Out::Do(Cmd::Read { ticket, .. })] = &w.update(ask_head("a.md"))[..] else {
        panic!("the head is asked")
    };
    let ticket = *ticket;
    let out = w.update(Msg::Toggle);
    assert!(
        matches!(&out[..], [Out::Open(false), Out::Cancel(t)] if *t == ticket),
        "{out:?}"
    );
    w.update(Msg::Toggle);
    assert!(
        matches!(&w.update(ask_head("a.md"))[..], [Out::Do(Cmd::Read { .. })]),
        "asked again"
    );
}

// WORK-6, WORK-14: the base of the delta starts at the base of the worktree, and the action
// `delta.base` switches it in turn to the last visit, git HEAD, `main` and `origin/main`, each from
// the top of the delta; the text of one base does not stand for the text of another.
#[test]
fn the_base_goes_in_turn_to_head_and_main() {
    let mut w = Work::default();
    let mut bases = vec![w.base()];
    for _ in 0..5 {
        w.scroll_delta(false, 4);
        w.switch_base();
        assert_eq!(w.view().scroll, 0);
        bases.push(w.base());
    }
    assert_eq!(
        bases,
        [
            Base::Worktree,
            Base::LastVisit,
            Base::GitHead,
            Base::Main,
            Base::OriginMain,
            Base::Worktree
        ]
    );
    w.switch_base();
    w.switch_base();
    let (ticket, _) = w.ask_head("a.md").expect("the text in git HEAD is asked");
    w.head_read(ticket, "a.md".into(), read("head"));
    assert_eq!(w.head_of("a.md"), Some(&Some("head".to_string())));
    w.switch_base();
    assert_eq!(
        w.head_of("a.md"),
        None,
        "the text of HEAD is not the text of main"
    );
    let (ticket, _) = w.ask_head("a.md").expect("the text in main is asked");
    w.head_read(ticket, "a.md".into(), read("main"));
    assert_eq!(w.head_of("a.md"), Some(&Some("main".to_string())));
    w.switch_base();
    assert_eq!(
        w.head_of("a.md"),
        None,
        "the text of main is not the text of origin/main"
    );
}

// WORK-16: when the user chooses another base of the worktree, the delta reads its base again:
// the text of the old base does not stand for the new one.
#[test]
fn a_new_worktree_base_reads_the_base_again() {
    let mut w = Work::default();
    assert_eq!(w.base(), Base::Worktree);
    let (ticket, _) = w.ask_head("a.md").expect("the text at the base is asked");
    w.head_read(ticket, "a.md".into(), read("old base"));
    assert_eq!(w.head_of("a.md"), Some(&Some("old base".to_string())));
    assert!(w.ask_head("a.md").is_none(), "asked once");
    w.base_moved();
    assert_eq!(w.head_of("a.md"), None, "the old text is not the new base");
    let (ticket, _) = w.ask_head("a.md").expect("asked again");
    w.head_read(ticket, "a.md".into(), read("new base"));
    assert_eq!(w.head_of("a.md"), Some(&Some("new base".to_string())));
}

// COMP-4, ADR 0008, TICKET-4: the pane opens; the text in git HEAD is asked once for a document;
// a visit that ends gives what it counted.
#[test]
fn the_delta_and_the_visit_change_by_their_messages() {
    let mut w = Work::default();
    assert!(matches!(&w.update(Msg::Toggle)[..], [Out::Open(true)]));
    assert!(
        matches!(&w.update(ask_head("a.md"))[..], [Out::Do(Cmd::Read { rel, .. })] if rel == "a.md")
    );
    assert!(w.update(ask_head("a.md")).is_empty(), "asked once");
    w.update(Msg::StartVisit(Some("a.md".into())));
    w.update(Msg::Edited);
    assert!(matches!(
        &w.update(Msg::EndVisit)[..],
        [Out::Ended { edited: true, .. }]
    ));
    assert!(w.update(Msg::EndVisit).is_empty());
    w.update(Msg::Close);
    assert!(!w.view().open);
}

// VIEW-4 (S81-121), COMP-3: the model lays the rows of a recap once for its text and width, and
// keeps the last ones: the head of a note takes them, and the view renders none. The work decides
// which of the recaps that the parent names it lays: a recap that it laid is not laid again.
#[test]
fn the_model_lays_the_rows_of_a_recap() {
    let mut w = Work::default();
    assert!(w.recap_rows("- one", 40).is_none());
    w.update(Msg::LayRecaps(vec![("- one".into(), 40)]));
    let rows = w.recap_rows("- one", 40).expect("the rows are laid").len();
    assert!(
        rows > 0 && w.recap_rows("- one", 30).is_none(),
        "another width has its own rows"
    );
    w.update(Msg::LayRecaps(vec![
        ("- one".into(), 40),
        ("- one".into(), 30),
    ]));
    assert_eq!(
        w.recaps_laid(),
        2,
        "only the recap that has no rows is laid"
    );
    let more = (0..super::RECAPS).map(|i| (format!("- {i}"), 40)).collect();
    w.update(Msg::LayRecaps(more));
    assert!(w.recap_rows("- one", 40).is_none(), "the oldest goes");
    assert!(
        w.recap_rows(&format!("- {}", super::RECAPS - 1), 40)
            .is_some()
    );
}

// VIEW-4 (S81-121), COMP-4: with the cache full, a batch whose earlier recap the model laid long ago
// and whose later recap is new keeps the rows of both: the heads show each recap of the batch now.
#[test]
fn a_batch_keeps_the_rows_of_each_of_its_recaps() {
    let mut w = Work::default();
    let full = (0..super::RECAPS).map(|i| (format!("- {i}"), 40)).collect();
    w.update(Msg::LayRecaps(full));
    w.update(Msg::LayRecaps(vec![
        ("- 0".into(), 40),
        ("- new".into(), 40),
    ]));
    assert!(
        w.recap_rows("- 0", 40).is_some() && w.recap_rows("- new", 40).is_some(),
        "the rows of each recap of the batch are there"
    );
    assert!(
        w.recap_rows("- 1", 40).is_none(),
        "the oldest of the others goes"
    );
}

// ASYNC-4, VIEW-4 (B4C-13): the lay of a recap in `update` highlights no line of its fences: its code
// shows plain.
#[test]
fn the_lay_of_a_recap_highlights_no_line() {
    let mut w = Work::default();
    let code: String = (0..200)
        .map(|i| format!("let x{i} = \"s\"; // n\n"))
        .collect();
    let text = format!("- the recap\n\n```rust\n{code}```\n");
    let parsed = highlight::parsed();
    w.update(Msg::LayRecaps(vec![(text.clone(), 60)]));
    assert_eq!(highlight::parsed(), parsed, "the lay highlights no line");
    assert!(
        w.recap_rows(&text, 60).is_some_and(|rows| rows.len() > 200),
        "the rows are laid"
    );
}

// WORK-6, WORK-14: the work asks for the text of the file at the commit of its base: the merge base
// of HEAD and the base of the worktree that the user chose, git HEAD for the last visit and for
// HEAD, and the branches `main` and `origin/main`, in the repository that the parent names.
#[test]
fn the_head_is_asked_at_the_commit_of_the_base() {
    let mut w = Work::default();
    w.update(Msg::Toggle);
    let mut revs = Vec::new();
    for _ in 0..5 {
        let out = w.update(Msg::AskHead {
            rel: ".worktrees/1/a.md".into(),
            root: "/r".into(),
            chosen: Some("topic".into()),
        });
        let read = out.into_iter().find_map(|o| {
            if let Out::Do(Cmd::Read { rel, root, rev, .. }) = o {
                Some((rel, root, rev))
            } else {
                None
            }
        });
        let (rel, root, rev) = read.expect("the text at the base is asked");
        assert_eq!(
            (rel.as_str(), root.as_path()),
            (".worktrees/1/a.md", Path::new("/r"))
        );
        revs.push(rev);
        // The last visit and git HEAD read the same commit: the next look asks again.
        w.update(Msg::SwitchBase);
        w.update(Msg::HeadAgain);
    }
    let branch = |name: &str| Some(Rev::Branch(name.into()));
    assert_eq!(
        revs,
        [
            Some(Rev::MergeBase(Some("topic".into()))),
            None,
            None,
            branch("main"),
            branch("origin/main")
        ]
    );
}

// ASYNC-4, VIEW-7, FAIL-1: the work asks for one diff at a time; a diff that came is the one the
// pane shows, and the next one can be asked for; the input of a diff that failed is not asked
// for again.
#[test]
fn a_diff_is_asked_once_until_its_answer() {
    let ask = |key| {
        Box::new(DiffAsk {
            key,
            path: "/r/a.md".into(),
            label: String::new(),
            old: String::new(),
            new: String::new(),
            width: 40,
        })
    };
    let mut w = Work::default();
    assert!(matches!(&w.update(Msg::AskDiff(ask(7)))[..], [Out::Do(Cmd::Diff(a))] if a.key == 7));
    assert!(w.diff_waits(8), "an ask runs");
    let diffed = Diffed {
        key: 7,
        path: "/r/a.md".into(),
        rows: Some(3),
    };
    assert!(
        w.update(Msg::News(News::Diffed(Box::new(diffed), vec![7])))
            .is_empty()
    );
    assert_eq!(
        w.diff_of(Path::new("/r/a.md")),
        Some((7, Some(3))),
        "the pane shows the diff that came"
    );
    assert!(!w.diff_waits(8), "the next diff can be asked for");
    w.update(Msg::AskDiff(ask(8)));
    assert!(w.update(Msg::News(News::DiffFailed(8))).is_empty());
    assert!(
        w.diff_waits(8) && !w.diff_waits(9),
        "the input that failed waits; another one is asked for"
    );
    assert_eq!(
        w.diff_of(Path::new("/r/a.md")),
        Some((7, Some(3))),
        "the pane keeps what it shows"
    );
}

// WORK-8, ASYNC-4: the work asks the runtime for the text of the changes; the changes that come go
// to the parent with their label, and a text with no change says so.
#[test]
fn the_changes_go_to_the_parent_or_say_there_are_none() {
    let mut w = Work::default();
    let ask = Box::new(DeltaText {
        label: "vs git HEAD".into(),
        rel: "a.md".into(),
        old: "a\n".into(),
        new: "b\n".into(),
    });
    assert!(
        matches!(&w.update(Msg::AskChanges(ask.clone()))[..], [Out::Do(Cmd::DeltaText(a))] if *a == ask)
    );
    let told = |diff: &str| News::Told {
        label: "vs git HEAD".into(),
        diff: diff.into(),
    };
    assert!(matches!(
        &w.update(Msg::News(told(" \n")))[..],
        [Out::NoChanges]
    ));
    let out = w.update(Msg::News(told("-a\n+b\n")));
    assert!(
        matches!(&out[..], [Out::Changes { label, diff }] if label == "vs git HEAD" && diff == "-a\n+b\n"),
        "{out:?}"
    );
}

// TICKET-1, WORK-17: the text of a base comes as news with the ticket of its read: the text of an
// older read does not stand for the newer one, and a base that was not read says why.
#[test]
fn the_text_of_the_base_comes_with_its_ticket() {
    let mut w = Work::default();
    w.update(Msg::Toggle);
    let ticket = |out: Vec<Out>| {
        out.into_iter()
            .find_map(|o| {
                if let Out::Do(Cmd::Read { ticket, .. }) = o {
                    Some(ticket)
                } else {
                    None
                }
            })
            .expect("a read")
    };
    let first = ticket(w.update(ask_head("a.md")));
    w.update(Msg::HeadAgain);
    let second = ticket(w.update(ask_head("a.md")));
    let news = |ticket, read| {
        Msg::News(News::Read {
            rel: "a.md".into(),
            ticket,
            read: Box::new(read),
        })
    };
    w.update(news(first, read("old")));
    assert!(w.head_of("a.md").is_none(), "the answer to an older read");
    let said = base::BaseSaid {
        base: None,
        missing: None,
        unread: Some("a defect".into()),
        main_from_origin: None,
    };
    w.update(news(
        second,
        AtBase {
            text: None,
            said: said.clone(),
        },
    ));
    assert_eq!(
        (w.head_of("a.md"), w.head_said("a.md")),
        (Some(&None), Some(&said))
    );
}

// VIEW-1, WORK-6, WORK-15: the view gives what the screen draws of the delta pane: whether it is
// open, its base, and the first row that shows.
#[test]
fn the_view_shows_the_pane_its_base_and_its_scroll() {
    let mut w = Work::default();
    assert_eq!(
        w.view(),
        View {
            open: false,
            base: Base::Worktree,
            scroll: 0,
            counts: false,
            next: Base::LastVisit,
        }
    );
    w.update(Msg::Toggle);
    w.update(Msg::Scroll { up: false, n: 4 });
    assert_eq!(
        w.view(),
        View {
            open: true,
            base: Base::Worktree,
            scroll: 4,
            counts: false,
            next: Base::LastVisit,
        }
    );
    w.update(Msg::SwitchBase);
    assert_eq!(
        w.view(),
        View {
            open: true,
            base: Base::LastVisit,
            scroll: 0,
            counts: false,
            next: Base::GitHead,
        }
    );
}

// WORK-15, WORK-17: a base whose read failed is no new file: the label names the base and why for
// every base, and the delta compares the note with itself; a file that the base, or git HEAD in
// place of a missing worktree base, does not have is a new file.
#[test]
fn a_base_that_was_not_read_is_no_new_file() {
    use super::label::{base_text, label_of};
    use crate::core::shared::tree::base::BaseSaid;
    let unread = |why: &str| BaseSaid {
        base: None,
        missing: None,
        unread: Some(why.into()),
        main_from_origin: None,
    };
    for (base, label) in [
        (Base::Worktree, "vs worktree base main · not read: a defect"),
        (Base::GitHead, "vs git HEAD · not read: a defect"),
        (Base::LastVisit, "vs git HEAD · not read: a defect"),
        (Base::Main, "vs main · not read: a defect"),
        (Base::OriginMain, "vs origin/main · not read: a defect"),
    ] {
        assert_eq!(
            label_of(base, Some("main".into()), Some(&unread("a defect"))),
            label,
            "{base:?}"
        );
    }
    let said = unread("a defect");
    assert_eq!(
        base_text(
            "vs main · not read: a defect".into(),
            Some(&None),
            Some(&said)
        ),
        ("vs main · not read: a defect".into(), None)
    );
    assert_eq!(
        base_text(
            "vs worktree base main".into(),
            Some(&None),
            Some(&BaseSaid::default())
        ),
        ("vs worktree base main · new file".into(), Some(""))
    );
    let head = BaseSaid {
        base: Some("main".into()),
        missing: Some("no main".into()),
        unread: None,
        main_from_origin: None,
    };
    let label = label_of(Base::Worktree, Some("main".into()), Some(&head));
    assert_eq!(label, "vs git HEAD (no worktree base: no main)");
    assert_eq!(
        base_text(label, Some(&None), Some(&head)),
        (
            "vs git HEAD (no worktree base: no main) · new file".into(),
            Some("")
        ),
        "not in HEAD either"
    );
    let text = Some("# a\n".to_string());
    assert_eq!(
        base_text("vs worktree base main".into(), Some(&text), None),
        ("vs worktree base main".into(), Some("# a\n"))
    );
    assert_eq!(label_of(Base::Worktree, None, None), "vs worktree base");
}

// WORK-1: a visit that ends counts as work only after an edit or enough scrolls and clicks: a
// short visit tells the parent nothing.
#[test]
fn a_visit_that_did_not_count_ends_with_nothing() {
    let mut w = Work::default();
    w.update(Msg::StartVisit(Some("a.md".into())));
    w.update(Msg::Interact(ENGAGED - 1));
    assert!(w.update(Msg::EndVisit).is_empty(), "a short visit");
    w.update(Msg::StartVisit(Some("a.md".into())));
    w.update(Msg::Interact(ENGAGED));
    let out = w.update(Msg::EndVisit);
    assert!(
        matches!(&out[..], [Out::Ended { path, interactions: ENGAGED, edited: false }] if path.as_path() == Path::new("a.md")),
        "{out:?}"
    );
}

// WORK-4, WORK-6, WORK-15, COMP-2: the base of the last visit is the text that the last visit that
// counted kept, with its label and its identity; with none kept, the label says so; the other bases
// name the base of the worktree. The parent gives the visit and the name as facts, and the work
// gives the label, the identity and the text as facts.
#[test]
fn the_base_of_the_last_visit_is_the_text_that_the_visit_kept() {
    let mut w = Work::default();
    let visit = || {
        Some((
            "since your last visit · Tue 1 Dec 10:30".to_string(),
            5,
            "kept\n",
        ))
    };
    let main = || Some("main".to_string());
    assert_eq!(
        w.base_label("a.md", visit(), main()),
        ("vs worktree base main".to_string(), 0),
    );
    assert_eq!(
        w.base_with_text("a.md", visit(), main()),
        ("vs worktree base main".to_string(), None),
        "the text of the base waits"
    );
    w.update(Msg::SwitchBase);
    let since = "since your last visit · Tue 1 Dec 10:30".to_string();
    assert_eq!(w.base_label("a.md", visit(), main()), (since.clone(), 5));
    assert_eq!(
        w.base_with_text("a.md", visit(), main()),
        (since, Some("kept\n".to_string()))
    );
    assert_eq!(
        w.base_label("a.md", None, main()),
        ("vs git HEAD (no visit saved yet)".to_string(), 0)
    );
}

// CORE-3, COMP-3 (decision D3 of #188): the runtime asks the visit to follow the note on screen;
// the work tells its parent, which knows the note on screen, and starts no visit itself.
#[test]
fn the_sync_of_the_visit_goes_to_the_parent() {
    let mut w = Work::default();
    assert!(matches!(&w.update(Msg::SyncVisit)[..], [Out::SyncVisit]));
    assert_eq!(w.visit_path(), None, "no visit starts");
}

// WORK-14, COMP-3: a pane that is closed asks for no head: the guard is the work's, not the
// root's.
#[test]
fn a_closed_pane_asks_for_no_head() {
    let mut w = Work::default();
    assert!(w.update(ask_head("a.md")).is_empty(), "closed: no ask");
    w.update(Msg::Toggle);
    assert!(matches!(
        &w.update(ask_head("a.md"))[..],
        [Out::Do(Cmd::Read { .. })]
    ));
    w.update(Msg::Toggle);
    assert!(
        w.update(ask_head("a.md")).is_empty(),
        "closed again: no ask"
    );
    w.update(Msg::Toggle);
    assert!(
        matches!(&w.update(ask_head("a.md"))[..], [Out::Do(Cmd::Read { .. })]),
        "the pane that opens asks again"
    );
}

// COMP-3: a close of a pane that is closed changes nothing and tells nothing.
#[test]
fn the_close_of_a_closed_pane_tells_nothing() {
    let mut w = Work::default();
    assert!(w.update(Msg::Close).is_empty());
    assert!(!w.view().open);
}

// WORK-1, WORK-4, COMP-3: the visit follows the note on screen: the same note keeps its count;
// another one ends the visit, which gives what counted, and starts a new one.
#[test]
fn the_visit_follows_the_note_on_screen() {
    let mut w = Work::default();
    let follow = |w: &mut Work, path: Option<&str>| w.update(Msg::Follow(path.map(Into::into)));
    assert!(follow(&mut w, Some("a.md")).is_empty());
    assert_eq!(w.visit_path(), Some(Path::new("a.md")));
    w.interact(ENGAGED);
    assert!(follow(&mut w, Some("a.md")).is_empty(), "the same note");
    assert!(w.visit_counts(), "the count stays");
    let out = follow(&mut w, Some("b.md"));
    assert!(
        matches!(&out[..], [Out::Ended { path, interactions: ENGAGED, edited: false }] if path == Path::new("a.md")),
        "{out:?}"
    );
    assert_eq!(w.visit_path(), Some(Path::new("b.md")));
    assert!(!w.visit_counts(), "a new visit has counted nothing");
    assert!(
        follow(&mut w, None).is_empty(),
        "a visit that did not count ends with nothing"
    );
    assert_eq!(w.visit_path(), None);
}

// WORK-1, COMP-3: the work tells the path of the visit that counts, for the recaps of the notes
// worked on, and none for a short stay.
#[test]
fn the_visit_that_counts_tells_its_path() {
    let mut w = Work::default();
    let told = |w: &mut Work| match &w.update(Msg::CountedVisit)[..] {
        [Out::CountedVisit(path)] => path.clone(),
        other => panic!("one answer: {other:?}"),
    };
    assert_eq!(told(&mut w), None, "no visit");
    w.start_visit(Some("a.md".into()));
    assert_eq!(told(&mut w), None, "a short stay");
    w.mark_edited();
    assert_eq!(told(&mut w), Some("a.md".into()));
    assert!(w.view().counts, "the view tells it too");
}

// ASYNC-4, VIEW-4, COMP-3: the work says that a diff needs an ask when no ask runs, the input did
// not fail, and the cache has no diff of the document for its key; it says nothing otherwise.
#[test]
fn a_diff_is_wanted_when_nothing_has_it_or_waits_for_it() {
    let mut w = Work::default();
    let path = Path::new("/r/a.md");
    let wanted = |w: &mut Work, p: &Path, key| {
        let out = w.update(Msg::WantDiff {
            path: p.into(),
            key,
            width: 30,
        });
        match &out[..] {
            [] => false,
            [
                Out::DiffWanted {
                    path,
                    key: k,
                    width: 30,
                },
            ] => {
                assert_eq!((path.as_path(), *k), (p, key));
                true
            }
            other => panic!("{other:?}"),
        }
    };
    assert!(wanted(&mut w, path, 7));
    let diffed = Diffed {
        key: 7,
        path: path.into(),
        rows: Some(2),
    };
    w.update(Msg::News(News::Diffed(Box::new(diffed), vec![7])));
    assert!(!wanted(&mut w, path, 7), "the cache has it");
    assert!(wanted(&mut w, path, 8), "another input");
    assert!(wanted(&mut w, Path::new("/r/b.md"), 7), "another document");
    w.diff_ask(8);
    assert!(!wanted(&mut w, path, 9), "an ask runs");
    w.diff_failed(9);
    assert!(!wanted(&mut w, path, 9), "the input failed");
    assert!(wanted(&mut w, path, 10));
}

// WORK-6, WORK-15: `delta.base` switches the bases in their cycle, and the button names the next
// one; the commit of a last visit that is not saved yet is git HEAD.
#[test]
fn the_bases_of_the_delta_go_round() {
    use super::view::{commit_of, next_base};
    let order = [
        Base::Worktree,
        Base::LastVisit,
        Base::GitHead,
        Base::Main,
        Base::OriginMain,
        Base::Worktree,
    ];
    order
        .windows(2)
        .for_each(|pair| assert_eq!(next_base(pair[0]), pair[1], "{pair:?}"));
    assert_eq!(commit_of(Base::LastVisit), Base::GitHead);
    assert_eq!(commit_of(Base::Main), Base::Main);
    let view = Work::default().view();
    assert_eq!(view.next, next_base(view.base));
}

// FILES-147: a text of the base whose default base `main` is missing while `origin/main` is there
// tells the parent that the checkout needs `main`; the answer to an older read does not.
#[test]
fn a_base_without_main_asks_for_main() {
    let mut w = Work::default();
    w.update(Msg::Toggle);
    let ticket = |out: Vec<Out>| {
        out.into_iter()
            .find_map(|o| match o {
                Out::Do(Cmd::Read { ticket, .. }) => Some(ticket),
                _ => None,
            })
            .expect("a read")
    };
    let first = ticket(w.update(ask_head("a.md")));
    w.update(Msg::HeadAgain);
    let second = ticket(w.update(ask_head("a.md")));
    let news = |ticket| {
        let said = base::BaseSaid {
            main_from_origin: Some("/r/.worktrees/1".into()),
            ..Default::default()
        };
        Msg::News(News::Read {
            rel: "a.md".into(),
            ticket,
            read: Box::new(AtBase { text: None, said }),
        })
    };
    assert!(w.update(news(first)).is_empty(), "an older read");
    let out = w.update(news(second));
    assert!(
        matches!(&out[..], [Out::NeedMain(dir)] if dir == Path::new("/r/.worktrees/1")),
        "{out:?}"
    );
}

// FILES-147, TICKET-1: a text of the default base that comes after the user chose another base is
// old: it tells no need of `main`.
#[test]
fn a_base_read_before_a_moved_base_needs_no_main() {
    let mut w = Work::default();
    w.update(Msg::Toggle);
    let ticket = w
        .update(ask_head("a.md"))
        .into_iter()
        .find_map(|o| match o {
            Out::Do(Cmd::Read { ticket, .. }) => Some(ticket),
            _ => None,
        })
        .expect("a read");
    w.update(Msg::BaseMoved);
    let said = base::BaseSaid {
        main_from_origin: Some("/r/.worktrees/1".into()),
        ..Default::default()
    };
    let read = Msg::News(News::Read {
        rel: "a.md".into(),
        ticket,
        read: Box::new(AtBase { text: None, said }),
    });
    let out = w.update(read);
    assert!(
        !out.iter().any(|o| matches!(o, Out::NeedMain(_))),
        "{out:?}"
    );
}
