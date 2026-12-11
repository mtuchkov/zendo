//! The recap of a worktree (FILES-28, FILES-93).
use super::*;

// FILES-93, FILES-97: the prompt of the recap names the base that the changes count from.
#[test]
fn the_recap_prompt_names_the_base() {
    let text = recap_prompt(".worktrees/1", "topic", "+a line\n");
    assert!(text.contains("Worktree: .worktrees/1\n--- the changes against the merge base with topic ---\n+a line\n"), "{text}");
}
