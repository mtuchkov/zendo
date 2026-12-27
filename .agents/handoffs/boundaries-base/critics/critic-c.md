# Critic of part C (architecture notes in every PR), head 942980694

Base 229dfba52. Clone `/data0/tmp-s4/s6/crit-c`. Probe files `/data0/tmp-s4/s6/crit-c-probe/`. Logs
`/data0/tmp-s4/s6/crit-c-logs/`.

## Verdict

**Accepted.** The hook does what the report and the docs say. Every body that the report, the
hook header, the template, or the test says fails does fail, on both paths (`--body` and `gh`).
The new test is red on the old hook (13/13) and green on the head. One low finding, which is
optional.

## Findings

| # | Location | Severity | Requirement | Finding | Suggested fix | Outcome |
| - | -------- | -------- | ----------- | ------- | ------------- | ------- |
| 1 | `.githooks/pr-requirements.sh`, `note=$(section Architecture …)` | low | AGENTS.md Architecture, Process (note "written from the template") | A section that holds only `###` headings and nothing under them passes (probe 12). The template says "do not delete the row", so a note with every row deleted is a form that the hook could catch cheaply. No doc claims that this form fails, so it is not a false claim. | Before the emptiness test, drop the lines that match `^#{3,} ` from the section, and add one case to `an_empty_architecture_section_fails`. Or leave it as a known limit. | open |

## Known limits (no finding)

- A note with meaningless text passes. This includes the template pasted as is, because its
  `[…]` placeholders count as text, and a single "x".
- A section that holds only a non-breaking space (U+00A0) passes (probe 16). `tr -d '[:space:]'`
  runs in the C locale. This is the same class as a meaningless note.
- A literal `<!--` inside a code fence counts as the start of a comment (probe 21). The result is
  still correct in that probe.
- The hook does not match heading variants, so a valid note in one of these forms fails: closing
  hashes (`## Architecture ##`), up to 3 leading spaces, or different case. A failure here is a
  safe error.

## The hook against the bodies of the brief

Exit codes. The `body` column uses `--body`. The `gh` column uses a fake `gh` on PATH
(`crit-c-probe/bin/gh`, `GITHUB_REPOSITORY=owner/repo`). The `-T` columns add a closed Task,
through `--closes "#5 (Task)" --changed` and through the fake `gh` (closing issue 5 of type Task,
files list). Log: `crit-c-logs/probe-head.txt`.

| Body | body | gh | body-T | gh-T |
| ---- | ---- | -- | ------ | ---- |
| 01 no `## Architecture` | 1 | 1 | 1 | 1 |
| 02 heading with nothing (EOF) | 1 | 1 | 1 | 1 |
| 03 heading with nothing, next `##` | 1 | 1 | 1 | 1 |
| 04 only an HTML comment | 1 | 1 | 1 | 1 |
| 05 only whitespace (spaces, tab) | 1 | 1 | 1 | 1 |
| 06 section filled | 0 | 0 | 1* | 1* |
| 07 section after `## Requirement changes` (with an item) | 0 | 0 | 0 | 0 |
| 08 CRLF, filled | 0 | 0 | 1* | 1* |
| 09 CRLF, comment only | 1 | 1 | 1 | 1 |
| 10 CRLF, whitespace only | 1 | 1 | 1 | 1 |
| 11 `###` sub headings with text | 0 | 0 | 1* | 1* |
| 12 `###` sub headings only | 0 | 0 | 1* | 1* |
| 13 heading with trailing spaces | 0 | 0 | 1* | 1* |
| 14 heading inside a comment | 1 | 1 | 1 | 1 |
| 15 comment with no end | 1 | 1 | 1 | 1 |
| 16 only U+00A0 | 0 | 0 | 1* | 1* |
| 17 two comments and `<!---->` | 1 | 1 | 1 | 1 |
| 18 parts at level `##` | 1 | 1 | 1 | 1 |
| 19 CRLF, `###` sub heading with text | 0 | 0 | 1* | 1* |
| 20 empty body | 1 | 1 | 1 | 1 |

\* Fails only on "no section `## Requirement changes` with list items", as it should: the body has
no such section. These bodies pass the note check (`crit-c-logs/probe-task.txt`).

Requirement changes still work (`crit-c-logs/probe-task.txt`):
- A CRLF body with a note and an item passes as a Task and as a Feature (`gh`).
- A `###` sub heading inside `## Requirement changes` does not end that section.
- A closed Bug skips the requirement check and still needs the note.

Against the old hook, the only change in the requirement check is that an item inside an HTML
comment no longer counts. This is a stricter rule, and the header and the test
`a_requirement_item_in_a_comment_is_no_item` state it.

Other bodies:
- The `.github/pull_request_template.md` as is: exit 1.
- The draft note `.agents/handoffs/boundaries-base/architecture-note.md`: exit 0, as the report
  says.

## Red and green

- The new test `pr_requirements` on the hook of 229dfba52, copied over the file in my clone:
  13/13 FAIL, exit 100 (`crit-c-logs/red-old-hook.log`).
  - The `gh` case is red for the right reason: the old hook says "nothing to check" and exits 0.
  - The `--body` cases are red partly because the old hook does not know `--body`.
- After the run I wrote the head file back with `git show HEAD:… >`. The tree is clean.
- On 942980694 all 13 pass, within the full nextest run.

## The rest of the brief

- **AGENTS.md "Architecture: the core and the runtime"** (950 words, before 964):
  - It names none of the deleted checks: `app_graph`, `graph-baseline`, `app-graph`,
    `core_source`, `core_update`, `core-baseline`, `ZENDO_UPDATE_GRAPH`, `graph_*`.
  - It still names `baseline-check.sh`, which stays.
  - The PR rule is in EARS: "The description of each pull request to `main` shall have a section
    `## Architecture` …".
  - Two names stay outside the section, in lines 159 and 405: `tests/graph-baseline.toml`. The
    same holds for the next paragraph of the boyscout skill (`tests/app-graph.md`). By the brief,
    these belong to part B.
- **Template** `docs/guides/templates/architecture-note.md`:
  - `status: "draft"`, 513 words with the tables, within one page.
  - It is linked from AGENTS.md and from `.skills/zendo-boyscout/SKILL.md` part I. The relative
    links resolve.
  - The PR template names its path in its comment.
- **Protected files**: no change to `tests/*-baseline.toml`, `project-structure.toml`, or
  `docs/book`.
- **actionlint** on `pr-requirements.yml` and `investigate.yml`: exit 0.
- **Full check on 942980694** (`CARGO_INCREMENTAL=0`, own target, deleted after):
  - clippy 0
  - nextest 0 (5763 passed, 14 skipped)
  - doc 0
  - fmt 0
  - `baseline-check.sh --base 229dfba52` 0
  - Logs: `crit-c-logs/{clippy,nextest,doc,fmt,baseline}.log`, `exit.txt`.
- **Commit messages**: `.githooks/commit-msg` gives 0 for all 4 commits. The author is the user.
  There is no attribution in the messages or the diff.
