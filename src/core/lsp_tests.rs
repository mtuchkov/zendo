//! The helpers of the tests of the language servers in the core, and the tests of the types.
use super::*;
use crate::lsp::client::{End, Event, Progress};

/// The time of the start of the tests.
pub fn t0() -> Instant {
    static T0: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    *T0.get_or_init(|| crate::testing::now().instant)
}

/// `t0` and `secs` seconds.
pub fn at(secs: u64) -> Instant {
    t0() + Duration::from_secs(secs)
}

pub fn lang(name: &str, ext: &str) -> Language {
    let list = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
    let (command, extensions, detect, checks) = (list(&["/usr/bin/rust-analyzer", "--log"]), list(&[ext]), list(&["Cargo.toml"]), list(&["cargo check", "cargo clippy"]));
    Language { name: name.into(), command, extensions, detect, checks, ..Default::default() }
}

/// The servers of `rust` (`.rs`) and `toy` (`.toy`).
pub fn lsp() -> Lsp {
    Lsp::of(vec![lang("rust", "rs"), lang("toy", "toy")])
}

/// The repository of the tests, and a checkout of it.
pub const ROOT: &str = "/r";

pub fn checkout(n: usize) -> PathBuf {
    if n == 0 { PathBuf::from(ROOT) } else { PathBuf::from(format!("{ROOT}/.worktrees/{n}")) }
}

pub fn key(n: usize, language: &str) -> Key {
    Key { checkout: checkout(n), language: language.into() }
}

/// What a step sees at `secs`, with checkout `active` active, in a trusted location.
pub fn seen(secs: u64, active: Option<usize>) -> Seen {
    Seen { now: at(secs), allowed: true, root: PathBuf::from(ROOT), active: active.map(checkout), held: None }
}

pub fn follow(l: &mut Lsp, secs: u64, active: usize) -> Vec<Out> {
    l.update(Msg::Follow(seen(secs, Some(active))))
}

pub fn found(l: &mut Lsp, n: usize, on: &[&str]) {
    l.update(Msg::News(News::Found { checkout: checkout(n), on: on.iter().map(|s| s.to_string()).collect() }, t0()));
}

/// The checkout `n` is active at `secs`, with `on` found there, and its servers start.
pub fn active(l: &mut Lsp, secs: u64, n: usize, on: &[&str]) {
    follow(l, secs, n);
    found(l, n, on);
    follow(l, secs, n);
}

/// The start of the server of `key` that runs now.
pub fn run(l: &Lsp, key: &Key) -> Run {
    l.running().into_iter().map(|w| w.run).find(|r| &r.key == key).unwrap_or_else(|| panic!("no server of {key:?} runs: {:?}", l.running()))
}

pub fn event(l: &mut Lsp, key: &Key, event: Event, secs: u64) -> Vec<Out> {
    let run = run(l, key);
    l.update(Msg::News(News::Event(run, event), at(secs)))
}

pub fn ready(l: &mut Lsp, key: &Key) {
    event(l, key, Event::Ready { encoding: Default::default() }, 0);
}

pub fn reading(percent: u32) -> Event {
    Event::Progress(Progress { titles: vec!["Indexing".into()], percent: Some(percent) })
}

/// The progress with the works `titles` open, the last one changed last.
pub fn works(titles: &[&str]) -> Event {
    Event::Progress(Progress { titles: titles.iter().map(|t| t.to_string()).collect(), percent: None })
}

pub fn failed() -> Event {
    Event::Ended { reason: End::Failed("it ended".into()) }
}

/// The commands for the servers in `out`.
pub fn sent(out: &[Out]) -> Vec<client::Cmd> {
    out.iter().filter_map(|o| if let Out::Do(LspCmd::Send(_, c)) = o { Some(c.clone()) } else { None }).collect()
}

// NAV-4: the name of a server is the file name of its program, as the tab row shows it.
#[test]
fn the_name_of_a_server_is_its_program() {
    assert_eq!(server_name(&lang("rust", "rs")), "rust-analyzer");
    assert_eq!(server_name(&Language { command: vec!["gopls".into()], ..Default::default() }), "gopls");
}

#[test]
fn a_server_that_never_started_is_off() {
    assert_eq!(lsp().state(&key(0, "rust")), &State::Off);
    assert_eq!((Want::of(Kind::Hover), Want::of(Kind::References)), (Want::Hover, Want::Places));
}
