//! The text of a chip: its marks in a text, and its label (CLAUDE-20, CLAUDE-41, CLAUDE-61 to
//! CLAUDE-64). The chat input makes the chips, and the transcript lays the messages that hold them.
use super::{CHAT_MARK, Chip};
use std::iter;
use std::path::Path;

pub const OPEN: char = '⟦';

pub const CLOSE: char = '⟧';

/// The first 15 chars of a text, each run of white space as one space, and `…` when the text goes
/// on (CLAUDE-20, CLAUDE-87).
pub fn text_head(text: &str) -> String {
    let flat = unescape(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let head: String = flat.chars().take(15).collect();
    if flat.chars().count() > 15 {
        format!("{head}…")
    } else {
        head
    }
}

/// A text chip says the first 15 chars of the text and, always, the number of its lines (CLAUDE-20, CLAUDE-41).
pub fn text_label(text: &str) -> String {
    let head = text_head(text);
    match text.trim().lines().count().max(1) {
        1 => format!("{head} · 1 line"),
        n => format!("{head} · {n} lines"),
    }
}

/// A chip that brings an instruction says the instruction and then what it acts on, as
/// `use this template: ates/spec.md` or `write here :12:5` (CLAUDE-87).
pub fn task_label(instruction: &str, what: &str) -> String {
    clean_label(&format!("{instruction} {what}"))
}

/// A label as a chip can hold it: a mark in it is a bracket, and it ends in no `\` and no space,
/// as a `\` before the close mark would escape it (CLAUDE-61, CLAUDE-87).
pub fn clean_label(base: &str) -> String {
    base.replace(OPEN, "[")
        .replace(CLOSE, "]")
        .trim()
        .trim_end_matches(|c: char| c == '\\' || c.is_whitespace())
        .to_string()
}

/// A file chip says the last 4 chars of its folder and the first 10 chars of its name: `ates/specificat`.
pub fn file_label(path: &Path) -> String {
    let name: String = path
        .file_name()
        .map(|n| n.to_string_lossy().chars().take(10).collect())
        .unwrap_or_default();
    let dir = path
        .parent()
        .and_then(|p| p.file_name())
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_default();
    if dir.is_empty() {
        return name;
    }
    let tail: String = dir
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("{tail}/{name}")
}

/// The chip spans of a text: `(start, end)` in chars, end after the close mark. A mark after an
/// odd run of `\\` is text (CLAUDE-61).
pub fn chip_ranges(line: &str) -> Vec<(usize, usize)> {
    let chars: Vec<char> = line.chars().collect();
    let real = |i: &usize| chars[..*i].iter().rev().take_while(|c| **c == '\\').count() % 2 == 0;
    let close_after = |i: usize| {
        (i + 1..chars.len())
            .filter(real)
            .find(|j| chars[*j] == CLOSE)
            .map(|j| (i, j + 1))
    };
    let mut from = 0;
    iter::from_fn(|| {
        let r = (from..chars.len())
            .filter(real)
            .filter(|i| chars[*i] == OPEN)
            .find_map(close_after)?;
        from = r.1;
        Some(r)
    })
    .collect()
}

/// The text of a chip as it was before `escape`.
pub fn unescape(text: &str) -> String {
    let (mut out, run) = text.chars().fold((String::new(), 0), |(mut out, run), c| {
        if c == '\\' {
            return (out, run + 1);
        }
        out.extend(iter::repeat_n(
            '\\',
            if c == OPEN || c == CLOSE {
                run / 2
            } else {
                run
            },
        ));
        out.push(c);
        (out, 0)
    });
    out.extend(iter::repeat_n('\\', run / 2));
    out
}

/// In a question that the transcript keeps, the label of a chip comes before its text and this
/// char, so the transcript shows the label of the chat input (CLAUDE-62). It does not go to the
/// agent.
pub const LABEL_END: char = '\u{2063}';

/// The label of a chip from the text in its marks: the label that the transcript keeps, else
/// (CLAUDE-64) a file for `@path`, the quoted lines with `↩` for text from the chat, or the first
/// 15 chars.
pub fn label_of(content: &str) -> String {
    if let Some((label, _)) = content.split_once(LABEL_END) {
        return label.to_string();
    }
    let text = unescape(content);
    if let Some(p) = text.strip_prefix('@').filter(|p| !p.contains('\n')) {
        return file_label(Path::new(p));
    }
    let quoted: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("> ").or((l == ">").then_some("")))
        .collect();
    if quoted.is_empty() {
        let head: String = text.chars().take(15).collect();
        return if text.chars().count() > 15 {
            format!("{head}…")
        } else {
            head
        };
    }
    let label = text_label(&quoted.join("\n"));
    if text.starts_with("Text from this chat") {
        format!("{CHAT_MARK} {label}")
    } else {
        label
    }
}

