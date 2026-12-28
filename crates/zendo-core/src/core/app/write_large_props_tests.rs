//! A property of write mode of large documents over random events (A6W-190, A6W-191): keys,
//! saves, the autosave, esc, the answers of a fake runtime in any order and with any outcome, a
//! touch, a change from outside, the open of the other document, and quits. The fake runtime
//! keeps two files in memory and answers as the real one: a save writes only over the bytes of
//! its base, a read only from the file of its scan.
use crate::core::app::SafeCmd;
use crate::core::shared::large_draft;
use crate::core::shared::large_draw;
use crate::core::shared::large_read;
use crate::core::shared::library_io;
use crate::core::times;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use proptest::prelude::{Just, ProptestConfig, Strategy, prop, prop_oneof};

use crate::core::app::new::tests;
use crate::core::app::{App, BaseHash, Cmd, Commands, Focus, Msg, cli, conflict, files, step};
use crate::core::docs;
use crate::core::shared::large_doc::{Sized, Step, Waiting};
use crate::core::shared::large_draft::{Saved, Written};
use crate::core::shared::large_read::{Failure, Scan, Stamp};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use crate::text::windows::LineIndex;
use proptest::test_runner::{RngSeed, TestRunner};
use std::cell;
use zendo_test_support::testing;

/// The budget of the windows: the files are larger.
const BUDGET: u64 = 64 << 10;

/// The message of the root that gives the answer `news` to the large documents, through the docs
/// group (COMP-6).
fn told(news: large_read::News) -> Msg {
    Msg::docs(news)
}

/// The words of a message that names edits that are not in the file.
const LOSS: [&str; 5] = [
    "quit again",
    "dropped",
    "not saved",
    "in no file",
    "changed on the disk",
];

fn scan_of(text: &str) -> Scan {
    let mut index = LineIndex::new(1024);
    index.push(text.as_bytes());
    let sums = text
        .as_bytes()
        .chunks(1024)
        .map(|block| block.iter().map(|byte| u64::from(*byte)).sum())
        .collect();
    Scan {
        index,
        sums,
        stamp: Stamp {
            len: text.len() as u64,
            ..Stamp::default()
        },
    }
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
        2 => Just(Event::Save),
        1 => Just(Event::Autosave),
        6 => (0usize..8, 0u8..3).prop_map(|(at, how)| Event::Answer(at, how)),
        1 => Just(Event::Touch),
        2 => (0usize..2).prop_map(Event::Outside),
        1 => Just(Event::Switch),
        1 => Just(Event::Quit),
    ]
}

/// The app, the files of the fake runtime and its requests that wait, and what the test saw.
struct World {
    app: App,
    clock: Instant,
    disk: BTreeMap<PathBuf, String>,
    pending: Vec<large_read::Cmd>,
    /// The messages of the status line, with the number of the event when each showed, and
    /// whether zendo stayed open after it, so that the user saw it.
    said: Vec<(usize, String, bool)>,
    /// For each file, the number of the event of its last key, and its first line after it.
    typed: BTreeMap<PathBuf, (usize, String)>,
    event: usize,
    exited: bool,
    /// The last event was a quit that kept zendo open.
    warned: bool,
    /// The message of the status line, with the end of its time: a new word ends later.
    flash: Option<(String, Instant)>,
    /// What the case did, for the share of the cases that reach each part.
    keys: bool,
    warnings: bool,
}

fn paths() -> [PathBuf; 2] {
    [PathBuf::from("/r/a.log"), PathBuf::from("/r/b.log")]
}

impl World {
    fn new() -> Self {
        let disk = paths()
            .into_iter()
            .map(|path| (path, (0..8_000).map(|n| format!("line {n:06}\n")).collect()))
            .collect();
        let app = tests::app();
        let mut world = Self {
            app,
            clock: testing::now(),
            disk,
            pending: Vec::new(),
            said: Vec::new(),
            typed: BTreeMap::new(),
            event: 0,
            exited: false,
            warned: false,
            flash: None,
            keys: false,
            warnings: false,
        };
        world.msg(Msg::Resize {
            width: 100,
            height: 30,
        });
        world.open(&paths()[0]);
        world
    }

