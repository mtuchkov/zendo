# Critic of the R1 integration (critic-int-r1)

Head `r1-int` `d169d49a` (worktree `.worktrees/4`), removal `r1-12a-removal` `f0433bc0`. Clone
`/data0/tmp-s4/s6/crit-int-r1`, target `/data0/tmp-s4/s6/crit-int-r1-target` (deleted at the end).

## Verdict

Accepted with one medium finding and three low findings. The medium finding is a known placeholder
that must be closed before the fast-forward. The code commits match their sources exactly. The
messages pass the hook, describe their ranges correctly, match ADR 0050, and have the user as author
with no attribution. The numbers in the docs commit agree with the graph at the tip.

## Findings

| # | Location | Severity | Finding | Suggested fix | Outcome |
| -- | -- | -- | -- | -- | -- |
| 1 | `.agents/handoffs/boundaries-base/s6-state.md` (critics table, row K); `review-of-the-user.md` "From R1", Part K | medium | Both files still say "critic-r1k2 (pending)", and `critics/critic-r1k2.md` is not copied. The report now exists (`/data0/tmp-s4/s6/critic-r1k2.md`, 15:48). Its verdict is "accepted with four low findings", all `open`: the unpin in the ToggleChat test, the two-terminal choice, the duplicated command arms, and `ChatWantsShow` against `Out::OpenPanel`. Rule change 3 puts lows from round 4 on into the handoff. These lows come from round 2, so they get a fix round, or the orchestrator must decide to record them. Without that, the docs commit records an unfinished review of part K. | Before the fast-forward: decide on the four lows. If they are fixed, fold the fix into `2bc54bcc`, regenerate the graph and update the K numbers. Then copy `critic-r1k2.md` into `critics/` and replace both placeholders with its verdict and the items that stay open (a docs-only amend). Rebuild `r1-12a-removal` on the new docs commit. | open |
| 2 | `.agents/handoffs/boundaries-base.md` §5 "Open follow-ups" ("(e) in part 2 but for 28 unit tests"); `architecture-boundaries-plan.md`, R1 Done paragraph ("moved to the root `tests/` but 28") | low | This understates the gap. `r1e-user-items.txt` and "From R1", Part E say that about 63 runtime tests still start a program: 28 with a start of their own, and about 35 through the git of the crate, which no guard sees. | Write "but about 63 (28 with a start of their own, about 35 through the git of the crate)" in both places. | open |
| 3 | `review-of-the-user.md` "From R1", "The orchestrator decisions" | low | The list runs D-O1, D-O2, D-O4 to D-O7, but boundaries-base.md §5 says "D-O1 to D-O7". No D-O3 exists in the orchestrator state, so a reader looks for a decision that is not there. | Add "D-O3: not assigned", or say in the heading that the number was skipped. | open |
| 4 | `review-of-the-user.md` "From R1", Part H, item on L26 and L27 | low | The record of L26 drops the remark of critic-r1h6 that ADR 0050 is wrong to put MODEL-2 (the item of a call) in class (a); it should be (b). The record of L27 drops "add to L18 and the ADR row". H6-3 is recorded as an open doc fix, but these two corrections of the ADR are not. ADR 0050 at the tip still shows class (a) and "—" for that row. | Record both as open doc fixes of ADR 0050, as H6-3 is: the row of the item of a call becomes (b) with L26, and the one-arm row gets L27. | open |

## Evidence

1. Fidelity
   - The tree of `ca832bf6` equals the tree of `aac5b3e1`: both are `a7c48f4e`. The parent of
     `ca832bf6` is `38d586b7`, and `38d586b7` is an ancestor of `aac5b3e1`.
   - K: I rebuilt the tree in a temporary index. I read the tree of `ca832bf6` and applied
     `git diff 938dd936 a995ea25` without the four graph files (`apply --cached --3way`, clean,
     4 new files). I then added `tests/app-graph.md`, `app-graph.dot`, `app-graph-top.dot` and
     `graph-baseline.toml` from `a995ea25`. The result is tree `53e00cee`, which equals the tree of
     `2bc54bcc`. So the graph files are those of `a995ea25`.
   - `f0433bc0` has parent `d169d49a`. Its patch equals the patch of `fb847a7c` except for the
     `index` lines. The author and the message are identical.
