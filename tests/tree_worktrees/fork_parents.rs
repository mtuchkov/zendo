//! A fork always continues its own parent (issue #79): the agent copies for each fork the session
//! of the thread of its own parent, and holds in the copy the questions of that thread up to the
//! fork and then the questions of the fork, also when forks of two sessions or of two repositories
//! start at once, when the user switches the session while a fork starts, when the parent answers,
//! and after a restart (FORK-1, FORK-5, FORK-9, FORK-13, FORK-25). The mock agent keeps the thread
//! of each session (`ZENDO_MOCK_THREADS`) and records the session that each fork copies.
use super::*;

/// The mock agent keeps the thread of each session: a fork copies the thread of its parent, and a
/// load replays the thread of the session, as Claude Code does.
pub(super) const THREADS: [(&str, &str); 1] = [("ZENDO_MOCK_THREADS", "1")];

/// The question of a prompt or of a user message, without the context that zendo sent with it.
fn question_of(text: &str) -> String {
    text.rsplit("Question:")
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

/// The questions of the thread `key`, without the context that zendo sent with them.
pub(super) fn questions(a: &App, key: &str) -> Vec<String> {
    query::agent(a).threads().get(key).map_or(Vec::new(), |t| {
        t.items()
            .iter()
            .filter_map(|i| match i {
                Item::User(u) => Some(question_of(u)),
                _ => None,
            })
            .collect()
    })
}

/// The answers of the thread `key`.
pub(super) fn answers(a: &App, key: &str) -> Vec<String> {
    query::agent(a).threads().get(key).map_or(Vec::new(), |t| {
        t.items()
            .iter()
            .filter_map(|i| match i {
                Item::Agent(s) => Some(s.clone()),
                _ => None,
            })
            .collect()
    })
}

/// The thread `key` has its session and answered its question `q`: no turn runs, and an answer
/// comes after `q`.
pub(super) fn answered_to(a: &App, key: &str, q: &str) -> bool {
    query::agent(a).threads().get(key).is_some_and(|t| {
        let items = t.items().to_vec();
        let asked = items
            .iter()
            .rposition(|i| matches!(i, Item::User(u) if u.ends_with(q)));
        t.busy().is_none()
            && t.session().is_some()
            && asked.is_some_and(|at| items[at..].iter().any(|i| matches!(i, Item::Agent(_))))
    })
}

/// The tab `key` of agent session `s` shows, after one `alt-l` for each tab before it.
pub(super) fn show_tab_of(a: &mut App, s: usize, key: &str) {
    for _ in tabs(a, s) {
        if shown(a) == key {
            return;
        }
        alt(a, 'l');
    }
    assert_eq!(shown(a), key, "the tab shows");
}

/// The session of the thread `key`.
fn session_of(a: &App, key: &str) -> String {
    let t = query::agent(a).threads().get(key);
    t.and_then(|t| t.session().map(String::from))
        .unwrap_or_else(|| panic!("the thread {key} has a session"))
}

/// The session that the agent copied for the fork whose session is `id`, as the mock agent
/// recorded it.
fn copied_from(root: &Path, id: &str) -> Option<String> {
    let forks = record(root, "mock-forks.json");
    let fork = forks.iter().find(|f| f["id"] == id)?;
    fork["parent"].as_str().map(String::from)
}

/// The questions that the agent holds in the session `id`: the prompts that the mock agent kept.
fn held(root: &Path, id: &str) -> Vec<String> {
    let text = fs::read_to_string(root.join(".zendo/mock-threads.json")).unwrap_or_default();
    let all: Value = serde_json::from_str(&text).unwrap_or_default();
    let prompts = all[id].as_array().cloned().unwrap_or_default();
    prompts
        .iter()
        .filter_map(Value::as_str)
        .map(question_of)
        .collect()
}

/// A fork, its parent thread and the questions that the agent holds in the copy of the fork.
struct Fork<'a> {
    key: &'a str,
    parent: &'a str,
    holds: &'a [&'a str],
}

/// The fork `f` continues its own parent: the agent copied the session of the thread of the parent
/// for it, and holds in it the questions of the parent up to the fork and then its own. The session
/// of the fork.
fn continues(a: &App, root: &Path, f: &Fork) -> String {
    let id = session_of(a, f.key);
    let parent = session_of(a, f.parent);
    assert_eq!(
        copied_from(root, &id),
        Some(parent),
        "the agent copied the session of the parent of {}",
        f.key
    );
    assert_eq!(
        held(root, &id),
        f.holds,
        "what the agent holds in {}",
        f.key
    );
    id
}

