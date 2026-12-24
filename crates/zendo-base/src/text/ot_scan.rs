//! The shared start and end of two texts, a scan of their bytes in blocks (C31).
use super::Op;
use std::cell;

/// The bytes that two texts compare at once: whole blocks first, then byte by byte in the block
/// where they differ.
const BLOCK: usize = 4096;

thread_local! {
    static SCANNED: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The bytes that the diffs compared or counted the chars of on this thread: a test sees that a
/// save scans only what it changed (BUDGET-1).
pub fn bytes_scanned() -> usize {
    SCANNED.get()
}

fn scanned(bytes: usize) {
    SCANNED.set(SCANNED.get() + bytes);
}

/// The chars of `text`, counted.
fn chars(text: &str) -> usize {
    scanned(text.len());
    text.chars().count()
}

/// The number of the first bytes that `x` and `y` share.
pub(super) fn same_start(x: &[u8], y: &[u8]) -> usize {
    let n = x.len().min(y.len());
    let mut at = 0;
    while at + BLOCK <= n && x[at..at + BLOCK] == y[at..at + BLOCK] {
        at += BLOCK;
    }
    let same = at
        + x[at..n]
            .iter()
            .zip(&y[at..n])
            .take_while(|(p, q)| p == q)
            .count();
    scanned(same);
    same
}

/// The number of the last bytes that `x` and `y` share.
pub(super) fn same_end(x: &[u8], y: &[u8]) -> usize {
    let n = x.len().min(y.len());
    let (x, y) = (&x[x.len() - n..], &y[y.len() - n..]);
    let mut kept = 0;
    while kept + BLOCK <= n && x[n - kept - BLOCK..n - kept] == y[n - kept - BLOCK..n - kept] {
        kept += BLOCK;
    }
    let same = kept
        + x[..n - kept]
            .iter()
            .rev()
            .zip(y[..n - kept].iter().rev())
            .take_while(|(p, q)| p == q)
            .count();
    scanned(same);
    same
}

impl Op {
    /// The operation of `diff`, when the first `start` bytes and the last `end` bytes of `a` are
    /// known to be the ones of `b`: the scans begin after them, so a save scans only the bytes that
    /// it changed (BUDGET-1). The operation is the one of `diff`.
    pub fn diff_known(a: &str, b: &str, known: (usize, usize)) -> Op {
        Op::diff_counted(a, b, known, None).0
    }

    /// The operation of `diff_known`, and the chars of `b`. With `all`, the chars of `a`, the chars
    /// that the operation keeps are counted at the shorter end of `a` and between the ends, with no
    /// count of the longer end (BUDGET-1).
    pub fn diff_counted(
        a: &str,
        b: &str,
        (start, end): (usize, usize),
        all: Option<usize>,
    ) -> (Op, usize) {
        let (x, y) = (a.as_bytes(), b.as_bytes());
        let start = start.min(x.len()).min(y.len());
        debug_assert!(x[..start] == y[..start], "the known start is the same");
        let mut pre = start + same_start(&x[start..], &y[start..]);
        while !(a.is_char_boundary(pre) && b.is_char_boundary(pre)) {
            pre -= 1;
        }
        let most = x.len().min(y.len()) - pre;
        let end = end.min(most);
        debug_assert!(
            x[x.len() - end..] == y[y.len() - end..],
            "the known end is the same"
        );
        let mut suf = end
            + same_end(
                &x[x.len() - most..x.len() - end],
                &y[y.len() - most..y.len() - end],
            );
        while !(a.is_char_boundary(x.len() - suf) && b.is_char_boundary(y.len() - suf)) {
            suf -= 1;
        }
        let (head, gone, tail, added) = (
            &a[..pre],
            &a[pre..x.len() - suf],
            &a[x.len() - suf..],
            &b[pre..y.len() - suf],
        );
        let (kept_head, kept_tail) = match all {
            Some(all) if head.len() > tail.len() => {
                let kept_tail = chars(tail);
                (all - kept_tail - chars(gone), kept_tail)
            }
            Some(all) => {
                let kept_head = chars(head);
                (kept_head, all - kept_head - chars(gone))
            }
            None => (chars(head), chars(tail)),
        };
        debug_assert!(
            kept_head == head.chars().count() && kept_tail == tail.chars().count(),
            "the chars of `a` are its chars"
        );
        let mut op = Op::default();
        op.retain(kept_head);
        op.insert(added);
        op.delete(gone);
        op.retain(kept_tail);
        (op, kept_head + chars(added) + kept_tail)
    }
}
