//! A small markdown renderer for notes. It knows the few things notes use:
//! headings, bullets, code fences, quotes, `code`, **bold**, [[links]],
//! #tags and EARS keywords. It wraps text itself, so callers know the height.

mod blocks;
mod change;
mod code;
mod doc_comment;
mod fence;
mod inline;
mod kept;
mod logicals;
mod renderer;
mod spare;
mod split;
use crate::text::editor;
#[cfg(test)]
pub(crate) use split::{rendered, renders};
mod starts;
mod table;
mod table_dash;
mod table_draw;
mod table_find;
mod table_grid;
mod table_line;
pub(crate) use table_line::table_line;
mod themed;
mod wrap;

use blocks::{Logical, bullet, heading, is_rule, join, only_tags, starts_block};
pub use blocks::{TASK_DONE, TASK_OPEN, task_box, toggle_task};
pub use change::lines_read;
pub use code::FILE_FENCE;
use code::{Pieces, code_lines, code_pieces};
pub(crate) use fence::fence_info;
use fence::{Cuts, Fence};
pub use inline::inline;
pub use kept::{Annotation, BlockState, BlockView, Kept, Live, Remade};
pub use split::{Parse, blocks, count_rows, inked_blocks, render_live_blocks};
pub use table::TABLE_STRIPE;
use table::{is_separator, lines_of, table_at};
#[cfg(test)]
pub(crate) use themed::render_chat;
pub use themed::{StyledLine, raw_rows, render, render_block, render_blocks, render_live, wrap};
use wrap::{hard_wrap, pad};
pub use wrap::{wrap_filled, wrap_rows, wrap_with};

use crate::text::highlight::Kind;
use crate::text::ink::{Hue, Ink, Piece, Row, Tone, piece, width_of};
use std::collections::HashMap;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    None,
    Added,
    Removed,
}

/// A render of a text: its rows as lines in the colors of a theme (`StyledLine`), or with no theme
/// (`Inked`).
#[derive(Clone)]
pub struct Rendered<L = StyledLine> {
    pub lines: Vec<L>,
    /// For each source line, the first rendered row.
    pub rows: Vec<usize>,
    /// For each rendered row, its words of prose: front matter, code and borders have none.
    pub words: Vec<usize>,
    /// Write mode: for each rendered row, the source line and char where it starts.
    pub starts: Vec<Option<(usize, usize)>>,
    /// For each rendered row, whether it is code: its spaces and bars are text (NOTE-28).
    pub code: Vec<bool>,
}

/// A render with no theme (MODEL-7): the layout of a text, which each theme styles (`themed`).
pub type Inked = Rendered<Row>;

/// The words of a row: pieces with a letter or a digit.
pub fn count_words(text: &str) -> usize {
    text.split_whitespace()
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count()
}

const EARS: [&str; 6] = ["WHEN", "WHILE", "IF", "THEN", "WHERE", "SHALL"];

/// Read mode of `src` with no theme (MODEL-7): the rows that `render` styles.
pub fn inked(src: &[(String, Mark)], width: usize, skip_title: bool) -> Inked {
    split::render_from(src, width, split::Parse::start(skip_title), None, false).0
}

/// `src` with no theme and no colors of code, as the geometry of a document has none: the rows of
/// a message of the chat or of a recap, with the start of each row of code, whose code the view
/// paints from the cache of the view (DOC-3, ASYNC-4). It has no front matter, whose pieces a
/// highlight makes: a first `---` is a rule.
pub fn inked_light(src: &[(String, Mark)], width: usize) -> Inked {
    split::render_from(
        src,
        width,
        split::Parse {
            front: false,
            ..split::Parse::start(false).light()
        },
        None,
        false,
    )
    .0
}

/// Write mode of `src` with no theme, with the line `raw` as source: the rows that `render_live`
/// styles.
pub fn inked_live(src: &[(String, Mark)], width: usize, raw: Option<usize>) -> Inked {
    split::render_from(src, width, split::Parse::start(true), raw, true).0
}

/// A source line as it is, wrapped as the editor wraps it, so the cursor stands on its char.
pub fn raw_inked(text: &str, width: usize) -> Vec<Row> {
    editor::wrap_line(text, width)
        .into_iter()
        .map(|(a, b)| {
            Row::whole(
                &text.chars().skip(a).take(b - a).collect::<String>(),
                Ink::of(Hue::Fg),
            )
        })
        .collect()
}

/// The state of one render: the lines so far, and whether a code fence is open.
struct Renderer {
    width: usize,
    skip_title: bool,
    out: Vec<Row>,
    fence: bool,
    title_skipped: bool,
    skip_blank: bool,
    code: HashMap<usize, Vec<(Kind, String)>>,
    /// The rows of code so far, each with the char of its line where it starts: a row of code is
    /// a hard wrap of its line.
    code_rows: Vec<(usize, usize)>,
    /// The rows of the front matter so far, each with the char of its line where it starts, by the
    /// count of the chars of the rows before it: a hard break of a long word can start a row with
    /// a space, which is a char of the line (B4C-30).
    front_rows: Vec<(usize, usize)>,
}

pub fn plain(src: &str) -> Vec<(String, Mark)> {
    src.lines().map(|l| (l.to_string(), Mark::None)).collect()
}

/// The first text of a new markdown file (FILES-19, STRUCT-13): `title` in the text of the
/// template of its folder, where the first heading becomes the title, or the title alone.
pub fn new_text(title: &str, template: Option<&str>) -> String {
    let Some(t) = template else {
        return format!("# {title}\n\n");
    };
    match t.lines().position(|l| l.starts_with("# ")) {
        Some(h) => {
            t.lines()
                .enumerate()
                .map(|(i, l)| {
                    if i == h {
                        format!("# {title}")
                    } else {
                        l.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
                + "\n"
        }
        None => format!("# {title}\n\n{t}"),
    }
}

/// Merge old and new text into one list of marked lines.
pub fn diff_lines(old: &str, new: &str) -> Vec<(String, Mark)> {
    use similar::{ChangeTag, TextDiff};
    let diff = TextDiff::from_lines(old, new);
    diff.iter_all_changes()
        .map(|c| {
            let text = c.value().trim_end_matches('\n').to_string();
            let mark = match c.tag() {
                ChangeTag::Equal => Mark::None,
                ChangeTag::Insert => Mark::Added,
                ChangeTag::Delete => Mark::Removed,
            };
            (text, mark)
        })
        .collect()
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
