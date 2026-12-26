//! The test renderer of visual evidence (docs/zendo/visual-evidence.md and
//! docs/zendo/visual-evidence-pictures.md): PNG pictures of snapshots, with no terminal.

use crate::evidence;

use evidence::picture;
use evidence::render::{self, Area, CELL_H, CELL_W, MARGIN, RED};
use evidence::snapshot::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use std::path::{Path, PathBuf};
use std::{env, fs, io};
use zendo_test_support::test_folder;

/// A folder of the test, empty: an interrupted run left nothing in it.
fn folder(name: &str) -> PathBuf {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-render-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn blank(w: u16, h: u16) -> Frame {
    Frame {
        buffer: Buffer::empty(Rect::new(0, 0, w, h)),
        cursor: None,
    }
}

/// A frame of 80 × 24 cells with colors, every modifier, box lines and a visible cursor.
fn sample() -> Frame {
    let mut f = blank(80, 24);
    let b = &mut f.buffer;
    b.set_string(
        0,
        0,
        "  main · docs/notes/a.md",
        Style::new()
            .fg(Color::Rgb(214, 211, 203))
            .bg(Color::Rgb(28, 30, 34)),
    );
    b.set_string(2, 2, "bold", Style::new().add_modifier(Modifier::BOLD));
    b.set_string(8, 2, "italic", Style::new().add_modifier(Modifier::ITALIC));
    b.set_string(16, 2, "dim", Style::new().add_modifier(Modifier::DIM));
    b.set_string(
        21,
        2,
        "under",
        Style::new()
            .add_modifier(Modifier::UNDERLINED)
            .underline_color(Color::Indexed(208)),
    );
    b.set_string(
        28,
        2,
        "crossed",
        Style::new().add_modifier(Modifier::CROSSED_OUT),
    );
    b.set_string(
        37,
        2,
        "reversed",
        Style::new()
            .add_modifier(Modifier::REVERSED)
            .fg(Color::Green),
    );
    b.set_string(0, 4, "┌──────┐ ✓ ✗ ⏵ → …", Style::new().fg(Color::Yellow));
    b.set_string(0, 5, "│ box  │", Style::new().fg(Color::Yellow));
    b.set_string(0, 6, "└──────┘", Style::new().fg(Color::Yellow));
    b.set_string(
        0,
        23,
        "   READ   alt-? keys",
        Style::new().fg(Color::Indexed(245)).bg(Color::Indexed(236)),
    );
    f.cursor = Some((10, 5));
    f
}

/// FNV-1a of 64 bits: a checksum with no crate, the same on every machine.
fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The checksum of the PNG of `sample`: a change of the renderer, of a crate or of the font
/// changes it, and so does a machine that draws other bytes (EVID-3).
const SAMPLE_PNG: u64 = 8_233_378_139_499_712_427;

// EVID-1, EVID-3: a snapshot becomes a PNG with no terminal, display, network or program, and
// the same snapshot gives the same bytes each time and on every machine.
#[test]
fn a_frame_renders_without_a_terminal() {
    let (one, two) = (
        picture::png(&render::draw(&sample(), None).unwrap()),
        picture::png(&render::draw(&sample(), None).unwrap()),
    );
    assert_eq!(one, two);
    let decoder = png::Decoder::new(io::Cursor::new(&one));
    let info = decoder.read_info().expect("a valid PNG").info().clone();
    assert_eq!(
        (info.width, info.height),
        ((80 + 2 * MARGIN) * CELL_W, (24 + 2 * MARGIN) * CELL_H)
    );
    assert_eq!(
        checksum(&one),
        SAMPLE_PNG,
        "the bytes of the PNG of the sample changed"
    );
}

// EVID-2: the crates of the renderer are dev-dependencies, and no code of zendo reaches them.
#[test]
fn the_renderer_is_test_code_only() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let dev = manifest
        .split("[dev-dependencies]")
        .nth(1)
        .expect("dev-dependencies");
    let dev = dev.split("\n[").next().unwrap();
    let main = manifest.split("[dev-dependencies]").next().unwrap();
    for krate in ["dejavu", "ab_glyph", "png"] {
        assert!(
            dev.lines().any(|l| l.starts_with(&format!("{krate} ="))),
            "{krate} is a dev-dependency"
        );
        assert!(
            !main.lines().any(|l| l.starts_with(&format!("{krate} ="))),
            "{krate} is no dependency of zendo"
        );
    }
    let mut stack = vec![root.join("src")];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).unwrap().map(Result::unwrap) {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = fs::read_to_string(&path).unwrap();
                let used = [
                    "dejavu::",
                    "ab_glyph",
                    "png::",
                    "evidence::render",
                    "evidence::picture",
                ]
                .into_iter()
                .find(|n| text.contains(n));
                assert_eq!(used, None, "{} reaches the renderer", path.display());
            }
        }
    }
}

