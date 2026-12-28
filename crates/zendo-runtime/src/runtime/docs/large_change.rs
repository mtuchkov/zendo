//! What the save of a large document does with a file that is not the base of its draft, as the
//! core named it in the command (ADR 0053). With a copy that holds the base, the text of zendo is
//! the edits over the copy, and it merges with the file by lines, as the text of a note does
//! (DOC-38, WRITE-12, ADR 0034); where they meet, the text of zendo goes beside the file
//! (WRITE-19). With no such copy, only a file that grew still holds the base in its first bytes
//! (DOC-43); any other change is a conflict, and nothing is written. The texts are in memory only
//! during the save, never on the loop (DOC-27).
use std::path::Path;
use std::{io, str};

use super::large_base;
use super::large_save::{applied, is_base};
use super::perform_files::not_utf8;
use crate::core::shared::large_draft::{Copy, Draft};
use crate::text::merge3;

/// What the save does with a file that changed.
pub(super) enum Change {
    /// The file gets the edits merged with the change from outside.
    Merged(Vec<u8>),
    /// The file keeps its bytes, and the text of zendo goes into `name~~`.
    Beside(Vec<u8>),
    /// Nothing is written.
    Conflict,
}

/// What the save of `draft` does with the file that holds `now`, by `copy`.
pub(super) fn over_change(
    locks: &Path,
    draft: &Draft,
    copy: Option<Copy>,
    now: &[u8],
) -> io::Result<Change> {
    let base = copy.and_then(|copy| large_base::read(locks, copy.held, draft.base()));
    let Some(base) = base else {
        return Ok(grown_text(draft, now).map_or(Change::Conflict, Change::Beside));
    };
    let mine = applied(draft, &base)?;
    // The edits that a save already merged are in the file: the merge is over the text that they
    // make, so that only the edits made since meet the changes from outside (DOC-38).
    let base = match draft.merged() {
        Some(merged) => merged.apply(&base).ok_or_else(not_over)?,
        None => base,
    };
    let texts = (
        str::from_utf8(&base),
        str::from_utf8(&mine),
        str::from_utf8(now),
    );
    let (Ok(base), Ok(mine), Ok(theirs)) = texts else {
        return Err(not_utf8());
    };
    Ok(match merge3::merge3(base, mine, theirs) {
        Some(merged) => Change::Merged(merged.into_bytes()),
        None => Change::Beside(mine.as_bytes().to_vec()),
    })
}

/// The merged edits of a draft are not over the lines of the copy of its base.
fn not_over() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "the merged edits are not over the lines of the copy",
    )
}

/// The edits of `draft` over the first bytes of `now`, when they are the base of the draft and more
/// bytes follow them: the file only grew since the scan. None when the old part changed, or is not
/// UTF-8 text (FAIL-5).
fn grown_text(draft: &Draft, now: &[u8]) -> Option<Vec<u8>> {
    let len = usize::try_from(draft.base().stamp().len).ok()?;
    let old = now
        .get(..len)
        .filter(|old| old.len() < now.len() && is_base(draft.base(), old))?;
    str::from_utf8(old).ok()?;
    draft.edits().apply(old)
}
