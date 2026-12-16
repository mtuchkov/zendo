//! The references of the acceptance test of the time budget. The reference of a step is its
//! longest cycle on `main`, rounded up to the next whole millisecond; its gate is the reference
//! +20 %. A step fails when its longest cycle, the best of up to three runs, is above its gate; a
//! step faster than its reference by a whole millisecond or more asks for a lower reference and
//! does not fail. The numbers come from a measurement of `main` on a quiet machine (2026-12-16),
//! with an earlier version of this test, whose first steps also held the start of the app: the
//! least of the runs of each step is in the comment of its line, and the documents had one run.
//! The step `start` has no reference. A change that makes a step faster on purpose lowers its
//! reference here, measured again on a quiet machine (`.githooks/perf-compare.sh`).

/// The references: test, step, reference in whole milliseconds.
const REFERENCE: [(&str, &str, u64); 33] = [
    ("perf-document-10-mb", "open", 2),        // 1,371 us
    ("perf-document-10-mb", "read_wheel", 1),  // 696 us
    ("perf-document-10-mb", "read_pages", 1),  // 802 us
    ("perf-document-10-mb", "read_ends", 1),   // 657 us
    ("perf-document-10-mb", "write_on", 1),    // 457 us
    ("perf-document-10-mb", "write_wheel", 1), // 548 us
    ("perf-document-10-mb", "write_pages", 1), // 659 us
    ("perf-document-10-mb", "write_ends", 1),  // 449 us
    ("perf-document-10-mb", "write_type", 1),  // 541 us
    ("perf-document-10-mb", "write_save", 1),  // 541 us
    ("perf-document-50-mb", "open", 2),        // 1,367 us
    ("perf-document-50-mb", "read_wheel", 1),  // 600 us
    ("perf-document-50-mb", "read_pages", 1),  // 886 us
    ("perf-document-50-mb", "read_ends", 1),   // 704 us
    ("perf-document-50-mb", "write_on", 1),    // 459 us
    ("perf-document-50-mb", "write_wheel", 1), // 532 us
    ("perf-document-50-mb", "write_pages", 1), // 720 us
    ("perf-document-50-mb", "write_ends", 1),  // 429 us
    ("perf-document-50-mb", "write_type", 1),  // 471 us
    ("perf-document-50-mb", "write_save", 1),  // 471 us
    ("perf-transcript", "chat_open", 9),       // 8,374 us
    ("perf-transcript", "chat_stream", 4),     // 3,909 us
    ("perf-transcript", "chat_wheel", 4),      // 3,753 us
    ("perf-transcript", "chat_pages", 4),      // 3,775 us
    ("perf-transcript", "transcript_on", 4),   // 3,391 us
    ("perf-transcript", "transcript_ends", 5), // 4,093 us
    ("perf-transcript", "transcript_wheel", 3), // 2,985 us
    ("perf-transcript", "transcript_pages", 7), // 6,452 us
    ("perf-tree", "tree_open", 1),             // 970 us
    ("perf-tree", "tree_scan", 1),             // 646 us
    ("perf-tree", "tree_expand", 11),          // 10,124 us
    ("perf-tree", "tree_ends", 1),             // 594 us
    ("perf-tree", "tree_rows", 1),             // 621 us
];

/// The reference and the gate of a step, in microseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Bound {
    pub(super) reference: u64,
    pub(super) gate: u64,
}

impl Bound {
    /// The bound of a reference of `millis` whole milliseconds: the gate is 20 % above it.
    pub(super) fn of_millis(millis: u64) -> Bound {
        Bound { reference: millis * 1_000, gate: millis * 1_200 }
    }
}

/// The bound of the step `step` of the test `test`.
pub(super) fn bound(test: &str, step: &str) -> Option<Bound> {
    REFERENCE.iter().find(|(t, s, _)| *t == test && *s == step).map(|(_, _, millis)| Bound::of_millis(*millis))
}

/// How the longest cycle of a step compares with its bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    /// Faster than the reference by a whole millisecond or more: the reference can go down.
    Lower,
    Within,
    /// Above the gate.
    Over,
}

impl Verdict {
    /// The verdict of the longest cycle `cycle` against `bound`.
    pub(super) fn of(bound: Bound, cycle: u64) -> Verdict {
        if cycle > bound.gate {
            Verdict::Over
        } else if cycle + 1_000 <= bound.reference {
            Verdict::Lower
        } else {
            Verdict::Within
        }
    }

    pub(super) fn word(self) -> &'static str {
        match self {
            Verdict::Lower => "lower the reference",
            Verdict::Within => "within",
            Verdict::Over => "OVER its gate",
        }
    }
}

/// The change of `value` against `reference`, in percent.
pub(super) fn change(reference: u64, value: u64) -> f64 {
    if reference == 0 { 0.0 } else { (value as f64 - reference as f64) * 100.0 / reference as f64 }
}
