use super::headers;
use crate::setup::config::read::read_text;
use std::time::{Duration, Instant};
use zendo_test_support::testing;

fn heads(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.split('\n').collect();
    headers(&lines)
        .iter()
        .enumerate()
        .filter(|(_, h)| **h)
        .map(|(i, _)| i + 1)
        .collect()
}

// CMD-17: a string of TOML ends where TOML ends it: a `\"` in a text in double quotes is a quote of
// the text, a `\` in a text in single quotes is a char, and `"""` or `'''` in a text of the other
// kind, or in a comment, starts nothing. A `[` in a string is no list.
#[test]
fn the_strings_of_toml_start_no_header_and_no_list() {
    assert_eq!(
        heads("a = [\"x\\\"]\", \"b\"]\n[notes]#c\npath = \"/n\""),
        [2]
    );
    assert_eq!(heads("a = 'C:\\'\n[notes]\npath = \"/n\""), [2]);
    assert_eq!(heads("a = 'x\"\"\"y'\n[notes]\nb = \"'''\"\n[x]"), [2, 4]);
    assert_eq!(
        heads("# a ''' or a \"\"\"\n[notes]\npath = \"/n\" # [x]\n[x]"),
        [2, 4]
    );
    assert_eq!(heads("a = \"[\"\n[notes]"), [2]);
    assert_eq!(
        heads("a = [\"\"\"\n[x]\n\"\"\", '''\n[y]\n''']\n[notes]"),
        [6]
    );
    assert_eq!(heads("a = \"\"\"x \\\"\"\" y\n[x]\n\"\"\"\n[notes]"), [4]);
    assert_eq!(
        heads("a = \"\"\"x\"\"\"\"\n[notes]"),
        [2],
        "four quotes: a quote of the text and the end"
    );
    assert_eq!(heads("a = ''''x'''''\n[notes]"), [2]);
    assert_eq!(
        heads("a = \"\"\n[notes]\nb = ''\n[x]"),
        [2, 4],
        "an empty text"
    );
}

// CMD-17: a line of a list over several lines is no header, also when it is a whole list as
// `[2]`: the line before it ends with `,` or `[`, so the list goes on. A whole header ends a list
// that a typo left open.
#[test]
fn a_list_in_a_list_is_no_header() {
    assert_eq!(
        heads("zz = [\n  [1],\n  [2]\n]\nmusic = false"),
        [0usize; 0]
    );
    assert_eq!(heads("w = [[\n1],\n[2]]\n[notes]"), [4]);
    assert_eq!(heads("w = [\n  # one\n  [1],\n\n  [2],\n]\n[notes]"), [7]);
    assert_eq!(
        heads("x = [1, 2\n[notes]\npath = \"/n\""),
        [2],
        "a typo left the list open"
    );
}

// CMD-17, CMD-18: the forms of the review of pull request 58 cost only their own line; the typo is
// in a table of a setting of zendo itself, which a typo costs only its line (PROFILE-14).
#[test]
fn a_typo_costs_only_its_line_after_a_string() {
    let files = [
        "trusted_dirs = [\"a\\\"]\", \"b\"]\n[notes]#c\npath = \"/n\"\nmachine = \"m\"\n[highlight]\noops\n",
        "zz = [\n  [1],\n  [2]\n]\n[notes]\npath = \"/n\"\nmachine = \"m\"\n[highlight]\noops\n",
        "# a '''\n[notes]\npath = \"/n\"\nmachine = \"m\"\n[highlight]\noops\n",
        "s = \"\"\"\n[notes]\npath = \"/evil\"\n\"\"\"\n[notes]\npath = \"/n\"\nmachine = \"m\"\n[highlight]\noops\n",
    ];
    for text in files {
        let (cfg, problems) = read_text(text);
        assert_eq!(
            cfg.notes_repo()
                .cloned()
                .map(|n| n.path.display().to_string())
                .as_deref(),
            Some("/n"),
            "{text}: {problems:?}"
        );
        assert_eq!(problems.len(), 1, "{text}: {problems:?}");
    }
}

