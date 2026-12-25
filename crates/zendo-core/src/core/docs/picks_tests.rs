//! The base window and the search of a link in the docs group, without the root (D-S6-1, COMP-4).
use super::{Cmd, Docs, Msg, Out};
use crate::core::app::Task;
use crate::core::docs::navigation::base_pick::{Answer, Cmd as BaseCmd, Found};
use crate::core::docs::navigation::link_open::{Cmd as LinkCmd, News as LinkNews, Opening};
use crate::core::shared::Ticket;
use crate::core::shared::base_window::Stage;
use crate::core::shared::field_msg::FieldMsg;
use crate::core::shared::link_ask::NoLink;
use crate::core::times;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers, ListAct};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Two clicks on the name of the worktree changed view of `.worktrees/1`: the ticket of the ask
/// for the branches that the group gives the root.
fn open(d: &mut Docs) -> Ticket {
    let label = || Some((PathBuf::from("/r"), PathBuf::from(".worktrees/1")));
    d.update(Msg::base_click(label()), times::now());
    let outs = d.update(Msg::base_click(label()), times::now());
    outs.iter()
        .find_map(|o| match o {
            Out::Do(Cmd::Base(BaseCmd::Branches { ticket, .. })) => Some(*ticket),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the window asks git for the branches: {outs:?}"))
}

/// The answer of git with the branches `list` for the ask `ticket`.
fn branches(d: &mut Docs, ticket: Ticket, list: &[&str]) -> Vec<Out> {
    let list = Ok(list.iter().map(ToString::to_string).collect());
    let answer = Answer::Branches { ticket, list };
    d.update(Msg::News(answer.into()), times::now())
}

// D-S6-1, FILES-91, FILES-92, TICKET-1: the group holds the base window: two clicks on the name
// ask git for the branches with a command for the root, and the window lists the branches of its
// own ticket.
#[test]
fn the_group_holds_the_base_window() {
    let mut d = Docs::default();
    let ticket = open(&mut d);
    branches(&mut d, ticket, &["main"]);
    assert_eq!(
        d.base_view().map(|v| v.rows),
        Some(vec!["main".to_string()])
    );
}

// D-S6-1, FILES-93, WORK-16: the branch that the user takes in the window is the base of the
// checkout in the tree of the group, with the words of the flash line; the root takes no step for
// it.
#[test]
fn a_base_taken_in_the_window_is_the_base_of_the_tree() {
    let mut d = Docs::default();
    let ticket = open(&mut d);
    branches(&mut d, ticket, &["main"]);
    let key = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    let enter = Msg::base_key(FieldMsg::Key { act: None, key }, Some(ListAct::Open), None);
    let outs = d.update(enter, times::now());
    let Some(BaseCmd::Check { dir, name, .. }) = outs.iter().find_map(|o| match o {
        Out::Do(Cmd::Base(ask)) => Some(ask.clone()),
        _ => None,
    }) else {
        panic!("the window asks git for the branch: {outs:?}")
    };
    let wait = Stage::Wait {
        name: "main".into(),
        fetch: false,
    };
    assert_eq!(
        d.base_view().map(|v| v.stage),
        Some(wait),
        "git reads the name"
    );
    let found = Found::Commit("refs/heads/main".into());
    let checked = Answer::Checked { dir, name, found };
    let outs = d.update(Msg::News(checked.into()), times::now());
    assert!(
        outs.iter()
            .any(|o| matches!(o, Out::Flash(words) if words == "worktree Δ vs main")),
        "the flash line names the base: {outs:?}"
    );
    assert_eq!(
        d.base_name(&PathBuf::from(".worktrees/1")),
        Some("main".to_string())
    );
    assert!(d.base_view().is_none(), "the window closes");
}

// FILES-92, TEXT-1: the view of the open base window gives the selection of its field: after a
// paste, `select_home` selects the whole name.
#[test]
fn the_view_of_the_base_window_gives_the_selection_of_its_field() {
    let mut d = Docs::default();
    open(&mut d);
    d.update(
        Msg::base_key(FieldMsg::Paste("main".into()), None, None),
        times::now(),
    );
    let key = KeyEvent::new(KeyCode::Home, KeyModifiers::SHIFT);
    let select = FieldMsg::Key {
        act: Some("select_home"),
        key,
    };
    d.update(Msg::base_key(select, None, None), times::now());
    let view = d.base_view().expect("the window is open");
    assert_eq!((view.text.as_str(), view.selection), ("main", Some((0, 4))));
}

/// The ask of the link `src/b.rs` in agent session `session`: the ticket of the search.
fn ask_link(d: &mut Docs, session: usize) -> Ticket {
    let texts = vec![("src/b.rs".to_string(), 2)];
    let place = (PathBuf::from("/repo"), PathBuf::from("/notes"));
    let ask = Msg::link_ask(texts, None, place, NoLink::Nothing, None, (session, None));
    let outs = d.update(ask, times::now());
    assert!(
        outs.iter().any(|o| matches!(o, Out::LinkAsked)),
        "the link is the latest wish of the user: {outs:?}"
    );
    outs.iter()
        .find_map(|o| match o {
            Out::Do(Cmd::Link(LinkCmd::Find { ticket, .. })) => Some(*ticket),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a search of the link: {outs:?}"))
}

/// The answer of the runtime that the link of `ticket` opens `/repo/src/b.rs` at line 3, while
/// the user is in agent session `session`.
fn found(d: &mut Docs, ticket: Ticket, session: usize) -> Vec<Out> {
    let news = LinkNews::Found {
        ticket,
        or: NoLink::Nothing,
        opening: Some(Opening::File("/repo/src/b.rs".into(), Some(3))),
    };
    d.update(Msg::news_here(news.into(), (session, None)), times::now())
}

// D-S6-1, LINK-2, LINK-8, TICKET-1: the group holds the search of a link and knows where the user
// is: the answer that comes while the user is in another agent session opens nothing, and the
// answer where the user asked opens the file at its line.
#[test]
fn the_group_opens_a_link_only_where_the_user_asked_it() {
    let mut d = Docs::default();
    let ticket = ask_link(&mut d, 0);
    let elsewhere = found(&mut d, ticket, 1);
    assert!(
        !elsewhere.iter().any(|o| matches!(o, Out::LinkFile(..))),
        "{elsewhere:?}"
    );
    let ticket = ask_link(&mut d, 0);
    let here = found(&mut d, ticket, 0);
    assert!(
        here.iter().any(|o| matches!(
            o,
            Out::LinkFile(path, Some(3)) if path.as_path() == Path::new("/repo/src/b.rs")
        )),
        "{here:?}"
    );
}

fn work_moves(d: &Docs) -> u64 {
    d.work().base_moves()
}

/// The user takes the branch `branch` as the base of the checkout `dir` in the base window: two
/// clicks on the name of the view, the branches of git, `enter` on the branch, and the answer of
/// git, which names its commit.
fn take_base(d: &mut Docs, dir: &str, branch: &str) {
    let label = || Some((PathBuf::from("/r"), PathBuf::from(dir)));
    d.update(Msg::base_click(label()), times::now());
    let outs = d.update(Msg::base_click(label()), times::now());
    let ticket = outs
        .iter()
        .find_map(|o| match o {
            Out::Do(Cmd::Base(BaseCmd::Branches { ticket, .. })) => Some(*ticket),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the window asks git for the branches: {outs:?}"));
    branches(d, ticket, &[branch]);
    let key = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    let enter = Msg::base_key(FieldMsg::Key { act: None, key }, Some(ListAct::Open), None);
    let outs = d.update(enter, times::now());
    let Some(BaseCmd::Check { dir, name, .. }) = outs.iter().find_map(|o| match o {
        Out::Do(Cmd::Base(ask)) => Some(ask.clone()),
        _ => None,
    }) else {
        panic!("the window asks git for the branch: {outs:?}")
    };
    let found = Found::Commit(format!("refs/heads/{branch}"));
    let checked = Answer::Checked { dir, name, found };
    d.update(Msg::News(checked.into()), times::now());
}

fn recap_check(d: &Docs) -> Option<Instant> {
    d.recap_next()
}

// FILES-100: a new base of the worktree of the session makes the recap of the worktree again at the
// next check. WORK-16: the delta reads its base again only when the base changed.
#[test]
fn a_new_base_refreshes_the_recap_and_the_delta_once() {
    let mut d = Docs::of("/r".into(), "/r/docs/notes".into(), times::now());
    let root = PathBuf::from("/r");
    d.update(
        Msg::tree_scan(root, None, Some(".worktrees/1".into()), false),
        times::now(),
    );
    d.update(
        Msg::library_recap(".worktrees/1".into(), None, "main".into()),
        times::now(),
    );
    assert!(recap_check(&d).is_some());
    let moves = work_moves(&d);
    take_base(&mut d, ".worktrees/1", "topic");
    assert_eq!(recap_check(&d), None, "the recap is made again");
    assert_eq!(work_moves(&d), moves + 1);
    d.update(
        Msg::library_recap(".worktrees/1".into(), None, "main".into()),
        times::now(),
    );
    take_base(&mut d, ".worktrees/1", "topic");
    assert_eq!(work_moves(&d), moves + 1, "the same base: no new read");
    assert!(recap_check(&d).is_some(), "the same base: no new recap");
    take_base(&mut d, ".worktrees/2", "topic");
    assert_eq!(
        work_moves(&d),
        moves + 2,
        "another checkout: its files in the delta read again"
    );
    assert!(
        recap_check(&d).is_some(),
        "another checkout: the recap of this worktree stays"
    );
}

// D-S6-1, TICKET-6, JUMP-3: the commands of the base window and of the search of a link are
// commands of the group that go with the commands of the root, as before the move; the search of
// a link keeps its order after the writes, and its ticket is of the task of a link.
#[test]
fn the_commands_of_the_window_and_the_link_go_with_the_root() {
    let mut d = Docs::default();
    let ticket = open(&mut d);
    let branches = Cmd::Base(BaseCmd::Branches {
        root: "/r".into(),
        dir: ".worktrees/1".into(),
        ticket,
    });
    assert!(branches.with_root(), "a command of the base window");
    assert!(!branches.link_in_order() && branches.task().is_none());
    let link = ask_link(&mut d, 0);
    let find = d
        .update(
            Msg::link_ask(
                vec![("src/b.rs".to_string(), 2)],
                None,
                (PathBuf::from("/repo"), PathBuf::from("/notes")),
                NoLink::Nothing,
                None,
                (0, None),
            ),
            times::now(),
        )
        .into_iter()
        .find_map(|o| match o {
            Out::Do(cmd @ Cmd::Link(_)) => Some(cmd),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a search of the link"));
    assert!(find.with_root() && find.link_in_order(), "{find:?}");
    assert_ne!(
        find.task(),
        Some((Task::Link, link)),
        "a new search, a new ticket"
    );
    assert!(matches!(find.task(), Some((Task::Link, _))), "{find:?}");
    let open = Cmd::Link(LinkCmd::Open("https://example.com".into()));
    assert!(open.with_root() && !open.link_in_order() && open.task().is_none());
}

// D-S6-1, LINK-8: an answer of the runtime that names a search of a link and comes in the news
// of the group without the session of the user opens nothing.
#[test]
fn a_link_answer_without_the_session_opens_nothing() {
    let mut d = Docs::default();
    let ticket = ask_link(&mut d, 0);
    let news = LinkNews::Found {
        ticket,
        or: NoLink::Nothing,
        opening: Some(Opening::File("/repo/src/b.rs".into(), Some(3))),
    };
    let outs = d.update(Msg::News(news.into()), times::now());
    assert!(
        !outs.iter().any(|o| matches!(o, Out::LinkFile(..))),
        "{outs:?}"
    );
}