    fn msg(&mut self, msg: Msg) {
        self.clock += Duration::from_millis(10);
        let cmds = step::update(&mut self.app, msg, times::at(self.clock));
        self.take(cmds);
    }

    fn run(&mut self, f: impl FnOnce(&mut App, &mut Commands)) {
        let mut cmds = Commands::default();
        f(&mut self.app, &mut cmds);
        let cmds = step::finish(&mut self.app, cmds);
        self.take(cmds);
    }

    /// The commands of a step: the requests wait, a cancel ends one, an open answers at once.
    fn take(&mut self, cmds: Vec<Cmd>) {
        for cmd in cmds {
            match cmd {
                Cmd::Safe(SafeCmd::Cancel(task, ticket)) => self
                    .pending
                    .retain(|ask| Cmd::docs(ask.clone()).task() != Some((task, ticket))),
                Cmd::Docs(docs::Cmd::Large(ask)) => self.pending.push(ask),
                Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument {
                    ticket,
                    path,
                    visible,
                    ..
                })) => self.msg(Msg::docs(library_io::News::LargeOpened {
                    ticket,
                    path,
                    budget: BUDGET,
                    height: visible.height,
                })),
                _ => {}
            }
        }
        // A message counts once, when it is said: a message shows for a while, and the same one
        // at a later event is no new word (A6W-200).
        let said = self.app.status.view().said.zip(self.app.status.ends_at());
        if let Some(said) = said.filter(|said| self.flash.as_ref() != Some(said)) {
            self.flash = Some(said.clone());
            self.said.push((self.event, said.0, !self.app.quit));
        }
    }

    /// The open of the file at `path`: its scan and its first reads are answered, so that its
    /// lines show and keys edit them (A6W-201).
    fn open(&mut self, path: &Path) {
        let path = path.to_path_buf();
        self.run(|app, cmds| files::open_file(app, cmds, path));
        self.app.focus = Focus::Note;
        let Some(doc) = self.app.docs.large_doc() else {
            return;
        };
        let mut answers = 0;
        while let Some(at) = self
            .pending
            .iter()
            .position(|ask| super::tests::doc_of(ask) == doc)
            .filter(|_| answers < 100)
        {
            self.answer(at, 0);
            answers += 1;
        }
    }

    fn key(&mut self, code: KeyCode) {
        self.msg(Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)));
    }

    /// The first line of the document of the note pane, and its file.
    fn first_line(&self) -> Option<(PathBuf, String)> {
        self.app.docs.large_doc()?;
        let path = self.app.docs.library_view().current?.to_path_buf();
        let (rows, _) = self.app.docs.large_rows(1)?;
        match rows.first()? {
            large_draw::Row::Text(text) => Some((path, text.to_string())),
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
            Event::Touch => self.run(tests::touched),
            Event::Outside(n) => {
                let text = self.disk.get_mut(&paths()[*n]).expect("the file");
                *text = if text.contains("line 000007") {
                    text.replacen("line 000007", "LINE 000007", 1)
                } else {
                    text.replacen("LINE 000007", "line 000007", 1)
                };
            }
            Event::Switch => {
                let other = paths()
                    .into_iter()
                    .find(|path| {
                        self.app.docs.large_doc().is_none()
                            || self.app.docs.library_view().current != Some(path)
                    })
                    .expect("a file");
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
        // A letter in read mode is an action of the app, not a key of the text.
        if !super::writes(&self.app) {
            return;
        }
        let before = self.first_line();
        self.key(KeyCode::Char(c));
        let after = self.first_line();
        if let Some((path, line)) =
            after.filter(|after| Some(after) != before.as_ref() && super::writes(&self.app))
        {
            self.typed.insert(path, (self.event, line));
            self.keys = true;
        }
    }

    /// The quit; a second quit right after a quit that kept zendo open always quits (WRITE-34).
    fn quit(&mut self, after_warning: bool) {
        self.run(conflict::quit);
        assert!(
            !after_warning || self.app.quit,
            "a second quit after a warning quits: {:?}",
            self.said.last()
        );
        self.warned = !self.app.quit;
        self.warnings |= self.warned;
    }

    /// The answer of the fake runtime to the request at `at`: the true one, or one of the others
    /// that the runtime can give.
    fn answer(&mut self, at: usize, how: u8) {
        if self.pending.is_empty() {
            return;
        }
        let ask = self.pending.remove(at % self.pending.len());
        let msg = self.news_of(ask, how);
        let quitting = self.app.quit;
        self.msg(told(msg));
        // An answer that keeps zendo open during the exit warns as a quit does (WRITE-34).
        if quitting && !self.app.quit {
            (self.warned, self.warnings) = (true, true);
        }
    }

    /// The news that answers `ask`, in the way `how` picks for its kind.
    fn news_of(&mut self, ask: large_read::Cmd, how: u8) -> large_read::News {
        match ask {
            large_read::Cmd::Index {
                doc, ticket, path, ..
            } => {
                let answer = match how {
                    1 => Err(Failure::Failed("no file".into())),
                    2 => Err(Failure::Changed),
                    _ => Ok(Box::new(scan_of(&self.disk[&path]))),
                };
                large_read::News::Indexed {
                    doc,
                    ticket,
                    answer,
                    grown: false,
                    more: false,
                }
            }
            large_read::Cmd::Read {
                doc,
                part,
                ticket,
                path,
                read,
                check,
            } => {
                let text = &self.disk[&path];
                let sums = scan_of(text).sums;
                let same = check.stamp.len == text.len() as u64
                    && check
                        .sums
                        .iter()
                        .enumerate()
                        .all(|(n, sum)| sums.get(check.first as usize + n) == Some(sum));
                let bytes =
                    || text.as_bytes()[read.bytes.start as usize..read.bytes.end as usize].to_vec();
                let answer = if how == 1 {
                    Err(Failure::Failed("no read".into()))
                } else if same {
                    Ok(bytes())
                } else {
                    Err(Failure::Changed)
                };
                large_read::News::Read {
                    doc,
                    part,
                    ticket,
                    read,
                    answer,
                    grown: false,
                }
            }
            large_read::Cmd::Save {
                doc,
                ticket,
                path,
                draft,
                ..
            } => {
                let answer = self.save(&path, &draft, how);
                large_read::News::Saved {
                    doc,
                    ticket,
                    path,
                    answer,
                }
            }
            ask @ (large_read::Cmd::Keep { .. } | large_read::Cmd::Forget { .. }) => {
                copied(ask, how)
            }
        }
    }

    /// The save of `draft` over the file: it writes only over the bytes of its base.
    fn save(&mut self, path: &Path, draft: &large_draft::Draft, how: u8) -> Result<Saved, String> {
        let text = self.disk[path].clone();
        let scan = scan_of(&text);
        let sized = Some(Sized {
            len: 1,
            hash: BaseHash::of("x"),
        });
        match how {
            1 => {
                return Ok(Saved::Waits(Waiting {
                    path: path.to_path_buf(),
                    backup: path.with_extension("log~~"),
                    file: sized.clone(),
                    kept: sized,
                }));
            }
            2 => return Err("the disk is full".into()),
            _ => {}
        }
        if draft.base().stamp().len != scan.stamp.len || draft.base().sums() != scan.sums.as_slice()
        {
            return Ok(Saved::Changed);
        }
        let saved = String::from_utf8(
            draft
                .edits()
                .apply(text.as_bytes())
                .expect("the edits are over the file"),
        )
        .unwrap();
        let written = scan_of(&saved);
        self.disk.insert(path.to_path_buf(), saved);
        Ok(Saved::Written(Written {
            len: written.stamp.len,
            block: written.index.block(),
            sums: written.sums,
            copied: false,
            copy_failed: None,
        }))
    }

    /// The exit ends once zendo quits and no write waits; it never waits once no save and no scan
    /// that a save waits for is left to answer (WRITE-7).
    fn check_exit(&mut self) {
        if self.exited || !self.app.quit {
            return;
        }
        let done = cli::writes_done(&self.app);
        let open = self.pending.iter().any(|ask| {
            matches!(
                ask,
                large_read::Cmd::Save { .. } | large_read::Cmd::Index { .. }
            )
        });
        assert!(
            done || open,
            "the exit waits for no request: {:?}",
            self.pending
        );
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
            let named = self.said.iter().any(|(when, said, open)| {
                *open
                    && when >= at
                    && said.contains(name.as_ref())
                    && LOSS.iter().any(|loss| said.contains(loss))
            });
            assert!(
                in_file || named,
                "the keys of {} are lost with no message: {line:?}; said {:?}",
                path.display(),
                self.said
            );
        }
    }

    /// The end: quits, and the answers to each request, until zendo exits: first the answers
    /// `exit`, which can fail, then the true ones.
    fn finish(&mut self, exit: &[(usize, u8)]) {
        let mut exit = exit.iter();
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
                let (at, how) = exit.next().copied().unwrap_or((0, 0));
                self.answer(at, how);
                self.check_exit();
                answers += 1;
            }
        }
        assert!(self.exited, "zendo exits: {:?}", self.said.last());
    }
}

