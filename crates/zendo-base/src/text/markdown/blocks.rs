//! Source lines joined into logical lines, and the kind of each block line.
use super::Mark;

/// One logical line: source lines that markdown reads as one paragraph or list item.
pub(super) struct Logical {
    pub(super) text: String,
    pub(super) mark: Mark,
    /// Source lines in it.
    pub(super) n: usize,
    /// Front matter: shown as it is, dim.
    pub(super) verbatim: bool,
    /// A line of a table, a logical line of its own (NOTE-47): its first line has the count of its
    /// lines, the others 0.
    pub(super) table: Option<usize>,
}

pub(super) fn is_rule(t: &str) -> bool {
    // It stops at the first char that is no rule: a joined paragraph is long (BUDGET-1).
    let mut chars = t.chars().filter(|c| !c.is_whitespace());
    let Some(first) = chars.next().filter(|c| matches!(c, '-' | '*' | '_')) else {
        return false;
    };
    let mut n = 1;
    chars.all(|c| {
        n += 1;
        c == first
    }) && n >= 3
}

/// A line that starts a block of its own and never continues the line before it.
pub(super) fn starts_block(t: &str) -> bool {
    t.is_empty()
        || heading(t).is_some()
        || bullet(t).is_some()
        || t.starts_with('>')
        || t.starts_with("```")
        || t.starts_with('|')
        || t.starts_with('<')
        || is_rule(t)
}

/// Join hard-wrapped lines: markdown reads them as one paragraph, so the reader rewraps them
/// to the width of the pane. Code, tables, headings, front matter and hard breaks stay.
/// `at_start`: the lines are the start of the document, where `---` opens the front matter; in a
/// block further down it is a rule. `in_fence`: the lines start in a code fence.
pub(super) fn join(src: &[(String, Mark)], at_start: bool, in_fence: bool) -> Vec<Logical> {
    let mut out: Vec<Logical> = Vec::new();
    let mut fence = in_fence;
    let mut front = at_start && src.first().is_some_and(|l| l.0.trim() == "---");
    // The lines of a table that are still to come: each is a logical line of its own.
    let mut held = 0;
    let mut finder = super::table_find::Finder::default();
    for (i, (raw, mark)) in src.iter().enumerate() {
        let t = raw.trim_start();
        let new = |verbatim| Logical {
            text: raw.clone(),
            mark: *mark,
            n: 1,
            verbatim,
            table: None,
        };
        if front {
            out.push(new(true));
            if i > 0 && t.trim() == "---" {
                front = false;
            }
            continue;
        }
        let table = (held == 0)
            .then(|| finder.find(src, i, fence))
            .flatten()
            .map(|m| m.parts.len());
        if held > 0 || table.is_some() {
            held = table.unwrap_or(held) - 1;
            out.push(Logical {
                table: Some(table.unwrap_or(0)),
                ..new(false)
            });
            continue;
        }
        if t.starts_with("```") {
            fence = !fence;
            out.push(new(false));
            continue;
        }
        if fence {
            out.push(new(false));
            continue;
        }
        match out.last_mut().filter(|l| continues(l, t, *mark)) {
            Some(l) => put_onto(l, t),
            None => out.push(new(false)),
        }
    }
    out
}

/// Whether the line `t` with the mark `mark` continues the logical line `l` before it.
fn continues(l: &Logical, t: &str, mark: Mark) -> bool {
    let lt = l.text.trim_start();
    let open = !lt.is_empty()
        && !l.verbatim
        && l.table.is_none()
        && l.mark == mark
        && heading(lt).is_none()
        && !lt.starts_with("```")
        && !lt.starts_with('|')
        && !lt.starts_with('<')
        && !is_rule(lt);
    let hard_break = l.text.ends_with("  ") || l.text.ends_with('\\');
    let quote = lt.starts_with('>');
    // A quote line with no text parts the paragraphs of the quote (TEXT-12).
    let bare = |s: &str| s.trim_start_matches(['>', ' ', '\t']).is_empty();
    open && !hard_break
        && if quote {
            t.starts_with('>') && !bare(lt) && !bare(t)
        } else {
            !starts_block(t)
        }
}

/// The line `t` onto the end of the logical line `l`: the paragraph grows in place, with no copy.
fn put_onto(l: &mut Logical, t: &str) {
    let more = if t.starts_with('>') {
        t.trim_start_matches('>').trim()
    } else {
        t.trim()
    };
    l.text.truncate(l.text.trim_end().len());
    l.text.push(' ');
    l.text.push_str(more);
    l.n += 1;
}

pub(super) fn only_tags(s: &str) -> bool {
    s.split_whitespace()
        .all(|w| w.len() > 1 && w.starts_with('#') && !w.starts_with("##"))
}

pub(super) fn heading(s: &str) -> Option<(usize, &str)> {
    let level = s.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&level) && s[level..].starts_with(' ') {
        Some((level, s[level..].trim()))
    } else {
        None
    }
}

/// The box of a task item: open or done; `None` for a line that is no task.
pub fn task_box(s: &str) -> Option<char> {
    let s = s.trim_start();
    let rest = ["- ", "* ", "+ "]
        .into_iter()
        .find_map(|p| s.strip_prefix(p))?;
    match rest.get(..4)? {
        "[ ] " => Some(TASK_OPEN),
        "[x] " | "[X] " => Some(TASK_DONE),
        _ => None,
    }
}

/// The line with its task checked, or open again; `None` for a line that is no task (TEXT-14).
pub fn toggle_task(line: &str) -> Option<String> {
    let at = line.len() - line.trim_start().len() + 2;
    let next = if task_box(line)? == TASK_OPEN {
        "[x]"
    } else {
        "[ ]"
    };
    Some(format!("{}{next}{}", &line[..at], &line[at + 3..]))
}

/// The box of an open task and of a done task on the screen.
pub const TASK_OPEN: char = '☐';
pub const TASK_DONE: char = '☑';

pub(super) fn bullet(s: &str) -> Option<&str> {
    for p in [
        "- [ ] ", "- [x] ", "- [X] ", "* [ ] ", "* [x] ", "+ [ ] ", "+ [x] ", "- ", "* ", "+ ",
    ] {
        if let Some(r) = s.strip_prefix(p) {
            return Some(r);
        }
    }
    number(s).map(|n| &s[n.len() + 1..])
}

/// The number of a numbered item with its `.` or `)`: `7.` of `7. seven`.
pub(super) fn number(s: &str) -> Option<&str> {
    let digits = s.chars().take_while(|c| c.is_ascii_digit()).count();
    let rest = &s[digits..];
    (digits > 0 && (rest.starts_with(". ") || rest.starts_with(") "))).then(|| &s[..digits + 1])
}
