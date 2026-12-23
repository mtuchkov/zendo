---
status: "draft"
date: "2026-12-22"
scope: "2816fa9c..d82fe2fb on refactor/link-throwaway (511139f5, bffa46e2, d82fe2fb), #314"
reviewer: "critic with a new context (critic-314e-1)"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: 2816fa9c..d82fe2fb (#314)

This review covers the three commits that claim to close #314: the agent group asks a throwaway
name or title itself, decides from its link how a pasted image is named and whether a name or
title check is due, ticks its board and refuses a side chat itself. It checks them against
AGENTS.md (CORE-1, MODEL-2/3, COMP-1 to COMP-8, the code limits, the tests),
`.skills/tea-component/SKILL.md` §11, and the issue. I found no behavior change. No production file
of `src/core/app` or `src/core/ui` names `link::`, `board_link::` or `images::` any more. The
baseline drops come from real changes of the design. Two medium findings remain: the root still
gates the light-model tick on a fact of the link, which the issue names, and the move of
`RecapJob` adds a new sibling edge from jobs to titles. Verdict: **REJECT** until R-1 and R-2 are
fixed or justified in the pull request.

## Scope

Reviewed: `git log -p 2816fa9c..d82fe2fb`, the touched files at `d82fe2fb`, and the code they call
(`link.rs` `ask_api`, `link/reads.rs`, `jobs.rs`, `composer_msg.rs` attach handling,
`side_chats.rs`, `cli_forks.rs`, `agent/terms.rs`, `work_names.rs`, `work_recap.rs`,
`work_title.rs`). Also the graph report diff (`tests/app-graph-top.dot`, `tests/graph-baseline.toml`)
and the requirement IDs in the removed and added test lines.

Not reviewed: I did not build or run tests. I may not run cargo in the worktree, and `/tmp` has
about 5 GB free, which is too little for a test build. So the exact baseline numbers and the
committed graph files were checked by reading, not by running the governance test.

### Behavior checks (no finding)

- Throwaway name/title (511139f5): the order of messages is the same as before. First the outs of
  the link, then `jobs::Msg::Start`, then `link::Msg::Throwaway`, with the same keys
  (`(recap) name N`, `(recap) title`). The title job now leaves out `rel`, `hash` and `text`. Nothing
  reads them for a title job: `recap_msg` and `writes_recap_of` filter by `is_recap()`, and
  `ui/review.rs` filters by `review`. So this is no change. `agent_step` and `send_title` give the
  same "asked" results as before.
- Pasted image (bffa46e2): the link's `ask_api` uses `api.checked()`, the same fact as the old
  `light_ready()`. The old `Unasked{Image}` could not happen while the root saw `light_ready`, and
  the new `running && takes_images` gate matches the old `sessions` flag. The old early return on
  `naming_off` is now the `Images::AskApi` guard. This guard is needed, because with the naming off
  the link has no API and would otherwise send the image to a throwaway session.
- Name and title gates: `name_waits` and `title_waits` drop only `names::Msg::Check`,
  `titles::Msg::Typed` and `titles::Msg::Next`, and each has one sender (`name_tick`, `title_tick`).
  The dropped messages give no outs, so `name_tick` and `title_tick` still return false in both
  `api_tick` and `recap_tick`. `light_pending()` was `link.api_pending()`, which is the same fact.
- Side chat refused (d82fe2fb): `open_side` now calls `take_attach` and `GiveAttach` to the same
  input before it shows the refusal. `take` + `extend` gives back the same vector, as the existing
  "5 side chats" path already does. Same text, same `keep_typed`. `side_chats::Msg::Open` has one
  sender. The refusal still comes before the limit check, as before.
- Board tick: the group sends the sessions (`Msg::Sessions`) and then `Tick` in the same step, from
  the same state. `board_running`, `board_slot`, `board_state`, `zendo_ids` and the fork limit give
  the same results as the old root code (`fork_slot_running` → `running_fork`, `slot_runs` →
  `cli.running`, `x.fork()` → `x.fork`). A stirred tick still polls first.
- Requirement IDs: each ID on a removed line comes back on an added line (mechanical check).
- Graph: `core/root -> core/board_link` (2) goes away, and so does `core/jobs -> core/root` (3),
  which is where the cycle cut 17 → 14 comes from. Root reads of the link facts (`takes_images`,
  `naming_off`, `light_pending`, `cannot_fork`, `title_asked`) go away. None of the new reads
  returns a model or a borrow. I found no hidden-read pattern of §11 behind the drops.

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |
| R-1 | medium | `src/core/app/work_names.rs:17`, `src/core/app/work_recap.rs:112` | "Closes #314", but the root still decides from a fact of the link when the light-model ticks run (`api_tick`: `app.agent.light_ready()`). It also decides when the agent is free from reads (`takes_job()`, `idle()`), not from outs. The issue names `api_tick`, `recap_tick` and `agent_free`. | COMP-3, COMP-7, #314 | |
| R-2 | medium | `src/core/jobs.rs:9,80`, `src/core/jobs/job.rs:4,22` | The move of `RecapJob` into jobs makes jobs name `titles::TitleJob`, a type of a sibling in the agent group. This adds the new edge `core/jobs -> core/titles` (2) in place of the old jobs → root edge. | COMP-2 | |
| R-3 | low | `src/core/agent/reads.rs:93`, `src/core/app/forks.rs:27` | The fork refusal is a getter that gives a decision (`no_fork_why`), which the root acts on. The side-chat refusal in the same commit is a message with an out (`Out::SideRefused`), and §11 asks for the message form. | COMP-3, tea §11 | |
| R-4 | low | `src/core/board_link.rs:61,179` | `Msg::Sessions` exists only to be followed at once by `Tick`. It leaves a transient copy of the sessions in the model of the board (taken by `mem::take` in `tick`): two messages and a field for one step. | MODEL-2 | |
| R-5 | low | `src/core/agent/board.rs:85` | `Agent::key_of_id` copies `app::side_info::key_of_id`. The new group code also names root re-exports (`app::SESSIONS`, `app::session_key`), although they live in `shared` and `transcript`. | COMP-2 | |
| R-6 | low | `src/core/agent/board_tests.rs:35-105`, `src/core/agent_tests.rs:1074` | The moved BOARD-3 decision has no COMP-4 test: `ready` (busy or asking → not ready unless a terminal runs) and `running` (slot or thread). `board_slot` and `zendo_ids` are tested only with no terminal and no fork, and the "runs in its terminal" branch of `no_fork_why` is not tested. The commit says "COMP-4 tests of the group for each moved decision". | COMP-4, BOARD-3 | |
| R-7 | low | `src/core/agent/board_tests.rs:18,74` | The tests change the model of a child directly (`transcript::update(&mut g.threads, ..)`) instead of sending `Msg::Transcript` to the group. | COMP-4, MODEL-3 | |
| R-8 | low | `src/core/app/board.rs:13,42`, `src/core/app/side_info.rs:57` | `board_slot`, `board_state_name` and `zendo_ids` of the root are now 1:1 forwarders to the group. | tea §11 | |
| R-9 | low | commit message of d82fe2fb | "No file of `src/core/app` or `src/core/ui` names `link::`, `board_link::` or `images::`" is true only for production files. Test files of the root still name them (`after_tests.rs`, `cli_tests.rs`, `chat_tests.rs`, `msg_tests.rs`, `events_tests.rs`, and others). | - | |

### R-1: the root still gates the light-model tick on the link

Suggested fix: let the group decide where a due name or title goes. One way: the root sends the
due checks each tick, and the group holds or routes them by its link (light model ready → ask now;
else only while `jobs.takes_job()`). The other way: the group says by an out when the agent becomes
free. If this is out of scope, say so in the pull request, list `api_tick` and `recap_tick` as
open, and write "Part of #314", not "Closes #314".

### R-2: jobs names a type of its sibling titles

Suggested fix: give the title job to the jobs as plain data that both use. One option is
`TitleJob` in `core::shared`: titles, jobs and `link::Question::Title` exchange the same
`(opened, old)` value. State in the pull request why this is a fact and not a move only to drop a
number. Otherwise, justify the sibling edge in the pull request.

### R-3: fork refusal as a getter

Suggested fix: route the fork ask through the group (for example `SidesMsg::AskNumber`, or a new
message of the group) and let the group answer `Out::ForkRefused(why)`, as it does with
`SideRefused`. Or record why a query is enough here.

### R-4: transient sessions in the board model

Suggested fix: let the group build `board_link::Msg::Tick { sessions, offline }` itself in
`board::tick`. The root then sends a group message with no sessions, so the board model needs no
`sessions` field.

### R-5: duplicate key helper and root re-exports

Suggested fix: put one `key_of_id` in `side_chats` or `transcript`, beside `fork_key` and
`session_key`, and call it from the root and from the group. Import `SESSIONS` and `session_key`
from `shared` and `transcript` in `agent/board.rs`.

### R-6: tests for the moved board decisions

Suggested fix: add a group test where a busy thread of session 0 holds a delivery of the board
(not ready) and an idle one gets it. Also add a test with an open fork in `zendo_ids` and
`session_state`.

### R-7: tests that change a child model directly

Suggested fix: send `Msg::Transcript(transcript::Msg::Session { .. })` and `Msg::Transcript(Send)`
through `g.update`.

### R-8: 1:1 forwarders in the root

Suggested fix: call `app.agent.board_slot`, `app.agent.session_state` and `app.agent.zendo_ids`
at their callers, and delete the forwarders.

### R-9: claim of the commit message

Suggested fix: write "No production file of …" in the pull request description.

## Checks run

Read-only git commands in the worktree only. No `cargo` run (worktree rule; `/tmp` has about 5 GB
free). Mechanical check of the requirement IDs on the removed and added lines of
`git diff 2816fa9c d82fe2fb -- src tests`: no ID dropped. `git grep` at `d82fe2fb`: no production
file of `src/core/app` or `src/core/ui` names `link::`, `board_link::` or `images::`. Code lines of
the changed files: `src/core/agent.rs` is at 300 (the limit), and all others are below.