/// After a restart, the tab of the fork `f` of agent session `s` shows, loads the session `id` of
/// the fork and shows the thread that the agent holds in it.
async fn comes_back(b: &mut App, s: usize, f: &Fork<'_>, id: &str) {
    b.switch_session(s);
    show_tab_of(b, s, f.key);
    let last = f.holds.last().copied().unwrap_or_default();
    let replayed = format!("(replayed answer to: {last})");
    // The agent replays the thread while it loads the session, and the session comes after it.
    let loaded = |b: &App| {
        let thread = query::agent(b).threads().get(f.key);
        thread.is_some_and(|t| t.session().is_some())
            && answers(b, f.key).iter().any(|s| s.contains(&replayed))
    };
    until(b, "the replayed thread of the fork and its session", loaded).await;
    assert_eq!(questions(b, f.key), f.holds, "the thread of {}", f.key);
    assert_eq!(session_of(b, f.key), id, "the fork keeps its session");
    alt(b, 'h');
}

/// The app of `root` again, as after a restart of zendo.
fn restart(a: App, root: &Path, dir: &Path) -> App {
    drop(a);
    let mut b = app_with(root, dir, &THREADS);
    b.open_panel();
    b
}

/// Forks of agent sessions 0 and 1 start at once, and the user switches the session while each
/// starts; with `again`, zendo starts again after the forks answered.
async fn forks_of_two_sessions(name: &str, again: bool) {
    let (root, dir, mut a) = fork_app_with(name, &THREADS);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first zero").await;
    a.switch_session(1);
    let one = session_key(1);
    ask_in(&mut a, &one, "first one").await;
    send(&mut a, "/fork of one");
    assert_eq!(shown(&a), "(fork 1-0)");
    a.switch_session(0);
    send(&mut a, "/fork of zero");
    assert_eq!(shown(&a), "(fork 0-0)");
    a.switch_session(1);
    until(&mut a, "the answers of both forks", |a| {
        answered_to(a, "(fork 0-0)", "of zero") && answered_to(a, "(fork 1-0)", "of one")
    })
    .await;
    let zero = Fork {
        key: "(fork 0-0)",
        parent: CHAT_KEY,
        holds: &["first zero", "of zero"],
    };
    let first = Fork {
        key: "(fork 1-0)",
        parent: &one,
        holds: &["first one", "of one"],
    };
    let (z, f) = (continues(&a, &root, &zero), continues(&a, &root, &first));
    if again {
        let mut b = restart(a, &root, &dir);
        comes_back(&mut b, 0, &zero, &z).await;
        comes_back(&mut b, 1, &first, &f).await;
    }
    remove(&[&root, &dir]);
}

// FORK-1, FORK-25, issue #79: the forks of two agent sessions, which start at once while the user
// switches the session, each continue the thread of their own session.
#[tokio::test]
async fn forks_of_two_sessions_continue_their_own_threads() {
    forks_of_two_sessions("fork-parents-sessions", false).await;
}

// FORK-1, FORK-5, FORK-25, issue #79: after a restart, the forks of two agent sessions that started
// at once each show and continue the thread of their own session.
#[tokio::test]
async fn forks_of_two_sessions_continue_their_own_threads_after_a_restart() {
    forks_of_two_sessions("fork-parents-sessions-again", true).await;
}

