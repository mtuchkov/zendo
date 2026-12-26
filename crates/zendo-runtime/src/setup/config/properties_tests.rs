//! Property tests of the reader and the writer of the config (docs/zendo/cli/config-errors.md):
//! generated valid files against a strict TOML reader, the same files with one typo, and saves.

use super::UserConfig;
use super::read::read_text;
use proptest::prelude::{
    Just, ProptestConfig, Strategy, any, prop, prop_assert, prop_assert_eq, prop_assume,
    prop_oneof, proptest,
};
use proptest::test_runner::RngSeed;
use std::collections::HashSet;
use std::env;

/// A setting or a table of a generated file: its lines, without the line end of its last line.
type Item = String;

fn key() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_]{0,5}".prop_filter("no key of zendo or of the tables of the test", |k| {
        let taken = [
            "sound",
            "music",
            "width",
            "agent",
            "notes",
            "profiles",
            "trusted_dirs",
            "name_models",
            "keys",
            "env",
            "stats",
            "usage",
            "keymap",
            "system_ca",
            "highlight",
            "lsp",
        ];
        !taken.contains(&k.as_str())
            && ![
                "dir",
                "user",
                "since",
                "meta",
                "a",
                "path",
                "machine",
                "claude",
                "sync_seconds",
            ]
            .contains(&k.as_str())
    })
}

