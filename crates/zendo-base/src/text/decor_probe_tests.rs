//! A timing probe of the highlight in the order of the loop of the UI (TICKET-10, BUDGET-1): a
//! thread for each parse as the executor starts them, a frame a short gap after each ask and after
//! each answer, and a frame each 16 ms while the parses run, on a fixed generated rust file. It
//! checks that each case gets its colors with no livelock, in at most two parses, and that no
//! `begin` on the loop takes more than a bound with slack for a loaded machine; it prints the
//! times. Run it in a release build: `cargo test --release --lib decor_probe -- --ignored --nocapture`.
use super::{Ask, Decor, Highlight, fill, run};
use crate::text::decor::asks;
use crate::text::decor::tests::rust;
use crate::text::markdown::Kept;
use std::hint;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zendo_test_support::testing;
use zendo_test_support::testing::host;

/// The longest `begin` on the loop that the probe allows: about twenty times the time that it
/// takes on 99,840 lines, far below the time of a livelock (D26-12).
const BEGIN: Duration = Duration::from_millis(10);

/// The rows of the windows of the frame `i` of a case.
type Rows = dyn Fn(usize) -> Vec<usize>;

/// What one case measured.
#[derive(Debug)]
struct Probe {
    colored: Option<Duration>,
    parses: usize,
    frames: usize,
    begin: Duration,
    asks: Duration,
}

/// The windows of the rows `rows(i)` of the frame `i` of `k` in the loop of the UI with the gap
/// `gap`, until each window of the frames after the scroll is in the cache, or 180 s.
fn probe(k: &Kept, rows: &Rows, gap: Duration) -> Probe {
    let decor = Arc::new(Mutex::new(Decor::default()));
    let (tx, rx) = host::channel();
    let start = testing::now();
    let mut p = Probe {
        colored: None,
        parses: 0,
        frames: 0,
        begin: Duration::ZERO,
        asks: Duration::ZERO,
    };
    let near = |row: usize| row.saturating_sub(100)..row + 100;
    let frame = |p: &mut Probe| {
        let t = testing::now();
        let asks: Vec<Ask> = rows(p.frames)
            .into_iter()
            .flat_map(|r| asks(k, near(r)))
            .collect();
        p.asks = p.asks.max(testing::since(t));
        let t = testing::now();
        let runs = decor.lock().unwrap().begin(&Highlight::Frame(asks));
        p.begin = p.begin.max(testing::since(t));
        p.frames += 1;
        for (id, ask) in runs {
            p.parses += 1;
            let (d, tx) = (Arc::clone(&decor), tx.clone());
            host::spawn(move || drop(tx.send(run(&d, id, ask))));
        }
    };
    let wait = |gap: Duration| {
        if !gap.is_zero() {
            host::sleep(gap)
        }
    };
    frame(&mut p);
    wait(gap);
    frame(&mut p);
    while testing::since(start) < Duration::from_secs(180) {
        match host::recv_timeout(&rx, Duration::from_millis(16)) {
            Ok(_) => wait(gap),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => unreachable!("the probe holds a sender"),
        }
        frame(&mut p);
        let last: Vec<Ask> = rows(usize::MAX)
            .into_iter()
            .flat_map(|r| asks(k, near(r)))
            .collect();
        let mut d = decor.lock().unwrap();
        if d.parses() == 0 && last.iter().all(|a| d.covers(a)) {
            p.colored = Some(testing::since(start));
            break;
        }
    }
    p
}

// TICKET-10, BUDGET-1 (D26-18): the probe of D26-10, D26-12 and D26-14 (release, by hand): each
// case of windows and gaps gets its colors, in at most two parses of the run, and no `begin` on the
// loop takes long.
#[test]
#[ignore = "a timing probe: run it by hand in a release build"]
fn decor_probe() {
    for n in [12_800, 99_840] {
        let mut k = Kept::code("rs");
        k.update(&rust(n), 80, None);
        let (end, mid) = (n - 60, n / 2);
        let alone = timed(|| {
            asks(&k, end - 100..end + 100)
                .iter()
                .map(|a| fill(&Mutex::new(Decor::default()), a))
                .collect::<Vec<_>>()
        });
        println!("{n} lines: a fill alone to the end, with no frame, {alone:?}");
        let scroll = move |i: usize| vec![end.saturating_sub(50 * i.min(100))];
        let cases: [(&str, &Rows); 4] = [
            ("end", &move |_| vec![end]),
            ("[end, mid]", &move |_| vec![end, mid]),
            ("[mid, end]", &move |_| vec![mid, end]),
            ("scroll", &scroll),
        ];
        for (name, rows) in cases {
            for gap in [
                Duration::ZERO,
                Duration::from_micros(100),
                Duration::from_millis(1),
            ] {
                // The bound on `begin` is a bound on time: the first of three runs within it counts.
                testing::within_three_runs_now(|| {
                    let p = probe(&k, rows, gap);
                    println!(
                        "{n} lines, {name}, gap {gap:?}: colored {:?}, parses {}, frames {}, max begin {:?}, max asks {:?}",
                        p.colored, p.parses, p.frames, p.begin, p.asks
                    );
                    assert!(
                        p.colored.is_some(),
                        "{n} lines, {name}, gap {gap:?}: the windows get their colors"
                    );
                    assert!(
                        p.parses <= 2,
                        "{n} lines, {name}, gap {gap:?}: no livelock, {} parses",
                        p.parses
                    );
                    testing::over(
                        &format!("{n} lines, {name}, gap {gap:?}: begin"),
                        p.begin,
                        BEGIN + Duration::from_nanos(1),
                    )
                });
            }
        }
    }
}

/// The time of `f`.
fn timed<T>(f: impl FnOnce() -> T) -> Duration {
    let t = testing::now();
    hint::black_box(f());
    testing::since(t)
}
