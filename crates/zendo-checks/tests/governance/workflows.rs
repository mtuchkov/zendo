//! The workflows of CI: `.github/workflows/rust.yml` has a job on the hosted image `macos-15` that
//! runs clippy with `-D warnings`, the tests with nextest and the doctests (issue #203, plan of
//! issue #190, D6). The label was `macos-latest` until 2026-12-24 and changed for runner capacity.
//! No workflow and no hook checks the version of a commit (ADR 0041, issue #205), and the job of
//! the workflow `Commit messages` has a name of its own among the required checks (D5). No crate
//! of the build reads YAML, so the check reads the lines of the file: the jobs are the keys under
//! `jobs:`, their steps are the entries of `steps:`, and the commands are the values of `run:`,
//! one line or a block. Not read: a `defaults:` block at the top of the workflow, and `set +e`
//! inside a block of commands.

use std::fs;
use std::path::PathBuf;

/// The commands that the macOS job runs, each a part of a `run:` value.
const MACOS_COMMANDS: [&str; 3] = [
    "cargo clippy --all-targets -- -D warnings",
    "cargo nextest run",
    "cargo test --doc",
];

/// The workflow of the jobs on Linux and on macOS.
const WORKFLOW: &str = ".github/workflows/rust.yml";

/// The label of the hosted macOS image of the macOS job (D6 of the plan of issue #190). It was
/// `macos-latest` until 2026-12-24: from 2026-12-23 GitHub gave that label no runner for 6 of 22
/// jobs, so the job pins an image with more capacity. Review the pin when GitHub announces the
/// retirement of the image `macos-15`.
const MACOS_RUNNER: &str = "macos-15";

/// The part of the tests that a runner of a matrix runs: the part of its shard.
const SHARD: &str = "${{ matrix.shard }}";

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
    let cut = line
        .char_indices()
        .find(|&(i, c)| c == '#' && (i == 0 || line[..i].ends_with(' ')))
        .map_or(line.len(), |(i, _)| i);
    line[..cut].trim_end()
}

