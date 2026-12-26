use super::{Problem, headers, read_raw, read_text};
use crate::setup::config::trust::Trust;
use std::time::{Duration, Instant};
use zendo_test_support::testing;

fn lines_of(problems: &[Problem]) -> Vec<usize> {
    problems.iter().filter_map(|p| p.line).collect()
}

// CMD-17, CMD-18: `a line with an error does not hide the others`: a value of the wrong type and a
// broken table header cost only their own settings, and the problems name their lines.
#[test]
fn a_line_with_an_error_does_not_hide_the_others() {
    let text = "agent = \"my-agent\"\nwidth = \"wide\"\nsound = true\n\n[name_models\nclaude = \"sonnet\"\n\n[notes]\npath = \"/n\"\nmachine = \"m\"\n";
    let (cfg, problems) = read_text(text);
    assert_eq!(
        (cfg.agent.as_deref(), cfg.sound),
        (Some("my-agent"), Some(true))
    );
    assert_eq!(cfg.notes_repo().map(|n| n.machine.as_str()), Some("m"));
    assert_eq!(cfg.width, None, "the value with an error is not read");
    assert_eq!(lines_of(&problems), [2, 5], "{problems:?}");
    assert!(
        problems
            .iter()
            .all(|p| !p.error.is_empty() && !p.error.contains('\n')),
        "{problems:?}"
    );
}

// CMD-17, CMD-18: a syntax error, the most common typo, costs only its own line: the settings
// before and after it in the same block stay.
#[test]
fn a_syntax_error_costs_only_its_line() {
    let (cfg, problems) = read_text("agent = \"my-agent\"\nsound = tru\nmusic = false\n");
    assert_eq!(
        (cfg.agent.as_deref(), cfg.sound, cfg.music),
        (Some("my-agent"), None, Some(false))
    );
    assert_eq!(lines_of(&problems), [2], "{problems:?}");
    let (cfg, problems) = read_text("[keys.read]\nask = \"a\"\nquit = no quotes\nfind = \"c\"\n");
    assert_eq!(
        cfg.keys["read"]
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["ask", "find"]
    );
    assert_eq!(lines_of(&problems), [3], "{problems:?}");
}

// PROFILE-14: a line with an error in a strict setting is an error of the whole setting: zendo
// uses none of its lines, and names the setting with the line.
#[test]
fn a_typo_in_a_strict_setting_costs_the_setting() {
    for (text, key, line) in [
        (
            "[profile_dirs]\nA = \"1\"\nB = no quotes\nC = \"3\"\n",
            "profile_dirs",
            3,
        ),
        (
            "sound = true\n[notes]\npath = \"/n\"\nmachine = \"m\"\nsync_seconds = 5x\n",
            "notes",
            5,
        ),
        ("[notes\npath = \"/n\"\nmachine = \"m\"\n", "notes", 1),
        ("agent = \"b\nsound = true\n", "agent", 1),
        ("system_ca = fals\n", "system_ca", 1),
        (
            "[name_models]\nclaude = sonnet\ncodex = \"x\"\n",
            "name_models",
            2,
        ),
    ] {
        let parts = super::super::parts::parts(read_raw(text), super::super::parts::Origin::Config);
        assert!(!parts.good.contains_key(key), "{text}: {:?}", parts.good);
        assert_eq!(
            parts.bad.get(key).and_then(|p| p.line),
            Some(line),
            "{text}: {:?}",
            parts.bad
        );
        assert_eq!(
            parts
                .problems
                .iter()
                .filter(|p| p.line == Some(line))
                .count(),
            1,
            "one problem: {:?}",
            parts.problems
        );
    }
    // A record of the trust keeps its own rule: the records without an error stay (TRUST-9).
    let (cfg, _) = read_text("[[trusted_dirs]]\ndir = \"/a\"\nuser = \"u\"\noops\n");
    assert_eq!(cfg.trusted_dirs.len(), 1);
}

// CMD-17: an array over several lines is one setting, also in a block with an error.
#[test]
fn an_array_over_lines_is_one_setting() {
    let text = "sound = tru\n[keys.read]\nadd_to_chat = [\n  \"+\",\n  \"m\",\n]\n[name_models]\nclaude = \"sonnet\"\n";
    let (cfg, problems) = read_text(text);
    assert_eq!(lines_of(&problems), [1], "{problems:?}");
    assert_eq!(
        cfg.name_models.get("claude").map(String::as_str),
        Some("sonnet")
    );
    assert!(!cfg.keys.is_empty(), "the keys of the read pane are read");
}

