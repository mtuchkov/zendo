//! The test renderer (EVID-1 to EVID-12, EVID-15 to EVID-17): the cells of a frame as pixels in
//! the font DejaVu Sans Mono of the crate `dejavu`, with no terminal, display or program.

use super::snapshot::Frame;
use ab_glyph::{Font, FontRef, PxScale, point};
use dejavu::sans_mono;
use ratatui::buffer::Cell;
use ratatui::style::{Color, Modifier};
use unicode_width::UnicodeWidthStr;

/// The size of a cell in pixels: 200 columns are 1,600 px (EVID-12).
pub const CELL_W: u32 = 8;
pub const CELL_H: u32 = 16;
/// The largest frame, in cells (EVID-15).
pub const MAX_COLUMNS: u16 = 200;
pub const MAX_ROWS: u16 = 60;
/// The margin around the frame, in cells (EVID-17).
pub const MARGIN: u32 = 1;

pub type Rgb = [u8; 3];

/// The background and the text of the theme Ink, for the cells with the color `Reset` (EVID-11).
pub const INK_BG: Rgb = [0x16, 0x17, 0x1A];
pub const INK_FG: Rgb = [0xD6, 0xD3, 0xCB];
/// The red of the rectangle around a change (EVID-16).
pub const RED: Rgb = [0xFF, 0x2D, 0x2D];

/// The cells that changed, as a rectangle of cells: columns `x0..=x1`, rows `y0..=y1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x0: u16,
    pub y0: u16,
    pub x1: u16,
    pub y1: u16,
}

/// A picture: rows of pixels, top to bottom.
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Rgb>,
}

impl Picture {
    fn new(width: u32, height: u32) -> Picture {
        Picture {
            width,
            height,
            pixels: vec![INK_BG; (width * height) as usize],
        }
    }

    pub fn at(&self, x: u32, y: u32) -> Rgb {
        self.pixels[(y * self.width + x) as usize]
    }

    fn set(&mut self, x: u32, y: u32, c: Rgb) {
        if x < self.width && y < self.height {
            self.pixels[(y * self.width + x) as usize] = c;
        }
    }

    pub fn fill(&mut self, (x, y, w, h): (u32, u32, u32, u32), c: Rgb) {
        (y..y + h).for_each(|py| (x..x + w).for_each(|px| self.set(px, py, c)));
    }
}

/// The faces of the font: regular, bold, oblique and bold oblique (EVID-10).
struct Faces {
    faces: [FontRef<'static>; 4],
    scale: PxScale,
    baseline: f32,
}

fn faces() -> Faces {
    let load = |bytes: &'static [u8]| {
        FontRef::try_from_slice(bytes).expect("the font of the crate dejavu")
    };
    let faces = [
        load(sans_mono::regular()),
        load(sans_mono::bold()),
        load(sans_mono::oblique()),
        load(sans_mono::bold_oblique()),
    ];
    let f = &faces[0];
    let advance = f.h_advance_unscaled(f.glyph_id('M'));
    let height = f.ascent_unscaled() - f.descent_unscaled();
    let em = f.units_per_em().expect("units per em");
    // The advance fills the width of a cell and the line fills its height, so that the lines of
    // boxes meet from cell to cell, as in a terminal.
    let scale = PxScale {
        x: CELL_W as f32 * em / advance,
        y: CELL_H as f32 * em / height,
    };
    let baseline = f.ascent_unscaled() * CELL_H as f32 / height;
    Faces {
        faces,
        scale,
        baseline,
    }
}

/// The characters of `text` that a face lacks: regular, bold, oblique and bold oblique, in order
/// (EVID-9).
pub fn missing(text: &str, face: usize) -> Vec<char> {
    let f = faces();
    text.chars()
        .filter(|&c| f.faces[face].glyph_id(c).0 == 0)
        .collect()
}

/// The picture of `frame`, with a red rectangle around `mark` (EVID-16, EVID-17); an error for a
/// frame over the limits of EVID-15.
pub fn draw(frame: &Frame, mark: Option<Area>) -> Result<Picture, String> {
    let area = frame.buffer.area;
    if area.width > MAX_COLUMNS || area.height > MAX_ROWS {
        return Err(format!(
            "the frame of {} × {} cells is larger than {MAX_COLUMNS} × {MAX_ROWS} (EVID-15)",
            area.width, area.height
        ));
    }
    let f = faces();
    let (cols, rows) = (
        u32::from(area.width) + 2 * MARGIN,
        u32::from(area.height) + 2 * MARGIN,
    );
    let mut pic = Picture::new(cols * CELL_W, rows * CELL_H);
    for y in 0..area.height {
        let mut x = 0;
        while x < area.width {
            let cell = &frame.buffer[(x, y)];
            let width = cell.symbol().width().max(1) as u16;
            // A terminal paints the cells under a wide character with its background.
            (x..(x + width).min(area.width)).for_each(|cx| background(&mut pic, cell, cx, y));
            symbol(&mut pic, &f, cell, x, y, width);
            x += width;
        }
    }
    if let Some((x, y)) = frame.cursor {
        cursor(&mut pic, x, y);
    }
    // The mark of two frames of other sizes covers the larger one: each picture holds its part.
    if let Some(m) = mark.filter(|m| m.x0 < area.width && m.y0 < area.height) {
        rectangle(
            &mut pic,
            Area {
                x1: m.x1.min(area.width - 1),
                y1: m.y1.min(area.height - 1),
                ..m
            },
        );
    }
    Ok(pic)
}

