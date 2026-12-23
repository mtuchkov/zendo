use std::env;
use std::path::PathBuf;
use std::time::Instant;
use zendo::core::shared::tree::{Tree, View};
use zendo::runtime::platform::tree_git::perform;

/// The time of a scan of `SCAN_DIR` and of the rows of its frames (BUDGET-1), by hand:
/// `SCAN_DIR=<repo> cargo test --release --test zz_scan -- --ignored --nocapture`.
#[test]
#[ignore]
fn scan_time() {
    let root = PathBuf::from(env::var("SCAN_DIR").unwrap());
    for (view, find, open) in [
        (View::Docs, None, false),
        (View::Text, None, false),
        (View::Text, None, true),
        (View::Text, Some("a"), false),
        (View::Text, Some("main rs"), false),
    ] {
        let mut t = Tree::default();
        t.view = view;
        let s = Instant::now();
        let scan = t.scan(&root).expect("a scan to do");
        t.scanned(perform(scan), Instant::now());
        let scan = s.elapsed().as_secs_f64() * 1e3;
        t.find = find.map(Into::into);
        if open {
            t.expand_all();
        }
        let ms = |s: Instant| s.elapsed().as_secs_f64() * 1e3;
        let s = Instant::now();
        t.settle();
        let n = t.rows().len();
        let first = ms(s);
        let s = Instant::now();
        (0..10).for_each(|_| drop(t.rows()));
        println!(
            "{view:?} {find:?} open {open}: {} files, scan {scan:.0} ms, {n} rows: first {first:.2} ms, then {:.3} ms each",
            t.files().len(),
            ms(s) / 10.0
        );
    }
}