// EVID-4: a picture goes into the folder that its caller names, outside the working tree.
#[test]
fn a_picture_goes_to_the_named_folder() {
    let dir = folder("named");
    let path = picture::save(&dir, "menu-after", &sample(), None).unwrap();
    assert_eq!(path, dir.join("menu-after.png"));
    assert!(path.exists());
    let inside = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let err = picture::save(&inside, "menu-after", &sample(), None).unwrap_err();
    assert!(err.contains("EVID-4"), "{err}");
    assert!(
        !inside.join("menu-after.png").exists(),
        "the working tree has no new file"
    );
    let _ = fs::remove_dir_all(&dir);
}

/// The pixels of the cells `(x0..=x1, y0..=y1)` of a picture.
fn cells(pic: &render::Picture, (x0, y0, x1, y1): (u16, u16, u16, u16)) -> Vec<render::Rgb> {
    let (left, top) = (
        (u32::from(x0) + MARGIN) * CELL_W,
        (u32::from(y0) + MARGIN) * CELL_H,
    );
    let (right, bottom) = (
        (u32::from(x1) + 1 + MARGIN) * CELL_W,
        (u32::from(y1) + 1 + MARGIN) * CELL_H,
    );
    (top..bottom)
        .flat_map(|y| (left..right).map(move |x| (x, y)))
        .map(|(x, y)| pic.at(x, y))
        .collect()
}

// EVID-16: a red rectangle frames the cells that differ, outside them, and leaves them as they are.
#[test]
fn a_red_rectangle_frames_the_change() {
    let before = blank(20, 5);
    let mut after = blank(20, 5);
    after
        .buffer
        .set_string(0, 0, "abcd", Style::new().fg(Color::Cyan));
    after
        .buffer
        .set_string(0, 1, "efgh", Style::new().fg(Color::Cyan));
    let mark = render::changed(&before, &after);
    assert_eq!(
        mark,
        Some(Area {
            x0: 0,
            y0: 0,
            x1: 3,
            y1: 1
        })
    );
    for frame in [&before, &after] {
        let (plain, marked) = (
            render::draw(frame, None).unwrap(),
            render::draw(frame, mark).unwrap(),
        );
        assert_eq!(
            cells(&plain, (0, 0, 3, 1)),
            cells(&marked, (0, 0, 3, 1)),
            "the changed cells stay as they are"
        );
        let red: Vec<(u32, u32)> = (0..marked.height)
            .flat_map(|y| (0..marked.width).map(move |x| (x, y)))
            .filter(|&(x, y)| marked.at(x, y) == RED)
            .collect();
        assert!(red.len() > 40, "a red rectangle shows");
        let inside = |&(x, y): &(u32, u32)| {
            (MARGIN * CELL_W..(4 + MARGIN) * CELL_W).contains(&x)
                && (MARGIN * CELL_H..(2 + MARGIN) * CELL_H).contains(&y)
        };
        assert!(
            !red.iter().any(inside),
            "the rectangle covers no changed cell"
        );
        // A whole cell lies between the rectangle and the change: the cells beside the change keep
        // their text clear of the red line.
        let (left, right) = (MARGIN * CELL_W, (4 + MARGIN) * CELL_W);
        let (top, bottom) = (MARGIN * CELL_H, (2 + MARGIN) * CELL_H);
        let near = |&(x, y): &(u32, u32)| {
            x + CELL_W >= left + 2
                && x + 2 < right + CELL_W
                && y + CELL_H >= top + 2
                && y + 2 < bottom + CELL_H
        };
        assert!(
            !red.iter().any(near),
            "no red within one cell of the change"
        );
    }
    assert_eq!(
        render::changed(&before, &before),
        None,
        "equal frames have no rectangle"
    );
}

