//! The generated data of the acceptance test of the time budget: documents of markdown, a
//! transcript with the shape of the largest real session, and a tree of files. Each is the same in
//! each run: a fixed seed, no clock, no file of the user. The shape of the transcript takes only
//! numbers of that session (the counts and the sizes), no text of it.
use crate::core::shared::agent::{Event, ToolInfo, ToolState};
use std::fs;
use std::path::Path;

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
    let (mut answer, mut call) = (0, 0);
    let mut events = Vec::with_capacity(shape.users + 2 * shape.answers + 2 * shape.tools);
    for turn in 0..shape.users {
        let text = |seeded: &mut Seeded, n: usize, longest: usize| {
            if n == longest {
                41_000
            } else {
                seeded.sized(&TEXTS)
            }
        };
        let size = text(&mut seeded, turn, usize::MAX);
        events.push(Event::UserText {
            key: key.into(),
            text: words(&mut seeded, size),
        });
        // The answers and the calls of this turn: as many as fall into it.
        let (answers_end, calls_end) = (
            (turn + 1) * shape.answers / shape.users,
            (turn + 1) * shape.tools / shape.users,
        );
        while answer < answers_end || call < calls_end {
            if answer < answers_end {
                let size = text(&mut seeded, answer, shape.answers / 2);
                events.push(Event::Text {
                    key: key.into(),
                    text: words(&mut seeded, size),
                });
                answer += 1;
            }
            if call < calls_end {
                let size = if call == shape.tools / 2 {
                    29_000
                } else {
                    seeded.sized(&RESULTS)
                };
                events.extend(tool(&mut seeded, key, call, size));
                call += 1;
            }
        }
        events.push(Event::TurnEnd {
            key: key.into(),
            stop: "end_turn".into(),
        });
    }
    events
}

/// A tree of `folders` folders of 10 subfolders each, with 10 files in each subfolder, in the folder
/// `docs` of `root`: half of them markdown.
pub(super) fn tree(root: &Path, folders: usize) {
    for folder in 0..folders {
        for sub in 0..10 {
            let dir = root.join(format!("docs/area_{folder:02}/part_{sub}"));
            fs::create_dir_all(&dir).unwrap();
            for file in 0..10 {
                let name = if file % 2 == 0 {
                    format!("file_{file}.md")
                } else {
                    format!("file_{file}.rs")
                };
                fs::write(dir.join(name), format!("# {folder} {sub} {file}\n")).unwrap();
            }
        }
    }
}
