//! The text of a chip: its marks in a text, and its label (CLAUDE-20, CLAUDE-41, CLAUDE-61 to
//! CLAUDE-64). The chat input makes the chips, and the transcript lays the messages that hold them.
use super::CHAT_MARK;
use std::iter;
use std::path::Path;

pub const OPEN: char = '⟦';

pub const CLOSE: char = '⟧';

/// A text chip says the first 15 chars of the text and, always, the number of its lines (CLAUDE-20, CLAUDE-41).
pub fn text_label(text: &str) -> String {
    let flat = unescape(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let head: String = flat.chars().take(15).collect();
    let head = if flat.chars().count() > 15 {
        format!("{head}…")
    } else {
        head
    };
    match text.trim().lines().count().max(1) {
        1 => format!("{head} · 1 line"),
        n => format!("{head} · {n} lines"),
    }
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
