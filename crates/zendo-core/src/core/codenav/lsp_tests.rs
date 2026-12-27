//! The helpers of the tests of the language servers in the core, and the tests of the types.
use super::{
    Duration, Instant, Key, Kind, Language, Looked, Lsp, LspCmd, Msg, News, Out, PathBuf, Run,
    Seen, State, Want, client, server_name,
};
use crate::core::shared::lsp::Listed;
use crate::core::shared::lsp::client::{End, Event, Progress};
use crate::core::times;
use std::sync::OnceLock;

/// The time of the start of the tests.
pub fn t0() -> Instant {
    static T0: OnceLock<Instant> = OnceLock::new();
    *T0.get_or_init(|| times::now().instant)
}

/// The state of the server of `key` in the model, `Off` while it never started.
pub fn state<'a>(l: &'a Lsp, key: &Key) -> &'a State {
    static OFF: State = State::Off;
    l.servers.get(key).map_or(&OFF, |s| &s.state)
}

/// `t0` and `secs` seconds.
pub fn at(secs: u64) -> Instant {
    t0() + Duration::from_secs(secs)
}

pub fn lang(name: &str, ext: &str) -> Language {
    let list = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
    Language {
        name: name.into(),
        command: list(&["/usr/bin/rust-analyzer", "--log"]),
        extensions: list(&[ext]),
        detect: list(&["Cargo.toml"]),
        on: list(&[ROOT]),
        ..Default::default()
    }
}

/// The servers of `rust` (`.rs`) and `toy` (`.toy`).
pub fn lsp() -> Lsp {
    Lsp::of(vec![lang("rust", "rs"), lang("toy", "toy")])
}

/// The repository of the tests, and a checkout of it.
pub const ROOT: &str = "/r";

pub fn checkout(n: usize) -> PathBuf {
    if n == 0 {
        PathBuf::from(ROOT)
    } else {
        PathBuf::from(format!("{ROOT}/.worktrees/{n}"))
    }
}

pub fn key(n: usize, language: &str) -> Key {
    Key {
        checkout: checkout(n),
        language: language.into(),
    }
}

/// What a step sees at `secs`, with checkout `active` active, in a trusted location.
pub fn seen(secs: u64, active: Option<usize>) -> Seen {
    Seen {
        now: at(secs),
        allowed: true,
        root: PathBuf::from(ROOT),
        active: active.map(checkout),
        held: None,
    }
}

pub fn follow(l: &mut Lsp, secs: u64, active: usize) -> Vec<Out> {
    l.update(Msg::Follow(seen(secs, Some(active))))
}

/// The look of checkout `n` finds the languages `on`, each on for the repository, and `toy`, where
/// `on` does not name it, neither on nor found.
pub fn found(l: &mut Lsp, n: usize, on: &[&str]) {
    let listed = |name: &&str| {
        (
            name.to_string(),
            Listed {
                on: on
                    .contains(name)
                    .then(|| PathBuf::from(ROOT))
                    .into_iter()
                    .collect(),
                off: Vec::new(),
            },
        )
    };
    let names = on
        .iter()
        .copied()
        .chain((!on.contains(&"toy")).then_some("toy"));
    let looked = Looked {
        main: Some(PathBuf::from(ROOT)),
        listed: names.collect::<Vec<_>>().iter().map(listed).collect(),
        has: on.iter().map(|s| s.to_string()).collect(),
    };
    l.update(Msg::News(
        News::Found {
            checkout: checkout(n),
            looked,
        },
        t0(),
    ));
}

/// The checkout `n` is active at `secs`, with `on` found there, and its servers start.
pub fn active(l: &mut Lsp, secs: u64, n: usize, on: &[&str]) {
    follow(l, secs, n);
    found(l, n, on);
    follow(l, secs, n);
}

/// The start of the server of `key` that runs now.
pub fn run(l: &Lsp, key: &Key) -> Run {
    l.running()
        .into_iter()
        .map(|w| w.run)
        .find(|r| &r.key == key)
        .unwrap_or_else(|| panic!("no server of {key:?} runs: {:?}", l.running()))
}

pub fn event(l: &mut Lsp, key: &Key, event: Event, secs: u64) -> Vec<Out> {
    let run = run(l, key);
    l.update(Msg::News(News::Event(run, event), at(secs)))
}

pub fn ready(l: &mut Lsp, key: &Key) {
    event(
        l,
        key,
        Event::Ready {
            encoding: Default::default(),
        },
        0,
    );
}

pub fn reading(percent: u32) -> Event {
    Event::Progress(Progress {
        open: 1,
        title: Some("Indexing".into()),
        percent: Some(percent),
    })
}

pub fn failed() -> Event {
    Event::Ended {
        reason: End::Failed("it ended".into()),
    }
}

/// The commands for the servers in `out`.
pub fn sent(out: &[Out]) -> Vec<client::Cmd> {
    out.iter()
        .filter_map(|o| {
            if let Out::Do(LspCmd::Send(_, c)) = o {
                Some(c.clone())
            } else {
                None
            }
        })
        .collect()
}

// NAV-4: the name of a server is the file name of its program, as the tab row shows it.
#[test]
fn the_name_of_a_server_is_its_program() {
    assert_eq!(server_name(&lang("rust", "rs")), "rust-analyzer");
    assert_eq!(
        server_name(&Language {
            command: vec!["gopls".into()],
            ..Default::default()
        }),
        "gopls"
    );
}

#[test]
fn a_server_that_never_started_is_off() {
    assert_eq!(state(&lsp(), &key(0, "rust")), &State::Off);
    assert_eq!(
        (Want::of(Kind::Hover), Want::of(Kind::References)),
        (Want::Hover, Want::Places)
    );
}

// LSP-2, LSP-3, LSP-8, CORE-3: the core makes the choice of the facts of the look: a language runs
// where its list `on` names the main checkout and the checkout has it; a path in both lists is off
// (Design); a language that is not asked, or that the checkout does not have, does not run; outside
// a repository nothing runs.
#[test]
fn the_core_chooses_the_languages_of_the_look() {
    let main = PathBuf::from("/srv/repo");
    let lists = |on: &[&str], off: &[&str]| Listed {
        on: on.iter().map(PathBuf::from).collect(),
        off: off.iter().map(PathBuf::from).collect(),
    };
    let looked = Looked {
        main: Some(main.clone()),
        listed: vec![
            ("rust".into(), lists(&["/srv/repo"], &[])),
            ("go".into(), lists(&["/srv/repo"], &["/srv/repo"])),
            ("toy".into(), lists(&[], &[])),
            ("zig".into(), lists(&["/srv/repo"], &[])),
            ("c".into(), lists(&["/srv/other", "/srv/repo"], &[])),
        ],
        has: vec!["c".into(), "go".into(), "toy".into(), "rust".into()],
    };
    assert_eq!(
        looked.on(),
        ["rust", "c"],
        "on and found, in the order of the look"
    );
    assert_eq!(
        Looked {
            main: None,
            ..looked.clone()
        }
        .on(),
        Vec::<String>::new(),
        "no repository"
    );
    let mut l = Lsp::of(vec![lang("rust", "rs"), lang("toy", "toy")]);
    follow(&mut l, 0, 0);
    l.update(Msg::News(
        News::Found {
            checkout: checkout(0),
            looked: Looked {
                main: Some(PathBuf::from(ROOT)),
                ..looked
            },
        },
        t0(),
    ));
    follow(&mut l, 0, 0);
    assert!(
        l.running().is_empty(),
        "the lists name another main checkout: no server"
    );
}
