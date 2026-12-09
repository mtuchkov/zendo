//! The lane alone, with commands that take their time.
use super::*;
use crate::core::app::Own;

// WRITE-7 (S76-2): the exit of a lane keeps its limit also when a read holds the lane and a write
// waits behind it: the name of the write comes back at the limit.
#[test]
fn the_close_of_the_lane_keeps_its_limit() {
    let mut lane = Lane::start(|command| match command {
        Cmd::LoadState { .. } => std::thread::sleep(Duration::from_secs(2)),
        _ => std::thread::sleep(Duration::from_secs(3)),
    });
    lane.push(Cmd::LoadState { root: "/lane".into() });
    lane.push(Cmd::Write { file: Own::State, text: String::new().into() });
    std::thread::sleep(Duration::from_millis(50));
    let start = Instant::now();
    let change = lane.close(Duration::from_millis(500));
    assert!(start.elapsed() < Duration::from_millis(1500), "{:?}", start.elapsed());
    assert_eq!(change, Some("the write of the state of zendo"));
}

// WRITE-7 (S76-11): when the exit took the commands that a gone thread left, the name that comes
// back at the limit is the one of the write that still runs, not the one of the first write it
// took.
#[test]
fn the_close_names_the_write_that_still_runs() {
    let mut lane = Lane::start(|command| match command {
        Cmd::LoadState { .. } => panic!("the thread of the lane ends"),
        Cmd::Write { file: Own::State, .. } => {}
        _ => std::thread::sleep(Duration::from_secs(3)),
    });
    lane.push(Cmd::LoadState { root: "/lane-names".into() });
    lane.push(Cmd::Write { file: Own::State, text: String::new().into() });
    lane.push(Cmd::Write { file: Own::Logs, text: String::new().into() });
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(lane.close(Duration::from_millis(500)), Some("the write of the undo history"));
}