// A6W-190, A6W-191, A6W-200, A6W-201, WRITE-7, WRITE-34: over any events, the exit never waits
// once every write is answered, each key is in its file or named in a message that zendo showed
// while it stayed open, and a second quit after a warning quits. A share of the cases types keys,
// and a share of them reaches a warning of a quit: the cases test what they mean to.
#[test]
fn no_key_is_lost_without_a_word_and_the_exit_never_hangs() {
    let seed = testing::proptest_seed();
    let config = ProptestConfig {
        cases: 400,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(seed),
        ..ProptestConfig::default()
    };
    let mut runner = TestRunner::new(config);
    let (cases, keys, warnings) = (cell::Cell::new(0), cell::Cell::new(0), cell::Cell::new(0));
    let answers = prop::collection::vec((0usize..8, 0u8..3), 0..12);
    let ran = runner.run(
        &(prop::collection::vec(event(), 0..40), answers),
        |(events, exit)| {
            let mut world = World::new();
            for event in &events {
                if world.exited {
                    break;
                }
                world.apply(event);
            }
            world.finish(&exit);
            cases.set(cases.get() + 1);
            keys.set(keys.get() + usize::from(world.keys));
            warnings.set(warnings.get() + usize::from(world.warnings));
            Ok(())
        },
    );
    if let Err(failure) = ran {
        panic!("{failure}");
    }
    let (cases, keys, warnings) = (cases.get(), keys.get(), warnings.get());
    println!("cases {cases}: with keys {keys}, with a warning of a quit {warnings}");
    assert!(
        keys * 2 >= cases && warnings * 4 >= cases,
        "cases {cases}: with keys {keys}, with a warning {warnings}"
    );
}

/// The news of the copy `ask` of the base: it holds the base, meets other bytes, or fails, in the
/// way `how` picks (DOC-37, DOC-40); a removal is told.
fn copied(ask: large_read::Cmd, how: u8) -> large_read::News {
    match ask {
        large_read::Cmd::Keep {
            doc, ticket, key, ..
        } => large_read::News::Kept {
            doc,
            ticket,
            key,
            answer: [Ok(true), Ok(false), Err("disk full".to_string())][usize::from(how % 3)]
                .clone(),
        },
        large_read::Cmd::Forget { doc, .. } => large_read::News::Forgot { doc },
        ask => panic!("no copy: {ask:?}"),
    }
}
