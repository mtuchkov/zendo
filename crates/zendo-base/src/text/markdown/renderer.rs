//! The lines of one render: the methods of `Renderer` that lay a logical line out as rows, as
//! front matter, as code, or as prose.
use super::{
    Hue, Ink, Logical, Mark, Piece, Renderer, Row, Tone, bullet, hard_wrap, heading, inline,
    only_tags, pad, piece, task_box, wrap_rows,
};
use crate::text::highlight::Kind;
use crate::text::rejoin::Cont;
use std::iter;
use unicode_width::UnicodeWidthStr;

/// The ink of a diff mark on top of an ink.
fn gutter(ink: Ink, mark: Mark) -> Ink {
    match mark {
        Mark::None => ink,
        Mark::Added => ink.fg(Hue::Add),
        Mark::Removed => ink.fg(Hue::Del).crossed(),
    }
}

impl Renderer {
    pub(super) fn line(&mut self, i: usize, logical: &Logical) {
        let width = self.width;
        let (raw, mark) = (&logical.text, logical.mark);
        let dim = Ink::of(Hue::Dim);
        if logical.verbatim {
            return self.front_line(i, raw, dim);
        }
        let trimmed = raw.trim_start();
        if trimmed.starts_with("```") {
            self.fence = !self.fence;
            let label = trimmed.trim_start_matches('`').trim();
            let label = if !self.fence || label.is_empty() {
                vec![]
            } else {
                vec![piece(format!(" {label}"), dim)]
            };
            self.out
                .push(pad(label, width, Ink::default().bg(Hue::Panel)));
            return;
        }
        if self.fence {
            return self.code_line(i, raw, mark);
        }
        if trimmed.is_empty() {
            if self.skip_blank {
                self.skip_blank = false;
            } else {
                self.out.push(Row::default());
            }
            return;
        }
        self.skip_blank = false;
        // In read mode the meta line shows the tags, so a line of only tags is hidden.
        if self.hide_tags && mark == Mark::None && only_tags(trimmed) {
            self.skip_blank = true;
            return;
        }
        self.prose(raw, mark);
    }

    /// Whether the logical line is the title line of the note: the first line with text after the
    /// front matter, when it is `# `. It shows as a heading (NOTE-52), and its words count none
    /// (LENGTH-4).
    pub(super) fn title_line(&mut self, logical: &Logical) -> bool {
        let text = logical.text.trim_start();
        if !self.title_ahead || logical.verbatim || text.is_empty() {
            return false;
        }
        self.title_ahead = false;
        !self.fence && logical.table.is_none() && text.starts_with("# ")
    }

    /// A line of the front matter: wrapped by its words, with no highlight in the wrap, so that the
    /// rows are the same with the kinds of its highlight and without them (DOC-3). A whole render
    /// puts the kinds of its pieces on the chars of its rows.
    fn front_line(&mut self, i: usize, raw: &str, dim: Ink) {
        let kinds: Option<Vec<Kind>> = self.code.get(&i).map(|p| {
            p.iter()
                .flat_map(|(kind, s)| iter::repeat_n(*kind, s.chars().count()))
                .collect()
        });
        let mut at = 0;
        for (k, row) in wrap_rows(vec![piece(raw.to_string(), dim)], self.width, "", "  ")
            .into_iter()
            .enumerate()
        {
            // The rows after the first start with an indent, which is no char of the line.
            let (lead, n) = if k == 0 {
                (0, row.text.chars().count())
            } else {
                (2, row.text.chars().count().saturating_sub(2))
            };
            let row = match &kinds {
                Some(kinds) => row.with_kinds(
                    &iter::repeat_n(Kind::Plain, lead)
                        .chain(kinds.iter().skip(at).take(n).copied())
                        .collect::<Vec<_>>(),
                ),
                None => row,
            };
            self.front_rows.push((self.out.len(), at));
            at += n;
            self.out.push(row);
        }
    }

    pub(super) fn code_line(&mut self, i: usize, raw: &str, mark: Mark) {
        let width = self.width;
        let ink = gutter(Ink::of(Hue::Fg).bg(Hue::Panel), mark);
        let pieces: Vec<Piece> = match self.code.get(&i).filter(|_| mark == Mark::None) {
            Some(p) => iter::once(piece("  ", ink))
                .chain(
                    p.iter()
                        .map(|(kind, s)| (s.clone(), Tone { ink, kind: *kind })),
                )
                .collect(),
            None => vec![piece(format!("  {raw}"), ink)],
        };
        // The first row starts with the indent of the panel, which is no char of the line. A row
        // after it continues the line where the wrap cut it, at the chars of the row above
        // (PANES-70).
        let (mut at, mut above) = (0usize, None);
        for (k, row) in hard_wrap(pieces, width).into_iter().enumerate() {
            let chars: usize = row.iter().map(|s| s.0.chars().count()).sum();
            self.code_rows.push((self.out.len(), at));
            at += if k == 0 {
                chars.saturating_sub(2)
            } else {
                chars
            };
            let cont = above.map(|above| Cont {
                above,
                lead: 0,
                space: false,
            });
            above = Some(chars);
            self.out.push(Row {
                cont,
                ..pad(row, width, Ink::default().bg(Hue::Panel))
            });
        }
    }

    /// A heading, a list item, a quote or a paragraph.
    fn prose(&mut self, raw: &str, mark: Mark) {
        let width = self.width;
        let trimmed = raw.trim_start();
        let base = gutter(Ink::of(Hue::Fg), mark);
        if let Some((level, text)) = heading(trimmed) {
            let hue = if level == 1 { Hue::Fg } else { Hue::Acc };
            self.out.extend(wrap_rows(
                vec![piece(text, gutter(Ink::of(hue).bold(), mark))],
                width,
                "",
                "",
            ));
            return;
        }
        let indent = raw.len() - trimmed.len();
        let pad_in = " ".repeat(indent.min(8));
        if let Some(rest) = bullet(trimmed) {
            // A task shows its box; a click on it checks the task (TEXT-14).
            let first = format!("{pad_in}{} ", task_box(trimmed).unwrap_or('•'));
            let hang = " ".repeat(first.width());
            let rows = wrap_rows(inline(rest, base), width, &first, &hang);
            self.out
                .extend(rows.into_iter().enumerate().map(|(i, row)| {
                    if i == 0 {
                        row.lead(Ink::of(Hue::Dim))
                    } else {
                        row
                    }
                }));
            return;
        }
        if let Some(rest) = trimmed
            .strip_prefix("> ")
            .or_else(|| trimmed.strip_prefix('>'))
        {
            let pieces = inline(rest, gutter(Ink::of(Hue::Dim), mark));
            self.out.extend(
                wrap_rows(pieces, width, "│ ", "│ ")
                    .into_iter()
                    .map(|row| row.lead(Ink::of(Hue::Line))),
            );
            return;
        }
        self.out
            .extend(wrap_rows(inline(trimmed, base), width, &pad_in, &pad_in));
    }
}