// CMD-17: a line of a list that is a value in brackets, as `[2]` or `[ "x" ]`, is an element.
#[test]
fn a_value_in_brackets_is_an_element() {
    for element in [
        "[2]",
        "[[2]]",
        "  [ \"x\" ]",
        "[true]",
        "[-1]",
        "[{ a = 1 }]",
        "[]",
        "['x']",
    ] {
        assert_eq!(
            heads(&format!("w = [\n  [1],\n{element},\n]\n[notes]")),
            [5],
            "{element} is an element"
        );
    }
}

// CMD-17: a list that a typo left open ends at a line that can only be a header: a name in
// brackets, as `[notes]` or `[[trusted_dirs]]`, is no value of a list, also after a comma.
#[test]
fn a_header_ends_a_list_that_a_typo_left_open() {
    assert_eq!(heads("x = [1,\n[notes]\n]"), [2]);
    let text = "trusted_dirs = [\n  \"/a\",\n  \"/b\",\n\n[notes]\npath = \"/n\"\nmachine = \"m\"\n\n[profiles.work]\nX = \"1\"\n";
    assert_eq!(heads(text), [5, 9]);
    let (cfg, problems) = read_text(text);
    assert_eq!(
        cfg.notes_repo()
            .cloned()
            .map(|n| n.path.display().to_string())
            .as_deref(),
        Some("/n"),
        "{problems:?}"
    );
    assert_eq!(
        cfg.profiles
            .get("work")
            .and_then(|p| p.get("X"))
            .map(String::as_str),
        Some("1"),
        "{problems:?}"
    );
    assert_eq!(heads("x = [1,\n[[trusted_dirs]]\ndir = \"/a\""), [2]);
    assert_eq!(
        heads("x = [1, 2\n[notes]\t# c\npath = \"/n\""),
        [2],
        "a comment after a tab"
    );
}

// CMD-17: a text over several lines that the file does not close is a typo of its line: the lines
// after it are read as code, and the tables there are read.
#[test]
fn a_text_that_does_not_close_costs_only_its_line() {
    let text = "sound = false\n[notes]\npath = \"/n\"\nmachine = \"m\"\n[highlight]\noops = \"\"\"x\n[profiles.work]\nX = \"1\"\n";
    assert_eq!(heads(text), [2, 5, 7]);
    let (cfg, problems) = read_text(text);
    assert_eq!(
        cfg.profiles
            .get("work")
            .and_then(|p| p.get("X"))
            .map(String::as_str),
        Some("1"),
        "{problems:?}"
    );
    assert_eq!(
        (
            cfg.notes_repo()
                .cloned()
                .map(|n| n.path.display().to_string())
                .as_deref(),
            problems.len()
        ),
        (Some("/n"), 1),
        "{problems:?}"
    );
    assert_eq!(
        heads("a = '''x\n[x]\nb = \"\"\"\n[y]\n\"\"\"\n[z]"),
        [2, 6],
        "a text that closes after it still counts"
    );
}

// CMD-17: a byte order mark before the first header is no part of it.
#[test]
fn a_byte_order_mark_is_no_part_of_the_first_header() {
    let text = "\u{feff}[notes]\npath = \"/n\"\nmachine = \"m\"\n[highlight]\noops\n";
    assert_eq!(heads(text), [1, 4]);
    let (cfg, problems) = read_text(text);
    assert_eq!(
        (
            cfg.notes_repo()
                .cloned()
                .map(|n| n.path.display().to_string())
                .as_deref(),
            problems.len()
        ),
        (Some("/n"), 1),
        "{problems:?}"
    );
}

// CMD-17: a comment and a string of a header line are no part of its name: a `]`, an `=` or a `,`
// there change nothing, in a valid file and after a list that a typo left open.
#[test]
fn a_comment_of_a_line_is_no_part_of_its_header() {
    assert_eq!(
        heads("a = [\n  [ # ]\n    1,\n  ],\n]\n[notes]\npath = \"/n\""),
        [6]
    );
    assert_eq!(
        heads("a = [\n  [[\"\"\"]\n\"\"\"]],\n]\n[notes]\npath = \"/n\""),
        [5]
    );
    assert_eq!(
        heads("x = [1, 2\n[notes] # see a = [b]\npath = \"/n\""),
        [2]
    );
    assert_eq!(heads("x = [1, 2\n[notes] # x, y]\npath = \"/n\""), [2]);
}

