//! The awk programs of the hooks run on Linux and on macOS (issue #203): a comparison in the
//! expression of `print` or `printf` stands in parentheses. The grammar of POSIX awk has no
//! comparison (`==`, `!=`, `<`, `<=`, `>=`) in an unparenthesized expression of `print`, as `>`
//! there is a redirection. The awk of macOS stops on it with a syntax error, while gawk and mawk
//! on Linux take it, so only the macOS job of CI would show it.
//!
//! The check reads the files of `.githooks` and `install.sh` as the shell does and takes their
//! programs of awk ([`shell`], [`programs`]), then reads each statement of `print` of each program, also over
//! several lines ([`print`]).

use std::fs;
use std::path::{Path, PathBuf};

#[path = "hook_awk/print.rs"]
mod print;
#[path = "hook_awk/programs.rs"]
mod programs;
#[path = "hook_awk/shell.rs"]
mod shell;

/// The comparisons outside parentheses in the prints of the awk programs of the shell script
/// `text`, each as `name:line: `op` in `line``.
fn findings(name: &str, text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let lines = &lines;
    programs::awk_programs(text)
        .into_iter()
        .flat_map(|program| {
            let start = program.line;
            print::bare_comparisons(&program.code)
                .into_iter()
                .map(move |(offset, op)| {
                    let n = start + offset;
                    let source = lines.get(n - 1).map_or("", |l| l.trim());
                    format!("{name}:{n}: `{op}` in `{source}`")
                })
        })
        .collect()
}

/// The files of the checkout whose awk programs run on each system: the hooks and the installer.
fn scripts(root: &Path) -> Vec<PathBuf> {
    let hooks = fs::read_dir(zendo_checks::at(".githooks")).expect("the folder .githooks");
    let mut files: Vec<PathBuf> = hooks
        .map(|entry| entry.expect("an entry of .githooks").path())
        .filter(|path| zendo_checks::at(path).is_file())
        .chain([root.join("install.sh")])
        .collect();
    files.sort();
    files
}

/// The lines of `text` outside comments that run awk, from 1: a program of awk starts on each.
fn awk_lines(text: &str) -> Vec<usize> {
    let lines = text.lines().enumerate();
    lines
        .filter(|(_, l)| !l.trim_start().starts_with('#') && runs_awk(l))
        .map(|(n, _)| n + 1)
        .collect()
}

/// True when `line` has the word `awk`, or a variable whose name ends with `AWK` (`$AWK`,
/// `"${MY_AWK}"`), before a quoted program or an option.
fn runs_awk(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.match_indices("awk").any(|(i, _)| {
        let word = !lower[..i].ends_with(|c: char| c.is_ascii_alphanumeric());
        let after = lower[i + 3..].trim_start_matches(['}', '"']);
        word && [" '", " \"", " -"].iter().any(|s| after.starts_with(s))
    })
}

#[test]
fn the_awk_programs_of_the_hooks_print_no_comparison_without_parentheses() {
    let root = zendo_checks::root();
    let mut found = Vec::new();
    for path in scripts(root) {
        let name = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();
        let text =
            fs::read_to_string(zendo_checks::at(&path)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let programs: Vec<usize> = programs::awk_programs(&text)
            .iter()
            .map(|p| p.line)
            .collect();
        let lost: Vec<usize> = awk_lines(&text)
            .into_iter()
            .filter(|n| !programs.contains(n))
            .collect();
        assert!(
            lost.is_empty(),
            "{name}: the reader of the shell finds no program of awk on the lines {lost:?}"
        );
        found.extend(findings(&name, &text));
    }
    assert!(
        found.is_empty(),
        "the awk of macOS stops on a comparison outside parentheses in print; put the expression in parentheses:\n{}",
        found.join("\n")
    );
}

#[path = "hook_awk_tests.rs"]
mod tests;