// CMD-18: a setting written twice is a problem at its second line; zendo uses the last.
#[test]
fn a_setting_written_twice_is_a_problem() {
    let (cfg, problems) = read_text("sound = true\nmusic = true\nsound = false\n");
    assert_eq!((cfg.sound, cfg.music), (Some(false), Some(true)));
    assert_eq!(lines_of(&problems), [3], "{problems:?}");
    let (_, problems) = read_text(
        "[notes]\npath = \"/a\"\nmachine = \"m\"\n[notes]\npath = \"/b\"\nmachine = \"m\"\n",
    );
    assert_eq!(lines_of(&problems), [4], "{problems:?}");
}

// CMD-17: an indented table header is a header; a `[` in an array over lines is not.
#[test]
fn an_indented_header_is_a_header() {
    let lines = [
        "agent = \"a\"",
        "  [notes]",
        "  path = \"/n\"",
        "x = [",
        "  [1, 2],",
        "]",
        "[name_models",
    ];
    assert_eq!(
        headers(&lines),
        [false, true, false, false, false, false, true]
    );
}

// CMD-17: a good file has no problems; an empty file is the defaults.
#[test]
fn a_good_file_has_no_problems() {
    let (cfg, problems) = read_text("sound = false\n\n[name_models]\nclaude = \"sonnet\"\n");
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        (cfg.sound, cfg.name_models.get("claude").map(String::as_str)),
        (Some(false), Some("sonnet"))
    );
    assert!(read_text("").1.is_empty());
}

// PROFILE-9: a variable of a profile is a text, a number, `true` or `false`. A value of another
// kind costs only its own variable: the profile and the other profiles stay.
#[test]
fn a_bad_value_of_a_profile_costs_only_its_variable() {
    let text = "[profiles.work]\nMAX_THINKING_TOKENS = 8000\nRATE = 0.5\nON = true\nBAD = [1]\nA = \"1\"\n\n[profiles.home]\nB = \"2\"\n";
    let (cfg, problems) = read_text(text);
    let work = &cfg.profiles["work"];
    let get = |k: &str| work.get(k).map(String::as_str);
    assert_eq!(
        (
            get("MAX_THINKING_TOKENS"),
            get("RATE"),
            get("ON"),
            get("A"),
            get("BAD")
        ),
        (Some("8000"), Some("0.5"), Some("true"), Some("1"), None)
    );
    assert_eq!(cfg.profiles["home"]["B"], "2");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].error.contains("profiles.work.BAD"),
        "{problems:?}"
    );
}

// PROFILE-5: the table `[env]` of an older zendo holds variables outside a profile. zendo does not
// use it, and says so at its line.
#[test]
fn the_old_env_table_is_a_problem() {
    let (cfg, problems) = read_text("sound = true\n\n[env]\nNODE_OPTIONS = \"--use-system-ca\"\n");
    assert_eq!(cfg.sound, Some(true));
    assert_eq!(lines_of(&problems), [3]);
    assert!(
        problems[0].error.contains("[env]") && problems[0].error.contains("~/.zendo/profiles/"),
        "{problems:?}"
    );
}

// PROFILE-9: a profile that is no table costs only itself: the other profiles stay.
#[test]
fn a_profile_that_is_no_table_costs_only_itself() {
    let (cfg, problems) = read_text("[profiles]\nwork = 5\n\n[profiles.home]\nA = \"1\"\n");
    assert_eq!(
        cfg.profiles.keys().map(String::as_str).collect::<Vec<_>>(),
        ["home"]
    );
    assert!(
        problems.len() == 1 && problems[0].error.contains("profiles.work"),
        "{problems:?}"
    );
}

// CMD-18: only the tables of one list, as `[[trusted_dirs]]`, go together; any other value that
// stands twice is a problem, also an empty list, and the last one counts.
#[test]
fn an_empty_list_written_twice_is_a_problem() {
    let (cfg, problems) = read_text(
        "[highlight]\nlanguages = [\"rust\"]\n\n[notes]\npath = \"/n\"\nmachine = \"m\"\n\n[highlight]\nlanguages = []\n",
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].error.contains("set twice"), "{problems:?}");
    assert_eq!(
        toml::Value::try_from(&cfg).unwrap()["highlight"]["languages"]
            .as_array()
            .map(Vec::len),
        Some(0)
    );
}

