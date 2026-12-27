//! Rows of text with no theme (MODEL-7): the layout gives each row its text and the ranges of its
//! inks, and the view turns an ink into a style of the theme. A change of the theme changes no row.
use crate::text::highlight::Kind;
pub use crate::text::rejoin::Cont;
use std::mem;
use std::time::Instant;
use unicode_width::UnicodeWidthStr;

/// A color slot of the theme, not a color. `Stripe` is the background of a striped row of a table,
/// which the theme computes (NOTE-34); `AddBg`, `AddEm`, `DelBg` and `DelEm` are the backgrounds of
/// the added and removed lines of the delta and of their changed words (WORK-5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Hue {
    /// No color of its own: what is under it shows.
    #[default]
    None,
    Fg,
    Dim,
    Line,
    Acc,
    Acc2,
    Add,
    Del,
    Bg,
    Panel,
    Sel,
    Stripe,
    AddBg,
    AddEm,
    DelBg,
    DelEm,
}

impl Hue {
    /// On the page of the chat, what stands on the panel takes the color of the page.
    const fn on_page(self) -> Hue {
        match self {
            Hue::Panel => Hue::Bg,
            hue => hue,
        }
    }
}

/// A style with no theme: the slots of its colors, and its modifiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Ink {
    pub fg: Hue,
    pub bg: Hue,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub crossed: bool,
    /// The piece is of the chip with this number in its message: a kind of its range, which no
    /// color tells.
    pub chip: Option<u32>,
}

impl Ink {
    /// Text in the slot `fg`.
    pub const fn of(fg: Hue) -> Ink {
        Ink {
            fg,
            bg: Hue::None,
            bold: false,
            italic: false,
            underline: false,
            crossed: false,
            chip: None,
        }
    }

    pub const fn fg(mut self, hue: Hue) -> Ink {
        self.fg = hue;
        self
    }

    pub const fn bg(mut self, hue: Hue) -> Ink {
        self.bg = hue;
        self
    }

    pub const fn bold(mut self) -> Ink {
        self.bold = true;
        self
    }

    pub const fn italic(mut self) -> Ink {
        self.italic = true;
        self
    }

    pub const fn underlined(mut self) -> Ink {
        self.underline = true;
        self
    }

    pub const fn crossed(mut self) -> Ink {
        self.crossed = true;
        self
    }

    pub const fn chip(mut self, number: u32) -> Ink {
        self.chip = Some(number);
        self
    }

    const fn on_page(mut self) -> Ink {
        (self.fg, self.bg) = (self.fg.on_page(), self.bg.on_page());
        self
    }
}

/// The ink of a piece of text, and its kind when it is code: the theme gives a kind its color over
/// the ink.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tone {
    pub ink: Ink,
    pub kind: Kind,
}

/// A piece of a row while the layout builds it: its text and its tone.
pub type Piece = (String, Tone);

/// A piece of text in an ink.
pub fn piece(text: impl Into<String>, ink: Ink) -> Piece {
    (
        text.into(),
        Tone {
            ink,
            kind: Kind::Plain,
        },
    )
}

/// The cells that pieces take.
pub fn width_of(pieces: &[Piece]) -> usize {
    pieces.iter().map(|p| p.0.width()).sum()
}

/// What a row shows that changes with the time or with the keymap: the layout keeps a place for
/// it, and the draw fills the place at its time and from its keymap (VIEW-8, KEYMAP-11). A row with
/// a place is not wrapped, so what fills the place changes no count of rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// A spinner that turns since the time: the model keeps the start, the draw the phase.
    Spin(Instant),
    /// The whole seconds since the time.
    Secs(Instant),
    /// How long no news came since the time, from a minute on; nothing before.
    Quiet(Instant),
    /// `Quiet` in a short form, for a status line with no room for the long one (ACT-2).
    QuietShort(Instant),
    /// The name of the key of the action in the keymap of the chat pane.
    Key(&'static str),
}

/// A row of a render with no theme.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub text: String,
    /// The ink of the whole row, under the inks of its ranges: the pad of a block, a line of code.
    pub fill: Ink,
    /// The pieces of the row, in order and with no gap: the chars `start..end` and their ink.
    pub inks: Vec<(usize, usize, Ink)>,
    /// The pieces of code that are not plain: the chars `start..end` of a piece and its kind.
    pub kinds: Vec<(usize, usize, Kind)>,
    /// The char where the time of a clock goes: the draw puts it in (`with_clock`).
    pub clock: Option<usize>,
    /// The chars where what changes with the time or the keymap goes, in order: the draw puts it
    /// in (`with_places`).
    pub places: Vec<(usize, Place)>,
    /// How the row continues the row above it, when the word wrap broke a line of the text there:
    /// a copy joins them as the source holds them (PANES-70).
    pub cont: Option<Cont>,
}

impl Row {
    /// The row of `pieces`.
    pub fn of(pieces: Vec<Piece>) -> Row {
        let mut row = Row::default();
        let mut at = 0;
        for (text, tone) in pieces {
            let end = at + text.chars().count();
            row.inks.push((at, end, tone.ink));
            if tone.kind != Kind::Plain && end > at {
                row.kinds.push((at, end, tone.kind));
            }
            row.text.push_str(&text);
            at = end;
        }
        row
    }

