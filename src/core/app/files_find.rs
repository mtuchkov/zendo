//! The find panel of the library as a message: the panel is a part of the library, and its parent
//! reaches it through this update.
use super::Files;

/// The update of the find panel, a part of the library.
pub fn update(files: &mut Files, msg: crate::core::app::FindMsg) -> Vec<crate::core::app::FindOut> {
    files.find.update(msg)
}
