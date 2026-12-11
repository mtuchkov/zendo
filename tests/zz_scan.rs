use std::time::Instant;
use zendo::docs::tree::{Tree, View, perform};

/// The time of a scan of `SCAN_DIR` and of the rows of its frames (BUDGET-1), by hand:
/// `SCAN_DIR=<repo> cargo test --release --test zz_scan -- --ignored --nocapture`.
#[test]
#[ignore]
fn scan_time() {
    let root = std::path::PathBuf::from(std::env::var("SCAN_DIR").unwrap());
    for (view, find) in [(View::Docs, None), (View::Text, None), (View::Text, Some("a")), (View::Text, Some("main rs"))] {
        let mut t = Tree::default();
        t.view = view;
        let s = Instant::now();
        let scan = t.scan(&root).expect("a scan to do");
        t.scanned(perform(scan), Instant::now());
        let scan = s.elapsed().as_secs_f64() * 1e3;
        t.find = find.map(Into::into);
        let ms = |s: Instant| s.elapsed().as_secs_f64() * 1e3;
        let s = Instant::now();
        let n = t.rows().len();
        let first = ms(s);
        let s = Instant::now();
        (0..10).for_each(|_| drop(t.rows()));
        println!("{view:?} {find:?}: {} files, scan {scan:.0} ms, {n} rows: first {first:.2} ms, then {:.3} ms each", t.files().len(), ms(s) / 10.0);
    }
}
