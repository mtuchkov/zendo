# Critic review 1 of issue #228 (graph changes comment)

Reviewed: the uncommitted change on `ci/graph-changes` in `.worktrees/4`, base `ff1f24dc`:
`.githooks/graph-changes.sh`, `.github/workflows/graph-changes.yml`,
`tests/governance/graph_changes.rs`, `tests/governance/main.rs`.

## Verdict

**Changes needed.** The design is sound and the deviation holds. Two correctness defects of the script
on edge cases, one gap of the workflow that leaves a stale comment, and missing tests that would have
caught the defects.

## The deviation (compare the committed top graph)

It holds. `tests/governance/app_graph.rs` (lines 441-445) asserts that `tests/app-graph-top.dot` equals
`report_top::dot_top(&graph)` on each run, and `rust.yml` runs the whole suite with nextest on each pull
request. `tests/graph-baseline.toml` holds exact counts that `failure::check` compares. So on a green pull
request both files are the graph of the code at the head, and at the merge base too, since that commit was
green on its branch. When the author forgets `ZENDO_UPDATE_GRAPH=1`, CI is red, and the comment shows the
committed file, which is acceptable. The remaining risk is coupling: the script parses the output format
of `report_top.rs` with a regex, and the tests use a fixture written by hand, so a change of that format
would go unnoticed (finding 4).

## Checks run

- `actionlint .github/workflows/graph-changes.yml`: clean.
- `sh .githooks/graph-changes.sh --base origin/refactor/terminal-facts~3`: 6 recounted edges and 4 keys,
  equal line for line to `git diff` of the two files.
- `--base 03fe8cf0~1` (the base has no top graph): all 239 edges listed as added, and the keys correct.
- `--base e6352f58~1` (the base has no baseline): **every key listed as removed, with the head number in
  the Base column** (finding 1).
- `--base no-such-rev`: exit 0, all 239 edges listed as added (finding 2).
- I could not test with dash or mawk here (`/bin/sh` is bash, awk is gawk). Reading the script, I found
  nothing that needs bash or gawk: only BRE sed, `comm`, `cut`, POSIX awk with a newline before `else`
  (the POSIX grammar allows it), and no `local`.

## Findings

| # | Location | Severity | Problem | Suggested fix |
| - | -------- | -------- | ------- | ------------- |
| 1 | `.githooks/graph-changes.sh`, the keys awk (`NR == FNR { old[$1] = $2; next }`) | medium | When `old-keys` is empty (the base has no baseline, or no key before the first table), `NR == FNR` also holds for the lines of `new-keys`. The script loads them into `old`, and the END block prints each key as removed: `\| key \| <head number> \| — \|`. The `items` and `counted` awks rely on the same idiom. They only give the right result because an empty first file there also means nothing to print. | Use `FILENAME == ARGV[1]` (or a `-v` flag set per file) in place of `NR == FNR` in all three awks, and add a test where the base has no baseline (and one where it has no top graph). |
| 2 | `.githooks/graph-changes.sh`, `at_base` (`git show … 2>/dev/null \|\| true`) | medium | A base that does not exist (a typo, a shallow clone, or a base branch that was not fetched) is treated like "the base has no file". The script then exits 0 and reports the whole graph as added, which looks like a real result. | Check the base first: `git rev-parse --verify -q "$base^{commit}" >/dev/null \|\| { echo "graph-changes: no commit $base" >&2; exit 2; }`. Then tell a missing file apart with `git cat-file -e "$base:$1" 2>/dev/null` before `git show`, so that other git errors are not swallowed. Add a test that a bad base fails. |
| 3 | `.github/workflows/graph-changes.yml`, `on.pull_request.paths` | medium | For `pull_request`, GitHub evaluates `paths` on the diff of the whole pull request against its base. When a later push reverts the change of both files, the workflow does not run, and the earlier comment keeps listing edges that the pull request no longer adds. The branch "No edge and no key of the graph changes any more" only runs when the files differ but no edge or key does. That breaks "it updates its comment on each push" of the issue. | Drop the `paths` filter. The job takes seconds, and with no change and no old comment it posts nothing. If the filter stays, document the gap. Optionally add the type `edited` (filtered on `github.event.changes.base`), so that a retarget of a stacked pull request refreshes the comment. |
| 4 | `tests/governance/graph_changes.rs`, `TOP` fixture | medium | The parser is checked only against a fixture written by hand. If `report_top::dot_top` changes its edge line (for example, it adds an attribute), the sed matches nothing, and the comment silently shows every edge as removed or shows nothing. No test fails. | Add a test that gives the script a base with an empty top graph and a head with the real committed `tests/app-graph-top.dot` (read via `CARGO_MANIFEST_DIR`), and asserts that the number of "Added" items equals the number of `->` lines of that file. Or make the script fail when a line with `->` does not match. |
| 5 | `.github/workflows/graph-changes.yml`, the post step (`old=$(gh api … \| head -n 1)`) | low | The default `run` shell is `bash -e` without `pipefail`. A failure of `gh api` (rate limit, network) is masked, `old` stays empty, and the step posts a second comment in place of updating the first. | Set `shell: bash` on the step (GitHub then uses `-eo pipefail`), or split the call: `ids=$(gh api …)`, then `old=$(printf '%s\n' "$ids" \| head -n 1)`. |
| 6 | `.githooks/graph-changes.sh`, `edges <"$TOP"` and `keys <"$BASELINE"` | low | When the head has no such file, the redirection fails with a raw shell error and no word of what is missing. That is reasonable, but neither the help text nor the tests cover it. | Either keep the behavior and state in the header that both files must exist at the head, or treat a missing head file like the base and print a clear message on stderr. |
| 7 | `.githooks/graph-changes.sh`, `keys` | low | Only the numbers before the first table are compared. Entries of `[numbers]` and `[tea_flat_messages_kept]` (named exceptions) are not listed, although the issue says "each key … that changed". A new kept exception does show indirectly through `governance_exceptions`. | Accept and say so in the comment text ("the numbers of the baseline"), or also list the added and removed names of each table as `table.name`. |
| 8 | the commit of the change | low | `Cargo.toml` does not raise the version yet (AGENTS.md "Commits"). The pull request also needs `## Requirement changes` (closes Task #228) and the boyscout file before it leaves draft. | Raise the version in the commit, and add both at the pull request. |

## No change needed

- Security: forks are skipped (`head.repo.full_name == github.repository`). There is no
  `pull_request_target`, `persist-credentials: false` is set, and `BASE_REF` and the number go through
  `env`, so nothing is interpolated into the scripts. The script from the head runs in a step without
  `GH_TOKEN`. In theory it could reach step 2 through `$GITHUB_ENV` or `$GITHUB_PATH`, but only an author
  with push access can do that, and such an author can already change the workflow in the pull request, so
  no privilege is gained. The permissions are `contents: read` and `pull-requests: write`.
- Checkout: `fetch-depth: 0` fetches `origin/<base>`, so the merge base works, also for stacked pull
  requests whose base is not `main`.
- Comment marker, bot login `github-actions[bot]`, `--paginate`, and PATCH with `-F body=@file`: correct.
- Tests: each test uses its own folder (`test_folder::own` + `tag`), a repo of its own, `--no-verify`,
  and no shared state, so they are safe to run in parallel. They do not sleep. The module doc names
  issue #228 and ADR 0040 (ADR 0040 does cover the type graph). Sizes are within the limits (92 and
  140 lines). I found no AI attribution, and the files are placed where `project-structure.toml` puts
  them (`.githooks`, `.github/workflows`, `tests/governance`).