/// The top left pixel of the cell `(x, y)` of the frame, inside the margin.
fn origin(x: u16, y: u16) -> (u32, u32) {
    (
        (u32::from(x) + MARGIN) * CELL_W,
        (u32::from(y) + MARGIN) * CELL_H,
    )
}

/// The foreground and the background of a cell, after `REVERSED` and `DIM` (EVID-7).
fn colors(cell: &Cell) -> (Rgb, Rgb) {
    let (mut fg, mut bg) = (rgb(cell.fg, INK_FG), rgb(cell.bg, INK_BG));
    if cell.modifier.contains(Modifier::REVERSED) {
        (fg, bg) = (bg, fg);
    }
    if cell.modifier.contains(Modifier::DIM) {
        fg = mix(fg, bg, 0.5);
    }
    (fg, bg)
}

fn background(pic: &mut Picture, cell: &Cell, x: u16, y: u16) {
    let (px, py) = origin(x, y);
    pic.fill((px, py, CELL_W, CELL_H), colors(cell).1);
}

/// The symbol of a cell over `width` cells, its underline and its line through (EVID-7, EVID-8),
/// or a placeholder when the font has no glyph for it (EVID-9).
fn symbol(pic: &mut Picture, f: &Faces, cell: &Cell, x: u16, y: u16, width: u16) {
    let (fg, bg) = colors(cell);
    let (px, py) = origin(x, y);
    let w = u32::from(width) * CELL_W;
    let m = cell.modifier;
    let face = &f.faces
        [usize::from(m.contains(Modifier::BOLD)) + 2 * usize::from(m.contains(Modifier::ITALIC))];
    let chars: Vec<char> = cell
        .symbol()
        .chars()
        .filter(|c| !matches!(c, '\u{FE00}'..='\u{FE0F}' | '\u{200D}'))
        .collect();
    match chars.first() {
        Some(' ') | None => {}
        Some(&c) if chars.len() == 1 && super::boxes::draw(pic, c, (px, py), (fg, bg)) => {}
        Some(_) if chars.iter().any(|&c| face.glyph_id(c).0 == 0) => {
            placeholder(pic, (px, py, w), fg)
        }
        Some(&c) => glyph(pic, face, f, c, (px, py), fg),
    }
    if m.contains(Modifier::UNDERLINED) {
        pic.fill((px, py + CELL_H - 2, w, 1), rgb(cell.underline_color, fg));
    }
    if m.contains(Modifier::CROSSED_OUT) {
        pic.fill((px, py + CELL_H / 2, w, 1), fg);
    }
}

fn glyph(
    pic: &mut Picture,
    face: &FontRef<'static>,
    f: &Faces,
    c: char,
    (px, py): (u32, u32),
    fg: Rgb,
) {
    let g = face
        .glyph_id(c)
        .with_scale_and_position(f.scale, point(px as f32, py as f32 + f.baseline));
    if let Some(outline) = face.outline_glyph(g) {
        let b = outline.px_bounds();
        outline.draw(|gx, gy, coverage| {
            let (x, y) = (
                b.min.x as i64 + i64::from(gx),
                b.min.y as i64 + i64::from(gy),
            );
            if let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y))
                && x < pic.width
                && y < pic.height
                && coverage > 0.0
            {
                pic.set(x, y, mix(fg, pic.at(x, y), shade(coverage)));
            }
        });
    }
}

/// A frame of the width of the symbol, for a symbol that the font lacks (EVID-9).
fn placeholder(pic: &mut Picture, (px, py, w): (u32, u32, u32), fg: Rgb) {
    let (x0, y0, x1, y1) = (px + 1, py + 2, px + w - 2, py + CELL_H - 3);
    pic.fill((x0, y0, x1 - x0 + 1, 1), fg);
    pic.fill((x0, y1, x1 - x0 + 1, 1), fg);
    pic.fill((x0, y0, 1, y1 - y0 + 1), fg);
    pic.fill((x1, y0, 1, y1 - y0 + 1), fg);
}

