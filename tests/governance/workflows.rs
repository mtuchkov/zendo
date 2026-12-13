//! The workflows of CI: `.github/workflows/rust.yml` has a job on `macos-latest` that runs clippy
//! with `-D warnings`, the tests with nextest and the doctests (issue #203, plan of issue #190,
//! D6). No crate of the build reads YAML, so the check reads the lines of the file: the jobs are
//! the keys under `jobs:`, and the commands are the values of `run:`, one line or a block.

use std::path::Path;

/// The commands that the macOS job runs, each a part of a `run:` value.
const MACOS_COMMANDS: [&str; 3] = ["cargo clippy --all-targets -- -D warnings", "cargo nextest run", "cargo test --doc"];

/// A job of a workflow: its key under `jobs:` and its lines, without comments.
struct Job {
    name: String,
    lines: Vec<String>,
}

/// The indent of `line`: the number of its leading spaces.
fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// `line` without its comment: a `#` at the start or after a space ends the line.
fn without_comment(line: &str) -> &str {
    let cut = line.char_indices().find(|&(i, c)| c == '#' && (i == 0 || line[..i].ends_with(' '))).map_or(line.len(), |(i, _)| i);
    line[..cut].trim_end()
}

/// The jobs of the workflow `text`: each key one level under the top-level key `jobs:`.
fn jobs(text: &str) -> Vec<Job> {
    let lines: Vec<&str> = text.lines().map(without_comment).filter(|l| !l.trim().is_empty()).collect();
    let body: Vec<&str> = lines.iter().skip_while(|l| **l != "jobs:").skip(1).take_while(|l| indent(l) > 0).copied().collect();
    let Some(level) = body.first().map(|l| indent(l)) else { return Vec::new() };
    body.iter().fold(Vec::new(), |mut jobs: Vec<Job>, line| {
        if indent(line) == level {
            jobs.push(Job { name: line.trim().trim_end_matches(':').to_string(), lines: Vec::new() });
        } else if let Some(job) = jobs.last_mut() {
            job.lines.push((*line).to_string());
        }
        jobs
    })
}

/// The value of the key `key` on `line`, a key of a mapping or of the first entry of a list.
fn value_of<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line.trim_start().trim_start_matches("- ").trim_start();
    rest.strip_prefix(key)?.strip_prefix(':').map(str::trim)
}

/// The commands of `job`: each `run:` value, and the lines of a `run: |` or `run: >` block.
fn commands(job: &Job) -> Vec<String> {
    let mut found = Vec::new();
    let mut block: Option<usize> = None;
    for line in &job.lines {
        if block.is_some_and(|level| indent(line) > level) {
            found.push(line.trim().to_string());
            continue;
        }
        block = None;
        match value_of(line, "run") {
            Some("|" | ">" | "|-" | ">-") => block = Some(indent(line)),
            Some(value) => found.push(value.to_string()),
            None => {}
        }
    }
    found
}

/// `job` runs on the runner `runner`.
fn runs_on(job: &Job, runner: &str) -> bool {
    job.lines.iter().filter_map(|l| value_of(l, "runs-on")).any(|v| v.trim_matches('"') == runner)
}

/// The problems of the workflow `text` against the macOS job of issue #203; empty when one job
/// on `macos-latest` runs each command of `MACOS_COMMANDS` and lets no failure pass.
fn macos_problems(text: &str) -> Vec<String> {
    let jobs = jobs(text);
    let Some(job) = jobs.iter().find(|j| runs_on(j, "macos-latest")) else {
        return vec!["no job runs on macos-latest".to_string()];
    };
    let run = commands(job);
    let missing = MACOS_COMMANDS.iter().filter(|c| !run.iter().any(|r| r.contains(**c))).map(|c| format!("the job {} does not run `{c}`", job.name));
    let lenient = job.lines.iter().filter(|l| value_of(l, "continue-on-error").is_some_and(|v| v != "false")).map(|l| format!("the job {} lets a failure pass: {}", job.name, l.trim()));
    missing.chain(lenient).collect()
}

const GOOD: &str = "name: Rust

on:
  pull_request:
    branches: [ \"main\" ]

jobs:
  lint:
    runs-on: ubuntu-latest
    steps:
    - run: cargo clippy --all-targets -- -D warnings

  # The macOS job.
  macos:
    runs-on: macos-latest
    steps:
    - uses: actions/checkout@v4
    - name: Lint
      run: cargo clippy --all-targets -- -D warnings
    - name: Tests
      run: |
        cargo nextest run --no-fail-fast
        cargo test --doc
";

#[test]
fn the_check_finds_the_jobs_and_their_commands() {
    let jobs = jobs(GOOD);
    let names: Vec<&str> = jobs.iter().map(|j| j.name.as_str()).collect();
    assert_eq!(names, ["lint", "macos"]);
    assert!(runs_on(&jobs[1], "macos-latest") && !runs_on(&jobs[0], "macos-latest"));
    assert_eq!(commands(&jobs[1]), ["cargo clippy --all-targets -- -D warnings", "cargo nextest run --no-fail-fast", "cargo test --doc"]);
    assert_eq!(macos_problems(GOOD), Vec::<String>::new());
}

#[test]
fn the_check_fails_without_a_macos_job() {
    let linux = GOOD.replace("macos-latest", "ubuntu-latest");
    assert_eq!(macos_problems(&linux), ["no job runs on macos-latest"]);
}

#[test]
fn the_check_fails_when_the_macos_job_misses_a_command() {
    let no_doc = GOOD.replace("        cargo test --doc\n", "");
    assert_eq!(macos_problems(&no_doc), ["the job macos does not run `cargo test --doc`"]);
    let lenient_lint = GOOD.replace("-D warnings\n    - name: Tests", "\n    - name: Tests");
    assert_eq!(macos_problems(&lenient_lint), ["the job macos does not run `cargo clippy --all-targets -- -D warnings`"]);
}

#[test]
fn a_command_in_a_comment_or_another_job_does_not_count() {
    let commented = GOOD.replace("        cargo nextest run --no-fail-fast\n", "        # cargo nextest run\n");
    assert_eq!(macos_problems(&commented), ["the job macos does not run `cargo nextest run`"]);
    let elsewhere = GOOD.replace("        cargo test --doc\n", "").replace("    - run: cargo clippy", "    - run: cargo test --doc\n    - run: cargo clippy");
    assert_eq!(macos_problems(&elsewhere), ["the job macos does not run `cargo test --doc`"]);
}

#[test]
fn the_check_fails_when_the_macos_job_lets_a_failure_pass() {
    let lenient = GOOD.replace("    - name: Tests\n", "    - name: Tests\n      continue-on-error: true\n");
    assert_eq!(macos_problems(&lenient), ["the job macos lets a failure pass: continue-on-error: true"]);
}

// Issue #203, plan of issue #190 (D5, D6): CI runs clippy, the tests and the doctests on macOS too.
#[test]
fn ci_runs_clippy_the_tests_and_the_doctests_on_macos() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/rust.yml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let problems = macos_problems(&text);
    assert!(problems.is_empty(), "{}: a job on macos-latest runs {MACOS_COMMANDS:?} (issue #203): {problems:?}", path.display());
}