/// A text in double quotes, with escapes of quotes and of `\`, and chars that look as TOML.
fn basic() -> impl Strategy<Value = String> {
    "[a-z \\[\\]#,=.{}'\"\\\\-]{0,12}"
        .prop_map(|s| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")))
}

/// A text in single quotes, with chars that look as TOML.
fn literal() -> impl Strategy<Value = String> {
    "[a-z \\[\\]#,=.{}\"\\\\-]{0,12}".prop_map(|s| format!("'{s}'"))
}

/// A text over several lines, of either kind, whose lines look as headers, comments and quotes.
fn long() -> impl Strategy<Value = String> {
    let line = prop_oneof![
        Just("[notes]".to_string()),
        Just("# c".to_string()),
        "[a-z \\[\\]#,=.'\"-]{0,10}"
    ];
    (prop::collection::vec(line, 0..4), any::<bool>()).prop_map(|(lines, basic)| {
        let (q, other) = if basic {
            ("\"\"\"", "'''")
        } else {
            ("'''", "\"\"\"")
        };
        let body: Vec<String> = lines
            .iter()
            .map(|l| {
                l.replace(q, other)
                    .replace('\\', "/")
                    .replace("\"\"", "\"")
                    .replace("''", "'")
            })
            .collect();
        format!("{q}\n{}\n{q}", body.join("\n"))
    })
}

/// A value of TOML in one line.
fn value() -> impl Strategy<Value = String> {
    let leaf = prop_oneof![
        any::<i32>().prop_map(|n| n.to_string()),
        any::<bool>().prop_map(|b| b.to_string()),
        basic(),
        literal()
    ];
    leaf.prop_recursive(2, 8, 4, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(|v| format!("[{}]", v.join(", "))),
            prop::collection::btree_map(key(), inner, 0..3).prop_map(|v| format!(
                "{{ {} }}",
                v.iter()
                    .map(|(k, v)| format!("{k} = {v}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        ]
    })
}

/// A list over several lines, with comments and blank lines between its elements, a list in it
/// that opens on the line of its first element, and a last element with or without a comma.
fn list() -> impl Strategy<Value = String> {
    let element = prop_oneof![
        value().prop_map(|v| format!("  {v},")),
        (value(), value()).prop_map(|(a, b)| format!("  [{a},\n    {b}],")),
        Just("  # c".to_string()),
        Just(String::new()),
    ];
    (
        prop::collection::vec(element, 0..5),
        prop::option::of(value()),
    )
        .prop_map(|(lines, last)| {
            let last = last.map(|v| format!("\n  {v}")).unwrap_or_default();
            format!("[\n{}{last}\n]", lines.join("\n"))
        })
}

/// A setting that zendo does not know, of any form.
fn unknown() -> impl Strategy<Value = Item> {
    (key(), prop_oneof![value(), long(), list()]).prop_map(|(k, v)| format!("{k} = {v}"))
}

/// The settings of zendo before the first table.
fn root() -> impl Strategy<Value = Vec<Item>> {
    let known = prop_oneof![
        any::<bool>().prop_map(|b| format!("sound = {b}")),
        any::<bool>().prop_map(|b| format!("music = {b}")),
        (40u16..200).prop_map(|w| format!("width = {w}")),
        basic().prop_map(|s| format!("agent = {s}")),
    ];
    prop::collection::vec(prop_oneof![known, unknown()], 0..6).prop_map(|items| {
        // A setting of zendo once: the first of a name stays.
        let mut seen = HashSet::new();
        items
            .into_iter()
            .filter(|i| seen.insert(i.split(" = ").next().unwrap_or("").to_string()))
            .collect()
    })
}

/// A record of the trust, and maybe a table under it.
fn record() -> impl Strategy<Value = Item> {
    (basic(), basic(), prop::option::of(unknown()), any::<bool>()).prop_map(
        |(dir, user, extra, meta)| {
            let extra = extra.map(|e| format!("\n{e}")).unwrap_or_default();
            let meta = if meta {
                "\n[trusted_dirs.meta]\na = 1"
            } else {
                ""
            };
            format!("[[trusted_dirs]]\ndir = {dir}\nuser = {user}{extra}{meta}")
        },
    )
}

/// The tables of zendo, each once.
fn tables() -> impl Strategy<Value = Vec<Item>> {
    let notes = (basic(), basic(), prop::option::of(unknown())).prop_map(|(p, m, e)| {
        format!(
            "[notes]\npath = {p}\nmachine = {m}{}",
            e.map(|e| format!("\n{e}")).unwrap_or_default()
        )
    });
    let name = prop_oneof![key(), basic()];
    let profile = (name, prop::collection::vec((key(), basic()), 0..3)).prop_map(|(p, vars)| {
        let mut seen = HashSet::new();
        let vars: Vec<String> = vars
            .into_iter()
            .filter(|(k, _)| seen.insert(k.clone()))
            .map(|(k, v)| format!("{k} = {v}"))
            .collect();
        format!("[profiles.{p}]\n{}", vars.join("\n"))
    });
    let models = basic().prop_map(|m| format!("[name_models]\nclaude = {m}"));
    (
        prop::option::of(notes),
        prop::option::of(profile),
        prop::option::of(models),
        prop::collection::vec(record(), 0..3),
    )
        .prop_map(|(n, p, m, r)| n.into_iter().chain(p).chain(m).chain(r).collect())
}

/// A valid file: its items, and how it is written.
#[derive(Clone, Debug)]
struct File {
    items: Vec<Item>,
    crlf: bool,
    bom: bool,
    end: bool,
}

impl File {
    fn text(&self, typo: Option<(usize, &str)>) -> String {
        let mut items = self.items.clone();
        if let Some((at, line)) = typo {
            items.insert(at.min(items.len()), line.to_string());
        }
        let text = format!(
            "{}{}{}",
            if self.bom { "\u{feff}" } else { "" },
            items.join("\n"),
            if self.end { "\n" } else { "" }
        );
        if self.crlf {
            text.replace('\n', "\r\n")
        } else {
            text
        }
    }
}

fn file() -> impl Strategy<Value = File> {
    let gap = prop_oneof![Just(None), Just(Some("")), Just(Some("# a comment"))];
    (
        root(),
        tables(),
        prop::collection::vec(gap, 8),
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
    )
        .prop_map(|(root, tables, gaps, crlf, bom, end)| {
            let mut items = Vec::new();
            for (i, item) in root.into_iter().chain(tables).enumerate() {
                items.extend(gaps[i % gaps.len()].map(str::to_string));
                items.push(item);
            }
            File {
                items,
                crlf,
                bom,
                end,
            }
        })
}

/// What zendo reads, as a value to compare.
fn reading(text: &str) -> (toml::Value, usize) {
    let (cfg, problems) = read_text(text);
    (toml::Value::try_from(&cfg).unwrap(), problems.len())
}

/// What a strict TOML reader reads, for zendo. TOML lets a reader take a line end in a text as
/// `\n`, and zendo does.
fn strict(text: &str) -> toml::Value {
    let cfg: UserConfig =
        toml::from_str(&text.trim_start_matches('\u{feff}').replace("\r\n", "\n"))
            .expect("the file is valid TOML");
    toml::Value::try_from(&cfg).unwrap()
}

/// What zendo reads from `text` without a typo, less the strict setting whose block holds the typo
/// at the item `at`: a line with an error costs a strict setting whole, and an older profile its
/// own table (PROFILE-14).
fn without_torn(f: &File, at: usize, valid: &str) -> toml::Value {
    let mut v = reading(valid).0;
    let header = f.items[..at]
        .iter()
        .rev()
        .find_map(|i| i.lines().next().filter(|l| l.starts_with('[')));
    let Some(header) = header.and_then(|h| toml::from_str::<toml::Table>(&format!("{h}\n")).ok())
    else {
        return v;
    };
    let Some(t) = v.as_table_mut() else { return v };
    match header.iter().next() {
        Some((k, toml::Value::Table(profiles))) if k == "profiles" => {
            if let (Some(toml::Value::Table(all)), Some(name)) =
                (t.get_mut("profiles"), profiles.keys().next())
            {
                all.remove(name);
            }
            if t.get("profiles")
                .and_then(toml::Value::as_table)
                .is_some_and(toml::Table::is_empty)
            {
                t.remove("profiles");
            }
        }
        Some((k, _)) if ["notes", "name_models"].contains(&k.as_str()) => drop(t.remove(k)),
        _ => {}
    }
    v
}

const TYPOS: [&str; 8] = [
    "oops", "= 1", "x y = 1", "a = \"x", "a = 'x", "]", "oops = [", "oops = {",
];

proptest! {
    // A fixed seed keeps `cargo test` the same at each run; `PROPTEST_SEED=<n>` tries other files.
    #![proptest_config(ProptestConfig {
        cases: 2000,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // CMD-23: a valid file reads as a TOML reader reads it, with no problem.
    #[test]
    fn a_valid_file_reads_as_toml(f in file()) {
        let text = f.text(None);
        prop_assert_eq!(reading(&text), (strict(&text), 0), "{}", text);
    }

    // CMD-24, CMD-25, PROFILE-14: one typo costs only its line: every setting reads as in the file
    // without it, but a strict setting whose block holds it, and the problems name the line of the
    // typo.
    #[test]
    fn a_typo_costs_only_its_line(f in file(), at in 0usize..16, typo in 0usize..TYPOS.len()) {
        let at = at % (f.items.len() + 1);
        let (text, valid) = (f.text(Some((at, TYPOS[typo]))), f.text(None));
        let line = 1 + f.items[..at].iter().map(|i| i.split('\n').count()).sum::<usize>();
        let (cfg, problems) = read_text(&text);
        prop_assert_eq!(toml::Value::try_from(&cfg).unwrap(), without_torn(&f, at, &valid), "{}", text);
        prop_assert!(problems.iter().any(|p| p.line == Some(line)), "line {}: {:?}\n{}", line, problems, text);
    }

    // CMD-24: a typo that opens a text over several lines costs only its line when no end of such a
    // text comes after it.
    #[test]
    fn an_open_text_costs_only_its_line(f in file(), at in 0usize..16, basic in any::<bool>()) {
        let at = at % (f.items.len() + 1);
        let q = if basic { "\"\"\"" } else { "'''" };
        prop_assume!(!f.items[at..].iter().any(|i| i.contains(q)));
        let typo = format!("oops = {q}x");
        let text = f.text(Some((at, &typo)));
        prop_assert_eq!(reading(&text).0, without_torn(&f, at, &f.text(None)), "{}", text);
    }

    // CMD-27: a save reads back with the new value and every other setting as before, in a valid
    // file and in one with a typo, and keeps the line end at the end and a byte order mark.
    #[test]
    fn a_save_reads_back(f in file(), typo in prop::option::of(0usize..6), at in 0usize..16, change in 0usize..5) {
        let at = at % (f.items.len() + 1);
        let text = f.text(typo.map(|t| (at, TYPOS[t])));
        let (old, problems) = read_text(&text);
        let mut new = old.copy();
        match change {
            0 => new.sound = Some(!new.sound.unwrap_or(true)),
            1 => new.width = Some(new.width.unwrap_or(80) + 1),
            2 => new.agent = Some("a \"new\" one".into()),
            3 => new.notes = None,
            _ => new.music = None,
        }
        let after = String::from_utf8(super::write::edit_bytes(text.as_bytes(), &old, &new).unwrap()).unwrap();
        let (read, now) = read_text(&after);
        prop_assert_eq!(toml::Value::try_from(&read).unwrap(), toml::Value::try_from(&new).unwrap(), "{}\n---\n{}", text, after);
        // A save adds no problem; the removal of a table takes a typo in it along.
        prop_assert!(now.len() <= problems.len() && (change == 3 || now.len() == problems.len()), "{:?}\n{}\n---\n{}", now, text, after);
        prop_assert_eq!(after.starts_with('\u{feff}'), text.starts_with('\u{feff}'));
        prop_assert!(!text.ends_with('\n') || after.ends_with('\n') || after.trim_start_matches('\u{feff}').is_empty(), "{:?}", after);
    }
}
