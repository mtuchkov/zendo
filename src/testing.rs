//! Helpers of the unit tests that are of no one module: the time of a message and the identity of
//! an app, with no runtime, so that the tests of the core do not name the runtime (CORE-8). The
//! folders of the tests are in `crate::test_folder`.
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use crate::core::app::At;

/// The time now, for a message of a test.
pub(crate) fn now() -> At {
    at(Instant::now())
}

/// The time of `instant`, for a message of a test.
pub(crate) fn at(instant: Instant) -> At {
    At { instant, local: chrono::Local::now() }
}

/// A new identity of an app of a test, for `app::new::init`: no two apps of the process get the
/// same one, also beside the identities of the runtime, which count up from 1 (VIEW-6).
pub(crate) fn identity() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1 << 62);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
