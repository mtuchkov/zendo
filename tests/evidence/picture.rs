//! The files of the pictures: a PNG within its limits, only in a folder outside the working tree
//! (EVID-4, EVID-12, EVID-15).

use super::render::{self, Area, Picture};
use super::snapshot::Frame;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The largest PNG (EVID-12).
pub const MAX_PNG: usize = 300 * 1024;

/// The bytes of a PNG of `pic`: a palette of the colors in the order that they come when there are
/// at most 256 of them, else RGB; 8 bits and a fixed compression, so that one picture gives the
/// same bytes on every machine (EVID-3).
pub fn png(pic: &Picture) -> Vec<u8> {
    let mut palette: Vec<render::Rgb> = Vec::new();
    let mut index = HashMap::new();
    for p in &pic.pixels {
        index.entry(*p).or_insert_with(|| {
            palette.push(*p);
            palette.len() - 1
        });
    }
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, pic.width, pic.height);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    let data: Vec<u8> = if palette.len() <= 256 {
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_palette(palette.iter().flatten().copied().collect::<Vec<u8>>());
        pic.pixels.iter().map(|p| index[p] as u8).collect()
    } else {
        encoder.set_color(png::ColorType::Rgb);
        pic.pixels.iter().flatten().copied().collect()
    };
    let mut writer = encoder.write_header().expect("a PNG header");
    writer.write_image_data(&data).expect("the PNG data");
    writer.finish().expect("the end of the PNG");
    out
}

/// Write the PNG of `frame` as `<name>.png` into `dir`, with a rectangle around `mark`. An error,
/// and no file, for a folder in the working tree (EVID-4), a frame over its size (EVID-15) or a
/// PNG over its limit (EVID-12).
pub fn save(dir: &Path, name: &str, frame: &Frame, mark: Option<Area>) -> Result<PathBuf, String> {
    outside_the_tree(dir)?;
    let bytes = png(&render::draw(frame, mark)?);
    if bytes.len() > MAX_PNG {
        return Err(format!(
            "the PNG of {name} has {} bytes, more than {MAX_PNG} (EVID-12)",
            bytes.len()
        ));
    }
    let path = dir.join(format!("{name}.png"));
    fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// A folder outside the working tree of zendo (EVID-4).
fn outside_the_tree(dir: &Path) -> Result<(), String> {
    let tree = fs::canonicalize(env!("CARGO_MANIFEST_DIR")).map_err(|e| e.to_string())?;
    let dir = fs::canonicalize(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if dir.starts_with(&tree) {
        return Err(format!(
            "{} is in the working tree: a picture goes only outside it (EVID-4)",
            dir.display()
        ));
    }
    Ok(())
}
