//! A property of write mode of large documents over random events (A6W-190, A6W-191): keys,
//! saves, the autosave, esc, the answers of a fake runtime in any order and with any outcome, a
//! touch, a change from outside, the open of the other document, and quits. The fake runtime
//! keeps two files in memory and answers as the real one: a save writes only over the bytes of
//! its base, a read only from the file of its scan.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use proptest::prelude::*;

use crate::core::app::{App, Cmd, Commands, Focus, Msg};
use crate::core::docs::large::{Failure, LargeCmd, LargeMsg, Saved, Scan, Sized, Stamp, Step, Waiting, Written};
use crate::text::windows::LineIndex;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// The budget of the windows: the files are larger.
const BUDGET: u64 = 64 << 10;

/// The words of a message that names edits that are not in the file.
const LOSS: [&str; 5] = ["quit again", "dropped", "not saved", "in no file", "changed on the disk"];

fn scan_of(text: &str) -> Scan {
    let mut index = LineIndex::new(1024);
    index.push(text.as_bytes());
    let sums = text.as_bytes().chunks(1024).map(|block| block.iter().map(|byte| u64::from(*byte)).sum()).collect();
    Scan { index, sums, stamp: Stamp { len: text.len() as u64, ..Stamp::default() } }
}

/// What the test does next.
#[derive(Clone, Debug)]
enum Event {
    Type(char),
    Esc,
    Save,
    Autosave,
    /// The answer to the pending request at this place, with this outcome.
    Answer(usize, u8),
    Touch,
    /// Another program changes a line of the file of this number.
    Outside(usize),
    Switch,
    Quit,
}

fn event() -> impl Strategy<Value = Event> {
    prop_oneof![
        4 => prop::sample::select(vec!['a', 'b', 'c']).prop_map(Event::Type),
        1 => Just(Event::Esc),
        1 => Just(Event::Save),
        1 => Just(Event::Autosave),
        6 => (0usize..8, 0u8..3).prop_map(|(at, how)| Event::Answer(at, how)),
        1 => Just(Event::Touch),
        1 => (0usize..2).prop_map(Event::Outside),
        1 => Just(Event::Switch),
        1 => Just(Event::Quit),
    ]
}

/// The app, the files of the fake runtime and its requests that wait, and what the test saw.
struct World {
    app: App,
    clock: Instant,
    disk: BTreeMap<PathBuf, String>,
    pending: Vec<LargeCmd>,
    /// The messages of the status line, with the number of the event when each showed, and
    /// whether zendo stayed open after it, so that the user saw it.
    said: Vec<(usize, String, bool)>,
    /// For each file, the number of the event of its last key, and its first line after it.
    typed: BTreeMap<PathBuf, (usize, String)>,
    event: usize,
    exited: bool,
    /// The last event was a quit that kept zendo open.
    warned: bool,
}

fn paths() -> [PathBuf; 2] {
    [PathBuf::from("/r/a.log"), PathBuf::from("/r/b.log")]
}

impl World {
    fn new() -> Self {
        let disk = paths().into_iter().map(|path| (path, (0..8_000).map(|n| format!("line {n:06}\n")).collect())).collect();
        let app = crate::core::app::new::tests::app();
        let mut world = Self { app, clock: Instant::now(), disk, pending: Vec::new(), said: Vec::new(), typed: BTreeMap::new(), event: 0, exited: false, warned: false };
        world.msg(Msg::Resize { width: 100, height: 30 });
        world.open(&paths()[0]);
        world
    }

    fn msg(&mut self, msg: Msg) {
        self.clock += Duration::from_millis(10);
        let cmds = crate::core::app::step::update(&mut self.app, msg, crate::testing::at(self.clock));
        self.take(cmds);
    }

    fn run(&mut self, f: impl FnOnce(&mut App, &mut Commands)) {
        let mut cmds = Commands::default();
        f(&mut self.app, &mut cmds);
        let cmds = crate::core::app::step::finish(&mut self.app, cmds);
        self.take(cmds);
    }

