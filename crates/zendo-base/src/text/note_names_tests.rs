use super::{slug, strip_date, tags_in, title_of};

#[test]
fn slug_is_short_and_clean() {
    assert_eq!(
        slug("Event log as the source of truth!"),
        "event-log-as-the-source-of-truth"
    );
    assert_eq!(slug("  Read  replicas / reports "), "read-replicas-reports");
    assert_eq!(slug("Кэш и TTL"), "кэш-и-ttl");
}

#[test]
fn date_prefix_is_removed() {
    assert_eq!(strip_date("2026-11-11-outbox-pattern"), "outbox-pattern");
    assert_eq!(strip_date("outbox-pattern"), "outbox-pattern");
}

#[test]
fn title_and_tags() {
    let body = "# Event log\n\n#orders and #consistency, see #42\n## Decision #not-a-tag\n```\n#nope\n```\n";
    assert_eq!(title_of(body).as_deref(), Some("Event log"));
    assert_eq!(tags_in(body), vec!["orders", "consistency"]);
}

// NOTE-54, NOTE-13: a `#word` in a block of tildes, or after a fence of three backticks in a block of
// four, is code and no tag.
#[test]
fn no_tags_in_each_form_of_fence() {
    assert_eq!(tags_in("~~~c\n#include x\n~~~\n#real"), vec!["real"]);
    assert_eq!(tags_in("````\n```\n#x\n```\n````\n#y"), vec!["y"]);
    assert_eq!(tags_in("```\n#a\n```rust\n#b\n```\n#c"), vec!["c"]);
}
