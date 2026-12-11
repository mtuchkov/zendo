//! A snapshot of the screen as text (EVID-27): the size, the symbols of the cells row by row, the
//! styles as runs of cells, and the cursor of each frame. A file holds one frame or more.

use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use std::fmt::Write as _;
use std::str::FromStr;
use unicode_width::UnicodeWidthStr;

/// One frame: the cells, and the cursor when the backend shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub buffer: Buffer,
    pub cursor: Option<(u16, u16)>,
}

impl Frame {
    /// The frame of a test terminal after a draw.
    pub fn of(terminal: &mut ratatui::Terminal<ratatui::backend::TestBackend>) -> Frame {
        let backend = terminal.backend();
        let cursor = backend.cursor_visible().then(|| backend.cursor_position()).map(|p| (p.x, p.y));
        Frame { buffer: backend.buffer().clone(), cursor }
    }
}

impl Frame {
    /// The symbols of each row, as the snapshot writes them.
    pub fn rows(&self) -> Vec<String> {
        (0..self.buffer.area.height).map(|y| row_text(&self.buffer, y)).collect()
    }

    /// Blank each row that holds `needle`: a row that changes with each build or machine.
    pub fn blank_rows_with(&mut self, needle: &str) {
        let rows: Vec<u16> = (0..self.buffer.area.height).filter(|&y| row_text(&self.buffer, y).contains(needle)).collect();
        assert!(!rows.is_empty(), "no row holds `{needle}`");
        for y in rows {
            (0..self.buffer.area.width).for_each(|x| {
                self.buffer[(x, y)].set_symbol(" ");
            });
        }
    }
}

/// The style of a cell as the snapshot writes it: foreground, background, modifiers, underline.
type Look = (Color, Color, Modifier, Color);

fn look(cell: &Cell) -> Look {
    (cell.fg, cell.bg, cell.modifier, cell.underline_color)
}

const PLAIN: Look = (Color::Reset, Color::Reset, Modifier::empty(), Color::Reset);

/// The text of the frames: what `tests/snapshots/<scenario>.frames` holds.
pub fn text(frames: &[Frame]) -> String {
    let mut out = String::from("zendo snapshot 1\n");
    frames.iter().for_each(|f| frame_text(f, &mut out));
    out
}

fn frame_text(frame: &Frame, out: &mut String) {
    let area = frame.buffer.area;
    let cursor = frame.cursor.map_or("-".to_string(), |(x, y)| format!("{x} {y}"));
    let _ = writeln!(out, "frame {} {} cursor {cursor}", area.width, area.height);
    (0..area.height).for_each(|y| {
        let _ = writeln!(out, "|{}|", row_text(&frame.buffer, y));
    });
    (0..area.height).for_each(|y| runs(&frame.buffer, y, out));
    out.push_str("end\n");
}

/// The symbols of row `y`: a character of two cells hides the cell after it.
fn row_text(buffer: &Buffer, y: u16) -> String {
    let (mut row, mut x) = (String::new(), 0);
    while x < buffer.area.width {
        let symbol = buffer[(x, y)].symbol();
        let width = symbol.width();
        row.push_str(if width == 0 { " " } else { symbol });
        x += u16::try_from(width.max(1)).unwrap_or(1);
    }
    row
}

/// The runs of cells of row `y` with one style that is not the plain one: `s y x0 x1 look`.
fn runs(buffer: &Buffer, y: u16, out: &mut String) {
    let width = buffer.area.width;
    let mut x = 0;
    while x < width {
        let l = look(&buffer[(x, y)]);
        let end = (x..width).take_while(|&e| look(&buffer[(e, y)]) == l).last().unwrap_or(x);
        if l != PLAIN {
            let _ = writeln!(out, "s {y} {x} {end} {}", look_text(l));
        }
        x = end + 1;
    }
}

fn look_text((fg, bg, modifier, under): Look) -> String {
    let mods: Vec<&str> = modifier.iter_names().map(|(name, _)| name).collect();
    let mods = if mods.is_empty() { "-".to_string() } else { mods.join("+") };
    format!("{fg} {bg} {mods} {under}")
}

/// The frames of a snapshot text, as `text` wrote them.
pub fn parse(text: &str) -> Result<Vec<Frame>, String> {
    let mut lines = text.lines();
    (lines.next() == Some("zendo snapshot 1")).then_some(()).ok_or("not a zendo snapshot of version 1")?;
    let mut frames = Vec::new();
    while let Some(head) = lines.next() {
        frames.push(parse_frame(head, &mut lines)?);
    }
    Ok(frames)
}

fn parse_frame<'a>(head: &str, lines: &mut impl Iterator<Item = &'a str>) -> Result<Frame, String> {
    let words: Vec<&str> = head.split(' ').collect();
    let num = |i: usize| words.get(i).and_then(|w| w.parse::<u16>().ok()).ok_or(format!("bad frame line: {head}"));
    (words.first() == Some(&"frame") && words.get(3) == Some(&"cursor")).then_some(()).ok_or(format!("bad frame line: {head}"))?;
    let (width, height) = (num(1)?, num(2)?);
    let cursor = if words.get(4) == Some(&"-") { None } else { Some((num(4)?, num(5)?)) };
    let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
    for y in 0..height {
        let row = lines.next().and_then(|r| r.strip_prefix('|')?.strip_suffix('|')).ok_or(format!("row {y} is missing"))?;
        buffer.set_stringn(0, y, row, usize::from(width), ratatui::style::Style::default());
    }
    for line in lines.by_ref() {
        if line == "end" {
            return Ok(Frame { buffer, cursor });
        }
        style_run(&mut buffer, line)?;
    }
    Err("a frame has no end".to_string())
}

fn style_run(buffer: &mut Buffer, line: &str) -> Result<(), String> {
    let bad = || format!("bad style line: {line}");
    let w: Vec<&str> = line.split(' ').collect();
    let n = |i: usize| w.get(i).and_then(|v| v.parse::<u16>().ok()).ok_or_else(bad);
    let color = |i: usize| w.get(i).and_then(|v| Color::from_str(v).ok()).ok_or_else(bad);
    (w.len() == 8 && w[0] == "s").then_some(()).ok_or_else(bad)?;
    let mods = if w[6] == "-" { Some(Modifier::empty()) } else { w[6].split('+').try_fold(Modifier::empty(), |all, name| Modifier::from_name(name).map(|m| all | m)) };
    let (y, x0, x1, fg, bg, under) = (n(1)?, n(2)?, n(3)?, color(4)?, color(5)?, color(7)?);
    let modifier = mods.ok_or_else(bad)?;
    for x in x0..=x1 {
        let cell = buffer.cell_mut((x, y)).ok_or_else(bad)?;
        (cell.fg, cell.bg, cell.modifier, cell.underline_color) = (fg, bg, modifier, under);
    }
    Ok(())
}
