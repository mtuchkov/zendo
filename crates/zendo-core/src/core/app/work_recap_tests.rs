//! What the prompt of the recap of a file asks Claude for.
use super::{GIT_CHANGES, recap_prompt};
use crate::core::shared::RecapInput;
use std::path::Path;

/// The prompt of the recap of a note with one new list item against git HEAD.
fn prompt_of_a_new_list() -> String {
    let input = RecapInput {
        rel: "notes/log.md".into(),
        text: "# Event log\n\n- a\n- b\n".into(),
        head: Some("# Event log\n\n- a\n".into()),
        commit: None,
        diff: "@@ -3 +3,2 @@\n - a\n+- b\n".into(),
    };
    recap_prompt(Path::new("/repo/notes/log.md"), &input)
}

// WORK-12: the recap says what the file is, and what changed against git HEAD.
#[test]
fn the_recap_asks_what_the_file_is_and_what_changed() {
    let prompt = prompt_of_a_new_list();
    assert!(prompt.contains("What the file is"), "{prompt}");
    assert!(prompt.contains("What changed"), "{prompt}");
    assert!(
        prompt.contains("what was added, removed or changed"),
        "{prompt}"
    );
    assert!(prompt.contains(GIT_CHANGES), "{prompt}");
}

// WORK-12: the recap says only what the file is and what changed, without a judgement: no opinion,
// no guess at why the changes were made, and nothing about the parts that did not change (issue
// #102: "looks like test input", "the rest of the specification is intact").
#[test]
fn the_recap_describes_the_changes_and_does_not_judge_them() {
    let prompt = prompt_of_a_new_list();
    assert!(!prompt.contains("why they matter"), "{prompt}");
    assert!(prompt.contains("Describe, do not judge"), "{prompt}");
    assert!(
        prompt.contains("no guess at why they were made"),
        "{prompt}"
    );
    assert!(
        prompt.contains("nothing about the parts that did not change"),
        "{prompt}"
    );
}