// CMD-17: after a list that a typo left open, a line in brackets is an element only when it holds
// a value of TOML; a name that only starts as a value, as `[1password]` or `[-x]`, is a header.
#[test]
fn only_a_value_of_toml_is_an_element() {
    for header in [
        "[1password]",
        "[-x]",
        "[\"q\".r]",
        "[[trusted_dirs]]",
        "[a.b]",
    ] {
        assert_eq!(
            heads(&format!("x = [1,\n{header}\npath = \"/n\"")),
            [2],
            "{header}"
        );
    }
    for element in ["[2026-01-01]", "[true]", "[inf]", "[\"x\"]", "[-1]"] {
        assert_eq!(
            heads(&format!("x = [1,\n{element}\n]\n[notes]")),
            [4],
            "{element}"
        );
    }
}

// CMD-17: when a line closes a text over several lines and opens another that the file does not
// close, the typo is the line of the second one: the first text stays a text.
#[test]
fn the_text_that_does_not_close_is_the_last_one() {
    assert_eq!(
        heads("a = [\n  \"\"\"\n[t]\n\"\"\", \"\"\"oops\n[notes]\npath = \"/n\""),
        [5]
    );
}

// CMD-17: a line of a valid list can open more lists than it closes, as `[[1]`: it goes on with
// the list, so it is no header.
#[test]
fn a_line_that_opens_lists_goes_on_with_the_list() {
    for line in [
        "[[1]",
        "[[]",
        "[ [ \"x\" ]",
        "[[1] # c",
        "[[1979-05-27T07:32:00Z]",
        "[[\"]\"]",
    ] {
        assert_eq!(
            heads(&format!("a = [\n  {line}\n  ]\n]\n[notes]\npath = \"/n\"")),
            [5],
            "{line}"
        );
    }
    assert_eq!(
        heads("a = [\n  [[[1]\n  ]]\n]\nsound = false\n[notes]"),
        [6]
    );
}

// CMD-17: after an element without a comma, a list that a typo left open cannot go on with a
// value, so a whole line in brackets there is a header.
#[test]
fn after_an_element_without_a_comma_a_line_in_brackets_is_a_header() {
    for header in [
        "[true]",
        "[\"quoted\"]",
        "[ \"x y\" ]",
        "['lit']",
        "[2026-01-01]",
        "[inf]",
    ] {
        assert_eq!(
            heads(&format!("oops = [1, 2\n{header}\nk = 1\n[notes]")),
            [2, 4],
            "{header}"
        );
    }
    assert_eq!(
        heads("w = [\n  [1]\n  # c\n\n[2]\n]"),
        [5],
        "a comment and a blank line keep the last char"
    );
}

// CMD-17: the scan reads a list once for each line, also a deep one: a config with a deep list or
// with very many brackets takes no noticeable time.
#[test]
fn a_deep_list_is_read_fast() {
    let deep = format!("a = {}1{}\n", "[".repeat(50), "]".repeat(50));
    let lines = format!("a = [\n{}]\n[notes]\n", "  [1],\n".repeat(5000));
    let many = format!("a = {}\n[x]\n", "[".repeat(10_000));
    // Whole lines in brackets deep in a list, after a comma: each is read as values of the list.
    let checked = format!("a = {}\n{}", "[".repeat(64), "[1]\n,\n".repeat(2500));
    for text in [deep, lines, many, checked] {
        // The code that read a line once for each depth took seconds here. A bound on the time of
        // a run: the first of at most three runs within it counts (AGENTS.md, Tests).
        testing::within_three_runs_now(|| {
            let start = Instant::now();
            let _ = heads(&text);
            testing::over("the scan", start.elapsed(), Duration::from_secs(2))
        });
    }
}

