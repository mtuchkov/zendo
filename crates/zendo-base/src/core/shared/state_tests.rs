use super::State;

// CLAUDE-45, CLAUDE-71: the draft of the chat input of an older zendo, which kept a default
// question apart from the text, still reads: the text stays, the question goes (issue #78).
#[test]
fn a_draft_with_a_default_question_of_an_older_zendo_still_reads() {
    let text = r#"{"drafts": {"0": {"text": "mine", "default": "What changed?"}}}"#;
    let s: State = serde_json::from_str(text).expect("the state reads");
    assert_eq!(s.drafts[&0].text, "mine");
    assert!(!s.text().contains("What changed?"), "{}", s.text());
}

// PROFILE-10: a rename and a delete of a file reach its thread in every agent and every profile.
#[test]
fn a_rename_and_a_delete_reach_the_threads_of_every_profile() {
    let mut s = State::default();
    s.set_session("claude", "docs/a.md", "plain".into());
    s.set_session("claude --profile work", "docs/a.md", "of-work".into());
    assert!(s.move_note("docs/a.md", "docs/b.md"));
    let at = |s: &State, note: &str| {
        (
            s.session("claude", note),
            s.session("claude --profile work", note),
        )
    };
    assert_eq!(
        at(&s, "docs/b.md"),
        (Some("plain".into()), Some("of-work".into()))
    );
    assert_eq!(at(&s, "docs/a.md"), (None, None));
    assert!(
        !s.move_note("docs/x.md", "docs/y.md"),
        "a file without a thread"
    );
    s.forget_note("docs/b.md");
    assert_eq!(at(&s, "docs/b.md"), (None, None));
}
