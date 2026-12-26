//! The lines of boxes and the blocks, drawn as a terminal draws them: they meet from cell to cell,
//! which the glyphs of the font do not (EVID-7).

use super::render::{CELL_H, CELL_W, Picture, Rgb};

/// The characters of one weight of line, and the shape of each: its arms up, down, left, right.
const LIGHT: &str = "─│┌┐└┘├┤┬┴┼╴╵╶╷";
const HEAVY: &str = "━┃┏┓┗┛┣┫┳┻╋";
const DOUBLE: &str = "═║╔╗╚╝╠╣╦╩╬";
const ROUND: &str = "╭╮╰╯";
const SHAPES: [&str; 15] = [
    "0011", "1100", "0101", "0110", "1001", "1010", "1101", "1110", "0111", "1011", "1111", "0010",
    "1000", "0001", "0100",
];

/// The arms of a line of a box: up, down, left and right; 0 none, 1 light, 2 heavy, 3 double.
fn arms(c: char) -> Option<[u8; 4]> {
    let (weight, i) = [LIGHT, HEAVY, DOUBLE, ROUND]
        .iter()
        .enumerate()
        .find_map(|(w, chars)| Some((w, chars.chars().position(|x| x == c)?)))?;
    let (weight, shape) = if weight == 3 {
        (1, SHAPES[i + 2])
    } else {
        (weight as u8 + 1, SHAPES[i])
    };
    let mut out = [0; 4];
    shape
        .bytes()
        .enumerate()
        .for_each(|(k, b)| out[k] = if b == b'1' { weight } else { 0 });
    Some(out)
}

/// Draw `c` into the cell at `(px, py)` when it is a line of a box or a block; false otherwise.
pub fn draw(pic: &mut Picture, c: char, (px, py): (u32, u32), (fg, bg): (Rgb, Rgb)) -> bool {
    match arms(c) {
        Some(a) => {
            line(pic, a, (px, py), fg);
            true
        }
        None => block(pic, c, (px, py), (fg, bg)),
    }
}

/// The strokes of a weight across the middle line `at`: light 1 px, heavy 2 px, double 2 × 1 px.
fn strokes(weight: u8, at: u32) -> Vec<(u32, u32)> {
    match weight {
        1 => vec![(at, 1)],
        2 => vec![(at, 2)],
        3 => vec![(at - 1, 1), (at + 2, 1)],
        _ => vec![],
    }
}

/// Each arm runs from the edge of the cell to its middle, and 3 px past it, so that the arms meet.
fn line(pic: &mut Picture, [up, down, left, right]: [u8; 4], (px, py): (u32, u32), fg: Rgb) {
    let (cx, cy) = (px + CELL_W / 2 - 1, py + CELL_H / 2 - 1);
    strokes(up, cx)
        .into_iter()
        .for_each(|(x, n)| pic.fill((x, py, n, cy - py + 3), fg));
    strokes(down, cx)
        .into_iter()
        .for_each(|(x, n)| pic.fill((x, cy - 1, n, py + CELL_H - cy + 1), fg));
    strokes(left, cy)
        .into_iter()
        .for_each(|(y, n)| pic.fill((px, y, cx - px + 3, n), fg));
    strokes(right, cy)
        .into_iter()
        .for_each(|(y, n)| pic.fill((cx - 1, y, px + CELL_W - cx + 1, n), fg));
}

/// The blocks: full, halves, eighths and shades.
fn block(pic: &mut Picture, c: char, (px, py): (u32, u32), (fg, bg): (Rgb, Rgb)) -> bool {
    let (w, h) = (CELL_W, CELL_H);
    let (x, y, bw, bh) = match c {
        '█' => (0, 0, w, h),
        '▀' => (0, 0, w, h / 2),
        '▐' => (w / 2, 0, w / 2, h),
        // ▁ to ▇: the lower eighths 1 to 7, ▄ among them.
        '▁'..='▇' => {
            let n = c as u32 - '▀' as u32;
            (0, h - h * n / 8, w, h * n / 8)
        }
        // ▉ to ▏: the left eighths 7 to 1, ▌ among them.
        '▉'..='▏' => (0, 0, w * ('█' as u32 + 8 - c as u32) / 8, h),
        '░' | '▒' | '▓' => {
            let t = match c {
                '░' => 0.25,
                '▒' => 0.5,
                _ => 0.75,
            };
            let m = |a: u8, b: u8| (f32::from(a) * t + f32::from(b) * (1.0 - t)).round() as u8;
            pic.fill(
                (px, py, w, h),
                [m(fg[0], bg[0]), m(fg[1], bg[1]), m(fg[2], bg[2])],
            );
            return true;
        }
        _ => return false,
    };
    pic.fill((px + x, py + y, bw, bh), fg);
    true
}
