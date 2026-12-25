# Critic: integration of agent passes 6–11 onto `boundaries/base` (`20f5f185..66515503`)

Worktree `/data0/src/zendo/.worktrees/4`, head `66515503`, read only. No build: the full check of
this exact head is in `/data0/tmp-s4/s6/integrate-agent-check.log` (HEAD `66515503`, clippy,
nextest 5592 run / 5592 passed / 14 skipped, doc tests, fmt, baseline-check, CI clippy 1.100.1,
`EXIT=0`).

## Verdict

**Not accepted, but only for the docs.** The rebase is correct: no code changed, the authors are
kept, the four rewords are accurate, and the plan conflicts were resolved with nothing lost. Two
statements in the handoff files are wrong or stale (F1, F2). Fix them in a follow-up docs commit.
No code and no commit of the chain needs to change.

## What I checked

1. **No code changed.** For each of the 46 pairs in the map, `git diff <orig> <new> -- . ':!.agents'`
   is empty. `git diff 43ef7840 66515503~1 -- . ':!.agents'` is empty too. The map is complete
   and in order: it matches `git rev-list --reverse` of `817700f9..43ef7840` and of
   `20f5f185..66515503~1`. The range has no merges. The only `.agents` change the chain makes,
   the 20-line groups block in the plan, is the same before and after the rebase.
2. **Authors and attribution.** All 46 commits keep the original author name, email and date
   (`%an|%ae|%aI` compared one by one). The committer is the user. No message in the range has
   `Co-Authored-By` or names an AI tool or model.
3. **Rewords.** All four pass `.githooks/commit-msg`; so do `66515503`, `cc3397a5` and
   `dae773e9` (messages saved under `/data0/tmp-s4/s6/critic-int-msgs/`). I compared each claim
   with the diff and with the tree at that commit:
   - `85c93333`: true. `processes::stop` returns `Vec<agent::Stop>`. `sources_polled::scan` and
     `watch_procs` use `agent::Scan`, and so does `Sink<agent::Scan>`. The `agent::Cmd::Stop`
     arm of `perform_agent::perform` maps into `Vec<agent::Msg>`, as the body now says. No
     baseline file changes.
   - `5f958e80`: true. The runtime test asserts `refused SIGKILL to the group 1 (npm run dev)`.
     It pins only the word and not the signal (see N1). The core test is as described: a scan
     5 s later gives `Stop { force: true }`.
   - `baa23ed3`: true. The groups (`conversation`, `background_work`, `connection`,
     `side_chats`, `terms_io`, `board_link`, `names`, `transcript`) name no sibling. `wrap.rs`
     takes `ComposerMsg`, `EditMsg` and `window::Msg` of `chat_input`. `mod.rs` re-exports
     `ComposerMsg`, `EditMsg`, `AT_ROWS`, `shown_chip` and `CONTINUE` from inside the
     conversation. The list leaves out `tools::Msg` (N2).
   - `2bef5193`: true. Outside `conversation/`, no non-test file has a path into `chat_input`,
     `hold` or `images`. The transcript names are exactly
     `transcript::{Thread, Threads, Drawn, Shown}`, `lay::Known`,
     `lay::after::{quiet_at, room_ends_at, spin}` and `lay::chips::chip_inks`
     (`mod.rs`, `reads.rs`, `view_draw.rs`). See N3.
4. **Plan conflicts.** Five commits touch the plan: `b7ae6f21`, `baa23ed3`, `85688bbf`,
   `12a53b70` and `0f518e4b`. Each one's diff of the plan has the same `+`/`-` lines as its
   original. `git diff 20f5f185 0f518e4b -- <plan>` adds only the groups block, so none of the
   base text is lost. The block appears once (`grep -c` = 1), right after the base paragraph
   "... Pass 6 is in work.*", and its records go in order: passes 6–7, 8, 9, 10, 11.
5. **Doc commits.**
   - Baselines in `dae773e9` (passes 3–5, `2cfb6d40^` → `817700f9`): all eight numbers are
     right, and no other key changed.
   - Baselines in `66515503` (`dae773e9` → `66515503`, where `20f5f185` has the same baselines
     as `dae773e9`): all six numbers are right, and no other key in the five baseline files
     changed.
   - Names in `66515503`: 27 `pub use` plus `Agent`, `Msg` and `lay` gives 30, which is right.
     The pass-10 figure of 37 (34 + 3) is right too.
   - Pass ranges in `s6-state.md` (7, 6, 10, 6, 8 and 9 commits): right.
   - `wip/s6-agent11` is at `43ef7840` on origin, as `s6-state.md` says.
   - The critic of pass 10 accepted that pass, as the docs say.
   - The left items check out: there are 15 `support::chat_view` reads; the four board facts
     and the three `transcript_*` facts have no non-test reader; the root names `ComposerMsg`;
     the `core/agent` entry of `tea_components_without_alone_test` is in `tests/app-graph.md`.
   - The ranges of passes 3–5 in `dae773e9` are right, and `9a29dc1b` exists.
   - The runtime still matched on the child types that `cc3397a5` lists.
   - The decisions of the user in `cc3397a5` match `s6-state.md` ("Rules of S6").
   - The language is plain technical English, with no AI attribution.

## Findings

