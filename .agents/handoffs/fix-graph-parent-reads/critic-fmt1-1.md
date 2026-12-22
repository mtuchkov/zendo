# Critic review 1 of issue #210, small batch (format/batch-small)

Reviewed: `refactor/group-code..format/batch-small` in `.worktrees/4`: 6b95d306 (the splits),
fe507abb, 44fde771, d6fe724d (the format). Read-only; no cargo run.

## Verdict

**Accept.** The format commits change only the layout, the splits keep the behavior, and no
baseline changed. Two low notes follow. Neither blocks the merge.

## Checks run

- **Tokens, all 98 formatted files, not a sample.** A script tokenized each file before and after
  its format commit: strings, raw strings, comments (whitespace normalized), identifiers, numbers
  and punctuation. It compared the multisets and then the order.
  - Every file differs only in `,`, `;`, `{` and `}`. These are match arms put into braces,
    trailing commas added or dropped, and `;` after `return`/`continue`.
  - Four files reorder tokens: `src/session/stops.rs`, `src/lsp/mod.rs`,
    `src/lsp/queue_tests.rs` and `src/lib.rs`. Each reorder is a `use` or `mod` line only. In
    `lib.rs`, `#[cfg(test)]` stays on `mod testing`.
  - No comment text changed.
- **rustfmt 1.100.1** (`--edition 2024 --config-path /dev/null`, as `format-check.sh` runs it):
  every `.rs` file of the range is clean at the head, also the new `src/agent/conn.rs`.
- **`tests/unformatted-files.txt`.** 98 lines were removed and none were added. Each removed file
  was changed in the range.
- **Limits.** Lines of code (nonblank, noncomment) at the head: acp.rs 228, conn.rs 175,
  agent/mod.rs 178, check.rs 262, conn_answer.rs 108, pty.rs 285, screen.rs 81. A rough
  brace-count scan found no function above 59 lines in the changed non-test files. The longest
  are `read_args` 59, `start` 54, `apply` 53 and `check` 53.
- **Behavior of the acp split** (6b95d306), checked line by line against the old `run` and
  `serve`:
  - The handshake runs before the loop (`Conn::open`). It emits the same `Ready` fields from the
    same capability fields.
  - The `select!` loop is unchanged.
  - Each `Cmd` arm does the same work in the same order with the same `?`. This holds for the fork
    guard, the open-or-load of the session in Prompt and Open, intercept or turn, Cancel, Forget
    (close first, then `shared.forget`) and Model (`shared.forget` first, then close).
  - `end_turn` emits the same events (Error, then TurnEnd "error").
  - `AcpAgent::from_str(&command)?` still fails before `serve` runs.
  - The serve closure gets its own `Arc` clone. `cwd` and `rx` move into it, as before.
- **Nesting.** The old `serve` (one 103-line match with nested `if let`/`match`) is now one short
  arm per command. In check.rs, the three nested `for`/`if` blocks are now iterator functions,
  and the order of the issues is the same (top, `[project]`, patterns, entries).
  `Conn::answer` only moves the match out of `answered`.
- **Replies.** The struct and its impl moved to `screen.rs` unchanged. `pty` and `screen` are
  private modules, so the move breaks no public path. The only test edits are the two imports.
- **Core and runtime.** `src/agent` and `src/session` are runtime modules. The model types stay in
  `core::shared::agent`, and nothing moved into `src/core`. `Conn` and `Caps` are runtime state
  (a connection handle), not a model.
- **Lists.** The entries in `tests/lists-baseline.toml` still name the files that do the work:
  - `src/agent/acp.rs` keeps the start of `AcpAgent` and the `OpenOptions` log;
  - `src/session/pty.rs` keeps its writes and `fcntl_dupfd_cloexec`;
  - `src/main.rs` is unchanged.
- **Baselines.** Only `tests/app-graph.md`, `tests/app-graph.dot` and
  `tests/unformatted-files.txt` changed. Every `*-baseline.toml` and `tests/app-graph-top.dot` is
  unchanged.
- **Commit messages.** `.githooks/commit-msg` accepts all four, and the headers have 47 to 70
  characters. There is no attribution line and no AI tool is named.
- **Skip of `src/main.rs`.** The reason is in the d6fe724d body and in the report. Formatted, the
  file has 422 lines of code. A split adds about +11 to `graph_cross_edges`, a key that may only
  go down. The exec entry of the lists has to stay in `main.rs`. The skip is sound under "no
  raised baseline". The file stays listed, so the burn-down still counts it.

## Findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| 1 | `tests/app-graph.md` (6b95d306), the line of the `core/root` route list | Low | The rewrite also drops `core::nav::Msg` and `core::nav::hover::Msg` from the names of `core/root`. The moves of this commit do not cause that. The base was stale: 28b3f403 took `nav::{self, hover}` out of `src/core/app/code_hover_tests.rs` and did not rewrite the report. The test compares only the summary of the report, so the drift passed. The change is correct, but the commit message says nothing about it. | Add a line to the 6b95d306 body: "also catches up the route list of core/root after 28b3f403". Or leave it, because the content is right. | open |
| 2 | `src/agent/mod.rs` `apply`; `src/agent/conn.rs` `Conn` | Low (info) | `apply` reads the `pub(super)` fields of `Conn` directly: `conn.shared.answers` and `conn.shared.replies`, `conn.cx`, `conn.caps.image`. This is runtime code, so no COMP rule applies. The report says it chose this to keep each graph pair on a node that already had it. | No change needed now. Later, methods `Conn::answer` and `Conn::reply` could hide the fields, if the graph numbers allow it. | no change needed |
