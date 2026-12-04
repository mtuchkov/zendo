//! The renders in the colors of a theme: the rows of the layout, which reads no theme (MODEL-7),
//! styled by the theme.
use super::*;
use crate::core::ui::theme::Theme;
use ratatui::text::{Line, Span};

/// A row of a render in the colors of a theme.
pub type StyledLine = Line<'static>;

impl Inked {
    /// The render in the colors of the theme `t`.
    pub fn themed(self, t: &Theme) -> Rendered {
        Rendered { lines: crate::core::ui::ink::lines(&self.lines, t), rows: self.rows, words: self.words, starts: self.starts, code: self.code }
    }
}

/// Render with a cache: each frame draws the same text again, and a fast scroll draws many frames.
/// The key holds every color of the theme: the float and its theme differ in colors, not in name.
pub fn render(src: &[(String, Mark)], width: usize, t: &Theme, skip_title: bool) -> Rendered {
    cached((src, width, *t, skip_title), || inked(src, width, skip_title).themed(t))
}

/// Write mode: the same look and wrap as read mode, with the start of each row in the source. The
/// line `raw` (the cursor line) shows as source where read mode shows nothing of it, and in a
/// table. The title is not in it: the head of the note shows it.
pub fn render_live(src: &[(String, Mark)], width: usize, t: &Theme, raw: Option<usize>) -> Rendered {
    cached((src, width, *t, raw, "live"), || inked_live(src, width, raw).themed(t))
}

/// The render of a text from the cache, or a new one.
fn cached(key: impl std::hash::Hash, make: impl FnOnce() -> Rendered) -> Rendered {
    use std::hash::Hasher;
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<u64, Rendered>> = Default::default();
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut h);
    let key = h.finish();
    if let Some(r) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return r;
    }
    let r = make();
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= 512 {
            c.clear();
        }
        c.insert(key, r.clone());
    });
    r
}

/// The render of a text with no cache: a test compares it with the render of its blocks.
#[cfg(test)]
pub(super) fn render_text(src: &[(String, Mark)], width: usize, t: &Theme, skip_title: bool, raw_line: Option<usize>, live: bool) -> Rendered {
    split::render_from(src, width, split::Parse::start(skip_title), raw_line, live).0.themed(t)
}

/// A source line as it is, wrapped as the editor wraps it, so the cursor stands on its char.
pub fn raw_rows(text: &str, width: usize, t: &Theme) -> Vec<Line<'static>> {
    crate::core::ui::ink::lines(&raw_inked(text, width), t)
}

/// Write mode: the render of the block `src` from the state of the parse at its start, with its
/// line `raw` as source, and the state at its end; with the start of each row in the block.
pub fn render_block(src: &[(String, Mark)], width: usize, t: &Theme, at: Parse, raw: Option<usize>) -> (Rendered, Parse) {
    let (r, end) = split::render_from(src, width, at, raw, true);
    (r.themed(t), end)
}

/// The render of `src` block by block, each from the state at its start: what `render` gives for
/// the whole document.
pub fn render_blocks(src: &[(String, Mark)], width: usize, t: &Theme, skip_title: bool) -> Rendered {
    inked_blocks(src, width, skip_title).themed(t)
}

/// Word-wrap styled spans to `width` columns.
pub fn wrap(spans: Vec<Span<'static>>, width: usize, first: &str, rest: &str) -> Vec<Line<'static>> {
    let pieces = spans.into_iter().map(|s| (s.content.into_owned(), s.style)).collect();
    let line = |row: Vec<(String, ratatui::style::Style)>| Line::from(row.into_iter().map(|(text, style)| Span::styled(text, style)).collect::<Vec<_>>());
    wrap_with(pieces, width, first, rest).into_iter().map(line).collect()
}

#[cfg(test)]
#[path = "themed_tests.rs"]
mod tests;
