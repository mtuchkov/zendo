//! The pictures of the snapshots that a pull request changes (EVID-29, EVID-32, EVID-33): the
//! snapshots at the merge base in one folder, the snapshots of the pull request in another.

use super::{picture, render, snapshot};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The most snapshots that get pictures in one pull request (EVID-32).
pub const MAX_SNAPSHOTS: usize = 20;

/// What a run drew: the pictures, and the changed snapshots past the limit, by name.
#[derive(Debug, Default, PartialEq)]
pub struct Drawn {
    pub pictures: Vec<String>,
    pub others: Vec<String>,
}

/// The names of the snapshots of `dir`, without `.frames`.
fn names(dir: &Path) -> BTreeSet<String> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_str()?
                .strip_suffix(".frames")
                .map(str::to_string)
        })
        .collect()
}

/// The text and the frames of the snapshot `name` in `dir`, when the folder has it.
fn read(dir: &Path, name: &str) -> Result<Option<(String, Vec<snapshot::Frame>)>, String> {
    let Ok(text) = fs::read_to_string(dir.join(format!("{name}.frames"))) else {
        return Ok(None);
    };
    let frames = snapshot::parse(&text).map_err(|e| format!("{name}: {e}"))?;
    if frames.is_empty() {
        return Err(format!("{name} has no frame"));
    }
    Ok(Some((text, frames)))
}

/// The frame of each side to draw: the first frame that differs, or the last one of a side with
/// fewer frames.
fn first_difference(
    b: Option<Vec<snapshot::Frame>>,
    a: Option<Vec<snapshot::Frame>>,
) -> (Option<snapshot::Frame>, Option<snapshot::Frame>) {
    let i = match (&b, &a) {
        (Some(b), Some(a)) => (0..b.len().max(a.len()))
            .find(|&i| b.get(i) != a.get(i))
            .unwrap_or(0),
        _ => 0,
    };
    let pick = |f: Option<Vec<snapshot::Frame>>| f.map(|mut f| f.swap_remove(i.min(f.len() - 1)));
    (pick(b), pick(a))
}

/// Draw into `out` a picture before and after of each snapshot that differs between `before` and
/// `after`, with a rectangle around the change; only after for a new snapshot, only before for a
/// deleted one (EVID-33); 20 snapshots at most, the others by name in `others.txt` (EVID-32).
pub fn draw(before: &Path, after: &Path, out: &Path) -> Result<Drawn, String> {
    let all: BTreeSet<String> = names(before).union(&names(after)).cloned().collect();
    let mut changed = Vec::new();
    for name in all {
        let (b, a) = (read(before, &name)?, read(after, &name)?);
        if b.as_ref().map(|x| &x.0) != a.as_ref().map(|x| &x.0) {
            let (b, a) = first_difference(b.map(|x| x.1), a.map(|x| x.1));
            changed.push((name, b, a));
        }
    }
    let others: Vec<String> = changed
        .iter()
        .skip(MAX_SNAPSHOTS)
        .map(|c| c.0.clone())
        .collect();
    let mut drawn = Drawn {
        others,
        ..Drawn::default()
    };
    for (name, b, a) in changed.into_iter().take(MAX_SNAPSHOTS) {
        let mark = b
            .as_ref()
            .zip(a.as_ref())
            .and_then(|(b, a)| render::changed(b, a));
        for (stage, frame) in [("before", b), ("after", a)] {
            if let Some(f) = frame {
                let file = format!("{name}-{stage}");
                picture::save(out, &file, &f, mark)?;
                drawn.pictures.push(format!("{file}.png"));
            }
        }
    }
    if !drawn.others.is_empty() {
        fs::write(out.join("others.txt"), drawn.others.join("\n") + "\n")
            .map_err(|e| e.to_string())?;
    }
    Ok(drawn)
}