    /// A row of one ink: `fill` is the ink of the row, and each line of `text` is a piece of it.
    pub fn whole(text: &str, fill: Ink) -> Row {
        Row::of(text.lines().map(|l| piece(l, Ink::default())).collect()).filled(fill)
    }

    pub fn filled(mut self, fill: Ink) -> Row {
        self.fill = fill;
        self
    }

    /// The pieces of the row, as `of` took them.
    pub fn pieces(&self) -> Vec<Piece> {
        let mut rest = self.text.as_str();
        let mut kinds = self.kinds.iter().peekable();
        let cut = |&(a, b, ink): &(usize, usize, Ink)| {
            let (part, tail) = rest.split_at(
                rest.char_indices()
                    .nth(b - a)
                    .map_or(rest.len(), |(i, _)| i),
            );
            rest = tail;
            let kind = kinds
                .next_if(|k| (k.0, k.1) == (a, b) && a < b)
                .map_or(Kind::Plain, |k| k.2);
            (part.to_string(), Tone { ink, kind })
        };
        self.inks.iter().map(cut).collect()
    }

    /// The row with the kind `kinds[i]` on its char `i`, plain after them: the kinds of its code
    /// from the cache of the view (DOC-3). Its pieces are cut where a kind changes.
    pub fn with_kinds(mut self, kinds: &[Kind]) -> Row {
        let kind = |i: usize| kinds.get(i).copied().unwrap_or_default();
        let (mut inks, mut ranges) = (Vec::with_capacity(self.inks.len()), Vec::new());
        for &(a, b, ink) in &self.inks {
            let cuts = (a + 1..b).filter(|&i| kind(i) != kind(i - 1)).chain([b]);
            let mut from = a;
            for to in cuts {
                inks.push((from, to, ink));
                if kind(from) != Kind::Plain && from < to {
                    ranges.push((from, to, kind(from)));
                }
                from = to;
            }
        }
        (self.inks, self.kinds) = (inks, ranges);
        self
    }

    /// The cells of the row.
    pub fn width(&self) -> usize {
        self.text.width()
    }

    /// The ink of the first piece becomes `ink`: the mark of an item, the bar of a quote.
    pub fn lead(mut self, ink: Ink) -> Row {
        if let Some(first) = self.inks.first_mut() {
            first.2 = ink;
        }
        self
    }

    /// The row with `time` at the place of its clock, in the ink of the piece that ends there. In
    /// a piece of code, the time is a piece of its own with no kind, and the code keeps its kind.
    pub fn with_clock(mut self, time: &str) -> Row {
        let Some(at) = self.clock.take() else {
            return self;
        };
        self.insert(at, time)
    }

    /// The row with what `fill` gives each of its places at the place, in the ink of the piece
    /// that ends there.
    pub fn with_places(mut self, fill: impl Fn(Place) -> String) -> Row {
        let places = mem::take(&mut self.places);
        places
            .into_iter()
            .rev()
            .fold(self, |row, (at, place)| row.insert(at, &fill(place)))
    }

    /// The row with `time` at the char `at`, in the ink of the piece that ends there.
    fn insert(mut self, at: usize, time: &str) -> Row {
        if time.is_empty() {
            return self;
        }
        let n = time.chars().count();
        let byte = self
            .text
            .char_indices()
            .nth(at)
            .map_or(self.text.len(), |(i, _)| i);
        self.text.insert_str(byte, time);
        let Some(k) = self.inks.iter().position(|r| r.0 <= at && at <= r.1) else {
            self.inks.push((at, at + n, Ink::default()));
            return self;
        };
        let (a, b, ink) = self.inks[k];
        self.inks[k + 1..]
            .iter_mut()
            .for_each(|r| (r.0, r.1) = (r.0 + n, r.1 + n));
        if self.kinds.iter().any(|r| r.0 < b && a < r.1) {
            let parts = [(a, at, ink), (at, at + n, ink), (at + n, b + n, ink)];
            self.inks
                .splice(k..=k, parts.into_iter().filter(|p| p.0 < p.1));
            let cut = |r: &(usize, usize, Kind)| match (r.0 >= at, r.1 > at) {
                (true, _) => vec![(r.0 + n, r.1 + n, r.2)],
                (false, true) => vec![(r.0, at, r.2), (at + n, r.1 + n, r.2)],
                (false, false) => vec![*r],
            };
            self.kinds = self.kinds.iter().flat_map(cut).collect();
        } else {
            self.inks[k].1 += n;
        }
        self
    }

    /// The row on the page of the chat: what stands on the panel takes the color of the page.
    pub fn on_page(mut self) -> Row {
        self.fill = self.fill.on_page();
        self.inks.iter_mut().for_each(|r| r.2 = r.2.on_page());
        self
    }
}

#[cfg(test)]
#[path = "ink_tests.rs"]
mod tests;
