use super::*;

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
    let src = chars(&format!("see the [spec](http://e.org/{url}) and more words here"));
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
