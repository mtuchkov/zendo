//! The wrap of styled text: a word longer than a row breaks between grapheme clusters.
use super::{wrap_filled, wrap_rows, wrap_with};
use crate::text::ink::{Ink, piece};
use crate::text::rejoin::{Cont, Part, joined};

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

/// The rows of `text` that `wrap_rows` makes at `width` with the hang `first` and `rest`, and the
/// text of them that a copy gives.
fn marked(text: &str, width: usize, first: &str, rest: &str) -> (Vec<Option<Cont>>, String) {
    let rows = wrap_rows(vec![piece(text, Ink::default())], width, first, rest);
    let parts: Vec<Part> = rows.iter().map(|r| Part::whole(&r.text, r.cont)).collect();
    (rows.iter().map(|r| r.cont).collect(), joined(&parts))
}

// PANES-70: the wrap tells how each row continues the row above it: after a break at a space, with
// that space; after a cut inside a long path, with nothing; a line break of the text starts a line.
// The rows join back to the text.
#[test]
fn the_wrap_tells_how_each_row_continues_the_row_above() {
    let space = |above, lead| {
        Some(Cont {
            above,
            lead,
            space: true,
        })
    };
    let cut = |above, lead| {
        Some(Cont {
            above,
            lead,
            space: false,
        })
    };
    let (conts, text) = marked("one two three four", 9, "", "");
    assert_eq!(conts, vec![None, space(7, 0), space(5, 0)]);
    assert_eq!(text, "one two three four");
    let path = "/a/very/long/path/to/the/file.md";
    let (conts, text) = marked(&format!("see {path} now"), 12, "• ", "  ");
    assert_eq!(text, format!("• see {path} now"));
    assert_eq!(conts[1], space(5, 2), "the path starts on a row of its own");
    assert_eq!(
        conts[2],
        cut(12, 2),
        "the path is cut at the end of the row"
    );
    let (conts, text) = marked("first line\nsecond", 40, "", "");
    assert_eq!(
        (conts, text.as_str()),
        (vec![None, None], "first line\nsecond")
    );
}

// PANES-70: a token with no space that the wrap cuts over rows, such as a run of ideographs, joins
// with nothing.
#[test]
fn a_cut_token_of_ideographs_joins_with_nothing() {
    let text = "漢字".repeat(8);
    let rows = super::wrap_marked(vec![(text.clone(), ())], 10, "", "").1;
    assert!(
        rows.iter().skip(1).all(|c| c.is_some_and(|c| !c.space)),
        "{rows:?}"
    );
}

// PANES-70: in a row narrower than the hang, a row that holds only the hang is no break at a space:
// the rows join back to the text with no stray space.
#[test]
fn a_row_of_only_the_hang_is_no_break_at_a_space() {
    let (conts, text) = marked("abc def", 3, "", "    ");
    assert_eq!(text, "abc def", "{conts:?}");
}
