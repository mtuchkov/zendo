use super::{UserConfig, changes, copy, edit_bytes, same};
use crate::core::shared::lsp;
use crate::setup::config::read::read_text;

/// The file `text` after `change` of its settings.
fn save(text: &str, change: impl FnOnce(&mut UserConfig)) -> String {
    let (old, _) = read_text(text);
    let mut new = copy(&old);
    change(&mut new);
    String::from_utf8(edit_bytes(text.as_bytes(), &old, &new).unwrap()).unwrap()
}

const BROKEN: &str = "\
agent = \"my-agent\"
width = \"wide\"
sound = true

[name_models
claude = \"sonnet\"

[notes]
path = \"/n\" # the clone
machine = \"m\"

# my env
[profile_dirs]
A = \"1\"
";

// CMD-19, FAIL-3, FAIL-5: `a saved setting changes one line`, in a file with an error: the line of the setting
// changes; without it, one line comes at the end of the settings before the first table.
#[test]
fn a_saved_setting_changes_one_line() {
    assert_eq!(
        save(BROKEN, |c| c.sound = Some(false)),
        BROKEN.replace("sound = true", "sound = false")
    );
    let without = BROKEN.replace("sound = true\n", "");
    let added = save(&without, |c| c.music = Some(false));
    assert_eq!(
        added,
        without.replace("width = \"wide\"\n", "width = \"wide\"\nmusic = false\n")
    );
}

// CMD-19: in a file without an error, the comments and the format stay; a new setting comes after
// the other settings, before the first table.
#[test]
fn a_saved_setting_keeps_the_comments() {
    let text = "# my zendo\nagent = \"my-agent\"  # mine\nsound = true # the bell\n\n[notes]\npath = \"/n\" # here\nmachine = \"m\"\n";
    assert_eq!(
        save(text, |c| c.sound = Some(false)),
        text.replace("sound = true # the bell", "sound = false # the bell")
    );
    let added = save(text, |c| c.music = Some(true));
    assert_eq!(
        added,
        text.replace(
            "sound = true # the bell\n",
            "sound = true # the bell\nmusic = true\n"
        )
    );
}

// CMD-19: a file that starts with a table gets the new setting on the first line.
#[test]
fn a_setting_goes_before_the_first_table() {
    let text = "[notes]\npath = \"/n\"\nmachine = \"m\"\n[name_models\n";
    assert_eq!(
        save(text, |c| c.sound = Some(false)),
        format!("sound = false\n{text}")
    );
}

// CMD-19: a setting in a table, as the notes repo or a folder of `[profile_dirs]`, changes only
// its line in the table; the comments of the table and the lines after it stay. With an error in
// the file and without.
#[test]
fn a_setting_in_a_table_changes_one_line() {
    let machine = save(BROKEN, |c| {
        c.notes_repo_mut().unwrap().machine = "laptop".into()
    });
    assert_eq!(
        machine,
        BROKEN.replace("machine = \"m\"", "machine = \"laptop\"")
    );
    let env = save(BROKEN, |c| {
        drop(
            c.profile_dirs
                .insert("NODE_OPTIONS".into(), "--use-system-ca".into()),
        )
    });
    assert_eq!(
        env,
        BROKEN.replace(
            "A = \"1\"\n",
            "A = \"1\"\nNODE_OPTIONS = \"--use-system-ca\"\n"
        )
    );
    let good = "[profile_dirs]\n# proxy for work\nHTTPS_PROXY = \"http://p\" # office\n";
    let env = save(good, |c| {
        drop(c.profile_dirs.insert("NODE_OPTIONS".into(), "x".into()))
    });
    assert_eq!(env, format!("{good}NODE_OPTIONS = \"x\"\n"));
}

// CMD-19: a new table goes at the end of the file, after an empty line.
#[test]
fn a_new_table_goes_at_the_end() {
    let text = "sound = tru\n";
    let out = save(text, |c| {
        drop(c.name_models.insert("claude".into(), "sonnet".into()))
    });
    assert_eq!(out, "sound = tru\n\n[name_models]\nclaude = \"sonnet\"\n");
}

// CMD-19: a file with CRLF line endings keeps them; only the line of the setting changes.
#[test]
fn crlf_line_endings_stay() {
    let text = "# c\r\nagent = \"a\"\r\nsound = true\r\n\r\n[notes]\r\npath = \"/n\"\r\nmachine = \"m\"\r\n";
    assert_eq!(
        save(text, |c| c.sound = Some(false)),
        text.replace("sound = true", "sound = false")
    );
    let broken = format!("{text}[name_models\r\n");
    assert_eq!(
        save(&broken, |c| c.sound = Some(false)),
        broken.replace("sound = true", "sound = false")
    );
}

// CMD-19: a setting written twice is saved once: the first line changes, the later ones go, so the
// next start reads the saved value.
#[test]
fn a_setting_written_twice_is_saved_once() {
    let out = save("sound = true\nmusic = true\nsound = true\n", |c| {
        c.sound = Some(false)
    });
    assert_eq!(out, "sound = false\nmusic = true\n");
    assert_eq!(read_text(&out).0.sound, Some(false));
}

// CMD-19: an indented table: the new setting goes before it, not into it.
#[test]
fn a_setting_goes_before_an_indented_table() {
    let text = "agent = \"a\"\n  [notes]\n  path = \"/n\"\n  machine = \"m\"\n[name_models\n";
    let out = save(text, |c| c.sound = Some(false));
    assert_eq!(
        out,
        text.replace("agent = \"a\"\n", "agent = \"a\"\nsound = false\n")
    );
}

// CMD-17, CMD-19: bytes that are not UTF-8, as a comment in Latin-1, stay as they are.
#[test]
fn bytes_that_are_not_utf8_stay() {
    let text: &[u8] = b"# caf\xE9\nsound = true\n";
    let (old, _) = read_text(&String::from_utf8_lossy(text));
    let mut new = copy(&old);
    new.sound = Some(false);
    assert_eq!(
        edit_bytes(text, &old, &new).unwrap(),
        b"# caf\xE9\nsound = false\n"
    );
}

// CMD-19: a setting that goes away takes its line, or its table, with it.
#[test]
fn a_removed_setting_takes_its_lines() {
    let text = "agent = \"my-agent\"\nsound = true\n[name_models\n";
    assert_eq!(
        save(text, |c| c.agent = None),
        "sound = true\n[name_models\n"
    );
    let out = save(BROKEN, |c| c.notes = None);
    assert_eq!(
        out,
        BROKEN.replace(
            "[notes]\npath = \"/n\" # the clone\nmachine = \"m\"\n\n",
            ""
        )
    );
}

// CMD-17: a file with CRLF line endings reads as one with LF, also after a save.
#[test]
fn crlf_reads_back() {
    let text = "# c\r\nagent = \"a\"\r\nsound = true\r\n\r\n[profile_dirs]\r\nA = \"1\"\r\n";
    let (cfg, problems) = read_text(text);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!((cfg.agent.as_deref(), cfg.sound), (Some("a"), Some(true)));
    let broken = format!("{text}[name_models\r\n");
    let (cfg, _) = read_text(&save(&broken, |c| c.sound = Some(false)));
    assert_eq!((cfg.agent.as_deref(), cfg.sound), (Some("a"), Some(false)));
}

// CMD-19: a table written twice: the save goes to the last one, the one that zendo reads.
#[test]
fn a_table_written_twice_saves_into_the_last() {
    let text = "sound = tru\n[notes]\npath = \"/n\"\nmachine = \"a\"\n[notes]\npath = \"/n\"\nmachine = \"b\"\n";
    let out = save(text, |c| c.notes_repo_mut().unwrap().machine = "c".into());
    assert_eq!(
        read_text(&out).0.notes_repo().cloned().map(|n| n.machine),
        Some("c".into())
    );
    assert_eq!(out, text.replace("machine = \"b\"", "machine = \"c\""));
}

// CMD-19: a dotted setting before the first table changes on its own line, without a new table.
#[test]
fn a_dotted_setting_changes_its_line() {
    let text = "sound = tru\nnotes.path = \"/n\"\nnotes.machine = \"m\"\n";
    let out = save(text, |c| c.notes_repo_mut().unwrap().machine = "c".into());
    assert_eq!(
        out,
        text.replace("notes.machine = \"m\"", "notes.machine = \"c\"")
    );
}

// CMD-19: a key with a control character is written as valid TOML, and reads back.
#[test]
fn a_key_with_a_control_character_reads_back() {
    let out = save("sound = tru\n", |c| {
        drop(c.profile_dirs.insert("A\u{1b}B".into(), "1".into()))
    });
    let (cfg, problems) = read_text(&out);
    assert_eq!(
        cfg.profile_dirs.get("A\u{1b}B").map(String::as_str),
        Some("1"),
        "{out}"
    );
    assert_eq!(
        problems.len(),
        1,
        "only the old line with an error: {problems:?}"
    );
}

// CMD-19: a new setting of a dotted table comes as one more dotted line after the others, not as a
// second form of the table.
#[test]
fn a_new_dotted_setting_joins_the_others() {
    let text = "sound = tru\nnotes.path = \"/n\"\nnotes.machine = \"m\"\nmusic = true\n";
    let out = save(text, |c| c.notes_repo_mut().unwrap().sync_seconds = 99);
    assert_eq!(
        out,
        text.replace(
            "notes.machine = \"m\"\n",
            "notes.machine = \"m\"\nnotes.sync_seconds = 99\n"
        )
    );
}

// CMD-19: zendo compares the settings of the config as values, and a `nan` is equal to a `nan`,
// also in a list and in a table: a setting with one is no change.
#[test]
fn a_nan_is_equal_to_a_nan() {
    let v = |text: &str| text.parse::<toml::Table>().unwrap().remove("v").unwrap();
    for (a, b) in [
        ("v = nan", "v = nan"),
        ("v = nan", "v = -nan"),
        ("v = [1, nan]", "v = [1, nan]"),
        ("v = { a = { b = nan } }", "v = { a = { b = nan } }"),
        ("v = 1.5", "v = 1.5"),
    ] {
        assert!(same(&v(a), &v(b)), "{a} and {b}");
    }
    for (a, b) in [
        ("v = nan", "v = 1.0"),
        ("v = [nan]", "v = [nan, nan]"),
        ("v = { a = nan }", "v = { b = nan }"),
        ("v = 1", "v = 1.0"),
        ("v = \"nan\"", "v = nan"),
    ] {
        assert!(!same(&v(a), &v(b)), "{a} and {b}");
    }
    let table = |text: &str| text.parse::<toml::Table>().unwrap();
    let mut out = Vec::new();
    changes(
        &table("a = nan\n[b]\nc = [nan]\n"),
        &table("a = nan\n[b]\nc = [nan]\n"),
        &[],
        &mut out,
    );
    assert!(out.is_empty(), "no change");
}

// CMD-19: zendo reads a date as its text: a date and its text are the same value, another text is
// not.
#[test]
fn a_date_is_equal_to_its_text() {
    let v = |text: &str| text.parse::<toml::Table>().unwrap().remove("v").unwrap();
    assert!(same(
        &v("v = 1979-05-27T07:32:00Z"),
        &v("v = \"1979-05-27T07:32:00Z\"")
    ));
    assert!(same(&v("v = [07:32:00]"), &v("v = [\"07:32:00\"]")));
    assert!(!same(&v("v = 1979-05-27"), &v("v = \"1979-05-28\"")));
    assert!(!same(&v("v = 1979-05-27"), &v("v = 1979-05-28")));
}

// CMD-19: a byte order mark stays the first char of the file, also when a new setting goes
// before the first table of a file with an error.
#[test]
fn a_byte_order_mark_stays_first() {
    for text in [
        "\u{feff}[notes]\npath = \"/n\"\nmachine = \"m\"\n[highlight]\noops\n",
        "\u{feff}[notes]\npath = \"/n\"\nmachine = \"m\"\n",
    ] {
        let after = save(text, |c| c.sound = Some(false));
        assert!(
            after.starts_with('\u{feff}') && after.matches('\u{feff}').count() == 1,
            "{after:?}"
        );
        let (cfg, _) = read_text(&after);
        assert_eq!(
            (
                cfg.sound,
                cfg.notes_repo()
                    .cloned()
                    .map(|n| n.path.display().to_string())
            ),
            (Some(false), Some("/n".into())),
            "{after:?}"
        );
    }
}

// CMD-19: in a file with an error, a setting over several lines, as a list or a text, changes and
// goes as a whole: no line of its old value stays behind.
#[test]
fn a_setting_over_several_lines_changes_as_a_whole() {
    let list = "trusted_dirs = [\n  \"/a\",\n  \"/b\",\n]\noops\n[notes]\npath = \"/n\"\nmachine = \"m\"\n";
    assert_eq!(
        save(list, |c| c.trusted_dirs.truncate(1)),
        "trusted_dirs = [\"/a\"]\noops\n[notes]\npath = \"/n\"\nmachine = \"m\"\n"
    );
    assert_eq!(
        save(list, |c| c.trusted_dirs.clear()),
        "oops\n[notes]\npath = \"/n\"\nmachine = \"m\"\n"
    );
    let text = "agent = \"\"\"\nmy\n\"\"\"\noops\n";
    assert_eq!(
        save(text, |c| c.agent = Some("x".into())),
        "agent = \"x\"\noops\n"
    );
    for out in [
        save(list, |c| c.trusted_dirs.truncate(1)),
        save(text, |c| c.agent = Some("x".into())),
    ] {
        assert_eq!(read_text(&out).1.len(), 1, "only the typo: {out}");
    }
}

// CMD-19: a line in a text over several lines is no setting: zendo changes the setting itself.
#[test]
fn a_line_in_a_text_is_no_setting() {
    let text = "s = \"\"\"\nsound = true\n\"\"\"\noops\nsound = false\n";
    assert_eq!(
        save(text, |c| c.sound = Some(true)),
        "s = \"\"\"\nsound = true\n\"\"\"\noops\nsound = true\n"
    );
}

// CMD-19: the removal of the last table of a file with an error keeps the line end at the end.
#[test]
fn the_line_end_at_the_end_stays() {
    let text = "oops\nsound = false\n[notes]\npath = \"/n\"\nmachine = \"m\"\n";
    assert_eq!(save(text, |c| c.notes = None), "oops\nsound = false\n");
    assert_eq!(
        save("oops\nsound = false", |c| c.sound = Some(true)),
        "oops\nsound = true"
    );
}

// CMD-19: a value with a line end, which zendo writes as a text over several lines, reads back,
// also in a file with an error.
#[test]
fn a_value_with_a_line_end_reads_back() {
    for text in [
        "[notes]\npath = \"/n\"\nmachine = \"m\"\n",
        "oops\n[notes]\npath = \"/n\"\nmachine = \"m\"\n[profiles.w]\nA = \"1\"\n",
    ] {
        let out = save(text, |c| {
            c.notes_repo_mut().unwrap().machine = "a\nb".into()
        });
        let (cfg, _) = read_text(&out);
        assert_eq!(
            cfg.notes_repo().cloned().map(|n| n.machine).as_deref(),
            Some("a\nb"),
            "{out}"
        );
    }
}

// CMD-19: after a typo that leaves a text or a list open, the writer changes the settings below it
// as they are read: a setting over several lines as a whole, a line between two open texts as a
// setting.
#[test]
fn the_writer_reads_the_settings_after_an_open_typo() {
    let text = "oops = \"\"\"x\ntrusted_dirs = [\n  \"/a\",\n  \"/b\",\n]\n[notes]\npath = \"/n\"\nmachine = \"m\"\n";
    let out = save(text, |c| c.trusted_dirs.truncate(1));
    assert_eq!(
        out,
        "oops = \"\"\"x\ntrusted_dirs = [\"/a\"]\n[notes]\npath = \"/n\"\nmachine = \"m\"\n"
    );
    let text = "oops1 = \"\"\"x\nsound = false\noops2 = \"\"\"y\n";
    assert_eq!(
        save(text, |c| c.sound = Some(true)),
        "oops1 = \"\"\"x\nsound = true\noops2 = \"\"\"y\n"
    );
    assert_eq!(
        save(text, |c| c.sound = None),
        "oops1 = \"\"\"x\noops2 = \"\"\"y\n"
    );
}

// FAIL-2, LSP-23: settings that have no TOML form, as a JSON null in the options of a server, are
// an error that says why; the edit does not give the file back unchanged as if all went well.
#[test]
fn settings_with_no_toml_form_are_an_error() {
    let old = UserConfig::default();
    let mut new = UserConfig::default();
    let options = serde_json::json!({"x": null}).as_object().cloned();
    new.lsp.insert(
        "rust".into(),
        lsp::Entry {
            options,
            ..Default::default()
        },
    );
    let err = edit_bytes(b"sound = true\n", &old, &new).expect_err("no TOML form");
    assert!(err.starts_with("the settings have no TOML form"), "{err}");
}