// EVID-8, EVID-9: a character of two cells takes both; a symbol that the font lacks shows as a
// placeholder of its width.
#[test]
fn a_wide_character_takes_two_cells() {
    let mut f = blank(6, 1);
    f.buffer
        .set_string(0, 0, "中ꙮx", Style::new().fg(Color::White).bg(Color::Blue));
    let pic = render::draw(&f, None).unwrap();
    let blue = render::rgb(Color::Blue, render::INK_BG);
    assert_eq!(
        pic.at((MARGIN + 2) * CELL_W - 4, MARGIN * CELL_H + 1),
        blue,
        "the cell under the wide character has its background"
    );
    let lit = |x0: u16, x1: u16| {
        (x0..=x1)
            .map(|x| {
                cells(&pic, (x, 0, x, 0))
                    .iter()
                    .filter(|&&p| p == [255, 255, 255])
                    .count()
            })
            .collect::<Vec<_>>()
    };
    let wide = lit(0, 1);
    assert!(
        wide.iter().all(|&n| n >= 12),
        "the placeholder of the wide character spans both cells: {wide:?}"
    );
    let narrow = lit(2, 2)[0];
    assert!(
        narrow >= 12,
        "the placeholder of the missing symbol fills its cell: {narrow}"
    );
    let edge = |x: u32| {
        (MARGIN * CELL_H + 2..(MARGIN + 1) * CELL_H - 3).all(|y| pic.at(x, y) == [255, 255, 255])
    };
    assert!(
        edge(MARGIN * CELL_W + 1) && edge((MARGIN + 2) * CELL_W - 2),
        "the sides of the wide placeholder are at the ends of its two cells"
    );
}

// EVID-15: a frame over 200 × 60 cells fails and writes no file.
#[test]
fn an_oversized_frame_writes_no_file() {
    let dir = folder("oversized");
    let err = picture::save(&dir, "big", &blank(201, 60), None).unwrap_err();
    assert!(err.contains("EVID-15"), "{err}");
    assert_eq!(
        fs::read_dir(&dir).unwrap().count(),
        0,
        "the folder has no file"
    );
    let _ = fs::remove_dir_all(&dir);
}

// EVID-12: the largest frame with text in each cell gives a PNG of at most 300 KB, 1,600 px wide
// without the margin.
#[test]
fn the_largest_frame_fits_its_limit() {
    let mut f = blank(200, 60);
    let text: String = (0..200)
        .map(|i| char::from(b'!' + (i * 7 % 90) as u8))
        .collect();
    (0..60).for_each(|y| {
        f.buffer.set_string(
            0,
            y,
            &text[usize::from(y % 7)..],
            Style::new().fg(Color::Indexed((y * 3 % 256) as u8)),
        )
    });
    let pic = render::draw(&f, None).unwrap();
    assert_eq!(pic.width - 2 * MARGIN * CELL_W, 1600);
    let bytes = picture::png(&pic);
    assert!(bytes.len() <= picture::MAX_PNG, "{} bytes", bytes.len());
}

