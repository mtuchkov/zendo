use super::*;
use crate::setup::config::read::read_text;

fn heads(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.split('\n').collect();
    headers(&lines).iter().enumerate().filter(|(_, h)| **h).map(|(i, _)| i + 1).collect()
}

// CMD-17: a string of TOML ends where TOML ends it: a `\"` in a text in double quotes is a quote of
// the text, a `\` in a text in single quotes is a char, and `"""` or `'''` in a text of the other
// kind, or in a comment, starts nothing. A `[` in a string is no list.
#[test]
fn the_strings_of_toml_start_no_header_and_no_list() {
    assert_eq!(heads("a = [\"x\\\"]\", \"b\"]\n[notes]#c\npath = \"/n\""), [2]);
    assert_eq!(heads("a = 'C:\\'\n[notes]\npath = \"/n\""), [2]);
    assert_eq!(heads("a = 'x\"\"\"y'\n[notes]\nb = \"'''\"\n[x]"), [2, 4]);
    assert_eq!(heads("# a ''' or a \"\"\"\n[notes]\npath = \"/n\" # [x]\n[x]"), [2, 4]);
    assert_eq!(heads("a = \"[\"\n[notes]"), [2]);
    assert_eq!(heads("a = [\"\"\"\n[x]\n\"\"\", '''\n[y]\n''']\n[notes]"), [6]);
    assert_eq!(heads("a = \"\"\"x \\\"\"\" y\n[x]\n\"\"\"\n[notes]"), [4]);
    assert_eq!(heads("a = \"\"\"x\"\"\"\"\n[notes]"), [2], "four quotes: a quote of the text and the end");
    assert_eq!(heads("a = ''''x'''''\n[notes]"), [2]);
    assert_eq!(heads("a = \"\"\n[notes]\nb = ''\n[x]"), [2, 4], "an empty text");
}

// CMD-17: a line of a list over several lines is no header, also when it is a whole list as
// `[2]`: the line before it ends with `,` or `[`, so the list goes on. A whole header ends a list
// that a typo left open.
#[test]
fn a_list_in_a_list_is_no_header() {
    assert_eq!(heads("zz = [\n  [1],\n  [2]\n]\nmusic = false"), [0usize; 0]);
    assert_eq!(heads("w = [[\n1],\n[2]]\n[notes]"), [4]);
    assert_eq!(heads("w = [\n  # one\n  [1],\n\n  [2],\n]\n[notes]"), [7]);
    assert_eq!(heads("x = [1, 2\n[notes]\npath = \"/n\""), [2], "a typo left the list open");
    assert_eq!(heads("x = [1,\n[notes]\n]"), [0usize; 0], "the list goes on after its comma");
}

// CMD-17, CMD-18: the forms of the review of pull request 58 cost only their own line.
#[test]
fn a_typo_costs_only_its_line_after_a_string() {
    let files = [
        "trusted_dirs = [\"a\\\"]\", \"b\"]\n[notes]#c\npath = \"/n\"\nmachine = \"m\"\noops\n",
        "zz = [\n  [1],\n  [2]\n]\n[notes]\npath = \"/n\"\nmachine = \"m\"\noops\n",
        "# a '''\n[notes]\npath = \"/n\"\nmachine = \"m\"\noops\n",
        "s = \"\"\"\n[notes]\npath = \"/evil\"\n\"\"\"\n[notes]\npath = \"/n\"\nmachine = \"m\"\noops\n",
    ];
    for text in files {
        let (cfg, problems) = read_text(text);
        assert_eq!(cfg.notes.map(|n| n.path.display().to_string()).as_deref(), Some("/n"), "{text}: {problems:?}");
        assert_eq!(problems.len(), 1, "{text}: {problems:?}");
    }
}
