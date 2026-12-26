//! The helpers of the tests of base and of the layers above it (ADR 0049): they build the types of
//! base or look at them, and change no result of the program. Behind the feature `testing`, which
//! only the dev-dependencies turn on, so that no build of the program compiles them.
use crate::core::shared::lsp::values::CallItem;
use crate::core::shared::theme::Theme;
use crate::core::shared::tree::{Made, Tree};
use crate::text::decor::{Decor, ask, fill};
use crate::text::markdown::{Kept, Mark, Rendered, split};
use std::sync::Mutex;

mod cells;
mod looks;
pub use cells::{assert_cells, styled_chars};
pub use looks::{assert_look, looks};

/// The cache with the highlight of each run of code of `kept`, as the runtime makes it: a test
/// compares the rows with the ones of a whole render.
pub fn filled(kept: &Kept) -> Decor {
    let decor = Mutex::new(Decor::default());
    for run in kept.code_runs(0..kept.totals().0) {
        let _ = fill(&decor, &ask(kept, &run));
    }
    decor.into_inner().unwrap()
}

/// A message of the chat in the colors of `t` with the highlight of its code, which the view paints
/// on the rows of `inked_light`.
pub fn render_chat(src: &[(String, Mark)], width: usize, t: &Theme) -> Rendered {
    let mut at = split::Parse::start(false);
    at.front = false;
    split::render_from(src, width, at, None, false).0.themed(t)
}

/// An item of the function `name` alone, as a server gives it (NAV-33).
pub fn call_item(name: &str) -> CallItem {
    CallItem::new(serde_json::json!({ "name": name }).to_string())
}

/// The three facts that `made_by_the_scan` gives, so that a failure names the one that broke.
#[derive(Debug)]
pub struct ScanMade {
    pub has_files: bool,
    pub made_something: bool,
    pub unchanged_by_make: bool,
}

/// Did the scan make all that the view of `tree` needs of the files, so that the tree makes nothing
/// of them on the UI thread (BUDGET-1)?
pub fn made_by_the_scan(tree: &mut Tree) -> ScanMade {
    let made = tree.made().clone();
    tree.settle();
    ScanMade {
        has_files: !tree.files().is_empty(),
        made_something: made != Made::default(),
        unchanged_by_make: *tree.made() == made,
    }
}
