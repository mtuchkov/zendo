//! The lane alone, with commands that the test holds.
use super::{Arc, Duration, Instant, Lane};
use crate::core::app::Cmd;
use crate::core::app::Own;
use crate::runtime::perform::keys::{change_of, write_of};
use zendo_test_support::testing::waits::{Signal, WITHIN};
use zendo_test_support::testing::{over, within_three_runs_now};

/// The commands of a lane that a test holds: each tells that it began, and waits until the test
/// opens `go`, at most twice `WITHIN`.
#[derive(Default)]
struct Held {
    began: Signal,
    go: Signal,
}

impl Held {
    fn hold(&self) {
        self.began.set();
        self.go.set_within(WITHIN * 2);
    }
}

// WRITE-7 (S76-2): the exit of a lane keeps its limit also when a read holds the lane and a write
// waits behind it: the name of the write comes back at the limit.
#[test]
fn the_close_of_the_lane_keeps_its_limit() {
    within_three_runs_now(|| {
        let held = Arc::new(Held::default());
        let theirs = Arc::clone(&held);
        let mut lane = Lane::start(move |_| theirs.hold(), change_of, write_of);
        lane.push(Cmd::LoadState {
            root: "/lane".into(),
        });
        lane.push(Cmd::Write {
            file: Own::State,
            text: String::new().into(),
        });
        held.began.wait("the read holds the lane");
        let start = Instant::now();
        let change = lane.close(Duration::from_millis(500));
        let took = start.elapsed();
        held.go.set();
        assert_eq!(change, Some("the write of the state of zendo"));
        over("the close of the lane", took, Duration::from_millis(1500))
    });
}

// WRITE-7 (S76-11): when the exit took the commands that a gone thread left, the name that comes
// back at the limit is the one of the write that still runs, not the one of the first write it
// took. The limit is a time: a run where the write did not start within it runs again.
#[test]
fn the_close_names_the_write_that_still_runs() {
    within_three_runs_now(|| {
        let held = Arc::new(Held::default());
        let (theirs, read) = (Arc::clone(&held), Arc::new(Signal::new()));
        let read_began = Arc::clone(&read);
        let work = move |command| match command {
            Cmd::LoadState { .. } => {
                read_began.set();
                panic!("the thread of the lane ends")
            }
            Cmd::Write {
                file: Own::State, ..
            } => {}
            _ => theirs.hold(),
        };
        let mut lane = Lane::start(work, change_of, write_of);
        lane.push(Cmd::LoadState {
            root: "/lane-names".into(),
        });
        lane.push(Cmd::Write {
            file: Own::State,
            text: String::new().into(),
        });
        lane.push(Cmd::Write {
            file: Own::Logs,
            text: String::new().into(),
        });
        read.wait("the read that ends the thread of the lane begins");
        let change = lane.close(Duration::from_millis(500));
        held.go.set();
        // A write that did not begin within the limit is not named: that run counts as over it.
        (change == Some("the write of the undo history"))
            .then_some(())
            .ok_or_else(|| format!("the close names {change:?}"))
    });
}