2. Messages
   - `.githooks/commit-msg` passes on `ca832bf6`, `2bc54bcc`, `d169d49a` and `f0433bc0`.
     Author and committer are Mikhail Tuchkov. There is no Co-Authored-By line and no attribution.
     The "Claude Code" in the K message names the product.
   - The H message names the dropped checks, which are indeed gone from `crates/zendo-checks`. It
     also says that `core_source`/`core_update` are kept with `core-baseline.toml`, which is true at
     the tip. It does not claim a text check that still holds a rule.
   - The compiler claims of the H message match ADR 0050: E0423, E0594 and E0596 for `Kept`;
     `Kept::update` is `pub(super)` in `app::shown::kept`. Also the `Sync` pin with E0277, the clippy
     bans, the forbid lints of `on_msg`/`perform`, E0308 for the view pins, and `unsafe_code` in the
     forbid list of `zendo-core/src/lib.rs`. The left-public list is the same in both.
   - The K message says debt 13 -> 0, coordination 114, `graph_decisions_outside_owner` 127 -> 114
     and core_cross 242 -> 241. These match `r1k-classes.md`, which has 13 debt rows and 114
     coordination rows, and the diff of the baseline.
3. The docs commit
   - Numbers against `172b1108` in `tests/graph-baseline.toml`, `tests/core-baseline.toml` and
     the summary of `tests/app-graph.md`:

     | Number | Before | After |
     | -- | -- | -- |
     | decisions | 217 | 114 |
     | shapes | 22 | 8 |
     | `parent_doors` | 24 | 0 |
     | `model_cells` | 2 | 0 |
     | `frame_reads` | 3 | 0 |
     | cross | 1179 | 1167 |
     | core_cross | 250 | 241 |
     | public fields | 130 | 129 |
     | `governance_exceptions` | 84 | 81 |

     They agree with `s6-state.md`, `boundaries-base.md`, the plan and the message.
   - "From R1" covers the following:
     - r1e: the runtime gap.
     - r1f: both deviations, D-RF1 to D-RF7, the copy of the routing facts and the raw acts.
     - r1g: item 1 as G1, and items 2 to 17.
     - r1h: U1 to U14, L1 to L25 by reference to the copied file, L26 and L27 explicitly, "Rules
       and their class", H6-3 and H6-4.
     - The decisions D-O1, D-O2, D-O4 to D-O7, D-RK1 to D-RK5 (D-RK4 replaced by D-O7) and G1.
     - The Elm debt test (13 -> 0, coordination 114), the steering of 2026-12-26 and the other
       records. N13 and L1 of r1afix5 were already in the file.
   - The copied files are byte-equal to their sources: 35 critic reports, `r1-plan.md`,
     `r1k-classes.md`, the four user-item files, the gate patch and its body. Only
     `critic-r1k2.md` is missing (finding 1).
   - The branch heads named in the handoff match the remote refs of the main repo: `ci/chain-tip`
     `6bd95266` and the `wip/r1*` table.
   - The identifiers of `row20-guide.md` all exist as `fn` at the tip. The four that do not are
     the words `cat`, `greet`, `pageup` and `rm`, which are not test names.
   - The changes from `172b1108` touch no `project-structure.toml`, no `docs/book` and no
     `Cargo.toml`. No document in `docs/zendo` or `docs/milestones` changed. ADR 0050 has 988
     words after its front matter, and its status is `draft`. Nothing names an AI tool as author.
   - `cargo nextest run -p zendo-checks` on `d169d49a`: 546 passed, 0 skipped, rc 0. Log:
     `/data0/tmp-s4/s6/crit-int-r1-checks.log`.