// CMD-17: a block with an error is read setting by setting, each once: a long file with many typos
// takes no noticeable time.
#[test]
fn a_long_file_with_many_typos_is_read_fast() {
    let text = format!(
        "{}[notes]\npath = \"/n\"\nmachine = \"m\"\n",
        "a = 1\noops = \"\"\"x\nb = 2\n".repeat(50) + &"c = 3\n".repeat(5000)
    );
    read_fast(&text);
}

/// The config `text`, whose notes repo is `/n`, reads within 2 s. A bound on the time of a run:
/// the first of at most three runs within it counts (AGENTS.md, Tests).
fn read_fast(text: &str) {
    testing::within_three_runs_now(|| {
        let start = Instant::now();
        let (cfg, _) = read_text(text);
        let took = start.elapsed();
        assert_eq!(
            cfg.notes_repo()
                .cloned()
                .map(|n| n.path.display().to_string())
                .as_deref(),
            Some("/n")
        );
        testing::over("the read", took, Duration::from_secs(2))
    });
}

// CMD-17, CMD-18: a typo that leaves a list, a table in braces or a text open costs only its line:
// a setting over several lines after it is read.
#[test]
fn a_setting_over_lines_after_an_open_typo_is_read() {
    for typo in [
        "oops = [",
        "oops = \"\"\"x",
        "oops = '''x",
        "oops = {",
        "  \"\"\"oops,",
        "x = [\n  1,\n}",
    ] {
        let text = format!("{typo}\ntrusted_dirs = [\n  \"/a\",\n]\n");
        let (cfg, problems) = read_text(&text);
        let dirs: Vec<&str> = cfg.trusted_dirs.iter().map(|r| r.dir()).collect();
        assert_eq!(dirs, ["/a"], "{typo}: {problems:?}");
    }
}

// CMD-17, CMD-18: two texts that typos leave open do not take the lines between them.
#[test]
fn the_lines_between_two_open_texts_are_read() {
    let (cfg, _) = read_text("oops1 = \"\"\"x\nsound = false\noops2 = \"\"\"y\n");
    assert_eq!(cfg.sound, Some(false));
    let (cfg, _) = read_text("oops = \"\"\"x\nsound = false\nagent = \"\"\"hi\n\"\"\"\n");
    assert_eq!(
        (cfg.sound, cfg.agent.as_deref()),
        (Some(false), Some("hi\n"))
    );
}

// CMD-17: thousands of typos that leave a list open read fast: each looks at most a few hundred
// lines ahead.
#[test]
fn many_open_lists_read_fast() {
    let text = format!(
        "{}[notes]\npath = \"/n\"\nmachine = \"m\"\n",
        "oops = [\n".repeat(5000)
    );
    read_fast(&text);
}

// CMD-17: the size of a setting comes from its brackets and strings only: a line in brackets
// inside its list is no header, also after a line with quotes.
#[test]
fn a_list_in_a_list_keeps_its_size_after_a_typo() {
    for text in [
        "trusted_dirs = [\n  [\"b\"]\n]\noops\n",
        "trusted_dirs = [\n  \"/a\",\n  [\"b\"]\n]\noops\n",
        "oops = [1,\ntrusted_dirs = [\n  [\"b\"]\n]\n",
    ] {
        let (cfg, problems) = read_text(text);
        assert_eq!(
            cfg.trusted_dirs
                .last()
                .map(|r| matches!(r, Trust::Other(_))),
            Some(true),
            "{text}: {problems:?}"
        );
    }
}

// CMD-17: a setting of any length is read after a typo in its block.
#[test]
fn a_long_setting_after_a_typo_is_read() {
    let entries: String = (0..1500).map(|n| format!("  \"/d{n}\",\n")).collect();
    let (cfg, problems) = read_text(&format!(
        "oops\ntrusted_dirs = [\n{entries}]\nsound = false\n"
    ));
    assert_eq!(
        (cfg.trusted_dirs.len(), cfg.sound, problems.len()),
        (1500, Some(false), 1),
        "{:?}",
        problems.first()
    );
}

// CMD-17, CMD-19: many typos with quotes read and write fast.
#[test]
fn many_open_lists_with_quotes_read_and_write_fast() {
    let text = format!(
        "{}[notes]\npath = \"/n\"\nmachine = \"m\"\n",
        "oops = [\"x\",\n".repeat(5000)
    );
    let steps = || super::super::sizes::STEPS_TAKEN.get();
    let before = steps();
    let (cfg, _) = read_text(&text);
    let mut new = cfg.copy();
    new.sound = Some(true);
    let _ = super::super::write::edit_bytes(text.as_bytes(), &cfg, &new).unwrap();
    // The work in place of the time, which a loaded machine makes longer: each open list is sized
    // to the next header, 12.5 million steps for all of them with no limit; the limit of the steps
    // of one file holds for the read and for each read of the write.
    let taken = steps() - before;
    assert!(taken <= 8_000_000, "{taken} steps");
    assert_eq!(
        cfg.notes_repo()
            .cloned()
            .map(|n| n.path.display().to_string())
            .as_deref(),
        Some("/n")
    );
}