    /// The commands of a step: the requests wait, a cancel ends one, an open answers at once.
    fn take(&mut self, cmds: Vec<Cmd>) {
        for cmd in cmds {
            match cmd {
                Cmd::Cancel(task, ticket) => self.pending.retain(|ask| ask.task() != (task, ticket)),
                Cmd::Large(ask) => self.pending.push(ask),
                Cmd::OpenDocument { ticket, path, .. } => self.msg(Msg::LargeOpened { ticket, path, budget: BUDGET }),
                _ => {}
            }
        }
        let said = self.app.status.flash().as_ref().map(|(text, _)| text.clone());
        let (event, open) = (self.event, !self.app.quit);
        if let Some(said) = said.filter(|said| self.said.last().is_none_or(|(when, last, _)| *when != event || last != said)) {
            self.said.push((self.event, said, open));
        }
    }

    fn open(&mut self, path: &Path) {
        let path = path.to_path_buf();
        self.run(|app, cmds| crate::core::app::files::open_file(app, cmds, path));
        self.app.focus = Focus::Note;
    }

    fn key(&mut self, code: KeyCode) {
        self.msg(Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)));
    }

    /// The first line of the document of the note pane, and its file.
    fn first_line(&self) -> Option<(PathBuf, String)> {
        let path = self.app.docs.large_view()?.path().to_path_buf();
        let (rows, _) = self.app.docs.large().rows(1)?;
        match rows.first()? {
            crate::core::docs::large::Row::Text(text) => Some((path, text.to_string())),
            _ => None,
        }
    }

    fn apply(&mut self, event: &Event) {
        // While zendo quits, the loop of the exit takes the answers of the runtime and no key.
        if self.app.quit && !matches!(event, Event::Answer(..) | Event::Outside(_)) {
            return;
        }
        self.event += 1;
        let quit_after_warning = self.warned;
        self.warned = false;
        match event {
            Event::Type(c) => self.type_key(*c),
            Event::Esc => self.key(KeyCode::Esc),
            Event::Save => self.run(|app, cmds| super::send(app, cmds, Step::Save)),
            Event::Autosave => {
                self.clock += Duration::from_secs(2);
                self.msg(Msg::Tick);
            }
            Event::Answer(at, how) => self.answer(*at, *how),
            Event::Touch => self.run(crate::core::app::read::large::touched),
            Event::Outside(n) => {
                let text = self.disk.get_mut(&paths()[*n]).expect("the file");
                *text = if text.contains("line 000007") { text.replacen("line 000007", "LINE 000007", 1) } else { text.replacen("LINE 000007", "line 000007", 1) };
            }
            Event::Switch => {
                let other = paths().into_iter().find(|path| self.app.docs.large_view().is_none_or(|view| view.path() != path)).expect("a file");
                self.open(&other);
            }
            Event::Quit => self.quit(quit_after_warning),
        }
        self.check_exit();
    }

    /// A key that types `c` in write mode; a key that the document takes is a key to keep.
    fn type_key(&mut self, c: char) {
        if !super::writes(&self.app) {
            self.key(KeyCode::Char('i'));
        }
        let before = self.first_line();
        self.key(KeyCode::Char(c));
        let after = self.first_line();
        if let Some((path, line)) = after.filter(|after| Some(after) != before.as_ref() && super::writes(&self.app)) {
            self.typed.insert(path, (self.event, line));
        }
    }

    /// The quit; a second quit right after a quit that kept zendo open always quits (WRITE-34).
    fn quit(&mut self, after_warning: bool) {
        self.run(crate::core::app::conflict::quit);
        assert!(!after_warning || self.app.quit, "a second quit after a warning quits: {:?}", self.said.last());
        self.warned = !self.app.quit;
    }

    /// The answer of the fake runtime to the request at `at`: the true one, or one of the others
    /// that the runtime can give.
    fn answer(&mut self, at: usize, how: u8) {
        if self.pending.is_empty() {
            return;
        }
        let ask = self.pending.remove(at % self.pending.len());
        let msg = match ask {
            LargeCmd::Index { doc, ticket, path, .. } => {
                let answer = match how {
                    1 => Err(Failure::Failed("no file".into())),
                    2 => Err(Failure::Changed),
                    _ => Ok(Box::new(scan_of(&self.disk[&path]))),
                };
                LargeMsg::Indexed { doc, ticket, answer, grown: false, more: false }
            }
            LargeCmd::Read { doc, part, ticket, path, read, check } => {
                let text = &self.disk[&path];
                let sums = scan_of(text).sums;
                let same = check.stamp.len == text.len() as u64 && check.sums.iter().enumerate().all(|(n, sum)| sums.get(check.first as usize + n) == Some(sum));
                let bytes = || text.as_bytes()[read.bytes.start as usize..read.bytes.end as usize].to_vec();
                let answer = if how == 1 { Err(Failure::Failed("no read".into())) } else if same { Ok(bytes()) } else { Err(Failure::Changed) };
                LargeMsg::Read { doc, part, ticket, read, answer, grown: false }
            }
            LargeCmd::Save { doc, ticket, path, draft } => {
                let answer = self.save(&path, &draft, how);
                LargeMsg::Saved { doc, ticket, path, answer }
            }
        };
        self.msg(Msg::Large(msg));
    }

    /// The save of `draft` over the file: it writes only over the bytes of its base.
    fn save(&mut self, path: &Path, draft: &crate::core::docs::large::Draft, how: u8) -> Result<Saved, String> {
        let text = self.disk[path].clone();
        let scan = scan_of(&text);
        let sized = Some(Sized { len: 1, hash: crate::core::app::BaseHash::of("x") });
        match how {
            1 => return Ok(Saved::Waits(Waiting { path: path.to_path_buf(), backup: path.with_extension("log~~"), file: sized.clone(), kept: sized })),
            2 => return Err("the disk is full".into()),
            _ => {}
        }
        if draft.base().stamp().len != scan.stamp.len || draft.base().sums() != scan.sums.as_slice() {
            return Ok(Saved::Changed);
        }
        let saved = String::from_utf8(draft.edits().apply(text.as_bytes()).expect("the edits are over the file")).unwrap();
        let written = scan_of(&saved);
        self.disk.insert(path.to_path_buf(), saved);
        Ok(Saved::Written(Written { len: written.stamp.len, block: written.index.block(), sums: written.sums }))
    }

    /// The exit ends once zendo quits and no write waits; it never waits once no save and no scan
    /// that a save waits for is left to answer (WRITE-7).
    fn check_exit(&mut self) {
        if self.exited || !self.app.quit {
            return;
        }
        let done = crate::core::app::cli::writes_done(&self.app);
        let open = self.pending.iter().any(|ask| matches!(ask, LargeCmd::Save { .. } | LargeCmd::Index { .. }));
        assert!(done || open, "the exit waits for no request: {:?}", self.pending);
        if done {
            self.exited = true;
            self.check_keys();
        }
    }

    /// Each key is in its file, or a message after it named the file and the loss (WRITE-34).
    fn check_keys(&self) {
        for (path, (at, line)) in &self.typed {
            let in_file = self.disk[path].lines().next() == Some(line.as_str());
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let named = self.said.iter().any(|(when, said, open)| *open && when >= at && said.contains(name.as_ref()) && LOSS.iter().any(|loss| said.contains(loss)));
            assert!(in_file || named, "the keys of {} are lost with no message: {line:?}; said {:?}", path.display(), self.said);
        }
    }

    /// The end: quits, and the true answers to each request, until zendo exits.
    fn finish(&mut self) {
        for _ in 0..6 {
            if self.exited {
                return;
            }
            self.event += 1;
            let after_warning = self.warned;
            self.quit(after_warning);
            self.check_exit();
            let mut answers = 0;
            while !self.exited && !self.pending.is_empty() && answers < 2_000 {
                self.event += 1;
                self.answer(0, 0);
                self.check_exit();
                answers += 1;
            }
        }
        assert!(self.exited, "zendo exits: {:?}", self.said.last());
    }
}

proptest! {
    // A fixed seed keeps `cargo test` the same at each run; `PROPTEST_SEED=<n>` tries others.
    #![proptest_config(ProptestConfig {
        cases: 300,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // A6W-190, A6W-191, WRITE-7, WRITE-34: over any events, the exit never waits once every
    // write is answered, each key is in its file or named in a message before zendo quits, and
    // a second quit after a warning quits.
    #[test]
    fn no_key_is_lost_without_a_word_and_the_exit_never_hangs(events in prop::collection::vec(event(), 0..40)) {
        let mut world = World::new();
        for event in &events {
            if world.exited {
                break;
            }
            world.apply(event);
        }
        world.finish();
    }
}
