//! The wrap of styled text: a word longer than a row breaks between grapheme clusters.
use super::{wrap_filled, wrap_with};

/// The rows of `text` wrapped to `width` cells, as text.
fn rows(text: &str, width: usize) -> Vec<String> {
    wrap_with(vec![(text.to_string(), ())], width, "", "")
        .into_iter()
        .map(|row| row.into_iter().map(|(t, ())| t).collect())
        .collect()
}

// WRITE-20, MODEL-7 (A7R-32): a hard break keeps each ZWJ sequence and each flag pair whole, and
// counts the cells that a cluster takes.
#[test]
fn a_hard_break_keeps_clusters_whole() {
    let family = "👨\u{200d}👩\u{200d}👧";
    let rows_of_families = rows(&family.repeat(20), 9);
    assert!(
        rows_of_families
            .iter()
            .all(|row| row.replace(family, "").is_empty()),
        "{rows_of_families:?}"
    );
    assert_eq!(
        rows_of_families[0].matches(family).count(),
        4,
        "a family takes 2 cells: {rows_of_families:?}"
    );
    let flag = "🇩🇪";
    let rows_of_flags = rows(&flag.repeat(20), 5);
    assert!(
        rows_of_flags
            .iter()
            .all(|row| row.replace(flag, "").is_empty()),
        "{rows_of_flags:?}"
    );
    assert_eq!(rows_of_flags.concat(), flag.repeat(20));
}

// WRITE-20 (A7R-41): `wrap_filled` breaks as type does (UAX #14): between two wide clusters, as two
// ideographs are, at the cluster that no longer fits, and inside another token only when the token
// is wider than a whole row, which then starts on the row that it comes to. A word that fits a
// row, also one exactly a row wide, moves whole to the next row. `wrap_with` still moves a long
// token (a long link of the chat starts on a row of its own).
#[test]
fn a_filled_wrap_breaks_between_ideographs_and_keeps_words() {
    let filled = |text: &str, width: usize| -> Vec<String> {
        wrap_filled(vec![(text.to_string(), ())], width, "", "")
            .into_iter()
            .map(|row| row.into_iter().map(|(t, ())| t).collect())
            .collect()
    };
    let long = "漢".repeat(8);
    assert_eq!(
        filled(&format!("Name: {long}"), 10),
        ["Name: 漢漢", "漢漢漢漢漢", "漢"]
    );
    assert_eq!(
        rows(&format!("Name: {long}"), 10),
        ["Name: ", "漢漢漢漢漢", "漢漢漢"]
    );
    assert_eq!(filled("Name: 漢漢漢", 10), ["Name: 漢漢", "漢"]);
    assert_eq!(filled("Name: ab漢字漢", 10), ["Name: ab漢", "字漢"]);
    assert_eq!(
        filled("Name: abc漢字", 10),
        ["Name: ", "abc漢字"],
        "no break between a letter and an ideograph"
    );
    assert_eq!(
        filled("Name: abcdefghijkl", 10),
        ["Name: abcd", "efghijkl"],
        "a word wider than a row"
    );
    assert_eq!(
        filled("Name: is 漢字漢字", 12),
        ["Name: is 漢", "字漢字"],
        "English, then Chinese"
    );
    assert_eq!(filled("Name: ordinary", 10), ["Name: ", "ordinary"]);
    assert_eq!(
        filled("Name:\na 漢漢漢漢漢漢", 10),
        ["Name:", "a 漢漢漢漢", "漢漢"]
    );
    assert_eq!(
        filled("Name:\nab abcdefghij", 10),
        ["Name:", "ab ", "abcdefghij"]
    );
    assert_eq!(
        filled("Name:\nab ordinary", 10),
        ["Name:", "ab ", "ordinary"]
    );
}