// CMD-17: a long line reads fast: the reader does not count a run of chars again for each char.
#[test]
fn a_long_line_reads_fast() {
    for text in [
        format!("x = \"\"\"\n{}\n\"\"\"\n", "A".repeat(30_000)),
        format!("x = 1 {}\noops\n", " ".repeat(30_000)),
    ] {
        // A bound on the time of a run: the first of at most three runs within it counts.
        testing::within_three_runs_now(|| {
            let start = Instant::now();
            let _ = read_text(&text);
            testing::over(
                "the read of a long line",
                start.elapsed(),
                Duration::from_secs(1),
            )
        });
    }
}

// CMD-17: a table under a table of a list, as `[trusted_dirs.meta]` after `[[trusted_dirs]]`,
// belongs to the last table of the list, as TOML reads it: the list keeps all its tables.
#[test]
fn a_table_under_a_table_of_a_list_keeps_the_list() {
    let text = "[[trusted_dirs]]\ndir = \"/x\"\nuser = \"bob\"\n[trusted_dirs.meta]\na = 1\n\n[[trusted_dirs]]\ndir = \"/y\"\nuser = \"carol\"\n";
    for text in [text.to_string(), format!("{text}oops\n")] {
        let (cfg, problems) = read_text(&text);
        let users: Vec<&str> = cfg.trusted_dirs.iter().map(|r| r.user()).collect();
        assert_eq!(users, ["bob", "carol"], "{problems:?}");
        let meta = toml::Value::try_from(&cfg.trusted_dirs).unwrap()[0]
            .get("meta")
            .cloned();
        assert_eq!(
            meta.and_then(|m| m.get("a").cloned()),
            Some(toml::Value::Integer(1))
        );
    }
}

// CMD-18: only a table under a table of a list, as `[x.y]` after `[[x]]`, goes into the last table
// of the list; a table of the same name as a list, or a table under a list in brackets, is an
// error of the file, and zendo shows it.
#[test]
fn a_table_that_meets_a_list_otherwise_is_a_problem() {
    for text in [
        "[[x]]\na = 1\n[x]\nb = 2\n",
        "x = [ { a = 1 } ]\n[x.y]\nb = 2\n",
        "[[x]]\ny = [{a = 1}]\n[x.y]\nb = 2\n",
        "[[x]]\na = 1\n[[x.y]]\nb = 2\n[x]\nc = 3\n",
        "[[trusted_dirs]]\ndir = \"/x\"\nuser = \"bob\"\n[trusted_dirs]\nsound = true\n",
    ] {
        let (_, problems) = read_text(text);
        assert!(
            problems.iter().any(|p| p.error.contains("set twice")),
            "{text}: {problems:?}"
        );
    }
    let (_, problems) = read_text("[[x]]\na = 1\n[x.y]\nb = 2\n[[x]]\na = 2\n");
    assert!(problems.is_empty(), "{problems:?}");
}

// CMD-17, CMD-18: a table of a list with an error after a byte order mark is one table of the list;
// a first line that only starts as `[[` is no header; a key written twice in a table of a list is
// named with its list.
#[test]
fn the_edges_of_a_table_of_a_list_with_an_error() {
    let (cfg, _) = read_text(
        "\u{feff}[[trusted_dirs]]\ndir = \"/x\"\noops\nuser = \"bob\"\n[[trusted_dirs]]\ndir = \"/y\"\nuser = \"carol\"\n",
    );
    assert_eq!(
        cfg.trusted_dirs
            .iter()
            .map(|r| r.user())
            .collect::<Vec<_>>(),
        ["bob", "carol"]
    );
    for text in ["[[\"\"\"\nsound = true\n", "[['''\nsound = true\n"] {
        assert_eq!(read_text(text).0.sound, Some(true), "{text}");
    }
    let (_, problems) = read_text("[[trusted_dirs]]\ndir = \"/x\"\ndir = \"/y\"\noops\n");
    assert!(
        problems
            .iter()
            .any(|p| p.error.contains("trusted_dirs.dir set twice")),
        "{problems:?}"
    );
}

