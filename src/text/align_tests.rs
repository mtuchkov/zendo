use super::{LOOK, ToSource, align, first_at_or_after, to_shown, to_source};
use proptest::prelude::ProptestConfig;
use proptest::test_runner::RngSeed;
use proptest::{collection, option};
use std::env;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

// NOTE-28: the cursor stays on the same char between read and write mode.
#[test]
fn markup_and_decoration_are_skipped() {
    let src = chars("- an **owner** of `x`");
    let shown = chars("• an owner of  x ");
    let map = align(&shown, &src);
    let i = shown.iter().position(|c| *c == 'w').unwrap();
    assert_eq!(src[to_source(&map, i, src.len())], 'w');
    let j = src.iter().position(|c| *c == 'x').unwrap();
    assert_eq!(shown[to_shown(&map, j)], 'x');
    // The bullet maps to the first word after it.
    assert_eq!(src[to_source(&map, 0, src.len())], 'a');
}

#[test]
fn a_table_row_maps_cell_by_cell() {
    let src = chars("| Warm | 31–180 days |");
    let shown = chars("│ Warm │ 31–180 days │");
    let map = align(&shown, &src);
    let i = shown.iter().position(|c| *c == '3').unwrap();
    assert_eq!(src[to_source(&map, i, src.len())], '3');
}

// NOTE-28, NOTE-31: past a link with a URL of thousands of chars, the chars after it map to their
// own place in the source.
#[test]
fn a_char_past_a_long_url_maps_to_its_place() {
    let url = "x".repeat(3000);
    let src = chars(&format!(
        "see the [spec](http://e.org/{url}) and more words here"
    ));
    let shown = chars("see the spec and more words here");
    let map = align(&shown, &src);
    let i = shown.iter().collect::<String>().find("words").unwrap();
    let j = to_source(&map, i, src.len());
    assert_eq!(src[j..j + 5].iter().collect::<String>(), "words");
}

// BUDGET-1: the index of the far look answers as the scan: the first place at or after the match
// so far, not the first or the last place of the word.
#[test]
fn the_index_gives_the_first_place_at_or_after() {
    let places = [2, 9, 30, 41];
    assert_eq!(first_at_or_after(&places, 0), Some(2));
    assert_eq!(first_at_or_after(&places, 9), Some(9));
    assert_eq!(first_at_or_after(&places, 10), Some(30));
    assert_eq!(first_at_or_after(&places, 42), None);
}

/// The far look as one scan of the source from `j`: what the index must answer.
fn scan_align(shown: &[char], source: &[char]) -> Vec<Option<usize>> {
    let mut j = 0;
    (0..shown.len())
        .map(|i| {
            let c = shown[i];
            let look = if c.is_whitespace() { 1 } else { LOOK };
            let near = (j..source.len().min(j + look)).find(|k| source[*k] == c);
            let word = &shown[i..shown.len().min(i + 4)];
            let far = || {
                (word.len() == 4 && !c.is_whitespace())
                    .then(|| {
                        source[j.min(source.len())..]
                            .windows(4)
                            .position(|w| w == word)
                            .map(|k| j + k)
                    })
                    .flatten()
            };
            let hit = near.or_else(far);
            if let Some(k) = hit {
                j = k + 1;
            }
            hit
        })
        .collect()
}

proptest::proptest! {
    #![proptest_config(ProptestConfig { cases: 2000, failure_persistence: None, rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)), ..ProptestConfig::default() })]

    // BUDGET-1, NOTE-28: the far look with its index gives the answer of a scan of the source.
    #[test]
    fn the_far_look_answers_as_a_scan(shown in "[ab │•x ]{0,60}", source in "[ab *x\\[\\]()]{0,400}") {
        let (shown, source): (Vec<char>, Vec<char>) = (shown.chars().collect(), source.chars().collect());
        proptest::prop_assert_eq!(align(&shown, &source), scan_align(&shown, &source));
    }
}

proptest::proptest! {
    #![proptest_config(ProptestConfig { cases: 2000, failure_persistence: None, rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)), ..ProptestConfig::default() })]

    // BUDGET-1: the source of shown chars at growing places, with pointers that move forward, is
    // `to_source` of each.
    #[test]
    fn to_source_forward_is_to_source(map in collection::vec(option::of(0usize..50), 0..40), len in 0usize..60, places in collection::vec(0usize..45, 0..20)) {
        let mut places = places;
        places.sort_unstable();
        let mut forward = ToSource::new(&map, len);
        for i in places {
            proptest::prop_assert_eq!(forward.at(i), to_source(&map, i, len));
        }
    }
}