/// A paste longer than this, in chars, is a chip even on one line (CLAUDE-42).
pub const PASTE_CHIP_CHARS: usize = 200;

/// A paste of more than one line, or of a long line, goes into the chat input as a chip (CLAUDE-42).
pub fn paste_is_chip(text: &str) -> bool {
    let t = text.trim();
    t.lines().count() > 1 || t.chars().count() > PASTE_CHIP_CHARS
}

/// Escape the marks of a text that goes into a chip: a mark gets a `\\`, and a run of `\\` right
/// before a mark or at the end doubles (CLAUDE-61).
pub fn escape(text: &str) -> String {
    escape_with(text, true)
}

/// The same for a text that goes into the chat input: a run at the end stays.
pub fn escape_marks(text: &str) -> String {
    escape_with(text, false)
}

fn escape_with(text: &str, end: bool) -> String {
    let (mut out, run) = text.chars().fold((String::new(), 0), |(mut out, run), c| {
        if c == '\\' {
            return (out, run + 1);
        }
        let n = if c == OPEN || c == CLOSE {
            2 * run + 1
        } else {
            run
        };
        out.extend(iter::repeat_n('\\', n));
        out.push(c);
        (out, 0)
    });
    out.extend(iter::repeat_n('\\', if end { 2 * run } else { run }));
    out
}

/// The text of a chip without the label that the transcript keeps before it.
pub fn body_of(content: &str) -> &str {
    content.split_once(LABEL_END).map_or(content, |(_, b)| b)
}

/// A chip whose text is only a short label: zendo does not know what it brought (CLAUDE-65).
pub fn unknown(content: &str) -> bool {
    !content.contains(LABEL_END)
        && !content.contains('\n')
        && !content.starts_with('@')
        && content.chars().count() <= 15
}

/// A chip as the transcript keeps it: its label, then its text, or `@` and its file (CLAUDE-62).
/// The chat input puts it into the text of a question, and the root into a question that goes back
/// to an input.
pub fn shown_chip(c: &Chip) -> String {
    let label = c.label.trim_matches([OPEN, CLOSE]);
    match (&c.context, &c.attach) {
        (Some(ctx), _) => format!("{OPEN}{label}{LABEL_END}{ctx}{CLOSE}"),
        (None, Some(a)) => format!(
            "{OPEN}{label}{LABEL_END}@{}{CLOSE}",
            escape(&a.path().display().to_string())
        ),
        (None, None) => c.label.clone(),
    }
}

/// The text with each chip as `chip` makes it; the chip of a range is the one with its label.
pub fn inline(text: &str, chips: &[Chip], chip: impl Fn(&Chip) -> String) -> String {
    let chars: Vec<char> = text.chars().collect();
    let (mut out, at) =
        chip_ranges(text)
            .into_iter()
            .fold((String::new(), 0), |(mut out, at), (a, b)| {
                let label: String = chars[a..b].iter().collect();
                out.extend(&chars[at..a]);
                out.push_str(&chips.iter().find(|c| c.label == label).map_or(label, &chip));
                (out, b)
            });
    out.extend(&chars[at..]);
    out
}
