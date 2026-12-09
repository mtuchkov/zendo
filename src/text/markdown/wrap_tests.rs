//! The wrap of styled text: a word longer than a row breaks between grapheme clusters.
use super::*;

/// The rows of `text` wrapped to `width` cells, as text.
fn rows(text: &str, width: usize) -> Vec<String> {
    wrap_with(vec![(text.to_string(), ())], width, "", "").into_iter().map(|row| row.into_iter().map(|(t, ())| t).collect()).collect()
}

// WRITE-20, MODEL-7 (A7R-32): a hard break keeps each ZWJ sequence and each flag pair whole, and
// counts the cells that a cluster takes.
#[test]
fn a_hard_break_keeps_clusters_whole() {
    let family = "👨\u{200d}👩\u{200d}👧";
    let rows_of_families = rows(&family.repeat(20), 9);
    assert!(rows_of_families.iter().all(|row| row.replace(family, "").is_empty()), "{rows_of_families:?}");
    assert_eq!(rows_of_families[0].matches(family).count(), 4, "a family takes 2 cells: {rows_of_families:?}");
    let flag = "🇩🇪";
    let rows_of_flags = rows(&flag.repeat(20), 5);
    assert!(rows_of_flags.iter().all(|row| row.replace(flag, "").is_empty()), "{rows_of_flags:?}");
    assert_eq!(rows_of_flags.concat(), flag.repeat(20));
}