| id | location | severity | rule it breaks | suggested fix |
|---|---|---|---|---|
| F1 | `66515503`: the S6 paragraph of `architecture-boundaries-plan.md` and "State after pass 11" in `s6-state.md`: "`agent/mod.rs` and the files of the agent level name nothing below a group in non-test code" (attributed to the pass-11 report) | medium | Handoffs (a handoff states what is done; it must be true). It also contradicts the S6 rule in `s6-state.md`: "The parent ... names nothing below a group". | The claim is false at `66515503`. `agent/mod.rs:51,53,54` re-exports `background_work::jobs::Out` (as `JobsOut`), `background_work::reviews::{Review, Reviews}` and `background_work::titles::Out` (as `TitlesOut`), and `agent/reads.rs:5` names `background_work::jobs::Jobs`. The same paragraph's "Left" list names `Jobs`, so the text contradicts itself. Drop the sentence, or limit it to the sessions group (which is true). Add the four re-exports from the children of `background_work`, and the `jobs::Jobs` read, to "Left". Note in the record that the pass-11 report overstates this, so that its critic checks it. |
| F2 | `.agents/handoffs/boundaries-base.md` at `66515503`: §1 ("s6-state.md: the S6 work that is not integrated"; "Agent: passes 1–5 on `boundaries/base` ... After pass 10: 37 names, three of the four groups"), §3 ("Agent pillar, passes 6–11 ... stacked on `817700f9`"), §4 steps 1, 2 and 4 ("Integrate the agent chain", "the six rewords") | medium | Handoffs: a handoff shall state what is done, what is next and what to watch. `66515503` made the plan and `s6-state.md` say passes 1–11 are integrated, but the handoff the next agent reads first still says passes 6–11 must be integrated. | Update §1, §3 and §4 in a follow-up docs commit: passes 1–11 on `boundaries/base` at `0f518e4b`; 30 names; four of four groups; agent rewords done; next is the docs chain, pass 12 (fixes from the pass-11 critic), the two docs rewords, the fold of `1fef107a`, and the docs plan line. The integrator's report already names this as left undone. |
| F3 | `critics/pending-doc-fixes.md` at `66515503` | low | Consistency with `s6-state.md` (Handoffs) | It still lists as open the rewords of agent pass-7 F2, pass-8 F1 and pass-9 F1, the agent part of the plan line, and "a critic for `cc3397a5` and `dae773e9`". `s6-state.md` says these are done. Mark them done, with the new hashes `85c93333`, `5f958e80`, `baa23ed3`, `2bef5193` and this report, or move them to a "Done" section. |
| F4 | `cc3397a5` (plan text, since replaced by `66515503`) and `dae773e9` (`boundaries-base.md:155`): "`agent/mod.rs` gives out 49 names" | low | Accuracy of the handoff | At `817700f9`/`cc3397a5`, `agent/mod.rs` has 45 `pub use` names plus `Agent`, `Msg` and `lay`, which is 48. That is the method of `66515503` and `s6-state.md`, and it gives 37 at pass 10 and 30 at pass 11. The 49 comes from the pass-5 critic and has no stated method. Write 48 (45 `pub use` + `Agent`, `Msg`, `lay`) in the handoff entry, or state the method that gives 49. |
| F5 | `dae773e9`, `boundaries-base.md` entry for passes 3–5: "`ui/thread*`, `ui/questions.rs` and `ui/background.rs` go" | low | Accuracy of the handoff | `ui/questions.rs` and `ui/background.rs` are gone, and 7 of the 10 `ui/thread*` files are gone. `ui/thread_chips.rs`, `ui/thread_chips/themed.rs` and `ui/thread_chips_tests.rs` are still at `817700f9` and at `66515503`. Write "`ui/thread.rs` and the thread tests and inks go (the chip inks of `ui/thread_chips*` stay)". If those files should go, add them to "Left". |
| N1 | body of `5f958e80` | nit | Commit accuracy (precision) | "stops group 1 with `force`" reads as if a stop happens. `may_stop` refuses group 1, so no signal goes out and the test pins the refusal line. Optional: "the stop of group 1 is refused, so no signal goes out; the test finds the word KILL in the refusal line". Leave it if a new reword is not worth a rebase. |
| N2 | body of `baa23ed3` | nit | Commit accuracy (completeness) | The list of grandchild types that the agent group still names leaves out `tools::Msg` of `chat_input::composer`, which `wrap.rs` builds in `tools_*` through a private `Msg::tools`. Optional. Record it in the plan record of pass 8 rather than reword again. |
| N3 | body of `2bef5193` | nit | Commit accuracy (precision) | "`Agent` names no type of the chat input" is true only by path. `mod.rs` and `wrap.rs` still name `ComposerMsg` and `EditMsg`, which are chat-input types, through the conversation's re-export. The next clause says so implicitly. Optional: "names no path into the chat input". |
| N4 | `66515503`, plan and `s6-state.md`: "`transcript_rows`, `transcript_row` and `transcript_selection`, which only tests read (about 30 sites)" | nit | Accuracy | I count about 38 test lines (14 in the unit tests of `core/agent`, 24 in `tests/`). Write "about 40", or give the exact count. |

Not a finding, for the record: none of the 47 commits in the range raises the version in
`Cargo.toml` (`0.165.118` throughout). The user decided that this rule binds `main` and not
stacked branches, so it is a gate for the PR to `main`.
