//! The skill `.skills/tea-component/SKILL.md`, the recipe to add or move a component of
//! `src/core`, agrees with the app graph (issue #225): it names each key `tea_*` that checks one of
//! its steps, each key of the graph that it names is a key of `tests/graph-baseline.toml`, and
//! each requirement ID that it names is in a requirement table of `docs/zendo`.

use std::collections::BTreeSet;
use std::path::Path;

use super::failure;
use std::fs;

/// The skill.
const SKILL: &str = ".skills/tea-component/SKILL.md";

/// The text of the skill.
fn skill() -> String {
    fs::read_to_string(zendo_checks::at(SKILL))
        .unwrap_or_else(|e| panic!("cannot read {SKILL}: {e}"))
}

/// The words of `text` that `keep` takes: a word holds letters, digits, `_` and `-`.
fn words(text: &str, keep: &dyn Fn(&str) -> bool) -> BTreeSet<String> {
    let parts = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'));
    parts.filter(|w| keep(w)).map(str::to_string).collect()
}

/// A key of the graph: a word `tea_*` or `graph_*`. The pattern `tea_*` itself ends with `_`, and
/// is no key.
fn key(word: &str) -> bool {
    let prefixed = word.starts_with("tea_") || word.starts_with("graph_");
    prefixed && !word.ends_with('_')
}

/// A requirement ID: capitals, a `-` and a number, such as `COMP-5`. A word of the same form that
/// is no requirement, such as `UTF-8`, fails the test: write it in other words in the skill.
fn requirement(word: &str) -> bool {
    word.split_once('-').is_some_and(|(name, number)| {
        !name.is_empty()
            && name.chars().all(|c| c.is_ascii_uppercase())
            && !number.is_empty()
            && number.chars().all(|c| c.is_ascii_digit())
    })
}

/// The IDs of the requirement tables of the documents under `dir`: the first cell of each row.
fn defined(dir: &Path, out: &mut BTreeSet<String>) {
    for path in fs::read_dir(zendo_checks::at(dir))
        .unwrap()
        .flatten()
        .map(|e| e.path())
    {
        if zendo_checks::at(&path).is_dir() {
            defined(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            let text = fs::read_to_string(zendo_checks::at(&path)).unwrap();
            let cells = text.lines().filter_map(|l| l.strip_prefix("| "));
            let ids = cells.filter_map(|cell| cell.split(' ').next());
            out.extend(ids.filter(|id| requirement(id)).map(str::to_string));
        }
    }
}

// Issue #225: the skill names each TEA key, and names no key that the graph does not have, so that
// the recipe and the test agree.
#[test]
fn the_skill_of_a_component_names_each_tea_key_and_no_other() {
    let named = words(&skill(), &key);
    let keys: BTreeSet<String> = failure::RULES.iter().map(|r| r.0.to_string()).collect();
    let missing: Vec<&String> = keys
        .iter()
        .filter(|k| k.starts_with("tea_") && !named.contains(*k))
        .collect();
    assert!(
        missing.is_empty(),
        "{SKILL} names no step that the TEA keys {missing:?} check: add the step with its key"
    );
    let known = |k: &&String| keys.contains(*k);
    let unknown: Vec<&String> = named.iter().filter(|k| !known(k)).collect();
    assert!(
        unknown.is_empty(),
        "{SKILL} names {unknown:?}, which are no keys of tests/graph-baseline.toml: name the key \
         that the test has"
    );
}

// The skill names each requirement by the ID of its specification (issue #225).
#[test]
fn the_skill_of_a_component_names_only_defined_requirements() {
    let mut ids = BTreeSet::new();
    defined(Path::new("docs/zendo"), &mut ids);
    let named = words(&skill(), &requirement);
    let unknown: Vec<&String> = named.difference(&ids).collect();
    assert!(
        unknown.is_empty(),
        "{SKILL} names {unknown:?}, which no requirement table of docs/zendo defines"
    );
}