// CMD-17: a text over several lines that the file does not close is a typo of its line, and the
// list around it goes on after that line as before it: after a `,` a line in brackets is still
// an element.
#[test]
fn a_list_goes_on_after_a_text_that_does_not_close() {
    assert_eq!(
        heads("trusted_dirs = [\n  \"/a\", \"\"\"oops\n  [\"/b\"]\n]\nsound = false\n"),
        [0usize; 0]
    );
    assert_eq!(
        heads("a = [ \"\"\"oops\n  [1]\n]\nsound = false\n"),
        [0usize; 0]
    );
    assert_eq!(
        heads("sound = false\nzz = [\n  [1],\n  \"\"\"oops,\n  [2]\n]\nmusic = true\n[notes]"),
        [8]
    );
    let (cfg, _) =
        read_text("trusted_dirs = [\n  \"/a\", \"\"\"oops\n  [\"/b\"]\n]\nsound = false\n");
    assert_eq!(cfg.sound, Some(false));
}

// CMD-17: TOML lets only a blank, a comment, `,`, `]` or `}` stand after the end of a text over
// several lines. An end with other code after it is the start of a new text that a typo left
// open, so the text before it is a typo too: two of them do not hide the tables between them.
#[test]
fn two_texts_that_do_not_close_do_not_pair_up() {
    let text = "sound = false\noops1 = \"\"\"x\n[notes]\npath = \"/n\"\nmachine = \"m\"\n[highlight]\noops2 = \"\"\"y\n[profiles.work]\nX = \"1\"\n";
    assert_eq!(heads(text), [3, 6, 8]);
    let (cfg, problems) = read_text(text);
    assert_eq!(
        cfg.notes_repo()
            .cloned()
            .map(|n| n.path.display().to_string())
            .as_deref(),
        Some("/n"),
        "{problems:?}"
    );
    assert_eq!(
        cfg.profiles
            .get("work")
            .and_then(|p| p.get("X"))
            .map(String::as_str),
        Some("1"),
        "{problems:?}"
    );
    // A valid end: a comma, a bracket, a comment.
    assert_eq!(
        heads("a = [\"\"\"\nx\n\"\"\", 1]\nb = \"\"\"\n[y]\n\"\"\" # c\n[notes]"),
        [7]
    );
    // Many such lines take no noticeable time.
    let many = format!("{}[notes]\n", "k = \\\"\"\"y\n".repeat(5000));
    // A bound on the time of a run: the first of at most three runs within it counts.
    testing::within_three_runs_now(|| {
        let start = Instant::now();
        assert_eq!(heads(&many).last(), Some(&5001));
        testing::over(
            "the scan of many texts",
            start.elapsed(),
            Duration::from_secs(2),
        )
    });
}

// CMD-17: a valid list as deep as the TOML reader reads, 80, is read as a list.
#[test]
fn a_valid_list_as_deep_as_toml_reads_is_a_list() {
    let deep = |n: usize| {
        format!(
            "a = {}\n[1]\n{}\n[notes]\npath = \"/n\"",
            "[".repeat(n),
            "]".repeat(n)
        )
    };
    // The element `[1]` is one list deeper than the brackets before it.
    assert_eq!(heads(&deep(64)), [4]);
    assert_eq!(heads(&deep(79)), [4]);
}

// CMD-17: found by the property tests: after a list that a typo left open, a header with a quoted
// key that holds `=` or `,` is a header: the check of a whole header reads the line as TOML.
#[test]
fn a_quoted_key_with_an_equal_sign_is_a_header() {
    // `[["a,b"]]` there is a value of TOML, a list in a list, so it is an element.
    for header in ["[profiles.\"=\"]", "[profiles.\",\"]", "[[\"a,b\".c]]"] {
        assert_eq!(
            heads(&format!("oops = [\n{header}\na = \"\"")),
            [2],
            "{header}"
        );
    }
    let (cfg, _) = read_text("sound = false\noops = [\n[profiles.\"=\"]\na = \"x\"\n");
    assert_eq!(
        cfg.profiles
            .get("=")
            .and_then(|p| p.get("a"))
            .map(String::as_str),
        Some("x")
    );
}
