//! The generated data of the acceptance test of the time budget: documents of markdown, a
//! transcript with the shape of the largest real session, and a tree of files. Each is the same in
//! each run: a fixed seed, no clock, no file of the user. The shape of the transcript takes only
//! numbers of that session (the counts and the sizes), no text of it.
use crate::core::shared::agent::{Event, ToolInfo, ToolState};
use std::fs;
use std::iter;
use std::ops::Range;
use std::path::{Path, PathBuf};
use zendo_test_support::test_folder;

/// A generator of numbers with a fixed seed (xorshift64).
pub(super) struct Seeded(u64);

impl Seeded {
    pub(super) fn new(seed: u64) -> Self {
        Seeded(seed.max(1))
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number in [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n.max(1) as u64).unwrap_or(0)
    }

    /// A size of the distribution `quantiles`: points (rank, size), interpolated on a log scale.
    fn sized(&mut self, quantiles: &[(f64, f64)]) -> usize {
        let u = self.unit();
        let pair = quantiles
            .windows(2)
            .find(|pair| u <= pair[1].0)
            .unwrap_or(&quantiles[quantiles.len() - 2..]);
        let ((r0, s0), (r1, s1)) = (pair[0], pair[1]);
        let at = ((u - r0) / (r1 - r0)).clamp(0.0, 1.0);
        (s0.ln() + at * (s1.ln() - s0.ln())).exp() as usize
    }
}

const WORDS: [&str; 24] = [
    "the", "loop", "draws", "a", "frame", "of", "zendo", "with", "budget", "cursor", "screen",
    "page", "file", "note", "agent", "tool", "result", "time", "cycle", "view", "update",
    "message", "terminal", "writer",
];

/// Words of about `size` bytes, with a blank line about each 400 bytes.
fn words(seeded: &mut Seeded, size: usize) -> String {
    let mut text = String::with_capacity(size + 16);
    let mut paragraph = 0;
    while text.len() < size {
        let word = WORDS[seeded.below(WORDS.len())];
        text.push_str(word);
        paragraph += word.len() + 1;
        if paragraph >= 400 {
            text.push_str("\n\n");
            paragraph = 0;
        } else {
            text.push(' ');
        }
    }
    text
}

/// A section of a document: a heading, paragraphs, a list, a table, fenced code, a link, and each
/// tenth section a long line. Its paragraph number ends its first paragraph (` p123`).
fn section(seeded: &mut Seeded, i: usize, out: &mut String) {
    use std::fmt::Write;
    let _ = write!(
        out,
        "## Section {i}\n\n{} [a link](https://example.com/{i}) and `code {i}` p{i}\n\n",
        words(seeded, 300).trim()
    );
    let _ = write!(
        out,
        "- the first item of {i}\n- a second item with **bold** text\n  - a nested item\n\n"
    );
    let _ = write!(
        out,
        "| name | value | note |\n| ---- | ----- | ---- |\n| row {i} | {} | {} |\n\n",
        seeded.below(1000),
        WORDS[seeded.below(WORDS.len())]
    );
    let _ = write!(
        out,
        "```rust\nfn section_{i}() -> u64 {{\n    {}\n}}\n```\n\n",
        seeded.below(100_000)
    );
    if i.is_multiple_of(10) {
        let _ = write!(out, "{}\n\n", words(seeded, 3000).replace('\n', " "));
    }
    let _ = write!(out, "{}\n\n", words(seeded, 200).trim());
}

/// A markdown document of at least `bytes` bytes: `ZFIRST` is its first word and `ZLAST` its last.
pub(super) fn markdown(bytes: usize) -> String {
    let mut seeded = Seeded::new(0x5eed_d0c5);
    let mut out = String::with_capacity(bytes + 8192);
    out.push_str("# ZFIRST\n\n");
    let mut i = 0;
    while out.len() < bytes {
        section(&mut seeded, i, &mut out);
        i += 1;
    }
    out.push_str("ZLAST\n");
    out
}