/// The cursor where the backend shows it: a bar under the cell (EVID-7).
fn cursor(pic: &mut Picture, x: u16, y: u16) {
    let (px, py) = origin(x, y);
    pic.fill((px, py + CELL_H - 3, CELL_W, 2), INK_FG);
}

/// A red line of 2 px on the outer 2 px of the cells around `m`, one cell outside the cells that
/// changed (EVID-16): it may cover the edge pixels of the neighbouring cells, such as an underline,
/// a cursor bar or a line of a box, never a cell that changed. The margin holds it at the edge of
/// the frame (EVID-17).
fn rectangle(pic: &mut Picture, m: Area) {
    let (left, top) = origin(m.x0, m.y0);
    let (right, bottom) = origin(m.x1 + 1, m.y1 + 1);
    let (x0, x1) = (left - CELL_W, right + CELL_W - 2);
    let (y0, y1) = (top - CELL_H, bottom + CELL_H - 2);
    pic.fill((x0, y0, x1 - x0 + 2, 2), RED);
    pic.fill((x0, y1, x1 - x0 + 2, 2), RED);
    pic.fill((x0, y0, 2, y1 - y0 + 2), RED);
    pic.fill((x1, y0, 2, y1 - y0 + 2), RED);
}

/// The cells that differ between two frames of one size, or the whole frame when the sizes differ.
pub fn changed(before: &Frame, after: &Frame) -> Option<Area> {
    let (a, b) = (before.buffer.area, after.buffer.area);
    if a != b {
        let (w, h) = (a.width.max(b.width), a.height.max(b.height));
        return Some(Area {
            x0: 0,
            y0: 0,
            x1: w.saturating_sub(1),
            y1: h.saturating_sub(1),
        });
    }
    let cursor = |f: &Frame| f.cursor;
    let mut cells: Vec<(u16, u16)> = (0..a.height)
        .flat_map(|y| (0..a.width).map(move |x| (x, y)))
        .filter(|&p| before.buffer[p] != after.buffer[p])
        .collect();
    if cursor(before) != cursor(after) {
        cells.extend(before.cursor.into_iter().chain(after.cursor));
    }
    let xs = cells.iter().map(|c| c.0);
    let ys = cells.iter().map(|c| c.1);
    Some(Area {
        x0: xs.clone().min()?,
        x1: xs.max()?,
        y0: ys.clone().min()?,
        y1: ys.max()?,
    })
}

/// The coverage of a pixel in 4 steps: a cell has few colors, so the PNG keeps a palette and
/// stays small (EVID-12).
fn shade(coverage: f32) -> f32 {
    (coverage.min(1.0) * 4.0).round() / 4.0
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |x: u8, y: u8| (f32::from(x) * t + f32::from(y) * (1.0 - t)).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

/// The pixels of a color of a cell; `Reset` takes the color of the theme (EVID-11).
pub fn rgb(c: Color, reset: Rgb) -> Rgb {
    match c {
        Color::Reset => reset,
        Color::Rgb(r, g, b) => [r, g, b],
        Color::Indexed(i) => indexed(i),
        named => indexed(named_index(named)),
    }
}

fn named_index(c: Color) -> u8 {
    let order = [
        Color::Black,
        Color::Red,
        Color::Green,
        Color::Yellow,
        Color::Blue,
        Color::Magenta,
        Color::Cyan,
        Color::Gray,
        Color::DarkGray,
        Color::LightRed,
        Color::LightGreen,
        Color::LightYellow,
        Color::LightBlue,
        Color::LightMagenta,
        Color::LightCyan,
        Color::White,
    ];
    order.iter().position(|&o| o == c).map_or(7, |i| i as u8)
}

/// The colors of xterm: 16 base colors, a cube of 6 × 6 × 6, and 24 grays.
fn indexed(i: u8) -> Rgb {
    const BASE: [Rgb; 16] = [
        [0, 0, 0],
        [205, 0, 0],
        [0, 205, 0],
        [205, 205, 0],
        [0, 0, 238],
        [205, 0, 205],
        [0, 205, 205],
        [229, 229, 229],
        [127, 127, 127],
        [255, 0, 0],
        [0, 255, 0],
        [255, 255, 0],
        [92, 92, 255],
        [255, 0, 255],
        [0, 255, 255],
        [255, 255, 255],
    ];
    let level = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
    match i {
        0..=15 => BASE[usize::from(i)],
        16..=231 => {
            let n = i - 16;
            [level(n / 36), level(n / 6 % 6), level(n % 6)]
        }
        _ => [8 + (i - 232) * 10; 3],
    }
}