/// Forks in two repositories start at once, each with its own zendo and agent; with `again`, both
/// start again after the forks answered.
async fn forks_of_two_repositories(name: &str, again: bool) {
    let (here, there) = (format!("{name}-a"), format!("{name}-b"));
    let (root_a, dir_a, mut a) = fork_app_with(&here, &THREADS);
    let (root_b, dir_b, mut b) = fork_app_with(&there, &THREADS);
    a.open_panel();
    b.open_panel();
    ask_in(&mut a, CHAT_KEY, "first here").await;
    ask_in(&mut b, CHAT_KEY, "first there").await;
    send(&mut a, "/fork of here");
    send(&mut b, "/fork of there");
    a.switch_session(1);
    b.switch_session(1);
    until(&mut a, "the answer of the fork here", |a| {
        answered_to(a, "(fork 0-0)", "of here")
    })
    .await;
    until(&mut b, "the answer of the fork there", |b| {
        answered_to(b, "(fork 0-0)", "of there")
    })
    .await;
    let fork = |holds| Fork {
        key: "(fork 0-0)",
        parent: CHAT_KEY,
        holds,
    };
    let (fa, fb) = (
        fork(&["first here", "of here"]),
        fork(&["first there", "of there"]),
    );
    let (ia, ib) = (continues(&a, &root_a, &fa), continues(&b, &root_b, &fb));
    if again {
        let (mut a, mut b) = (restart(a, &root_a, &dir_a), restart(b, &root_b, &dir_b));
        comes_back(&mut a, 0, &fa, &ia).await;
        comes_back(&mut b, 0, &fb, &ib).await;
    }
    remove(&[&root_a, &dir_a, &root_b, &dir_b]);
}

// FORK-1, FORK-25, issue #79: forks that start at once in two repositories each continue the thread
// of their own repository.
#[tokio::test]
async fn forks_of_two_repositories_continue_their_own_threads() {
    forks_of_two_repositories("fork-parents-repos", false).await;
}

// FORK-1, FORK-5, FORK-25, issue #79: after a restart of both, forks of two repositories each show
// and continue the thread of their own repository.
#[tokio::test]
async fn forks_of_two_repositories_continue_their_own_threads_after_a_restart() {
    forks_of_two_repositories("fork-parents-repos-again", true).await;
}

/// The user asks for a fork in the tab of a fork, which zendo refuses, then makes a second fork
/// from the thread; with `again`, zendo starts again after the forks answered.
async fn a_fork_of_a_fork(name: &str, again: bool) {
    let (root, dir, mut a) = fork_app_with(name, &THREADS);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork zero");
    until(&mut a, "the answer of fork 0-0", |a| {
        answered_to(a, "(fork 0-0)", "zero")
    })
    .await;
    send(&mut a, "/fork deeper");
    assert_eq!(flash(&a), "a fork has no forks of its own");
    assert_eq!(tabs(&a, 0), ["(fork 0-0)"], "no fork of the fork opens");
    assert_eq!(
        record(&root, "mock-forks.json").len(),
        1,
        "the agent copied once"
    );
    assert_eq!(common::input::text(&a), "/fork deeper");
    alt(&mut a, 'h');
    send(&mut a, "/fork one");
    until(&mut a, "the answer of fork 0-1", |a| {
        answered_to(a, "(fork 0-1)", "one")
    })
    .await;
    let zero = Fork {
        key: "(fork 0-0)",
        parent: CHAT_KEY,
        holds: &["first", "zero"],
    };
    let one = Fork {
        key: "(fork 0-1)",
        parent: CHAT_KEY,
        holds: &["first", "one"],
    };
    let (z, o) = (continues(&a, &root, &zero), continues(&a, &root, &one));
    if again {
        let mut b = restart(a, &root, &dir);
        comes_back(&mut b, 0, &one, &o).await;
        comes_back(&mut b, 0, &zero, &z).await;
    }
    remove(&[&root, &dir]);
}

// FORK-9, FORK-1, FORK-25, issue #79: a fork in a fork does not open, and the next fork continues
// the thread of the agent session, not the fork that showed.
#[tokio::test]
async fn a_fork_of_a_fork_continues_the_thread() {
    a_fork_of_a_fork("fork-parents-of-fork", false).await;
}

// FORK-9, FORK-5, FORK-25, issue #79: after a restart, a fork made after a refused fork of a fork
// still continues the thread of the agent session.
#[tokio::test]
async fn a_fork_of_a_fork_continues_the_thread_after_a_restart() {
    a_fork_of_a_fork("fork-parents-of-fork-again", true).await;
}

