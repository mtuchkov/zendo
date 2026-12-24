//! Rows with no theme: their pieces, their ranges, and the place of a clock (MODEL-7); and their
//! look written out as text, which the tests of the views compare (`looks`, `assert_look`).
use super::{Hue, Ink, Kind, Piece, Place, Row, Tone, piece};

fn code(text: &str, kind: Kind) -> Piece {
    (
        text.to_string(),
        Tone {
            ink: Ink::of(Hue::Fg),
            kind,
        },
    )
}

// MODEL-7: the ranges of a row are in chars, in order and with no gap, and its pieces come back
// as the layout gave them: an empty piece, a wide char and a kind of code too.
#[test]
fn a_row_gives_back_its_pieces() {
    let pieces = vec![
        piece("", Ink::default()),
        piece("漢字 ", Ink::of(Hue::Dim).bold()),
        code("let", Kind::Keyword),
        code(" x", Kind::Plain),
        piece("", Ink::of(Hue::Acc)),
    ];
    let row = Row::of(pieces.clone());
    assert_eq!(row.text, "漢字 let x");
    assert_eq!(
        row.inks.iter().map(|r| (r.0, r.1)).collect::<Vec<_>>(),
        vec![(0, 0), (0, 3), (3, 6), (6, 8), (8, 8)]
    );
    assert_eq!(row.kinds, vec![(3, 6, Kind::Keyword)]);
    assert_eq!(row.pieces(), pieces);
    assert_eq!(row.width(), 10);
}

// MODEL-7: a row of one ink has the ink as its fill, and a piece for each line of its text.
#[test]
fn a_row_of_one_ink_fills_the_row() {
    let row = Row::whole("two\nlines", Ink::of(Hue::Dim).italic());
    assert_eq!(
        (row.text.as_str(), row.fill),
        ("twolines", Ink::of(Hue::Dim).italic())
    );
    assert_eq!(
        row.inks,
        vec![(0, 3, Ink::default()), (3, 8, Ink::default())]
    );
    assert!(Row::whole("", Ink::of(Hue::Fg)).inks.is_empty());
}

// MODEL-7: the time of a clock goes into the place that the row keeps for it, in the piece that
// ends there; the pieces after it move, and a row with no place stays as it is.
#[test]
fn the_time_goes_to_the_place_of_the_clock() {
    let mut row = Row::of(vec![
        piece("read · ", Ink::of(Hue::Dim)),
        piece("!", Ink::of(Hue::Del)),
    ]);
    assert_eq!(row.clone().with_clock("3 s"), row, "no place");
    row.clock = Some(7);
    let timed = row.with_clock("3 s");
    assert_eq!(timed.text, "read · 3 s!");
    assert_eq!(
        timed.inks,
        vec![(0, 10, Ink::of(Hue::Dim)), (10, 11, Ink::of(Hue::Del))]
    );
    assert_eq!(timed.clock, None);
    let empty = Row {
        clock: Some(0),
        ..Row::default()
    }
    .with_clock("3 s");
    assert_eq!(
        (empty.text.as_str(), empty.inks),
        ("3 s", vec![(0, 3, Ink::default())])
    );
}

// MODEL-7 (review W51X-2): the time of a clock in a row of code is a piece of its own with no
// kind, and the code before it and around it keeps its kind.
#[test]
fn the_time_of_a_clock_keeps_the_kind_of_the_code_around_it() {
    let row = |at: usize| {
        Row {
            clock: Some(at),
            ..Row::of(vec![code("let", Kind::Keyword), code(" x", Kind::Plain)])
        }
        .with_clock("ab")
    };
    let time = code("ab", Kind::Plain);
    assert_eq!(
        row(3).pieces(),
        vec![
            code("let", Kind::Keyword),
            time.clone(),
            code(" x", Kind::Plain)
        ],
        "at the end of the piece"
    );
    assert_eq!(
        row(1).pieces(),
        vec![
            code("l", Kind::Keyword),
            time.clone(),
            code("et", Kind::Keyword),
            code(" x", Kind::Plain)
        ],
        "inside the piece"
    );
    assert_eq!(
        row(0).pieces(),
        vec![time, code("let", Kind::Keyword), code(" x", Kind::Plain)],
        "before the piece"
    );
}

// MODEL-7: on the page of the chat, the panel of code and of inline code is the page.
#[test]
fn the_panel_is_the_page_in_the_chat() {
    let row = Row::of(vec![piece(" x ", Ink::of(Hue::Fg).bg(Hue::Panel))])
        .filled(Ink::default().bg(Hue::Panel))
        .on_page();
    assert_eq!(
        (row.fill.bg, row.inks[0].2.bg, row.inks[0].2.fg),
        (Hue::Bg, Hue::Bg, Hue::Fg)
    );
}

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

pub(crate) fn looks(rows: &[Row]) -> String {
    rows.iter().map(look).collect()
}

/// The look against the text of the test, with the first line that differs.
pub(crate) fn assert_look(got: &str, want: &str) {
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