// WRITE-20 (A7R-60): `wrap_filled` keeps the rules of CJK type (UAX #14 LB13, LB14, LB21): no row
// starts with a closing mark, `ー` or a small kana, and no row ends with an opening bracket; the
// break moves back a cluster, also in a token wider than a whole row.
#[test]
fn a_filled_wrap_starts_no_row_with_a_closing_mark() {
    let filled = |text: &str, width: usize| -> Vec<String> {
        wrap_filled(vec![(text.to_string(), ())], width, "", "")
            .into_iter()
            .map(|row| row.into_iter().map(|(t, ())| t).collect())
            .collect()
    };
    assert_eq!(filled("Name: 漢字，漢字", 10), ["Name: 漢", "字，漢字"]);
    assert_eq!(filled("Name: 漢「字」漢", 10), ["Name: 漢", "「字」漢"]);
    assert_eq!(filled("Name: ラーメン", 8), ["Name: ", "ラーメン"]);
    assert_eq!(
        filled("Name: 漢字漢字漢字漢，字", 10),
        ["Name: 漢字", "漢字漢字", "漢，字"]
    );
    // A token wider than a row with no allowed break in the rest of the row moves to the next row
    // and breaks there; only a full row with no allowed break cuts at any cluster, with no loop and
    // no empty row.
    assert_eq!(
        filled("Name: 漢」」漢字漢字漢字", 10),
        ["Name: ", "漢」」漢字", "漢字漢字"]
    );
    assert_eq!(
        filled(&format!("Name: {}", "」".repeat(12)), 10),
        ["Name: ", "」」」」」", "」」」」」", "」」"]
    );
    let named: Vec<String> = wrap_filled(vec![("漢」」」漢".to_string(), ())], 10, "Name: ", "")
        .into_iter()
        .map(|row| row.into_iter().map(|(t, ())| t).collect())
        .collect();
    assert_eq!(
        named,
        ["Name: ", "漢」」」漢"],
        "a token that fits a row moves past a wide name"
    );
}

// WRITE-20 (A7R-70): the iteration marks, the sound marks, the small katakana and the closing
// quotes start no row, and the opening quote ends none.
#[test]
fn a_filled_wrap_keeps_each_mark_of_cjk_type() {
    let filled = |text: &str| -> Vec<String> {
        wrap_filled(vec![(text.to_string(), ())], 10, "", "")
            .into_iter()
            .map(|row| row.into_iter().map(|(t, ())| t).collect())
            .collect()
    };
    // A7R-81: also the white brackets, `゠` and the small comma and full stop.
    for mark in "ゝゞヽヾ〻゛゜ㇰㇱㇲㇳㇴㇵㇶㇷㇸㇹㇺㇻㇼㇽㇾㇿ〞〟〛｠゠﹐﹒".chars()
    {
        assert_eq!(
            filled(&format!("Name: 漢字{mark}漢")),
            ["Name: 漢".to_string(), format!("字{mark}漢")],
            "{mark}"
        );
    }
    for mark in "〝〚｟".chars() {
        assert_eq!(
            filled(&format!("Name: 漢{mark}字漢")),
            ["Name: 漢".to_string(), format!("{mark}字漢")],
            "{mark}"
        );
    }
}

// WRITE-20 (A7R-80): in a token wider than a row, Latin text between ideographs stays whole: a row
// breaks beside an ideograph, not between two narrow clusters, unless the Latin run is itself
// wider than a row.
#[test]
fn a_filled_wrap_keeps_a_latin_word_inside_chinese_text() {
    let filled = |text: &str| -> Vec<String> {
        wrap_filled(vec![(text.to_string(), ())], 10, "", "")
            .into_iter()
            .map(|row| row.into_iter().map(|(t, ())| t).collect())
            .collect()
    };
    assert_eq!(
        filled("漢字漢字abcdefgh漢字"),
        ["漢字漢字", "abcdefgh漢", "字"]
    );
    assert_eq!(
        filled("漢字abcdefghijkl漢字"),
        ["漢字", "abcdefghij", "kl漢字"]
    );
    // A7R-90: a Latin run wider than a row before ideographs is cut on the row that it comes to,
    // as a move would cut it too.
    assert_eq!(
        filled("Name: abcdefghijklmnop漢字"),
        ["Name: abcd", "efghijklmn", "op漢字"]
    );
    // A7R-100: a Latin word that a whole row can hold before its ideographs moves whole.
    assert_eq!(
        filled("Name: abcdefgh漢字漢字"),
        ["Name: ", "abcdefgh漢", "字漢字"]
    );
}
