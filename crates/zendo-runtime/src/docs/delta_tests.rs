use super::{Hue, Ink, Tag, compute, rows};
use crate::text::ink;

#[test]
fn counts_and_numbers() {
    let d = compute("a\nb\nc\n", "a\nB x\nc\nd\n", 1);
    assert_eq!((d.added, d.removed), (2, 1));
    let del = d.rows.iter().find(|r| r.tag == Tag::Del).unwrap();
    assert_eq!(del.old, Some(2));
    let add = d.rows.iter().find(|r| r.tag == Tag::Add).unwrap();
    assert_eq!(add.new, Some(2));
}

#[test]
fn changed_words_are_marked() {
    let d = compute(
        "the relay shall publish each row\n",
        "the relay shall publish each log row\n",
        0,
    );
    let add = d.rows.iter().find(|r| r.tag == Tag::Add).unwrap();
    let emph: String = add
        .parts
        .iter()
        .filter(|(e, _)| *e)
        .map(|(_, s)| s.as_str())
        .collect();
    assert!(emph.contains("log"), "{:?}", add.parts);
    assert!(!emph.contains("relay"));
}

#[test]
fn far_changes_get_a_gap() {
    let old: String = (1..=20).map(|i| format!("l{i}\n")).collect();
    let new = old.replace("l2\n", "x\n").replace("l18\n", "y\n");
    let d = compute(&old, &new, 1);
    assert!(d.rows.iter().any(|r| r.tag == Tag::Gap));
}

// WORK-5, MODEL-7: the rows of an added and a removed line fill the width, with no theme.
#[test]
fn rows_fill_the_width() {
    let d = compute("a\n", "b\n", 0);
    for row in rows(&d, 30) {
        assert_eq!(row.width(), 30, "{row:?}");
    }
}

// WORK-5: the changed words of a changed line are bold on the stronger background of their side;
// the words that stay are on the background of the line, and a line that stays has none.
#[test]
fn the_changed_words_have_the_stronger_background() {
    let d = compute(
        "same\nthe relay shall publish each row\n",
        "same\nthe relay shall publish each log row\n",
        1,
    );
    let rows = rows(&d, 60);
    let ink_of = |row: &ink::Row, word: &str| {
        let at = row
            .text
            .chars()
            .collect::<String>()
            .find(word)
            .map(|b| row.text[..b].chars().count())
            .expect("the word");
        row.inks
            .iter()
            .find(|r| r.0 <= at && at < r.1)
            .map(|r| r.2)
            .expect("an ink")
    };
    let add = rows
        .iter()
        .find(|r| r.text.contains(" + "))
        .expect("the added line");
    assert_eq!(ink_of(add, "log"), Ink::of(Hue::Fg).bg(Hue::AddEm).bold());
    assert_eq!(ink_of(add, "relay"), Ink::of(Hue::Fg).bg(Hue::AddBg));
    let del = rows
        .iter()
        .find(|r| r.text.contains(" - "))
        .expect("the removed line");
    assert_eq!(ink_of(del, "relay"), Ink::of(Hue::Fg).bg(Hue::DelBg));
    let same = rows
        .iter()
        .find(|r| r.text.contains("same"))
        .expect("the line that stays");
    assert_eq!(ink_of(same, "same"), Ink::of(Hue::Fg));
}