/// The shape of the largest real session: its counts, and the sizes of its texts and of the results
/// of its tool calls in bytes, as points (rank, size).
pub(super) struct Shape {
    pub(super) users: usize,
    pub(super) answers: usize,
    pub(super) tools: usize,
}

/// The counts of the largest real session.
pub(super) const LARGEST: Shape = Shape {
    users: 3_700,
    answers: 7_000,
    tools: 6_900,
};
/// The texts: median 110, p99 13 KB, the longest 41 KB.
const TEXTS: [(f64, f64); 4] = [(0.0, 12.0), (0.5, 110.0), (0.99, 13_000.0), (1.0, 41_000.0)];
/// The results of the tool calls: median 0.5 KB, p90 3 KB, p99 9 KB, the longest 29 KB.
const RESULTS: [(f64, f64); 5] = [
    (0.0, 40.0),
    (0.5, 500.0),
    (0.9, 3_000.0),
    (0.99, 9_000.0),
    (1.0, 29_000.0),
];

/// The lines of a result of a tool of about `size` bytes.
fn result_lines(seeded: &mut Seeded, size: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut left = size;
    while left > 0 {
        let width = 40 + seeded.below(80);
        let line: String = words(seeded, width).replace('\n', " ");
        left = left.saturating_sub(line.len() + 1);
        lines.push(line);
    }
    lines
}

/// The two events of the tool call `n`: its start, and its end with a result of `size` bytes.
fn tool(seeded: &mut Seeded, key: &str, n: usize, size: usize) -> [Event; 2] {
    let (id, title, kind) = (
        format!("tool-{n}"),
        format!("Read src/module_{}.rs", n % 300),
        ["read", "edit", "search"][n % 3].to_string(),
    );
    let start = Event::Tool {
        key: key.into(),
        id: id.clone(),
        title: title.clone(),
        kind: kind.clone(),
        state: ToolState::Pending,
        info: ToolInfo::default(),
    };
    let info = ToolInfo {
        place: Some(format!("src/module_{}.rs", n % 300)),
        input: Some(format!("{{\"file\": \"src/module_{}.rs\"}}", n % 300)),
        output: result_lines(seeded, size),
        ..ToolInfo::default()
    };
    [
        start,
        Event::Tool {
            key: key.into(),
            id,
            title,
            kind,
            state: ToolState::Done,
            info,
        },
    ]
}

/// The events of a transcript of the shape `shape` in the thread `key`, as the agent sends them:
/// each turn a question of the user, then answers and tool calls in turn, and the end of the
/// turn. The longest text and the longest result are in the middle of the transcript.
pub(super) fn transcript(key: &str, shape: &Shape) -> Vec<Event> {
    let mut seeded = Seeded::new(0x7a5c_41b7);
    let mut events = Vec::with_capacity(shape.users + 2 * shape.answers + 2 * shape.tools);
    events.extend((0..shape.users).flat_map(|turn| turn_events(&mut seeded, key, shape, turn)));
    events
}

/// The events of the turn `turn` of a transcript of the shape `shape`: the question of the user;
/// then the answers and the tool calls that fall into the turn, an answer and a call in turn
/// while both last; and the end of the turn.
fn turn_events(seeded: &mut Seeded, key: &str, shape: &Shape, turn: usize) -> Vec<Event> {
    let share = |count: usize, turn: usize| turn * count / shape.users;
    let answers = share(shape.answers, turn)..share(shape.answers, turn + 1);
    let calls = share(shape.tools, turn)..share(shape.tools, turn + 1);
    let longest = answers.len().max(calls.len());
    let padded = |range: Range<usize>| range.map(Some).chain(iter::repeat(None)).take(longest);
    let size = seeded.sized(&TEXTS);
    let mut events = vec![Event::UserText {
        key: key.into(),
        text: words(seeded, size),
    }];
    for (answer, call) in padded(answers).zip(padded(calls)) {
        events.extend(answer.map(|n| answer_event(seeded, key, n, shape.answers / 2)));
        events.extend(
            call.into_iter()
                .flat_map(|n| call_events(seeded, key, n, shape.tools / 2)),
        );
    }
    events.push(Event::TurnEnd {
        key: key.into(),
        stop: "end_turn".into(),
    });
    events
}