/// The jobs of the workflow `text`: each key one level under the top-level key `jobs:`.
fn jobs(text: &str) -> Vec<Job> {
    let lines: Vec<&str> = text
        .lines()
        .map(without_comment)
        .filter(|l| !l.trim().is_empty())
        .collect();
    let body: Vec<&str> = lines
        .iter()
        .skip_while(|l| **l != "jobs:")
        .skip(1)
        .take_while(|l| indent(l) > 0)
        .copied()
        .collect();
    let Some(level) = body.first().map(|l| indent(l)) else {
        return Vec::new();
    };
    body.iter().fold(Vec::new(), |mut jobs: Vec<Job>, line| {
        if indent(line) == level {
            jobs.push(Job {
                name: line.trim().trim_end_matches(':').to_string(),
                lines: Vec::new(),
            });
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

/// The lines of the mapping under `key`, a key at the level of the first line of `lines`.
fn section(lines: &[String], key: &str) -> Vec<String> {
    let Some(level) = lines.first().map(|l| indent(l)) else {
        return Vec::new();
    };
    let mut rest = lines
        .iter()
        .skip_while(|l| !(indent(l) == level && value_of(l, key) == Some("")));
    rest.next().map_or_else(Vec::new, |_| {
        rest.take_while(|l| indent(l) > level).cloned().collect()
    })
}

/// The steps of `job`: the lines of each entry of its list `steps:`.
fn steps(job: &Job) -> Vec<Vec<String>> {
    let level = job.lines.first().map_or(0, |l| indent(l));
    let body: Vec<&String> = job
        .lines
        .iter()
        .skip_while(|l| !(indent(l) == level && value_of(l, "steps") == Some("")))
        .skip(1)
        .take_while(|l| indent(l) > level || l.trim_start().starts_with("- "))
        .collect();
    let item = body.first().map_or(0, |l| indent(l));
    body.into_iter()
        .fold(Vec::new(), |mut steps: Vec<Vec<String>>, line| {
            match steps.last_mut() {
                Some(step) if !(indent(line) == item && line.trim_start().starts_with("- ")) => {
                    step.push(line.clone())
                }
                _ => steps.push(vec![line.clone()]),
            }
            steps
        })
}

/// The commands of `lines`: each `run:` value, and the lines of a `run: |` or `run: >` block.
fn commands(lines: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    let mut block: Option<usize> = None;
    for line in lines {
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

/// The value of the key `key` of `step`, a key at the level of the step.
fn step_value<'a>(step: &'a [String], key: &str) -> Option<&'a str> {
    let keys = step.first().map_or(0, |l| indent(l) + 2);
    step.iter()
        .enumerate()
        .filter(|(i, l)| *i == 0 || indent(l) == keys)
        .find_map(|(_, l)| value_of(l, key))
}

/// The value of the key `key` of `job`, a key at the level of the job, not of a step.
fn job_value<'a>(job: &'a Job, key: &str) -> Option<&'a str> {
    let level = job.lines.first().map_or(0, |l| indent(l));
    job.lines
        .iter()
        .filter(|l| indent(l) == level && !l.trim_start().starts_with("- "))
        .find_map(|l| value_of(l, key))
}

/// The expression `expression` without `${{ }}`.
fn bare(expression: &str) -> String {
    expression
        .trim_start_matches("${{")
        .trim_end_matches("}}")
        .trim()
        .to_string()
}

/// The condition `if:` of `step`, without `${{ }}`; `None` when the step has none.
fn condition(step: &[String]) -> Option<String> {
    step_value(step, "if").map(bare)
}

/// `step` runs in a runner of the matrix with the shards `shards`: it has no condition, or the
/// condition `matrix.shard == <k>` with `k` one of the shards.
fn runs(step: &[String], shards: &[String]) -> bool {
    condition(step).is_none_or(|c| {
        c.strip_prefix("matrix.shard ==")
            .is_some_and(|k| shards.iter().any(|s| s == k.trim()))
    })
}

/// The command `command` lets its failure pass: it ends a failure with `|| true` or `|| :`, or
/// has any `||` after a command of `MACOS_COMMANDS`.
fn swallows(command: &str) -> bool {
    let tight: String = command.split_whitespace().collect();
    let after_required = MACOS_COMMANDS
        .iter()
        .filter_map(|c| command.find(c).map(|i| &command[i..]))
        .any(|rest| rest.contains("||"));
    tight.contains("||true") || tight.contains("||:") || after_required
}

/// The shell `shell` stops at the first failure: `bash`, `sh`, or a command with a short flag that
/// holds `e`, such as `bash -e {0}`. A step without a shell runs `bash -e {0}`.
fn stops_at_failure(shell: &str) -> bool {
    matches!(shell, "bash" | "sh")
        || shell
            .split_whitespace()
            .any(|t| t.starts_with('-') && !t.starts_with("--") && t.contains('e'))
}

/// `job` runs on the runner `runner`.
fn runs_on(job: &Job, runner: &str) -> bool {
    job.lines
        .iter()
        .filter_map(|l| value_of(l, "runs-on"))
        .any(|v| v.trim_matches('"') == runner)
}

/// The partitions of the tests of `job`: the part and the count of each
/// `--partition count:<part>/<count>`. The part can have spaces, such as `${{ matrix.shard }}`.
fn partitions(job: &Job) -> Vec<(String, usize)> {
    commands(&job.lines)
        .iter()
        .filter_map(|c| partition(c))
        .collect()
}

/// The part and the count of the partition of `command`; `None` without one.
fn partition(command: &str) -> Option<(String, usize)> {
    let (part, after) = command
        .split_once("--partition count:")?
        .1
        .split_once('/')?;
    let count = after
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .ok()?;
    Some((part.trim().to_string(), count))
}

/// The number of parts of the tests of `job`: the count of its partition, 1 without one.
fn parts(job: &Job) -> usize {
    partitions(job)
        .iter()
        .map(|(_, count)| *count)
        .max()
        .unwrap_or(1)
}

/// The shards of `job`: the values of `strategy.matrix.shard`, such as `[ 1, 2 ]`; empty without
/// it. A matrix with `include:` or `exclude:` is an error: the check reads only `shard:`.
fn shards(job: &Job) -> Result<Vec<String>, String> {
    let matrix = section(&section(&job.lines, "strategy"), "matrix");
    let level = matrix.first().map_or(0, |l| indent(l));
    let keys: Vec<&String> = matrix.iter().filter(|l| indent(l) == level).collect();
    if let Some(key) = keys
        .iter()
        .find(|l| value_of(l, "include").is_some() || value_of(l, "exclude").is_some())
    {
        return Err(format!(
            "the job {} has `{}` in its matrix: the check reads only `shard: [ ... ]`",
            job.name,
            key.trim()
        ));
    }
    let list = keys.iter().find_map(|l| value_of(l, "shard")).unwrap_or("");
    Ok(list
        .trim_matches(['[', ']'])
        .split(',')
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
        .collect())
}

/// The problems of the parts of the tests of `job`: each runner runs the part of its shard in a
/// step without a condition, and the matrix runs each part once.
fn part_problems(job: &Job, shards: &Result<Vec<String>, String>) -> Vec<String> {
    let count = parts(job);
    let want: Vec<String> = (1..=count).map(|n| n.to_string()).collect();
    let fixed = partitions(job).into_iter().filter(|(part, count)| *count > 1 && part != SHARD).map(|(part, count)| format!("the job {} runs the part {part} of {count} of the tests in each runner, in place of `{SHARD}`", job.name));
    let matrix = match shards {
        Err(problem) => Some(problem.clone()),
        Ok(found) => (count > 1 && *found != want).then(|| format!("the job {} runs {count} parts of the tests, but its matrix has the shards {found:?}", job.name)),
    };
    let in_parts = |step: &&Vec<String>| {
        commands(step)
            .iter()
            .filter_map(|c| partition(c))
            .any(|(_, count)| count > 1)
    };
    let guarded = steps(job)
        .iter()
        .filter(in_parts)
        .filter_map(|s| condition(s))
        .map(|c| {
            format!(
                "the job {} runs a part of the tests only if: {c}: each runner runs its part",
                job.name
            )
        })
        .collect::<Vec<_>>();
    fixed.chain(matrix).chain(guarded).collect()
}

/// The problems of the shells of `job`: each step with a command of `MACOS_COMMANDS` runs in a
/// shell that stops at a failure, its own or the default of the job.
fn shell_problems(job: &Job) -> Vec<String> {
    let default = section(&section(&job.lines, "defaults"), "run")
        .iter()
        .find_map(|l| value_of(l, "shell"))
        .map(str::to_string);
    let steps = steps(job);
    let problem = |command: &&str| {
        let with = steps
            .iter()
            .filter(|s| commands(s).iter().any(|r| r.contains(*command)));
        let shell = with
            .filter_map(|s| {
                step_value(s, "shell")
                    .map(str::to_string)
                    .or_else(|| default.clone())
            })
            .find(|sh| !stops_at_failure(sh))?;
        Some(format!(
            "the job {} runs `{command}` with the shell `{shell}`, which does not stop at a failure",
            job.name
        ))
    };
    MACOS_COMMANDS.iter().filter_map(problem).collect()
}

/// The problems of the commands of `job`: a step that can run runs each command of
/// `MACOS_COMMANDS`.
fn command_problems(job: &Job, shards: &[String]) -> Vec<String> {
    let steps = steps(job);
    let problem = |command: &&str| {
        let with: Vec<&Vec<String>> = steps
            .iter()
            .filter(|s| commands(s).iter().any(|r| r.contains(*command)))
            .collect();
        match with.first() {
            None => Some(format!("the job {} does not run `{command}`", job.name)),
            Some(step) if !with.iter().any(|s| runs(s, shards)) => Some(format!(
                "the job {} runs `{command}` only if: {}",
                job.name,
                condition(step).unwrap_or_default()
            )),
            Some(_) => None,
        }
    };
    MACOS_COMMANDS.iter().filter_map(problem).collect()
}

/// The places where `job` lets a failure pass: `continue-on-error`, or a command that `swallows`.
fn lenient_problems(job: &Job) -> Vec<String> {
    let flags = job
        .lines
        .iter()
        .filter(|l| value_of(l, "continue-on-error").is_some_and(|v| v != "false"))
        .map(|l| l.trim().to_string());
    let swallowed = commands(&job.lines).into_iter().filter(|c| swallows(c));
    flags
        .chain(swallowed)
        .map(|place| format!("the job {} lets a failure pass: {place}", job.name))
        .collect()
}

/// The problems of the workflow `text` against the macOS job of issue #203; empty when one job
/// on `MACOS_RUNNER` runs always, runs each command of `MACOS_COMMANDS` in a step that runs, lets
/// no failure pass, and runs each part of its tests once.
fn macos_problems(text: &str) -> Vec<String> {
    let Some(job) = macos_job(text) else {
        return vec![format!("no job runs on {MACOS_RUNNER}")];
    };
    let shards = shards(&job);
    let found = shards.clone().unwrap_or_default();
    let condition: Vec<String> = job_value(&job, "if")
        .map(|c| format!("the job {} runs only if: {}", job.name, bare(c)))
        .into_iter()
        .collect();
    [
        condition,
        command_problems(&job, &found),
        lenient_problems(&job),
        shell_problems(&job),
        part_problems(&job, &shards),
    ]
    .concat()
}

/// The macOS job of the workflow `text`.
fn macos_job(text: &str) -> Option<Job> {
    jobs(text).into_iter().find(|j| runs_on(j, MACOS_RUNNER))
}

/// The text of the workflow `WORKFLOW` of the checkout.
fn rust_yml() -> String {
    read(WORKFLOW)
}

/// The text of the file `rel` of the checkout.
fn read(rel: &str) -> String {
    let path = zendo_checks::root().join(rel);
    fs::read_to_string(zendo_checks::at(&path))
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// The files of the check of the version of each commit, which ADR 0041 removes (issue #205):
/// `version-merge.yml` came with pull request #138, and stays out too.
const VERSION_CHECKS: [&str; 4] = [
    ".github/workflows/version.yml",
    ".github/workflows/version-merge.yml",
    ".githooks/version-bump.sh",
    ".githooks/pull-versions.sh",
];

/// The files of `.github/workflows` and `.githooks` of the checkout whose text names a file of
/// `VERSION_CHECKS`.
fn callers_of_version_checks() -> Vec<String> {
    let root = zendo_checks::root();
    let names: Vec<&str> = VERSION_CHECKS
        .iter()
        .filter_map(|f| f.rsplit('/').next())
        .collect();
    let files = [".github/workflows", ".githooks"]
        .into_iter()
        .flat_map(|dir| {
            fs::read_dir(zendo_checks::at(dir))
                .unwrap()
                .flatten()
                .map(|e| e.path())
        });
    let calls = |path: &PathBuf| {
        fs::read_to_string(zendo_checks::at(path))
            .is_ok_and(|text| names.iter().any(|n| text.contains(n)))
    };
    let mut found: Vec<String> = files
        .filter(calls)
        .filter_map(|p| Some(p.strip_prefix(root).ok()?.display().to_string()))
        .collect();
    found.sort();
    found
}

// ADR 0041, issue #205: a version for each release tag, not for each commit. No workflow and no
// hook checks the version of a commit: the files of the check are gone, and nothing calls them.
#[test]
fn no_workflow_or_hook_checks_the_version_of_a_commit() {
    let left: Vec<&str> = VERSION_CHECKS
        .into_iter()
        .filter(|f| zendo_checks::at(f).exists())
        .collect();
    assert!(
        left.is_empty(),
        "the check of the version of each commit is gone (ADR 0041): delete {left:?}"
    );
    let callers = callers_of_version_checks();
    assert!(
        callers.is_empty(),
        "no workflow and no hook calls a check of the version of each commit (ADR 0041): {callers:?}"
    );
}

/// The burn-down of the format of ADR 0040, which issue #210 ends: the list of the unformatted
/// files, the script that checked the other files, and the check of the list.
const FORMAT_BURN_DOWN: [&str; 3] = [
    "tests/unformatted-files.txt",
    ".githooks/format-check.sh",
    "tests/governance/format_list.rs",
];

// ADR 0040, issue #210: the list of the unformatted files is empty and gone, with its script and
// its check, and the job `format` of CI checks each file with the pinned rustfmt.
#[test]
fn ci_checks_the_format_of_each_file_with_the_pinned_rustfmt() {
    let left: Vec<&str> = FORMAT_BURN_DOWN
        .into_iter()
        .filter(|f| zendo_checks::at(f).exists())
        .collect();
    assert!(
        left.is_empty(),
        "the burn-down of the format is over (ADR 0040, #210): delete {left:?}"
    );
    let text = rust_yml();
    let format = jobs(&text).into_iter().find(|j| j.name == "format");
    let commands = format.map(|j| commands(&j.lines)).unwrap_or_default();
    assert!(
        commands
            .iter()
            .any(|c| c == "cargo +1.100.1 fmt --all -- --check"),
        "{WORKFLOW}: the job `format` runs `cargo +1.100.1 fmt --all -- --check` (ADR 0040): {commands:?}"
    );
}

// Plan of issue #190 (D5), issue #205: the required checks name their jobs apart, so the job of
// `Commit messages` is not a second `lint` beside the job `lint` of `rust.yml`.
#[test]
fn the_job_of_the_commit_messages_is_named_commit_messages() {
    let names: Vec<String> = jobs(&read(".github/workflows/commit-messages.yml"))
        .into_iter()
        .map(|j| j.name)
        .collect();
    assert_eq!(
        names,
        ["commit-messages"],
        ".github/workflows/commit-messages.yml: its one job is `commit-messages` (D5 of the plan of issue #190)"
    );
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
    runs-on: macos-15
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
    assert!(runs_on(&jobs[1], MACOS_RUNNER) && !runs_on(&jobs[0], MACOS_RUNNER));
    assert_eq!(
        commands(&jobs[1].lines),
        [
            "cargo clippy --all-targets -- -D warnings",
            "cargo nextest run --no-fail-fast",
            "cargo test --doc"
        ]
    );
    assert_eq!(macos_problems(GOOD), Vec::<String>::new());
}

#[test]
fn the_check_fails_without_a_macos_job() {
    let linux = GOOD.replace(MACOS_RUNNER, "ubuntu-latest");
    assert_eq!(macos_problems(&linux), ["no job runs on macos-15"]);
}

// D6: the job pins the image `MACOS_RUNNER`; `macos-latest` got too few runners (2026-12-24).
#[test]
fn the_check_fails_when_the_macos_job_runs_on_macos_latest() {
    let latest = GOOD.replace(MACOS_RUNNER, "macos-latest");
    assert_eq!(macos_problems(&latest), ["no job runs on macos-15"]);
}

#[test]
fn the_check_fails_when_the_macos_job_misses_a_command() {
    let no_doc = GOOD.replace("        cargo test --doc\n", "");
    assert_eq!(
        macos_problems(&no_doc),
        ["the job macos does not run `cargo test --doc`"]
    );
    let lenient_lint = GOOD.replace("-D warnings\n    - name: Tests", "\n    - name: Tests");
    assert_eq!(
        macos_problems(&lenient_lint),
        ["the job macos does not run `cargo clippy --all-targets -- -D warnings`"]
    );
}

#[test]
fn a_command_in_a_comment_or_another_job_does_not_count() {
    let commented = GOOD.replace(
        "        cargo nextest run --no-fail-fast\n",
        "        # cargo nextest run\n",
    );
    assert_eq!(
        macos_problems(&commented),
        ["the job macos does not run `cargo nextest run`"]
    );
    let elsewhere = GOOD.replace("        cargo test --doc\n", "").replace(
        "    - run: cargo clippy",
        "    - run: cargo test --doc\n    - run: cargo clippy",
    );
    assert_eq!(
        macos_problems(&elsewhere),
        ["the job macos does not run `cargo test --doc`"]
    );
}

#[test]
fn the_check_fails_when_the_macos_job_lets_a_failure_pass() {
    let lenient = GOOD.replace(
        "    - name: Tests\n",
        "    - name: Tests\n      continue-on-error: true\n",
    );
    assert_eq!(
        macos_problems(&lenient),
        ["the job macos lets a failure pass: continue-on-error: true"]
    );
}

#[test]
fn the_check_fails_when_a_part_of_the_tests_has_no_runner() {
    let two = GOOD.replace(
        "cargo nextest run --no-fail-fast",
        "cargo nextest run --no-fail-fast --partition count:${{ matrix.shard }}/2",
    );
    assert_eq!(parts(&macos_job(&two).unwrap()), 2);
    assert_eq!(
        macos_problems(&two),
        ["the job macos runs 2 parts of the tests, but its matrix has the shards []"]
    );
    let one_shard = two.replace(
        "    runs-on: macos-15\n",
        "    runs-on: macos-15\n    strategy:\n      matrix:\n        shard: [ 1 ]\n",
    );
    assert_eq!(
        macos_problems(&one_shard),
        ["the job macos runs 2 parts of the tests, but its matrix has the shards [\"1\"]"]
    );
    let both = one_shard.replace("shard: [ 1 ]", "shard: [ 1, 2 ]");
    assert_eq!(macos_problems(&both), Vec::<String>::new());
}

// Issue #203, plan of issue #190 (D6): the tests on macOS took 971 s alone in the probe run
// 49052280761, over 15 minutes, so they run in two parts, each on a runner of its own, on the
// hosted image `MACOS_RUNNER`. The label changed from `macos-latest` on 2026-12-24 for runner
// capacity.
#[test]
fn the_tests_on_macos_run_in_two_parts() {
    let job = macos_job(&rust_yml())
        .unwrap_or_else(|| panic!("{WORKFLOW}: no job runs on {MACOS_RUNNER} (issue #203)"));
    assert_eq!(
        parts(&job),
        2,
        "{WORKFLOW}: the job {} runs the tests in two parts (D6 of the plan of issue #190)",
        job.name
    );
}

// Issue #203, plan of issue #190 (D5, D6): CI runs clippy, the tests and the doctests on macOS too.
#[test]
fn ci_runs_clippy_the_tests_and_the_doctests_on_macos() {
    let problems = macos_problems(&rust_yml());
    assert!(
        problems.is_empty(),
        "{WORKFLOW}: a job on {MACOS_RUNNER} runs {MACOS_COMMANDS:?} (issue #203): {problems:?}"
    );
}

/// `GOOD` with the tests in two parts, and a matrix of two shards.
fn two_parts() -> String {
    GOOD.replace(
        "cargo nextest run --no-fail-fast",
        "cargo nextest run --no-fail-fast --partition count:${{ matrix.shard }}/2",
    )
    .replace(
        "    runs-on: macos-15\n",
        "    runs-on: macos-15\n    strategy:\n      matrix:\n        shard: [ 1, 2 ]\n",
    )
}

#[test]
fn the_check_fails_when_each_runner_runs_the_same_part() {
    assert_eq!(macos_problems(&two_parts()), Vec::<String>::new());
    let fixed = two_parts().replace("count:${{ matrix.shard }}/2", "count:1/2");
    assert_eq!(
        macos_problems(&fixed),
        [
            "the job macos runs the part 1 of 2 of the tests in each runner, in place of `${{ matrix.shard }}`"
        ]
    );
}

#[test]
fn the_check_fails_when_a_step_with_a_command_cannot_run() {
    let never = GOOD.replace(
        "    - name: Tests\n",
        "    - name: Tests\n      if: false\n",
    );
    assert_eq!(
        macos_problems(&never),
        [
            "the job macos runs `cargo nextest run` only if: false",
            "the job macos runs `cargo test --doc` only if: false"
        ]
    );
    let no_shard = two_parts().replace(
        "    - name: Lint\n",
        "    - name: Lint\n      if: matrix.shard == 0\n",
    );
    assert_eq!(
        macos_problems(&no_shard),
        [
            "the job macos runs `cargo clippy --all-targets -- -D warnings` only if: matrix.shard == 0"
        ]
    );
    let first = two_parts().replace(
        "    - name: Lint\n",
        "    - name: Lint\n      if: ${{ matrix.shard == 1 }}\n",
    );
    assert_eq!(macos_problems(&first), Vec::<String>::new());
    let without_matrix = GOOD.replace(
        "    - name: Lint\n",
        "    - name: Lint\n      if: matrix.shard == 1\n",
    );
    assert_eq!(
        macos_problems(&without_matrix),
        [
            "the job macos runs `cargo clippy --all-targets -- -D warnings` only if: matrix.shard == 1"
        ]
    );
}

#[test]
fn the_check_fails_when_a_command_swallows_its_failure() {
    let or_true = GOOD.replace("cargo test --doc\n", "cargo test --doc || true\n");
    assert_eq!(
        macos_problems(&or_true),
        ["the job macos lets a failure pass: cargo test --doc || true"]
    );
    let or_colon = GOOD.replace(
        "-D warnings\n    - name: Tests",
        "-D warnings || :\n    - name: Tests",
    );
    assert_eq!(
        macos_problems(&or_colon),
        ["the job macos lets a failure pass: cargo clippy --all-targets -- -D warnings || :"]
    );
}

#[test]
fn the_check_reads_the_shards_only_under_strategy_matrix() {
    let elsewhere = two_parts().replace(
        "    strategy:\n      matrix:\n        shard: [ 1, 2 ]\n",
        "    env:\n      shard: [ 1, 2 ]\n",
    );
    assert_eq!(
        macos_problems(&elsewhere),
        ["the job macos runs 2 parts of the tests, but its matrix has the shards []"]
    );
    let include = two_parts().replace(
        "        shard: [ 1, 2 ]\n",
        "        shard: [ 1, 2 ]\n        include:\n        - shard: 3\n",
    );
    assert_eq!(
        macos_problems(&include),
        ["the job macos has `include:` in its matrix: the check reads only `shard: [ ... ]`"]
    );
    let exclude = include.replace("include:", "exclude:");
    assert_eq!(
        macos_problems(&exclude),
        ["the job macos has `exclude:` in its matrix: the check reads only `shard: [ ... ]`"]
    );
}

#[test]
fn the_check_fails_when_a_step_with_a_part_of_the_tests_has_a_condition() {
    let first_only = two_parts().replace(
        "    - name: Tests\n",
        "    - name: Tests\n      if: matrix.shard == 1\n",
    );
    assert_eq!(
        macos_problems(&first_only),
        [
            "the job macos runs a part of the tests only if: matrix.shard == 1: each runner runs its part"
        ]
    );
}

#[test]
fn the_check_fails_when_the_macos_job_has_a_condition() {
    let never = GOOD.replace(
        "    runs-on: macos-15\n",
        "    if: false\n    runs-on: macos-15\n",
    );
    assert_eq!(
        macos_problems(&never),
        ["the job macos runs only if: false"]
    );
    let push = GOOD.replace(
        "    runs-on: macos-15\n",
        "    runs-on: macos-15\n    if: ${{ github.event_name == 'push' }}\n",
    );
    assert_eq!(
        macos_problems(&push),
        ["the job macos runs only if: github.event_name == 'push'"]
    );
}

#[test]
fn the_check_fails_when_a_required_command_is_followed_by_an_or() {
    let echo = GOOD.replace("cargo test --doc\n", "cargo test --doc || echo skipped\n");
    assert_eq!(
        macos_problems(&echo),
        ["the job macos lets a failure pass: cargo test --doc || echo skipped"]
    );
    let exit = GOOD.replace(
        "cargo nextest run --no-fail-fast\n",
        "cargo nextest run --no-fail-fast || exit 0\n",
    );
    assert_eq!(
        macos_problems(&exit),
        ["the job macos lets a failure pass: cargo nextest run --no-fail-fast || exit 0"]
    );
}

#[test]
fn the_check_fails_when_a_shell_does_not_stop_at_a_failure() {
    let with_shell = |shell: &str| {
        GOOD.replace(
            "    - name: Tests\n",
            &format!("    - name: Tests\n      shell: {shell}\n"),
        )
    };
    for keeps in [
        "bash",
        "sh",
        "bash -e {0}",
        "bash --noprofile --norc -eo pipefail {0}",
    ] {
        assert_eq!(
            macos_problems(&with_shell(keeps)),
            Vec::<String>::new(),
            "the shell {keeps} stops at a failure"
        );
    }
    let doc = |shell: &str| {
        format!(
            "the job macos runs `cargo nextest run` with the shell `{shell}`, which does not stop at a failure"
        )
    };
    let both = |shell: &str| {
        vec![
            doc(shell),
            doc(shell).replace("cargo nextest run", "cargo test --doc"),
        ]
    };
    assert_eq!(macos_problems(&with_shell("bash {0}")), both("bash {0}"));
    assert_eq!(macos_problems(&with_shell("pwsh")), both("pwsh"));
    let defaults = GOOD.replace(
        "    runs-on: macos-15\n",
        "    runs-on: macos-15\n    defaults:\n      run:\n        shell: bash {0}\n",
    );
    let all = [
        doc("bash {0}").replace(
            "cargo nextest run",
            "cargo clippy --all-targets -- -D warnings",
        ),
        doc("bash {0}"),
        doc("bash {0}").replace("cargo nextest run", "cargo test --doc"),
    ];
    assert_eq!(macos_problems(&defaults), all);
}
