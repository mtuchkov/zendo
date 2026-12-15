use super::{Rng, Seed};

#[test]
fn same_seed_same_numbers() {
    // MSG-4: the core draws the same numbers from the same seed.
    let draw = |seed| {
        let mut rng = Rng::new(Seed(seed));
        (0..8).map(|_| rng.next_u64()).collect::<Vec<_>>()
    };
    assert_eq!(draw(7), draw(7));
    assert_ne!(draw(7), draw(8));
}

#[test]
fn within_stays_in_its_range() {
    // TEA-5: the sides and the places of the rectangles are drawn from a range, its ends too.
    let mut rng = Rng::new(Seed(1));
    assert!(
        (0..1000)
            .map(|_| rng.within(10..=12))
            .all(|n| (10..=12).contains(&n))
    );
    assert_eq!(rng.within(5..=5), 5);
}
