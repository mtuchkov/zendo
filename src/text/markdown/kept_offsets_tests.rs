use super::{Offsets, add};
use proptest::prelude::{ProptestConfig, Strategy, prop, prop_assert_eq, prop_oneof, proptest};
use proptest::test_runner::RngSeed;
use std::env;

/// One change of the sums: a splice, a cut, sums at the end, a shift from an entry, rows added.
#[derive(Clone, Debug)]
enum Op {
    Splice(usize, usize, Vec<(usize, usize, usize)>),
    Truncate(usize),
    Extend(Vec<(usize, usize, usize)>),
    Shift(usize, (usize, usize, usize)),
    Rows(usize, usize, isize),
}

fn sums() -> impl Strategy<Value = (usize, usize, usize)> {
    (0usize..1000, 0usize..1000, 0usize..1000)
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        (0usize..40, 0usize..5, prop::collection::vec(sums(), 0..5))
            .prop_map(|(a, n, m)| Op::Splice(a, n, m)),
        (0usize..40).prop_map(Op::Truncate),
        prop::collection::vec(sums(), 0..5).prop_map(Op::Extend),
        (0usize..40, sums()).prop_map(|(j, d)| Op::Shift(j, d)),
        (0usize..40, 0usize..5, -50isize..50).prop_map(|(a, n, d)| Op::Rows(a, n, d)),
    ]
}

/// The op `op` on the sums `o` and on the plain list `want`.
fn apply(o: &mut Offsets, want: &mut Vec<(usize, usize, usize)>, op: Op) {
    let clamp = |a: usize, n: usize, len: usize| a.min(len)..(a + n).min(len);
    match op {
        Op::Splice(a, n, m) => {
            let r = clamp(a, n, want.len());
            want.splice(r.clone(), m.iter().copied());
            o.splice(r, m.into_iter());
        }
        Op::Truncate(n) => {
            let n = n.max(1);
            want.truncate(n);
            o.truncate(n);
        }
        Op::Extend(m) => {
            want.extend(m.iter().copied());
            o.extend(m.into_iter());
        }
        Op::Shift(j, d) => {
            want.iter_mut().skip(j).for_each(|s| *s = add(*s, d));
            o.shift_from(j, d);
        }
        Op::Rows(a, n, d) => {
            let r = clamp(a, n, want.len());
            want[r.clone()]
                .iter_mut()
                .for_each(|s| s.1 = s.1.wrapping_add_signed(d));
            o.add_rows(r, d);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // D17-5, BUDGET-1: the sums with a shift that waits read as a plain list of the sums after any
    // splice, cut, extension, shift from an entry and change of rows.
    #[test]
    fn the_sums_with_a_waiting_shift_read_as_a_plain_list(ops in prop::collection::vec(op(), 0..30)) {
        let (mut o, mut want) = (Offsets::new(), vec![(0, 0, 0)]);
        for op in ops {
            apply(&mut o, &mut want, op);
            prop_assert_eq!(o.len(), want.len());
            prop_assert_eq!(o.range(0..o.len()).collect::<Vec<_>>(), want.clone());
        }
    }
}

// BUDGET-1: a shift from a block near the last shift, or near the end, writes only the entries
// between: the work of a page down or of the end of a long note does not grow with its length.
#[test]
fn a_shift_near_the_last_one_writes_only_the_entries_between() {
    let work = |n: usize| {
        let mut o = Offsets::new();
        o.extend((1..n).map(|i| (i, i, i)));
        let before = super::worked();
        o.shift_from(100, (1, 2, 3));
        o.shift_from(150, (1, 1, 1));
        o.shift_from(n - 20, (2, 2, 2));
        o.shift_from(120, (0, 5, 0));
        assert_eq!(o.get(n - 1), (n - 1 + 4, n - 1 + 10, n - 1 + 6));
        super::worked() - before
    };
    let (short, long) = (work(10_000), work(100_000));
    assert!(short <= 200, "the entries between the shifts: {short}");
    assert_eq!(short, long, "the same work in a list ten times as long");
}
