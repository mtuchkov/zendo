//! AGENTS.md, Documentation: a document has about two pages, 1,000 words, and each requirement
//! has the syntax of its pattern. The gaps that exist are counted in
//! `tests/doc-limits-baseline.toml`: a new one fails, and a closed one lowers its number.

use std::fs;
use std::path::{Path, PathBuf};

const WORDS: usize = 1000;
const FOLDERS: [&str; 2] = ["docs/zendo", "docs/milestones"];

fn documents(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(zendo_checks::at(dir)).unwrap().flatten() {
        let path = dir.join(entry.file_name());
        if zendo_checks::at(&path).is_dir() {
            documents(&path, out);
        } else if path.extension().is_some_and(|x| x == "md") {
            out.push(path);
        }
    }
}

/// The words of the text after the front matter. A mark of a table has no letter and no digit,
/// so it is no word.
fn words(text: &str) -> usize {
    let body = text
        .strip_prefix("---")
        .and_then(|rest| rest.split_once("\n---"))
        .map_or(text, |(_, body)| body);
    body.split_whitespace()
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .count()
}

/// The first word that the pattern asks for; `None` for a pattern with no keyword.
fn keyword(pattern: &str) -> Option<Option<&'static str>> {
    match pattern {
        "Ubiquitous" => Some(None),
        "Event" => Some(Some("When")),
        "State" => Some(Some("While")),
        "Optional" => Some(Some("Where")),
        "Unwanted" => Some(Some("If")),
        _ => None,
    }
}

/// A row `| ID | Pattern | Requirement | Source |` whose requirement starts with a different
/// word than its pattern asks for.
fn wrong_pattern(line: &str) -> Option<String> {
    let cells: Vec<&str> = line.split('|').map(str::trim).collect();
    let [_, id, pattern, text, ..] = cells[..] else {
        return None;
    };
    let (wanted, first) = (keyword(pattern)?, text.split_whitespace().next()?);
    let ok = match wanted {
        Some(word) => first == word,
        None => !["When", "While", "Where", "If"].contains(&first),
    };
    (!ok).then(|| format!("{id}: the pattern {pattern} and the first word `{first}`"))
}

fn baseline(key: &str) -> usize {
    let text = fs::read_to_string(zendo_checks::at("tests/doc-limits-baseline.toml")).unwrap();
    let table: toml::Table = text.parse().unwrap();
    usize::try_from(table[key].as_integer().unwrap()).unwrap()
}

fn all() -> Vec<(PathBuf, String)> {
    let mut paths = Vec::new();
    FOLDERS
        .iter()
        .for_each(|folder| documents(Path::new(folder), &mut paths));
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            (
                path.clone(),
                fs::read_to_string(zendo_checks::at(path)).unwrap(),
            )
        })
        .collect()
}

#[test]
fn the_number_of_long_documents_is_the_baseline() {
    let long: Vec<String> = all()
        .iter()
        .map(|(path, text)| (path, words(text)))
        .filter(|(_, n)| *n > WORDS)
        .map(|(path, n)| format!("{}: {n} words", path.display()))
        .collect();
    assert_eq!(
        long.len(),
        baseline("documents_over_limit"),
        "documents over {WORDS} words:\n{}",
        long.join("\n")
    );
}

#[test]
fn the_number_of_wrong_patterns_is_the_baseline() {
    let wrong: Vec<String> = all()
        .iter()
        .flat_map(|(path, text)| {
            text.lines()
                .filter_map(wrong_pattern)
                .map(move |gap| format!("{}: {gap}", path.display()))
        })
        .collect();
    assert_eq!(
        wrong.len(),
        baseline("patterns_wrong"),
        "requirements with a wrong pattern:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn a_mark_of_a_table_is_no_word_and_the_front_matter_does_not_count() {
    assert_eq!(
        words(
            "---\nstatus: \"draft\"\n---\n# A title\n\n| ID | Text |\n| -- | ---- |\n| X-1 | One two. |\n"
        ),
        7
    );
}

#[test]
fn a_row_must_start_with_the_word_of_its_pattern() {
    assert!(
        wrong_pattern("| X-1 | Event | When a key comes, the system shall act. | Design |")
            .is_none()
    );
    assert!(wrong_pattern("| X-2 | Ubiquitous | The system shall act. | Design |").is_none());
    assert!(
        wrong_pattern("| X-3 | Ubiquitous | When a key comes, the system shall act. | Design |")
            .is_some()
    );
    assert!(
        wrong_pattern("| X-4 | Unwanted | When a key comes, the system shall act. | Design |")
            .is_some()
    );
    assert!(wrong_pattern("| ID | Pattern | Requirement | Source |").is_none());
}