/// The answer `n` of the agent: 41,000 bytes for the longest, `longest`.
fn answer_event(seeded: &mut Seeded, key: &str, n: usize, longest: usize) -> Event {
    let size = if n == longest {
        41_000
    } else {
        seeded.sized(&TEXTS)
    };
    Event::Text {
        key: key.into(),
        text: words(seeded, size),
    }
}

/// The two events of the tool call `n`: a result of 29,000 bytes for the longest, `longest`.
fn call_events(seeded: &mut Seeded, key: &str, n: usize, longest: usize) -> [Event; 2] {
    let size = if n == longest {
        29_000
    } else {
        seeded.sized(&RESULTS)
    };
    tool(seeded, key, n, size)
}

/// A tree of `folders` folders of 10 subfolders each, with 10 files in each subfolder, in the folder
/// `docs` of `root`: half of them markdown.
pub(super) fn tree(root: &Path, folders: usize) {
    let files = (0..folders)
        .flat_map(|folder| (0..10).map(move |sub| (folder, sub)))
        .flat_map(|(folder, sub)| (0..10).map(move |file| (folder, sub, file)));
    for (folder, sub, file) in files {
        let dir = root.join(format!("docs/area_{folder:02}/part_{sub}"));
        fs::create_dir_all(&dir).unwrap();
        let kind = if file % 2 == 0 { "md" } else { "rs" };
        fs::write(
            dir.join(format!("file_{file}.{kind}")),
            format!("# {folder} {sub} {file}\n"),
        )
        .unwrap();
    }
}

/// The hash FNV-1a of 64 bits of `bytes`, on from `hash`.
fn fnv(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The start of the hash FNV-1a of 64 bits.
const FNV: u64 = 0xcbf2_9ce4_8422_2325;

/// The number of the events of a transcript, and the hash of their text.
fn events_hash(events: &[Event]) -> (usize, u64) {
    let hash = events
        .iter()
        .fold(FNV, |h, event| fnv(h, format!("{event:?}").as_bytes()));
    (events.len(), hash)
}

/// The paths of the files of `dir` and of its folders, in their order.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .flat_map(|p| if p.is_dir() { files(&p) } else { vec![p] })
        .collect();
    found.sort();
    found
}

/// The number of the files of the tree in `root`, and the hash of their paths and their text.
fn tree_hash(root: &Path) -> (usize, u64) {
    let found = files(root);
    let hash = found.iter().fold(FNV, |h, path| {
        let rel = path.strip_prefix(root).unwrap().to_string_lossy();
        fnv(fnv(h, rel.as_bytes()), &fs::read(path).unwrap())
    });
    (found.len(), hash)
}

// BUDGET-1 (#369): the generated data of the acceptance tests stay byte for byte the same, so
// that the references of the steps, measured on these data, stay valid.
#[test]
fn the_generated_data_stay_the_same() {
    let small = Shape {
        users: 20,
        answers: 40,
        tools: 40,
    };
    assert_eq!(
        events_hash(&transcript("thread", &LARGEST)),
        (28200, 14670634783500116959),
        "the transcript of LARGEST"
    );
    assert_eq!(
        events_hash(&transcript("thread", &small)),
        (160, 9031190947697714016),
        "the transcript of more events"
    );
    let root = test_folder::temp("zendo-perf-data-tree");
    let _ = fs::remove_dir_all(&root);
    tree(&root, 50);
    assert_eq!(
        tree_hash(&root),
        (5000, 15395555644410857389),
        "the tree of 5,000 files"
    );
    let _ = fs::remove_dir_all(&root);
    let text = markdown(1 << 20);
    assert_eq!(
        (text.len(), fnv(FNV, text.as_bytes())),
        (1051751, 4876086721772244452),
        "the document"
    );
}
