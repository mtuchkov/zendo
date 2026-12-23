//! The echo of a command at the start of its output, which the result of the command leaves out
//! (TERM-78), also for a block of several lines that zendo sends to the shell.
use super::output::plain;
use std::iter;

/// A row of the plain text that the echo of a command leaves.
#[derive(Clone, Copy)]
enum Row<'a> {
    /// The row that holds the prompt: the first line of a block, or the whole joined form, after a
    /// prompt that can end with any character (`~$`); or the tail of it that a wrapped row keeps.
    Prompted(&'a str),
    /// A later line of the command, alone or after a continuation prompt that ends with a space;
    /// or the tail of a wrapped row.
    Line(&'a str),
    /// A line of the first paint of a pasted block, which bash paints again after the prompt: the
    /// line, or any end of it.
    Painted(&'a str),
    /// A row that the shell clears after its echo (zsh), or the empty row of an empty line.
    Blank,
}

/// The number of lines at the start of `lines`, the plain lines of the raw output `out`, that are
/// the echo of `command`, which went into the shell as `sent`: the block with bracketed paste, its
/// joined form `a && b` without it, or empty for a command of the user. Each form of the echo that
/// a shell writes is tried; a form counts only when all its rows match, so a line of output that
/// only looks like a line of the command stays.
pub fn echo_len((command, sent): (&str, &str), lines: &[String], out: &[u8]) -> usize {
    let block: Vec<&str> = command.trim().lines().map(str::trim).collect();
    // A command line that the user typed holds the prompt.
    let (block, joined) = match block[..] {
        [] | [_] => {
            let short = command.rsplit("$ ").next().unwrap_or(command).trim();
            (vec![short], short)
        }
        // A pasted block has no joined form: the empty form matches no line.
        _ if sent.contains('\n') => (block, ""),
        _ => (block, sent),
    };
    // No form has more rows than the bash form: the rows after it are not read.
    let rows: Vec<&[u8]> = out.split(|b| *b == b'\n').take(2 * block.len()).collect();
    let forms = forms(&block, joined, sent.contains('\n'));
    let len = forms
        .iter()
        .find(|form| matches(form, lines, &rows))
        .map(Vec::len);
    len.unwrap_or_default()
}

/// The forms of the echo of `block`, in the order that they are tried: bash with bracketed paste
/// paints the block, goes up, and paints it again after the prompt, over its last line; a shell
/// with no paint of its own echoes the lines; without bracketed paste the shell gets the joined
/// form; zsh clears each row of its echo of a `pasted` block, or the one row of a joined form.
fn forms<'a>(block: &[&'a str], joined: &'a str, pasted: bool) -> Vec<Vec<Row<'a>>> {
    type Kind<'a> = fn(&'a str) -> Row<'a>;
    let row = |l: &'a str, kind: Kind<'a>| if l.is_empty() { Row::Blank } else { kind(l) };
    let first_paint = block[..block.len() - 1]
        .iter()
        .map(|l| row(l, Row::Painted));
    let rest = || block[1..].iter().map(|l| row(l, Row::Line));
    let lines = || iter::once(row(block[0], Row::Prompted)).chain(rest());
    let mut forms = vec![
        first_paint.chain(lines()).collect(),
        lines().collect(),
        vec![Row::Prompted(joined)],
    ];
    if pasted {
        forms.push(vec![Row::Blank; block.len()]);
    }
    forms.push(vec![Row::Blank]);
    forms
}

/// The first lines of the output are the rows of `form`; `rows` are the raw rows of the lines.
fn matches(form: &[Row], lines: &[String], rows: &[&[u8]]) -> bool {
    let fits = form.len() <= lines.len() && form.len() <= rows.len();
    fits && form
        .iter()
        .zip(lines)
        .zip(rows)
        .all(|((f, l), raw)| f.shows(l, raw))
}

impl Row<'_> {
    fn shows(self, line: &str, raw: &[u8]) -> bool {
        let tail = line.trim();
        let ends = |want: &str| !tail.is_empty() && want.ends_with(tail);
        match self {
            Row::Blank => tail.is_empty(),
            Row::Prompted(want) => after_prompt(line, want) || (wrapped(raw) && ends(want)),
            Row::Line(want) => whole(line, want) || (wrapped(raw) && ends(want)),
            Row::Painted(want) => whole(line, want) || ends(want),
        }
    }
}

/// `line` ends with `want`, after a prompt of any form. Row 0 after `run` is the echo; only a
/// shell that echoes nothing at all can lose a first output line that ends with the command.
fn after_prompt(line: &str, want: &str) -> bool {
    !want.is_empty() && line.trim_end().ends_with(want)
}

/// `line` is `want`, alone or after a prompt that ends with a space.
fn whole(line: &str, want: &str) -> bool {
    let before = line
        .trim_end()
        .strip_suffix(want)
        .filter(|_| !want.is_empty());
    before.is_some_and(|b| b.is_empty() || b.ends_with(char::is_whitespace))
}

/// The first bare carriage return of the raw row comes after text and before more bytes, as
/// readline writes at the wrap of a line wider than the terminal: a space or the first character
/// of the next row, then `\r` (bash 5.2, and bash 3.2 of macOS: the probe of #216). An edge that
/// stays open (recorded in #373): when no echo row comes first, a first row of output with such a
/// return whose text ends the command, as `done` of `printf 'x\r'; echo done`, is taken for the
/// tail of a wrapped echo, and its line goes.
fn wrapped(raw: &[u8]) -> bool {
    let bare = |i: &usize| raw[*i] == b'\r' && raw.get(i + 1).is_some_and(|b| *b != b'\r');
    (1..raw.len())
        .find(bare)
        .is_some_and(|i| !plain(&raw[..i]).trim().is_empty())
}