// EVID-17: the margin holds the rectangle of an area that touches each edge of the frame.
#[test]
fn the_margin_holds_a_rectangle_at_the_edge() {
    let f = blank(10, 4);
    let pic = render::draw(
        &f,
        Some(Area {
            x0: 0,
            y0: 0,
            x1: 9,
            y1: 3,
        }),
    )
    .unwrap();
    let frame = |x: u32, y: u32| {
        (MARGIN * CELL_W..(10 + MARGIN) * CELL_W).contains(&x)
            && (MARGIN * CELL_H..(4 + MARGIN) * CELL_H).contains(&y)
    };
    let red: Vec<(u32, u32)> = (0..pic.height)
        .flat_map(|y| (0..pic.width).map(move |x| (x, y)))
        .filter(|&(x, y)| pic.at(x, y) == RED)
        .collect();
    let (w, h) = (
        2 * (10 + 2 * MARGIN) * CELL_W,
        2 * (4 + 2 * MARGIN) * CELL_H,
    );
    assert!(
        red.len() >= ((w + h) as usize) / 2,
        "the whole rectangle shows: {} red pixels",
        red.len()
    );
    assert!(
        !red.iter().any(|&(x, y)| frame(x, y)),
        "the rectangle lies outside the frame"
    );
}

// EVID-7: the lines of boxes meet from cell to cell, across and down, as in a terminal.
#[test]
fn box_lines_meet_from_cell_to_cell() {
    let mut f = blank(3, 3);
    f.buffer
        .set_string(0, 0, "┌─┐", Style::new().fg(Color::White));
    f.buffer
        .set_string(0, 1, "│ │", Style::new().fg(Color::White));
    f.buffer
        .set_string(0, 2, "└━┘", Style::new().fg(Color::White));
    let pic = render::draw(&f, None).unwrap();
    let white = |x: u32, y: u32| pic.at(x, y) == [255, 255, 255];
    let (left, top) = (MARGIN * CELL_W, MARGIN * CELL_H);
    let row = (top..top + 3 * CELL_H)
        .find(|&y| white(left + CELL_W, y))
        .expect("the top line");
    assert!(
        (left + CELL_W / 2..left + 5 * CELL_W / 2).all(|x| white(x, row)),
        "the top line runs across the cells"
    );
    let col = (left..left + CELL_W)
        .find(|&x| white(x, top + CELL_H + 4))
        .expect("the left line");
    assert!(
        (top + CELL_H / 2..top + 5 * CELL_H / 2).all(|y| white(col, y)),
        "the left line runs down the cells"
    );
}

// EVID-16, EVID-17: the rectangle of two frames of other sizes stays closed in each picture.
#[test]
fn a_rectangle_of_frames_of_two_sizes_stays_closed() {
    let (small, large) = (blank(10, 3), blank(12, 3));
    let mark = render::changed(&small, &large);
    for (frame, w) in [(&small, 10u32), (&large, 12)] {
        let pic = render::draw(frame, mark).unwrap();
        let x1 = (w + MARGIN) * CELL_W + CELL_W - 2;
        assert!(
            x1 < pic.width,
            "the right side fits in the picture of {w} columns"
        );
        assert!(
            (MARGIN * CELL_H..(3 + MARGIN) * CELL_H).all(|y| pic.at(x1, y) == RED),
            "the right side of the picture of {w} columns is red"
        );
    }
}

// EVID-7, EVID-9: each face of the font has each letter of Russian, so a Russian text shows in the
// pictures with its glyphs, bold and italic too, and with no placeholder.
#[test]
fn russian_letters_have_their_glyphs() {
    let letters: String = ('А'..='я').chain(['Ё', 'ё', '№', '«', '»', '—']).collect();
    for face in 0..4 {
        assert_eq!(
            render::missing(&letters, face),
            Vec::<char>::new(),
            "face {face}"
        );
    }
}
