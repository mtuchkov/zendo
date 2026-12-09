use super::super::{Large, LargeCmd, LargeMsg, Scan, Stamp};
use crate::core::app::Cmd;
use crate::text::windows::{LineIndex, Shape};
use std::ops::Range;

/// A budget of 1,024 bytes: the spot of a scan, in blocks of 64 bytes.
const SHAPE: Shape = Shape { budget: 1024, margin: 4 };

/// A text of `bytes` bytes, in lines of 9 bytes and a last part.
fn text(bytes: u64) -> String {
    (0..bytes).map(|n| if n % 9 == 8 { '\n' } else { 'x' }).collect()
}

/// The scan of `text` as the runtime gives it, with blocks of 64 bytes.
fn scan_of(text: &str) -> Box<Scan> {
    let mut index = LineIndex::new(64);
    index.push(text.as_bytes());
    let sums = (0..(text.len() as u64).div_ceil(64)).collect();
    Box::new(Scan { index, sums, stamp: Stamp { len: text.len() as u64, ..Stamp::default() } })
}

/// The one scan among `cmds`.
fn scan_in(cmds: &[Cmd]) -> LargeCmd {
    let found: Vec<LargeCmd> = cmds.iter().filter_map(|cmd| if let Cmd::Large(ask @ LargeCmd::Index { .. }) = cmd { Some(ask.clone()) } else { None }).collect();
    assert_eq!(found.len(), 1, "one scan in {cmds:?}");
    found[0].clone()
}

/// The answer of `ask` for a file of `len` bytes; `grown` when it extends the scan before.
fn indexed(ask: &LargeCmd, len: u64, grown: bool) -> LargeMsg {
    let LargeCmd::Index { doc, ticket, .. } = ask.clone() else { unreachable!() };
    LargeMsg::Indexed { doc, ticket, answer: Ok(scan_of(&text(len))), grown, more: false }
}

/// The lengths of the file and the spots of `scans` scans of the watch, from a file of `start`
/// bytes that grows by `growth` bytes before each scan. No window holds any bytes, so the bytes
/// that a scan checks are its spot alone.
fn spots(start: u64, growth: u64, scans: usize) -> Vec<(u64, Range<u64>)> {
    let (mut large, cmds) = Large::open(3, "/docs/log.md".into(), SHAPE);
    large.update(indexed(&scan_in(&cmds), start, false));
    let mut len = start;
    (0..scans)
        .map(|_| {
            let scan = scan_in(&large.touched());
            let LargeCmd::Index { held, known: Some(known), .. } = &scan else { panic!("a scan with the scan before: {scan:?}") };
            assert_eq!((held.len(), known.stamp.len), (1, len), "{held:?}");
            let spot = (len, held[0].clone());
            len += growth;
            large.update(indexed(&scan, len, true));
            spot
        })
        .collect()
}

/// The rounds of `spots`: the number of scans from a spot at 0 to the next one, with the length
/// of the file at the start of the round.
fn rounds(spots: &[(u64, Range<u64>)]) -> Vec<(u64, usize)> {
    let starts: Vec<usize> = spots.iter().enumerate().filter(|(_, (_, spot))| spot.start == 0).map(|(at, _)| at).collect();
    starts.windows(2).map(|pair| (spots[pair[0]].0, pair[1] - pair[0])).collect()
}

// A6b draft (read off the loop), A6W-41, A6W-60: a round of the spot covers the length of the
// file at its start, in ceil(length / budget) scans, also when the file grows by a quarter of the
// budget before each scan.
#[test]
fn a_round_of_the_spot_covers_the_length_at_its_start() {
    let spots = spots(2700, 256, 16);
    let rounds = rounds(&spots);
    assert!(rounds.len() >= 3, "{spots:?}");
    for (len, scans) in rounds {
        assert_eq!(scans as u64, len.div_ceil(SHAPE.budget), "a round from {len} bytes: {spots:?}");
    }
}

// A6b draft (read off the loop), A6W-41, A6W-60: in a file that grows by the budget or more
// before each scan, each byte that the file has at a scan is checked within 2 × ceil(length /
// budget) scans from it.
#[test]
fn a_file_that_grows_by_the_budget_is_checked_round() {
    for growth in [1024, 1080, 2048] {
        let spots = spots(2700, growth, 40);
        for (at, (len, _)) in spots.iter().enumerate().take(12) {
            let bound = 2 * len.div_ceil(SHAPE.budget) as usize;
            for byte in (0..*len).step_by(64) {
                let found = spots[at..].iter().position(|(_, spot)| spot.contains(&byte));
                assert!(found.is_some_and(|scans| scans < bound), "growth {growth}: byte {byte} of scan {at} found after {found:?} scans, bound {bound}");
            }
        }
    }
}
