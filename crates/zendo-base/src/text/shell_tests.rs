use super::{blocks, for_shell};

fn cmds(src: &str) -> Vec<String> {
    blocks(src).into_iter().map(|b| b.command).collect()
}

// TERM-7: fenced blocks of a shell language, and blocks where the first line with text has a `$ `
// prompt.
#[test]
fn shell_blocks_are_shell_fences_and_prompt_blocks() {
    let src = "Run:\n\n```sh\ncargo test\nls -la\n```\n\n```rust\nfn main() {}\n```\n\n```\n$ echo hi\n```\n\n```\nplain text\n```\n";
    assert_eq!(cmds(src), vec!["cargo test\nls -la", "echo hi"]);
    let b = &blocks(src)[0];
    assert_eq!((b.fence, b.close), (2, 5), "the source lines of the fences");
    for lang in ["bash", "zsh", "fish", "shell", "console", "Bash"] {
        assert_eq!(
            cmds(&format!("```{lang}\nmake\n```\n")),
            vec!["make"],
            "{lang}"
        );
    }
}

// TERM-9: from a block with prompts only the text after each `$ ` goes, the output stays.
#[test]
fn a_prompt_block_gives_only_the_commands() {
    let src = "```console\n$ echo hi\nhi\n$ ls\na.md\n```\n";
    assert_eq!(cmds(src), vec!["echo hi\nls"]);
    let untagged = "```\n$ echo one\none\n$ echo two\n```\n";
    assert_eq!(
        cmds(untagged),
        vec!["echo one\necho two"],
        "an untagged block with output (issue #95)"
    );
}

// TERM-7: a block without a shell language is a shell block only when its first line with text
// has a prompt.
#[test]
fn a_block_that_starts_with_output_is_not_a_prompt_block() {
    assert!(cmds("```\nTotal: 5\n$ echo hi\n```\n").is_empty());
    assert!(cmds("```\nplain text\n```\n").is_empty());
}

// TERM-7: an empty line before the first prompt does not count: the first line with text has it.
#[test]
fn a_prompt_block_may_start_with_an_empty_line() {
    assert_eq!(cmds("```text\n\n$ ls\na.md\n```\n"), vec!["ls"]);
}

#[test]
fn an_indented_fence_and_an_open_fence_at_the_end() {
    let src = "- step:\n\n  ```bash\n  cd docs\n  ```\n\n```sh\necho tail";
    assert_eq!(cmds(src), vec!["cd docs", "echo tail"]);
}

// TERM-1: without bracketed paste, the lines of a block become one line that runs only on enter.
#[test]
fn without_bracketed_paste_the_lines_join() {
    assert_eq!(for_shell("a\nb", true), "a\nb");
    assert_eq!(for_shell("a\nb", false), "a && b");
    assert_eq!(
        for_shell("cargo test \\\n  --all\nls", false),
        "cargo test --all && ls"
    );
}

// TERM-7, NOTE-54: a block of tildes is a shell block; a fence of three backticks in a block of four
// is code of the outer block and opens no shell block.
#[test]
fn shell_blocks_follow_the_rule_of_the_fences() {
    assert_eq!(cmds("~~~sh\nls -la\n~~~\n"), vec!["ls -la"]);
    assert!(cmds("````md\n```sh\nls\n```\n````\n").is_empty());
    let b = &blocks("~~~~bash\necho a\n~~~\necho b\n~~~~\nafter")[0];
    assert_eq!(
        (b.fence, b.close, b.command.as_str()),
        (0, 4, "echo a\n~~~\necho b")
    );
}
