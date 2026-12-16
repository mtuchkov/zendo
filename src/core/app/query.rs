//! The queries of the root (CORE-3): free functions that read the model and change nothing, which
//! the runtime calls in place of a function of the core past `update`.
use super::App;

/// The steps of the quit ended zendo: the loop ends (WRITE-7).
pub fn quits(app: &App) -> bool {
    app.ending.view().ends
}
