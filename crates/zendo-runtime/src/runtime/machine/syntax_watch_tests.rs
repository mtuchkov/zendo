use super::{Duration, PathBuf, Watched, stamp, watch_from};
use crate::core::app::Msg;
use crate::core::machine::syntax_ask;
use crate::runtime::platform::sink::Sink;
use crate::runtime::platform::syntax_load::Loader;
use crate::text::syntaxes::Syntaxes;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use std::{env, fs, thread};
use tokio::sync::mpsc;
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

// SYNTAX-5: the stamp of the plugin folder changes when a syntax comes, and when it changes.
#[test]
fn the_stamp_sees_a_syntax_come_and_change() {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-syntax-stamp-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let empty = stamp(&dir);
    fs::write(dir.join("notes.txt"), "not a syntax").unwrap();
    assert_eq!(stamp(&dir), empty, "another file is no syntax");
    fs::write(dir.join("ears.sublime-syntax"), "name: EARS\n").unwrap();
    let one = stamp(&dir);
    assert_ne!(one, empty);
    fs::write(dir.join("ears.sublime-syntax"), "name: EARS 2\n").unwrap();
    assert_ne!(stamp(&dir), one, "a change of size counts");
    let _ = fs::remove_dir_all(&dir);
}

// SYNTAX-5: the first look of the source compares with the folder as the load at the start read
// it: a syntax that came between the load and the first look makes a change, whose news names the
// folder. The test loads with a loader and syntaxes of its own.
#[test]
fn a_syntax_between_the_load_and_the_first_look_is_a_change() {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-syntax-first-look-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let syntaxes = Syntaxes::new();
    let loader = Loader::new(&syntaxes);
    loader.load(&dir);
    fs::write(dir.join("ears.sublime-syntax"), "name: EARS\n").unwrap();
    let watched: Watched<PathBuf> = Arc::new(Mutex::new(Some(dir.clone())));
    let (tell, mut told) = mpsc::unbounded_channel();
    let source = Arc::clone(&watched);
    let changed = thread::scope(|s| {
        s.spawn(|| watch_from(source, Sink::new(&tell), |dir| loader.read_stamp(dir)));
        let end = Instant::now() + waits::WITHIN;
        let mut changed = false;
        while !changed && Instant::now() < end {
            changed = matches!(told.try_recv(), Ok(Msg::Syntax(syntax_ask::Msg::Changed { dir: d })) if d == dir);
            thread::sleep(Duration::from_millis(20));
        }
        *watched.lock().unwrap() = None;
        changed
    });
    assert!(
        changed,
        "the first look sees the syntax that came after the load, within {:?}",
        waits::WITHIN
    );
    let _ = fs::remove_dir_all(&dir);
}

// ADR 0043, COMP-6: the source of the syntaxes tells the question about the syntaxes only.
const _: fn(Watched<PathBuf>, Sink<syntax_ask::Msg>) = super::watch_syntaxes;