/// A fork starts while its parent answers; the parent then ends its turn and answers once more.
/// With `again`, zendo starts again after that.
async fn a_fork_during_an_answer(name: &str, again: bool) {
    let root = repo(name, &[("README.txt", "x\n")]);
    fs::create_dir_all(root.join(".zendo")).unwrap();
    let (dir, slow) = (board_dir(name), root.join(".zendo").join("slow-ends"));
    let _ = fs::remove_file(&slow);
    let slow_ends = slow.display().to_string();
    let vars = [THREADS[0], ("ZENDO_MOCK_SLOW_UNTIL", &slow_ends)];
    let mut a = app_with(&root, &dir, &vars);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "slow");
    // The fork goes while the agent answers: after the first part of the answer came.
    until(&mut a, "the first part of the slow answer", |a| {
        let last = answers(a, CHAT_KEY).pop().unwrap_or_default();
        questions(a, CHAT_KEY).last().is_some_and(|q| q == "slow")
            && last.contains("I start with the parser")
    })
    .await;
    send(&mut a, "/fork meanwhile");
    until(&mut a, "the answer of the fork", |a| {
        answered_to(a, "(fork 0-0)", "meanwhile")
    })
    .await;
    fs::write(&slow, "").unwrap();
    alt(&mut a, 'h');
    until(&mut a, "the end of the turn of the parent", |a| {
        answered_to(a, CHAT_KEY, "slow")
    })
    .await;
    ask_in(&mut a, CHAT_KEY, "after").await;
    let fork = Fork {
        key: "(fork 0-0)",
        parent: CHAT_KEY,
        holds: &["first", "slow", "meanwhile"],
    };
    let id = continues(&a, &root, &fork);
    if again {
        drop(a);
        let mut b = app_with(&root, &dir, &vars);
        b.open_panel();
        comes_back(&mut b, 0, &fork, &id).await;
    }
    remove(&[&root, &dir]);
}

// FORK-13, FORK-25, issue #79: a fork made while its parent answers continues the thread as the
// agent holds it then, and holds no later question of the parent.
#[tokio::test]
async fn a_fork_during_an_answer_continues_its_parent() {
    a_fork_during_an_answer("fork-parents-busy", false).await;
}

// FORK-13, FORK-5, FORK-25, issue #79: after a restart, a fork made while its parent answered still
// continues the thread as the agent held it then.
#[tokio::test]
async fn a_fork_during_an_answer_continues_its_parent_after_a_restart() {
    a_fork_during_an_answer("fork-parents-busy-again", true).await;
}

// FORK-1, FORK-5: after a restart each fork shows its own thread: the copy of the thread of its
// parent, then its own questions, and no message of the other fork (issue #79).
#[tokio::test]
async fn each_fork_shows_its_own_thread_after_a_restart() {
    let (root, dir, mut a) = fork_app_with("fork-restart-two", &THREADS);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork zero");
    until(&mut a, "the answer of fork 0-0", |a| {
        answered_to(a, "(fork 0-0)", "zero")
    })
    .await;
    // A fork has no forks of its own: the second fork is one of the thread of the agent session.
    alt(&mut a, 'h');
    assert_eq!(shown(&a), CHAT_KEY);
    alt(&mut a, 'f');
    until(&mut a, "the tab of fork 0-1", |a| shown(a) == "(fork 0-1)").await;
    send(&mut a, "one");
    until(&mut a, "the answer of fork 0-1", |a| {
        answered_to(a, "(fork 0-1)", "one")
    })
    .await;
    let mut b = restart(a, &root, &dir);
    let mut restored = tabs(&b, 0);
    restored.sort();
    assert_eq!(restored, ["(fork 0-0)", "(fork 0-1)"]);
    show_tab_of(&mut b, 0, "(fork 0-1)");
    until(&mut b, "the replayed thread of fork 0-1", |b| {
        answers(b, "(fork 0-1)")
            .iter()
            .any(|s| s.contains("(replayed answer to: one)"))
    })
    .await;
    alt(&mut b, 'h');
    show_tab_of(&mut b, 0, "(fork 0-0)");
    until(&mut b, "the replayed thread of fork 0-0", |b| {
        answers(b, "(fork 0-0)")
            .iter()
            .any(|s| s.contains("(replayed answer to: zero)"))
    })
    .await;
    let (one, zero) = (questions(&b, "(fork 0-1)"), questions(&b, "(fork 0-0)"));
    let (one_said, zero_said) = (answers(&b, "(fork 0-1)"), answers(&b, "(fork 0-0)"));
    remove(&[&root, &dir]);
    assert_eq!(one, ["first", "one"], "{one_said:?}");
    assert_eq!(zero, ["first", "zero"], "{zero_said:?}");
    assert!(
        !one_said.iter().any(|s| s.contains("zero")),
        "no answer of fork 0-0 in fork 0-1: {one_said:?}"
    );
    assert!(
        !zero_said.iter().any(|s| s.contains("one)")),
        "no answer of fork 0-1 in fork 0-0: {zero_said:?}"
    );
}

