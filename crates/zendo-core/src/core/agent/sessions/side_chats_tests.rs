use super::{
    BOUNDARY, CONFIRM, Cmd, FORK_ASK, ForkEdit, MOST, Msg, Out, Outgoing, Permission, SESSIONS,
    Side, SideChats, Told,
};
use crate::core::shared::agent;
use crate::core::shared::agent::{fork_id, is_side, is_tab};
use crate::text::session_ids as ids;
use std::path::PathBuf;
use std::time::Duration;
use zendo_test_support::testing;

/// Open a side chat of session `s`: its key.
fn open(sides: &mut SideChats, s: usize) -> Option<String> {
    match sides.update(Msg::Open { session: s }).pop() {
        Some(Out::Opened { key, .. }) => Some(key),
        _ => None,
    }
}

fn open_fork(sides: &mut SideChats, s: usize, n: usize, show: bool) -> Option<String> {
    match sides
        .update(Msg::OpenFork {
            session: s,
            id: ids::fork(s, n),
            show,
        })
        .pop()
    {
        Some(Out::Opened { key, .. }) => Some(key),
        _ => None,
    }
}

fn question(text: &str) -> Box<Outgoing> {
    Box::new(Outgoing {
        question: text.into(),
        text: text.into(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 0,
        fresh: false,
    })
}

// ASIDE-8, ASIDE-22: an agent session has at most 5 side chats; a new one shows.
#[test]
fn a_session_has_at_most_five_side_chats() {
    let mut s = SideChats::default();
    let keys: Vec<String> = (0..MOST).map(|_| open(&mut s, 2).unwrap()).collect();
    assert_eq!(s.shown(2), keys.last().map(String::as_str));
    assert!(matches!(
        s.update(Msg::Open { session: 2 }).pop(),
        Some(Out::Full)
    ));
    assert!(s.of(1).is_empty(), "the side chats belong to their session");
    assert!(keys.iter().all(|k| is_side(k)) && !is_side("(chat 2)"));
    assert_eq!(s.session_of(&keys[0]), Some(2));
}

// ASIDE-9: a side chat is named by its number, then by the first words of its first question.
#[test]
fn a_side_chat_is_named_by_its_first_question() {
    let mut s = SideChats::default();
    let key = open(&mut s, 0).unwrap();
    assert_eq!(s.get(&key).unwrap().label(), "side 1");
    s.update(Msg::Forking {
        key: key.clone(),
        out: question("what does the parser do with tabs"),
    });
    s.update(Msg::Forking {
        key: key.clone(),
        out: question("another question"),
    });
    assert_eq!(s.get(&key).unwrap().label(), "side 1 what does the parser");
}

// ASIDE-11, ASIDE-19: the tabs go round with the thread first; a closed side chat shows the thread.
#[test]
fn the_tabs_go_round_and_a_close_shows_the_thread() {
    let mut s = SideChats::default();
    let (a, b) = (open(&mut s, 1).unwrap(), open(&mut s, 1).unwrap());
    s.update(Msg::Step {
        session: 1,
        back: false,
    });
    assert_eq!(s.shown(1), None, "after the last tab comes the thread");
    s.update(Msg::Step {
        session: 1,
        back: false,
    });
    assert_eq!(s.shown(1), Some(a.as_str()));
    s.update(Msg::Step {
        session: 1,
        back: true,
    });
    s.update(Msg::Step {
        session: 1,
        back: true,
    });
    assert_eq!(s.shown(1), Some(b.as_str()));
    assert!(matches!(
        s.update(Msg::Close(b.clone())).pop(),
        Some(Out::Closed { .. })
    ));
    assert_eq!(s.shown(1), None);
    assert_eq!(s.of(1).len(), 1);
    let c = open(&mut s, 1).unwrap();
    assert_ne!(c, b, "a key is not used twice");
}

// ASIDE-9, ASIDE-12: the number of a side chat is not used twice in its session, and each tab has
// a chat input of its own, which goes with it.
#[test]
fn a_number_and_an_input_are_not_used_twice() {
    let mut s = SideChats::default();
    let (a, _) = (open(&mut s, 0).unwrap(), open(&mut s, 0).unwrap());
    let Some(Out::Closed { input, .. }) = s.update(Msg::Close(a)).pop() else {
        panic!("closed")
    };
    let c = open(&mut s, 0).unwrap();
    let labels: Vec<String> = s.of(0).iter().map(Side::label).collect();
    assert_eq!(labels, ["side 2", "side 3"], "{c}");
    assert!(
        s.of(0)
            .iter()
            .all(|x| x.input() >= SESSIONS && x.input() != input)
    );
}

// FORK-1, ASIDE-9, ASIDE-22, FORK-18: a fork is a tab by its id; a session has at most 5 forks beside
// its side chats; the open forks tell their zendo sessions.
#[test]
fn forks_are_tabs_by_their_ids() {
    let mut s = SideChats::default();
    let side = open(&mut s, 0).unwrap();
    let keys: Vec<String> = (0..MOST)
        .map(|n| open_fork(&mut s, 0, n, n == 0).unwrap())
        .collect();
    assert_eq!(keys[0], "(fork 0-0)");
    assert_eq!(fork_id(&keys[1]), Some(ids::fork(0, 1)));
    assert_eq!(open_fork(&mut s, 0, 9, false), None);
    assert!(open(&mut s, 0).is_some(), "side chats count apart");
    s.update(Msg::Forking {
        key: keys[0].clone(),
        out: question("try the other parser"),
    });
    assert_eq!(s.get(&keys[0]).unwrap().label(), "0-0 try the other parser");
    assert_eq!(s.forks().count(), MOST);
    let numbers: Vec<usize> = (0..MOST).map(|n| ids::fork(0, n)).collect();
    assert_eq!(s.fork_ids(), numbers, "the zendo sessions of the forks");
    assert!(is_tab(&keys[0]) && is_tab(&side) && !is_tab("(chat)"));
}

// ASIDE-3, FORK-11: only the first question of a tab takes its boundary.
#[test]
fn the_boundary_goes_once() {
    let mut s = SideChats::default();
    let side = open(&mut s, 0).unwrap();
    let fork = open_fork(&mut s, 0, 0, false).unwrap();
    assert!(
        matches!(s.update(Msg::Bound(side.clone())).pop(), Some(Out::Boundary(b)) if b == BOUNDARY)
    );
    assert!(s.update(Msg::Bound(side)).is_empty());
    assert!(
        matches!(s.update(Msg::Bound(fork)).pop(), Some(Out::Boundary(b)) if b.contains("zendo session 0-0") && b.contains(".worktrees/0-0"))
    );
}

// FORK-19, HISTORY-12: a second press of the same action within a few seconds confirms it, once.
#[test]
fn a_second_press_confirms_once() {
    let mut s = SideChats::default();
    let at = testing::now();
    let press = |s: &mut SideChats, what: &str, at| {
        s.update(Msg::Press {
            what: what.into(),
            at,
        })
        .pop()
    };
    assert!(press(&mut s, "new thread", at).is_none());
    s.update(Msg::Pressed {
        what: "new thread".into(),
        at,
    });
    assert!(
        press(&mut s, "close (fork 0-0)", at).is_none(),
        "another action does not confirm"
    );
    s.update(Msg::Pressed {
        what: "new thread".into(),
        at,
    });
    assert!(matches!(
        press(&mut s, "new thread", at + Duration::from_secs(2)),
        Some(Out::Again)
    ));
    assert!(
        press(&mut s, "new thread", at + Duration::from_secs(3)).is_none(),
        "once"
    );
    s.update(Msg::Pressed {
        what: "new thread".into(),
        at,
    });
    assert!(
        press(&mut s, "new thread", at + CONFIRM).is_none(),
        "too late"
    );
}

// FORK-2, FORK-16: the notices of the forks wait for the thread of their parent, and go once.
#[test]
fn the_notices_wait_for_their_thread() {
    let mut s = SideChats::default();
    s.update(Msg::Tell {
        session: 1,
        text: "from zendo · fork 1-0".into(),
    });
    assert!(matches!(s.update(Msg::TakeTells(0)).pop(), Some(Out::Tells(t)) if t.is_empty()));
    assert!(matches!(s.update(Msg::TakeTells(1)).pop(), Some(Out::Tells(t)) if t.len() == 1));
    assert!(matches!(s.update(Msg::TakeTells(1)).pop(), Some(Out::Tells(t)) if t.is_empty()));
}

/// A permission request of the agent of fork `0-1` for request 4, with choices to allow always,
/// to allow once and to reject.
fn fork_edit() -> Box<ForkEdit> {
    let choice = |id: &str, allow, always| agent::Choice {
        id: id.into(),
        name: format!("{id} name"),
        allow,
        always,
    };
    let choices = vec![
        choice("always", true, true),
        choice("once", true, false),
        choice("no", false, false),
    ];
    Box::new(ForkEdit {
        key: "(fork 0-1)".into(),
        request: 4,
        title: "Edit a.rs".into(),
        choices,
        tree: "/r/.worktrees/0-1".into(),
        paths: vec!["/r/a.rs".into()],
        blind: false,
    })
}

/// The permission request of the agent of fork `0-1`, as the group tells it: plain data.
fn permission(diffs: Vec<agent::DiffView>, kind: &str) -> Msg {
    Msg::Permission(Box::new(Permission {
        id: ids::fork(0, 1),
        key: "(fork 0-1)".into(),
        request: 4,
        title: "Edit a.rs".into(),
        kind: kind.into(),
        diffs,
        choices: fork_edit().choices,
        root: "/r".into(),
    }))
}

// FORK-10: the side chats build the edit of a fork from the plain data of its permission request:
// the files of its diffs from the root, and the worktree of the fork; an edit that shows no file
// may go anywhere.
#[test]
fn a_permission_of_a_fork_becomes_its_edit() {
    let mut s = SideChats::default();
    let diff = agent::DiffView {
        path: "a.rs".into(),
        old: None,
        new: "x".into(),
    };
    let out = s.update(permission(vec![diff], "edit"));
    let [Out::Ask(Cmd::Edit(e))] = &out[..] else {
        panic!("{out:?}");
    };
    assert_eq!(e.key, "(fork 0-1)");
    assert_eq!(e.tree, PathBuf::from("/r/.worktrees/0-1"));
    assert_eq!(e.paths, vec![PathBuf::from("/r/a.rs")]);
    assert!(!e.blind);
    assert_eq!((e.request, e.title.as_str()), (4, "Edit a.rs"));
    let ids: Vec<(&str, &str, bool, bool)> = e
        .choices
        .iter()
        .map(|c| (c.id.as_str(), c.name.as_str(), c.allow, c.always))
        .collect();
    let want = [
        ("always", "always name", true, true),
        ("once", "once name", true, false),
        ("no", "no name", false, false),
    ];
    assert_eq!(ids, want);
    for (kind, blind) in [
        ("edit", true),
        ("delete", true),
        ("move", true),
        ("read", false),
    ] {
        let out = s.update(permission(Vec::new(), kind));
        assert!(
            matches!(&out[..], [Out::Ask(Cmd::Edit(e))] if e.blind == blind && e.paths.is_empty()),
            "{kind}: {out:?}"
        );
    }
}

// FORK-10, ASK-1: an edit of a fork inside its worktree goes at once, with the choice that allows
// it once; the side chats tell their parent the answer for the agent.
#[test]
fn an_edit_inside_the_worktree_of_a_fork_is_allowed_once() {
    let mut s = SideChats::default();
    let out = s.update(Msg::Told(Told::Edit {
        edit: fork_edit(),
        outside: false,
    }));
    assert!(
        matches!(&out[..], [Out::Allow { request: 4, option: Some(o) }] if o == "once"),
        "{out:?}"
    );
}

// FORK-10, ASK-2: the user answers an edit of a fork outside its worktree: the question goes to
// the thread of the fork with the choices of the agent, under a request of the forks.
#[test]
fn an_edit_outside_the_worktree_of_a_fork_asks_the_user() {
    let mut s = SideChats::default();
    let out = s.update(Msg::Told(Told::Edit {
        edit: fork_edit(),
        outside: true,
    }));
    let [
        Out::Outside {
            key,
            request,
            title,
            choices,
        },
    ] = &out[..]
    else {
        panic!("no question: {out:?}")
    };
    assert_eq!(
        (key.as_str(), *request, title.as_str()),
        ("(fork 0-1)", FORK_ASK + 4, "Edit a.rs")
    );
    let ids: Vec<(&str, &str)> = choices
        .iter()
        .map(|(id, name)| (id.as_str(), name.as_str()))
        .collect();
    assert_eq!(
        ids,
        [
            ("always", "always name"),
            ("once", "once name"),
            ("no", "no name")
        ]
    );
}

// FORK-7, FORK-19, HISTORY-12, TICKET-1: the side chats ask the runtime about the checkouts, and
// the answers go to the parent with the ticket of the action that waits for them, which the parent
// keeps.
#[test]
fn the_answers_about_the_checkouts_keep_their_ticket() {
    let mut s = SideChats::default();
    let asked = s.update(Msg::AskNumber {
        parent: 2,
        start: 1,
        ticket: 7,
    });
    assert!(
        matches!(
            &asked[..],
            [Out::Ask(Cmd::Number {
                parent: 2,
                start: 1,
                ticket: 7
            })]
        ),
        "{asked:?}"
    );
    let asked = s.update(Msg::AskDirty {
        dirs: vec!["/r".into()],
        ticket: 8,
    });
    assert!(
        matches!(&asked[..], [Out::Ask(Cmd::Dirty { dirs, ticket: 8 })] if dirs.len() == 1),
        "{asked:?}"
    );
    let asked = s.update(permission(Vec::new(), "edit"));
    assert!(
        matches!(&asked[..], [Out::Ask(Cmd::Edit(e))] if e.request == 4),
        "{asked:?}"
    );
    let number = s.update(Msg::Told(Told::Number {
        n: Some(2),
        ticket: 7,
    }));
    assert!(
        matches!(
            &number[..],
            [Out::Number {
                n: Some(2),
                ticket: 7
            }]
        ),
        "{number:?}"
    );
    let dirty = s.update(Msg::Told(Told::Dirty {
        dirty: Some("/r".into()),
        ticket: 8,
    }));
    assert!(
        matches!(&dirty[..], [Out::Dirty { dirty: Some(d), ticket: 8 }] if d.as_os_str() == "/r"),
        "{dirty:?}"
    );
}

// FAIL-1, TICKET-1: a look at the checkouts that failed goes to the parent with its ticket, so
// that the action that waits for it waits no more.
#[test]
fn a_failed_look_goes_to_the_parent_with_its_ticket() {
    let mut s = SideChats::default();
    let out = s.update(Msg::Told(Told::Failed { ticket: 3 }));
    assert!(matches!(&out[..], [Out::Failed { ticket: 3 }]), "{out:?}");
}

// COMP-4, ASIDE-2, ASIDE-4: an event of the agent is late for a side chat that the user closed,
// and for no open side chat and no other thread.
#[test]
fn an_event_of_a_closed_side_chat_is_late() {
    let mut s = SideChats::default();
    let key = open(&mut s, 1).expect("a side chat");
    let late = |s: &mut SideChats, key: &str| s.update(Msg::Late(key.to_string()));
    assert!(late(&mut s, &key).is_empty(), "open");
    assert!(late(&mut s, "(agent 0)").is_empty(), "no side chat");
    s.update(Msg::Close(key.clone()));
    assert!(matches!(&late(&mut s, &key)[..], [Out::Late(k)] if *k == key));
}

// ASIDE-9, VIEW-1: the view of the side chats of an agent session gives what the tab row draws of
// them: its tabs as facts, in their order, and the key of the tab that shows; the tabs of another
// session are not in it.
#[test]
fn the_view_gives_the_tabs_of_a_session_and_the_one_that_shows() {
    let mut s = SideChats::default();
    let first = open(&mut s, 1).expect("a side chat");
    let second = open(&mut s, 1).expect("a second side chat");
    let view = s.view(1);
    let keys: Vec<&str> = view.tabs.iter().map(|t| t.key.as_str()).collect();
    assert_eq!(keys, [first.as_str(), second.as_str()]);
    assert_eq!(view.shown, Some(second.as_str()), "a new one shows");
    assert_eq!(s.view(0).tabs, [], "another session");
    assert_eq!(s.view(0).shown, None);
}

/// The fork of the session `from` for the tab `key`, as the root asks it: the ticket of the ask.
fn ask_fork(sides: &mut SideChats, key: &str, from: &str) -> u64 {
    ask_fork_after(sides, key, from, &[])
}

/// The fork of `ask_fork`, of a thread that sent the texts `last` last.
fn ask_fork_after(sides: &mut SideChats, key: &str, from: &str, last: &[&str]) -> u64 {
    let asked = sides.update(Msg::AskFork {
        key: key.into(),
        from: from.into(),
        servers_of: key.into(),
        read_only: false,
        last: agent::SentTexts {
            texts: last.iter().map(|t| t.to_string()).collect(),
            replayed: false,
        },
    });
    match &asked[..] {
        [
            Out::Fork {
                key: k,
                from: f,
                ticket,
                ..
            },
        ] if k == key && f == from => *ticket,
        _ => panic!("the ask goes to the agent with a ticket: {asked:?}"),
    }
}

/// What the side chats say of the copy of the session `from` that came for the tab `key` as the
/// answer `ticket`.
fn forked(sides: &mut SideChats, key: &str, ticket: u64, from: &str) -> Vec<Out> {
    forked_told(sides, key, (ticket, from), None)
}

/// What the side chats say of the copy of `forked`, whose agent told `told` of its parent.
fn forked_told(
    sides: &mut SideChats,
    key: &str,
    (ticket, from): (u64, &str),
    told: Option<(&str, Option<&str>)>,
) -> Vec<Out> {
    let told = told.map(|(parent, last)| agent::ForkParent {
        parent: parent.into(),
        last_user: last.map(String::from),
    });
    sides.update(Msg::Forked {
        key: key.into(),
        ticket,
        from: from.into(),
        told,
    })
}

// FORK-25, TICKET-1, COMP-6: a tab opens only the copy of its last ask: an answer to an earlier
// ask goes unseen, a copy of another session than the one that the tab asked to copy does not
// open, and the copy that the tab asked for opens; after the tab closed, no answer opens.
#[test]
fn a_tab_opens_only_the_copy_that_it_asked_for() {
    let mut s = SideChats::default();
    let key = open_fork(&mut s, 0, 0, true).unwrap();
    let first = ask_fork(&mut s, &key, "parent");
    let last = ask_fork(&mut s, &key, "parent");
    assert_ne!(first, last, "each ask has its own ticket");
    assert!(s.fork_asked(&key));
    let old = forked(&mut s, &key, first, "parent");
    assert!(old.is_empty(), "an earlier ask waits no more: {old:?}");
    let other = forked(&mut s, &key, last, "another");
    assert!(
        matches!(&other[..], [Out::ForkOfOther(k)] if *k == key),
        "a copy of another session does not open: {other:?}"
    );
    let came = forked(&mut s, &key, last, "parent");
    assert!(
        matches!(&came[..], [Out::ForkCame(k)] if *k == key),
        "the copy that the tab asked for opens: {came:?}"
    );
    let side = open(&mut s, 0).unwrap();
    let ticket = ask_fork(&mut s, &side, "parent");
    s.update(Msg::Close(side.clone()));
    let late = forked(&mut s, &side, ticket, "parent");
    assert!(late.is_empty(), "a closed tab opens no copy: {late:?}");
}

// FORK-25, TICKET-1: the asks of two tabs at once keep their own tickets and parents: the copy of
// each tab opens only in that tab.
#[test]
fn the_copies_of_two_tabs_open_each_in_its_own_tab() {
    let mut s = SideChats::default();
    let zero = open_fork(&mut s, 0, 0, true).unwrap();
    let one = open_fork(&mut s, 1, 0, true).unwrap();
    let t0 = ask_fork(&mut s, &zero, "s0");
    let t1 = ask_fork(&mut s, &one, "s1");
    let swapped = forked(&mut s, &zero, t1, "s1");
    assert!(
        swapped.is_empty(),
        "the answer of the other tab: {swapped:?}"
    );
    let crossed = forked(&mut s, &one, t1, "s0");
    assert!(matches!(&crossed[..], [Out::ForkOfOther(_)]), "{crossed:?}");
    assert!(matches!(&forked(&mut s, &zero, t0, "s0")[..], [Out::ForkCame(k)] if *k == zero));
    assert!(matches!(&forked(&mut s, &one, t1, "s1")[..], [Out::ForkCame(k)] if *k == one));
}

// FORK-25: where the agent tells the parent of a copy and the start of its last user message, the
// copy opens only when they are the session that the tab asked to copy and a message that starts
// as one of the texts that its thread sent last: cut at 200 code points, or longer by the link of
// a file or a text joined to it; a last message that the agent could not read checks only the
// parent.
#[test]
fn a_tab_opens_no_copy_whose_told_parent_or_last_message_differs() {
    let mut s = SideChats::default();
    let key = open_fork(&mut s, 0, 0, true).unwrap();
    let long = format!("Notes folder: x\n{}\nQuestion: go", "word ".repeat(60));
    let sent = ["Question: first", long.as_str()];
    let t = ask_fork_after(&mut s, &key, "p", &sent);
    let came = |o: &[Out]| matches!(o, [Out::ForkCame(k)] if *k == key);
    let other = |o: &[Out]| matches!(o, [Out::ForkOfOther(k)] if *k == key);
    let start: String = long.chars().take(200).collect();
    let told =
        |s: &mut SideChats, parent, last| forked_told(s, &key, (t, "p"), Some((parent, last)));
    assert!(
        other(&told(&mut s, "q", Some("Question: first"))),
        "another parent"
    );
    assert!(
        other(&told(&mut s, "p", Some("a question of another thread"))),
        "another message"
    );
    assert!(
        came(&told(&mut s, "p", Some(&start))),
        "the start of the last text, cut at 200"
    );
    assert!(
        came(&told(&mut s, "p", Some("Question: first"))),
        "the text before it"
    );
    assert!(
        came(&told(&mut s, "p", None)),
        "a message that the agent could not read"
    );
    assert!(
        came(&forked_told(&mut s, &key, (t, "p"), None)),
        "an agent that tells nothing"
    );
    let link = Some("Question: first[@a.md](file:///r/a.md)");
    assert!(
        came(&told(&mut s, "p", link)),
        "a short text with the link of its file"
    );
    let joined = Some("Question: firstAlso say LEMON.");
    assert!(
        came(&told(&mut s, "p", joined)),
        "a text joined with the next one"
    );
}

// FORK-25 (B-13 of #454): after a restart the replay joins user messages, such as the mark of a
// stopped turn and the next question, or two questions with only tool calls between them: a
// copy whose last user message is inside a replayed message opens; inside a text that went in
// this run, it does not.
#[test]
fn a_copy_may_end_inside_a_replayed_message() {
    let mut s = SideChats::default();
    let key = open_fork(&mut s, 0, 0, true).unwrap();
    let joined = "[Request interrupted by user for tool use]Question: second".to_string();
    let questions = "Question: aQuestion: b".to_string();
    let ask = |s: &mut SideChats, replayed| {
        let last = agent::SentTexts {
            texts: vec![joined.clone(), questions.clone()],
            replayed,
        };
        let asked = s.update(Msg::AskFork {
            key: key.clone(),
            from: "p".into(),
            servers_of: key.clone(),
            read_only: false,
            last,
        });
        match &asked[..] {
            [Out::Fork { ticket, .. }] => *ticket,
            _ => panic!("{asked:?}"),
        }
    };
    let t = ask(&mut s, true);
    for last in ["Question: second", "Question: b"] {
        let told = Some(("p", Some(last)));
        let came = forked_told(&mut s, &key, (t, "p"), told);
        assert!(matches!(&came[..], [Out::ForkCame(_)]), "{last}: {came:?}");
    }
    let t = ask(&mut s, false);
    let told = Some(("p", Some("Question: second")));
    let other = forked_told(&mut s, &key, (t, "p"), told);
    assert!(matches!(&other[..], [Out::ForkOfOther(_)]), "{other:?}");
}
