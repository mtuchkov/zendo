//! The renders in the colors of a theme: the rows of the layout, which reads no theme (MODEL-7),
//! styled by the theme.
use super::{
    Inked, Mark, Parse, Rendered, inked, inked_blocks, inked_live, raw_inked, split, wrap_with,
};
use crate::core::shared::ink;
use crate::core::shared::theme::Theme;
use ratatui::style::Style;
use ratatui::text::{Line, Span};

/// A row of a render in the colors of a theme.
pub type StyledLine = Line<'static>;

impl Inked {
    /// The render in the colors of the theme `t`.
    pub fn themed(self, t: &Theme) -> Rendered {
        Rendered {
            lines: ink::lines(&self.lines, t),
            rows: self.rows,
            words: self.words,
            starts: self.starts,
            code: self.code,
        }
    }
}

/// The render of `src` at `width` in the colors of the theme `t`: the rows of the layout, which
/// reads no theme (MODEL-7), styled.
pub fn render(src: &[(String, Mark)], width: usize, t: &Theme, skip_title: bool) -> Rendered {
    inked(src, width, skip_title).themed(t)
}

/// A message of the chat in the colors of `t` with the highlight of its code, which the view paints
/// on the rows of `inked_light`: for a test.
#[cfg(test)]
pub(crate) fn render_chat(src: &[(String, Mark)], width: usize, t: &Theme) -> Rendered {
    split::render_from(
        src,
        width,
        split::Parse {
            front: false,
            ..split::Parse::start(false)
        },
        None,
        false,
    )
    .0
    .themed(t)
}

/// Write mode: the same look and wrap as read mode, with the start of each row in the source. The
/// line `raw` (the cursor line) shows as source where read mode shows nothing of it, and in a
/// table. The title is not in it: the head of the note shows it.
pub fn render_live(
    src: &[(String, Mark)],
    width: usize,
    t: &Theme,
    raw: Option<usize>,
) -> Rendered {
    inked_live(src, width, raw).themed(t)
}

/// The render of a text with no cache: a test compares it with the render of its blocks.
#[cfg(test)]
pub(super) fn render_text(
    src: &[(String, Mark)],
    width: usize,
    t: &Theme,
    skip_title: bool,
    raw_line: Option<usize>,
    live: bool,
) -> Rendered {
    split::render_from(src, width, split::Parse::start(skip_title), raw_line, live)
        .0
        .themed(t)
}

/// A source line as it is, wrapped as the editor wraps it, so the cursor stands on its char.
pub fn raw_rows(text: &str, width: usize, t: &Theme) -> Vec<Line<'static>> {
    ink::lines(&raw_inked(text, width), t)
}

/// Write mode: the render of the block `src` from the state of the parse at its start, with its
/// line `raw` as source, and the state at its end; with the start of each row in the block.
pub fn render_block(
    src: &[(String, Mark)],
    width: usize,
    t: &Theme,
    at: Parse,
    raw: Option<usize>,
) -> (Rendered, Parse) {
    let (r, end) = split::render_from(src, width, at, raw, true);
    (r.themed(t), end)
}

/// The render of `src` block by block, each from the state at its start: what `render` gives for
/// the whole document.
pub fn render_blocks(
    src: &[(String, Mark)],
    width: usize,
    t: &Theme,
    skip_title: bool,
) -> Rendered {
    inked_blocks(src, width, skip_title).themed(t)
}

/// Word-wrap styled spans to `width` columns.
pub fn wrap(
    spans: Vec<Span<'static>>,
    width: usize,
    first: &str,
    rest: &str,
) -> Vec<Line<'static>> {
    let pieces = spans
        .into_iter()
        .map(|s| (s.content.into_owned(), s.style))
        .collect();
    let line = |row: Vec<(String, Style)>| {
        Line::from(
            row.into_iter()
                .map(|(text, style)| Span::styled(text, style))
                .collect::<Vec<_>>(),
        )
    };
    wrap_with(pieces, width, first, rest)
        .into_iter()
        .map(line)
        .collect()
}

#[cfg(test)]
#[path = "themed_tests.rs"]
mod tests;