/// Session 0 answered `first`, and `/fork go` went, with a mock agent that answers the fork with
/// `_meta.zendo.fork` as `how` asks (`match`, `parent` or `message`).
async fn fork_named(name: &str, how: &str) -> (PathBuf, PathBuf, App) {
    let vars = [THREADS[0], ("ZENDO_MOCK_FORK_META", how)];
    let (root, dir, mut a) = fork_app_with(name, &vars);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork go");
    assert_eq!(shown(&a), "(fork 0-0)");
    (root, dir, a)
}

// FORK-25: where the agent names the parent of the copy and its last user message, and they are
// the session and the last question of the thread, the fork opens and answers.
#[tokio::test]
async fn a_fork_whose_agent_names_its_parent_opens() {
    let (root, dir, mut a) = fork_named("fork-parents-named", "match").await;
    until(&mut a, "the answer of the fork", |a| {
        answered_to(a, "(fork 0-0)", "go")
    })
    .await;
    let fork = Fork {
        key: "(fork 0-0)",
        parent: CHAT_KEY,
        holds: &["first", "go"],
    };
    continues(&a, &root, &fork);
    remove(&[&root, &dir]);
}

/// The fork of `fork_named` does not open: the tab says why, the question is back in its input,
/// and the agent closed the copy.
async fn a_fork_named_wrong(name: &str, how: &str) {
    let (root, dir, mut a) = fork_named(name, how).await;
    let said = |a: &App| {
        query::agent(a)
            .threads()
            .get("(fork 0-0)")
            .is_some_and(|t| {
                t.items().iter().any(
                |i| matches!(i, Item::Error(e) if e.contains("is not of the thread of this tab")),
            )
            })
    };
    until(&mut a, "the error in the tab of the fork", said).await;
    let closed = |_: &App| {
        record(&root, "mock-forks.json")
            .first()
            .is_some_and(|f| f["closed"] == true)
    };
    until(&mut a, "the agent closed the copy", closed).await;
    assert_eq!(common::input::text(&a), "go", "the question is back");
    let t = query::agent(&a)
        .threads()
        .get("(fork 0-0)")
        .map(|t| t.session().is_none());
    assert_eq!(t, Some(true), "the fork has no session");
    let asked = questions(&a, "(fork 0-0)");
    assert!(
        !asked.iter().any(|q| q == "go"),
        "the question left the tab: {asked:?}"
    );
    remove(&[&root, &dir]);
}

// FORK-25, ASIDE-18: a copy whose agent names another parent does not open.
#[tokio::test]
async fn a_fork_whose_agent_names_another_parent_does_not_open() {
    a_fork_named_wrong("fork-parents-named-other", "parent").await;
}

// FORK-25, ASIDE-18: a copy whose last user message is not one that the thread sent does not open.
#[tokio::test]
async fn a_fork_whose_copy_ends_with_another_message_does_not_open() {
    a_fork_named_wrong("fork-parents-named-message", "message").await;
}

// FORK-25, FORK-5: after a restart, before the thread sends a text again, a fork whose agent names
// the parent and the last user message of the replayed thread opens: the thread offers the user
// messages that the agent replayed.
#[tokio::test]
async fn a_fork_after_a_restart_whose_agent_names_its_parent_opens() {
    let vars = [THREADS[0], ("ZENDO_MOCK_FORK_META", "match")];
    let (root, dir, mut a) = fork_app_with("fork-parents-named-again", &vars);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    drop(a);
    let mut b = app_with(&root, &dir, &vars);
    b.open_panel();
    b.switch_session(0);
    until(&mut b, "the replayed thread of session 0", |b| {
        answers(b, CHAT_KEY)
            .iter()
            .any(|s| s.contains("(replayed answer to: first)"))
    })
    .await;
    send(&mut b, "/fork go");
    until(&mut b, "the answer of the fork", |b| {
        answered_to(b, "(fork 0-0)", "go")
    })
    .await;
    let fork = Fork {
        key: "(fork 0-0)",
        parent: CHAT_KEY,
        holds: &["first", "go"],
    };
    continues(&b, &root, &fork);
    remove(&[&root, &dir]);
}