// CMD-17, CMD-18: the names of the lists of tables come from the keys of their headers, as TOML
// reads them: a quoted key with a `]`, a space or an escape names the same list each time; a
// header that does not read makes no list.
#[test]
fn a_list_of_tables_is_named_by_its_keys() {
    for text in [
        "[[\"ab\"]]\nx = 1\n[[\"ab\"]]\nx = 2\n",
        "[[\"a]b\"]]\nx = 1\n[[\"a]b\"]]\nx = 2\n",
        "[[\"a. b\"]]\nx = 1\n[[\"a. b\"]]\nx = 2\n",
        "[[\"ab\"]]\nx = 1\n[\"ab\".c]\ny = 2\n",
        "[[ x . y ]]\na = 1\n[[x.y]]\na = 2\n",
    ] {
        let (_, problems) = read_text(text);
        assert!(problems.is_empty(), "{text}: {problems:?}");
    }
    let (_, problems) = read_text("x = [ { a = 1 } ]\n[[x]] junk\n[x.y]\nb = 2\n");
    assert!(
        problems.iter().any(|p| p.error.contains("set twice")),
        "{problems:?}"
    );
}

// CMD-17, PROFILE-1: a config file of an older zendo, with each section that exists, reads into the
// settings with no problem, and the settings written back read as the same settings.
#[test]
fn an_old_config_file_with_each_section_reads_and_writes_back() {
    let text = "agent = \"codex\"\nsystem_ca = true\nkeymap = \"~/.zendo/keymap.toml\"\nwidth = 90\nsound = false\nmusic = true\nstats = false\nusage = true\ntips = false\nauto_recap = false\n\
trusted_dirs = [\"/a\", { dir = \"/b\", user = \"u\", since = \"2026-01-01\" }]\n\
repo_consents = [{ dir = \"/c\", hash = \"h\", user = \"u\", since = \"2026-01-02\", answer = \"y\" }]\n\
profile_dirs = { \"~/src/work\" = \"work\" }\n\n\
[profiles.work]\nMAX = 8000\n\n[keys.read]\nadd_to_chat = [\"+\", \"m\"]\n\n[highlight]\nlanguages = [\"rs\"]\ndeclined = [\"zig\"]\n\n\
[find]\nexclude = { glob = [\"*.lock\"] }\nsort = \"dir\"\n\n[name_models]\nclaude = \"sonnet\"\n\n[hint_models]\ncodex = \"luna\"\n\n\
[notes]\npath = \"/n\"\nmachine = \"m\"\nsync_seconds = 30\n\n[lsp.rust]\ncommand = [\"rust-analyzer\"]\nextensions = [\"rs\"]\n";
    let (cfg, problems) = read_text(text);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        (
            cfg.agent.as_deref(),
            cfg.system_ca,
            cfg.width,
            cfg.sound,
            cfg.music
        ),
        (Some("codex"), Some(true), Some(90), Some(false), Some(true))
    );
    assert_eq!(
        (cfg.stats, cfg.usage, cfg.tips, cfg.auto_recap),
        (Some(false), Some(true), Some(false), Some(false))
    );
    assert_eq!(cfg.keymap.as_deref(), Some("~/.zendo/keymap.toml"));
    assert_eq!(
        cfg.trusted_dirs.iter().map(Trust::dir).collect::<Vec<_>>(),
        ["/a", "/b"]
    );
    assert_eq!(cfg.repo_consents.len(), 1);
    assert_eq!(cfg.profile_dirs["~/src/work"], "work");
    assert_eq!(cfg.profiles["work"]["MAX"], "8000");
    assert_eq!(cfg.keys["read"].len(), 1);
    assert_eq!(
        cfg.highlight.as_ref().and_then(|h| h.declined.clone()),
        Some(vec!["zig".to_string()])
    );
    assert!(cfg.find.is_some());
    assert_eq!(cfg.name_models["claude"], "sonnet");
    assert_eq!(cfg.hint_models["codex"], "luna");
    assert_eq!(
        cfg.notes_repo()
            .map(|n| (n.machine.as_str(), n.sync_seconds)),
        Some(("m", 30))
    );
    assert!(cfg.lsp["rust"].command.is_some());
    let written = toml::to_string_pretty(&cfg).unwrap();
    let (again, problems) = read_text(&written);
    assert!(problems.is_empty(), "{problems:?}\n{written}");
    assert_eq!(toml::to_string_pretty(&again).unwrap(), written);
}
