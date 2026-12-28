//! The headings of a markdown text, the targets of `#slug` links (JUMP-1, NOTE-54).
use super::headings;

// JUMP-1, NOTE-54: a `#` line in a code block is no heading: a block of four backticks holds an
// inner fence of three, and a fence with an info string does not close a block; the code blocks
// read as read mode reads them.
#[test]
fn a_heading_line_in_each_form_of_code_block_is_none() {
    let text = "# one\n````md\n```\n# not\n```\n````\n```rust\n# not either\n```rust\n# still not\n```\n~~~\n# no\n~~~\n# two";
    let found: Vec<(usize, &str)> = headings(text).collect();
    assert_eq!(found, [(0, "one"), (14, "two")]);
}
