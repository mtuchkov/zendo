//! The shared start and end of two texts, a scan of their bytes in blocks (C31).

/// The bytes that two texts compare at once: whole blocks first, then byte by byte in the block
/// where they differ.
const BLOCK: usize = 4096;

/// The number of the first bytes that `x` and `y` share.
pub(super) fn same_start(x: &[u8], y: &[u8]) -> usize {
    let n = x.len().min(y.len());
    let mut at = 0;
    while at + BLOCK <= n && x[at..at + BLOCK] == y[at..at + BLOCK] {
        at += BLOCK;
    }
    at + x[at..n].iter().zip(&y[at..n]).take_while(|(p, q)| p == q).count()
}

/// The number of the last bytes that `x` and `y` share.
pub(super) fn same_end(x: &[u8], y: &[u8]) -> usize {
    let n = x.len().min(y.len());
    let (x, y) = (&x[x.len() - n..], &y[y.len() - n..]);
    let mut kept = 0;
    while kept + BLOCK <= n && x[n - kept - BLOCK..n - kept] == y[n - kept - BLOCK..n - kept] {
        kept += BLOCK;
    }
    kept + x[..n - kept].iter().rev().zip(y[..n - kept].iter().rev()).take_while(|(p, q)| p == q).count()
}
