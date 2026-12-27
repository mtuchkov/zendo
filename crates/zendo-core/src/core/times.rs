//! The time of a message of a test of the core or the runtime (`At`): now, an instant, or noon of a
//! day. The core reads no clock, also for a test: the clock is `testing::clock`, and the core only
//! builds the time from what it gives (CORE-1, CORE-8).
use crate::core::shared::At;
use std::time::Instant;
use zendo_test_support::testing;

/// The time now, for a message of a test.
pub(in crate::core) fn now() -> At {
    let (instant, local) = testing::clock();
    At { instant, local }
}

/// The time of `instant`, for a message of a test.
pub(in crate::core) fn at(instant: Instant) -> At {
    At {
        instant,
        local: testing::clock().1,
    }
}

/// A time for a test that needs a date: its calendar time is noon of `day` in the local zone, and
/// its instant is the instant of now.
pub(in crate::core) fn noon(day: chrono::NaiveDate) -> At {
    let noon = day
        .and_hms_opt(12, 0, 0)
        .and_then(|t| t.and_local_timezone(chrono::Local).single());
    At {
        local: noon.expect("noon of a day is a local time"),
        ..now()
    }
}
