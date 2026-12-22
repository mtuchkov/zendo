//! The references of the acceptance test of the time budget. The reference of a step is its
//! longest cycle on `main`, rounded up to the next whole millisecond; its gate is the reference
//! +20 %. A step fails when its longest cycle, the best of up to three runs, is above its gate; a
//! step faster than its reference by a whole millisecond or more asks for a lower reference and
//! does not fail. The numbers come from `.githooks/perf-compare.sh origin/main` on a quiet machine
//! (2026-12-16, main 31f37065, the other sessions paused, exactly three runs on each side): the
//! best of the three runs of each step is in the comment of its line.
//! The step `start` has no reference. A change that makes a step faster on purpose lowers its
//! reference here, measured again on a quiet machine (`.githooks/perf-compare.sh`).

/// The references: test, step, reference in whole milliseconds.
const REFERENCE: [(&str, &str, u64); 33] = [
    ("perf-document-10-mb", "open", 1),         // 852 us
    ("perf-document-10-mb", "read_wheel", 1),   // 776 us
    ("perf-document-10-mb", "read_pages", 1),   // 859 us
    ("perf-document-10-mb", "read_ends", 1),    // 770 us
    ("perf-document-10-mb", "write_on", 1),     // 482 us
    ("perf-document-10-mb", "write_wheel", 1),  // 600 us
    ("perf-document-10-mb", "write_pages", 1),  // 736 us
    ("perf-document-10-mb", "write_ends", 1),   // 477 us
    ("perf-document-10-mb", "write_type", 1),   // 489 us
    ("perf-document-10-mb", "write_save", 1),   // 665 us
    ("perf-document-50-mb", "open", 1),         // 797 us
    ("perf-document-50-mb", "read_wheel", 1),   // 595 us
    ("perf-document-50-mb", "read_pages", 1),   // 743 us
    ("perf-document-50-mb", "read_ends", 1),    // 742 us
    ("perf-document-50-mb", "write_on", 1),     // 490 us
    ("perf-document-50-mb", "write_wheel", 1),  // 596 us
    ("perf-document-50-mb", "write_pages", 1),  // 675 us
    ("perf-document-50-mb", "write_ends", 1),   // 466 us
    ("perf-document-50-mb", "write_type", 1),   // 473 us
    ("perf-document-50-mb", "write_save", 1),   // 652 us
    ("perf-transcript", "chat_open", 9),        // 8,486 us
    ("perf-transcript", "chat_stream", 4),      // 3,929 us
    ("perf-transcript", "chat_wheel", 4),       // 3,726 us
    ("perf-transcript", "chat_pages", 5),       // 4,303 us
    ("perf-transcript", "transcript_on", 4),    // 3,446 us
    ("perf-transcript", "transcript_ends", 5),  // 4,662 us
    ("perf-transcript", "transcript_wheel", 4), // 3,108 us
    ("perf-transcript", "transcript_pages", 7), // 6,079 us
    ("perf-tree", "tree_open", 1),              // 643 us
    ("perf-tree", "tree_scan", 1),              // 678 us
    ("perf-tree", "tree_expand", 12),           // 11,773 us
    ("perf-tree", "tree_ends", 1),              // 588 us
    ("perf-tree", "tree_rows", 1),              // 673 us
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
        Bound {
            reference: millis * 1_000,
            gate: millis * 1_200,
        }
    }
}

/// The steps of the test `test` in the table, with their bounds.
pub(super) fn listed(test: &str) -> Vec<(&'static str, Bound)> {
    REFERENCE
        .iter()
        .filter(|(t, ..)| *t == test)
        .map(|(_, step, millis)| (*step, Bound::of_millis(*millis)))
        .collect()
}

/// The bound of the step `step` of the test `test`.
pub(super) fn bound(test: &str, step: &str) -> Option<Bound> {
    REFERENCE
        .iter()
        .find(|(t, s, _)| *t == test && *s == step)
        .map(|(_, _, millis)| Bound::of_millis(*millis))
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
    if reference == 0 {
        0.0
    } else {
        (value as f64 - reference as f64) * 100.0 / reference as f64
    }
}
