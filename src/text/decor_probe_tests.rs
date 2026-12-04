//! A timing probe of the highlight in the order of the loop of the UI (TICKET-10, BUDGET-1,
//! ASYNC-4): a thread for each parse as the executor starts them, a frame a short gap after each
//! ask and after each answer, and a frame each 16 ms while the parses run. It reports the time to
//! color, the parses and frames, and the longest `begin` on the loop. Run it in a release build:
//! `cargo test --release --lib decor_probe -- --ignored --nocapture`.
use super::*;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

/// A rust file of `n` lines, made of the sources of zendo.
fn source(n: usize) -> Vec<(String, Mark)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/text");
    let mut files: Vec<_> = std::fs::read_dir(root).expect("src/text").filter_map(Result::ok).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "rs")).collect();
    files.sort();
    let lines: Vec<String> = files.iter().flat_map(|p| std::fs::read_to_string(p).unwrap_or_default().lines().map(str::to_string).collect::<Vec<_>>()).collect();
    lines.iter().cycle().take(n).map(|l| (l.clone(), Mark::None)).collect()
}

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
    let decor = Arc::new(std::sync::Mutex::new(Decor::default()));
    let (tx, rx) = channel();
    let start = Instant::now();
    let mut p = Probe { colored: None, parses: 0, frames: 0, begin: Duration::ZERO, asks: Duration::ZERO };
    let near = |row: usize| row.saturating_sub(100)..row + 100;
    let frame = |p: &mut Probe| {
        let t = Instant::now();
        let asks: Vec<Ask> = rows(p.frames).into_iter().flat_map(|r| asks(k, near(r))).collect();
        p.asks = p.asks.max(t.elapsed());
        let t = Instant::now();
        let runs = decor.lock().unwrap().begin(&Highlight::Frame(asks));
        p.begin = p.begin.max(t.elapsed());
        p.frames += 1;
        for (id, ask) in runs {
            p.parses += 1;
            let (d, tx) = (Arc::clone(&decor), tx.clone());
            std::thread::spawn(move || tx.send(run(&d, id, ask)));
        }
    };
    let wait = |gap: Duration| if !gap.is_zero() { std::thread::sleep(gap) };
    frame(&mut p);
    wait(gap);
    frame(&mut p);
    while start.elapsed() < Duration::from_secs(180) {
        match rx.recv_timeout(Duration::from_millis(16)) {
            Ok(_) => wait(gap),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => unreachable!("the probe holds a sender"),
        }
        frame(&mut p);
        let last: Vec<Ask> = rows(usize::MAX).into_iter().flat_map(|r| asks(k, near(r))).collect();
        let mut d = decor.lock().unwrap();
        if d.parses() == 0 && last.iter().all(|a| d.covers(a)) {
            p.colored = Some(start.elapsed());
            break;
        }
    }
    p
}

// TICKET-10, BUDGET-1, ASYNC-4: the probe of D26-10, D26-12 and D26-14 (release, by hand).
#[test]
#[ignore = "a timing probe: run it by hand in a release build"]
fn decor_probe() {
    for n in [12_800, 99_840] {
        let mut k = Kept::code("rs");
        k.update(&source(n), 80, None);
        let (end, mid) = (n - 60, n / 2);
        let alone = timed(|| asks(&k, end - 100..end + 100).iter().map(|a| fill(&std::sync::Mutex::new(Decor::default()), a)).collect::<Vec<_>>());
        println!("{n} lines: a fill alone to the end, with no frame, {alone:?}");
        let scroll = move |i: usize| vec![end.saturating_sub(50 * i.min(100))];
        let cases: [(&str, &Rows); 4] = [("end", &move |_| vec![end]), ("[end, mid]", &move |_| vec![end, mid]), ("[mid, end]", &move |_| vec![mid, end]), ("scroll", &scroll)];
        for (name, rows) in cases {
            for gap in [Duration::ZERO, Duration::from_micros(100), Duration::from_millis(1)] {
                let p = probe(&k, rows, gap);
                println!("{n} lines, {name}, gap {gap:?}: colored {:?}, parses {}, frames {}, max begin {:?}, max asks {:?}", p.colored, p.parses, p.frames, p.begin, p.asks);
            }
        }
        let mut src = k.source().to_vec();
        src.insert(0, ("// a new first line".into(), Mark::None));
        let t = Instant::now();
        k.update(&src, 80, None);
        println!("{n} lines: an update that inserts a first line {:?}, the hashes alone {:?}", t.elapsed(), timed(|| hashes(&src, src.len())));
    }
}

/// The time of `f`.
fn timed<T>(f: impl FnOnce() -> T) -> Duration {
    let t = Instant::now();
    std::hint::black_box(f());
    t.elapsed()
}

// BUDGET-1: the cost of the text of the model on an edit that moves each line of a code file.
#[test]
#[ignore = "a timing probe: run it by hand in a release build"]
fn decor_probe_edit() {
    for n in [12_800, 99_840] {
        let mut k = Kept::code("rs");
        let mut src = source(n);
        k.update(&src, 80, None);
        src.insert(0, ("// a new first line".into(), Mark::None));
        let update = timed(|| k.update(&src, 80, None));
        let mut typed = src.clone();
        typed[0].0.push('x');
        let typing = timed(|| k.update(&typed, 80, None));
        println!("{n} lines: insert a first line {update:?}, type in it {typing:?}, the text of the chunks {:?}, the hashes {:?}", timed(|| Chunks::of(&src, n)), timed(|| hashes(&src, n)));
    }
}
