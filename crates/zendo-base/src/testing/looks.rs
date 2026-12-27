//! The look of rows with no theme written out as text, which the tests of the views compare: the
//! text with its places, the fill, and the runs of one ink and one kind (MODEL-7).
use crate::text::highlight::Kind;
use crate::text::ink::{Hue, Ink, Place, Row};

/// An ink as words: the slot of the text, the slot of its background, its flags.
fn ink(i: Ink) -> String {
    let mut out = format!("{:?}", i.fg);
    if i.bg != Hue::None {
        out.push_str(&format!(" on {:?}", i.bg));
    }
    let flags = [
        (i.bold, " bold"),
        (i.italic, " italic"),
        (i.underline, " underline"),
        (i.crossed, " crossed"),
    ];
    flags.iter().filter(|f| f.0).for_each(|f| out.push_str(f.1));
    out.extend(i.chip.map(|k| format!(" chip {k}")));
    out
}

/// The look of a row: its text with `{clock}` at the place of the time, its fill, and the runs of
/// chars of one ink and one kind, if it has chars.
fn look(row: &Row) -> String {
    let chars: Vec<char> = row.text.chars().collect();
    let of = |at: usize| {
        (
            row.inks
                .iter()
                .find(|r| r.0 <= at && at < r.1)
                .map_or(Ink::default(), |r| r.2),
            row.kinds
                .iter()
                .find(|r| r.0 <= at && at < r.1)
                .map_or(Kind::Plain, |r| r.2),
        )
    };
    let mut runs: Vec<(usize, usize, (Ink, Kind))> = Vec::new();
    for at in 0..chars.len() {
        match runs.last_mut() {
            Some(run) if run.2 == of(at) => run.1 = at + 1,
            _ => runs.push((at, at + 1, of(at))),
        }
    }
    let mut text = row.text.clone();
    let name = |place: &Place| match place {
        Place::Spin(_) => "{spin}".to_string(),
        Place::Secs(_) => "{secs}".to_string(),
        Place::Quiet(_) => "{quiet}".to_string(),
        Place::QuietShort(_) => "{quiet short}".to_string(),
        Place::Key(action) => format!("{{key {action}}}"),
    };
    let marks = row
        .clock
        .map(|at| (at, "{clock}".to_string()))
        .into_iter()
        .chain(row.places.iter().map(|(at, place)| (*at, name(place))));
    for (at, mark) in marks.collect::<Vec<_>>().into_iter().rev() {
        text.insert_str(chars[..at].iter().map(|c| c.len_utf8()).sum(), &mark);
    }
    let fill = if row.fill == Ink::default() {
        String::new()
    } else {
        format!(" fill {}", ink(row.fill))
    };
    let kind = |k: Kind| {
        if k == Kind::Plain {
            String::new()
        } else {
            format!(" {k:?}")
        }
    };
    let runs: Vec<String> = runs
        .iter()
        .map(|(a, b, (i, k))| format!("{a}..{b} {}{}", ink(*i), kind(*k)))
        .collect();
    let runs = if runs.is_empty() {
        String::new()
    } else {
        format!("    {}\n", runs.join("; "))
    };
    format!("|{text}|{fill}\n{runs}")
}

pub fn looks(rows: &[Row]) -> String {
    rows.iter().map(look).collect()
}

/// The look against the text of the test, with the first line that differs.
pub fn assert_look(got: &str, want: &str) {
    let first = got
        .lines()
        .zip(want.lines())
        .position(|(g, w)| g != w)
        .map(|i| (i + 1, got.lines().nth(i), want.lines().nth(i)));
    assert!(
        got == want,
        "the look changed at {first:?}; the look now:\n{got}"
    );
}
