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

// NOTE-10 (#74): the title of a note with front matter is its first `# ` line after the front
// matter; a note without one has none.
#[test]
fn the_title_comes_after_the_front_matter() {
    assert_eq!(
        title_of("---\ntitle: x\n---\n\n# zendo\n\ntext\n").as_deref(),
        Some("zendo")
    );
    assert_eq!(title_of("---\ntitle: x\n---\ntext\n# late\n"), None);
    assert_eq!(title_of("---\nunclosed\n# zendo\n"), None);
}
