---
status: "completed"
date: "2026-12-23"
scope: "refactor/pillars-docs..01f0471b on refactor/pillars-screen (PR #432), #363 step 2; wrap-up of critic rounds 1 to 5 and the fix of E-2 (01f0471b)"
reviewer: "critic with a new context"
level: "the findings of one code review, the suggested fixes, and the critic review of each fix"
---

# Code review: wrap-up of the Screen move (#363 step 2)

This wrap-up checks that each finding of the five critic rounds (`critic-363-screen-1.md` to
`-5.md`) is fixed or handled, checks commit `01f0471b`, which fixes E-2 of round 5, and compares
the description of PR #432 with the code. All 21 findings are fixed. R-2 of round 1 is handled:
a guard fails on a new case, and the handoff defers the rule that does not depend on the layout
to guard 1 (step 3). The assertions of `01f0471b` catch a mutant in which only the error of
`groups_in_place` is raised for a root name. Each of the three root-name assertions catches it
alone. The assertions at `8117dbee` let the same mutant pass. The PR description matches the
code. Verdict: **ACCEPT**, with no new finding.

## Scope

Reviewed:

- The five reports at `01f0471b` and every finding in them.
- `git show 01f0471b`: only `tests/governance/pillars_tests.rs` (the doc and two assertions of
  `a_name_is_a_child_of_one_group_only`) and the round 5 report change. `git diff 8117dbee
  01f0471b` touches no file under `src/` and leaves `pillars.rs` as it is. No file under `src/`
  has changed since `324cc12a`.
- The current code of each finding: `only_declares` (`pillars.rs:238`, `ItemMod { content: None,
  .. }`), `of_the_core`, `groups_in_place`, `one_group_each`, `no_root_names` (no group
  exemption), `models_under_a_flat_child`, `hidden_components`, `KNOWN_FLAT` (8 entries), the
  wording (none of the old phrases is left in `tests/governance`), and handoff lines 220 to 227
  (guard 1, `composer` with `chat_input.rs`, `composer_msg` and `window`).
- The live PR (`gh pr view 432`): its head is `01f0471b`, the same as `origin/refactor/pillars-screen`.
  It is a draft with base `refactor/pillars-docs`.

Not reviewed: the design of the move and of the rules, which rounds 1 to 5 covered. Not run:
nextest of the whole suite and the doc tests. `01f0471b` changes only one test file, and I ran
its test binary.

## Status of the findings of rounds 1 to 5

| Finding | Round | Severity | Verified outcome | Evidence at `01f0471b` |
| ------- | ----- | -------- | ---------------- | ---------------------- |
| R-1 | 1 | medium | fixed | `only_declares` matches only `mod x;` with no body and `use`. The inline-module probe is a case of `a_module_that_only_declares_modules_has_no_shape`. |
| R-2 | 1 | medium | handled: guard now, layout-free rule deferred to guard 1 | `no_new_child_in_the_flat_layout_holds_models` with `KNOWN_FLAT` (8 entries). The module doc says that only `x/mod.rs` makes a group. Handoff line 220 names guard 1 (step 3). |
| R-3 | 1 | low | fixed | Unique group names (`try_fold` error), `groups_in_place`, `one_group_each`, so `module_in` cannot loop. |
| R-4 | 1 | low | fixed | One wording, "a pillar with no group is no component". `ticket_parts_in` says "each group". |
| N-1 | 2 | low | fixed | `groups_in_place` and `one_group_each`. The cases `pillar`, `cross` and `two` of `a_name_is_a_child_of_one_group_only`. |
| N-2 | 2 | low | fixed | `models_under_a_flat_child` collects the models over `x.rs` and `x/`. `composer` is in `KNOWN_FLAT`, the module doc and the handoff. |
| N-3 | 2 | low | fixed | The fixture has `plain` (a visible module with no model). |
| N-4 | 2 | low | fixed | The PR body lists the flat guard, the name rules, the inline-module exception and MODEL-3. |
| C-1 | 3 | low | fixed | `no_root_names` covers root modules and nested groups, with the cases `root`, `file` and `group`. |
| C-2 | 3 | low | fixed | Fixture `n` with its `update` in `p/f.rs`. The handoff names `chat_input.rs`. |
| C-3 | 3 | low | fixed | `hidden_components` collects the models over the group's `mod.rs` and all its private parts. Fixture `sib` + `sib_msg`. |
| D-1 | 4 | low | fixed | The group exemption is gone from `no_root_names`. Case `group`. |
| D-2 | 4 | low | fixed | The fixture root declares the private `mod version;`. Case `file`. |
| D-3 | 4 | low | fixed | Fixture `hid2`, whose `update` is in the group's `mod.rs`. |
| D-4 | 4 | low | fixed | The body names the root-name rule and the private-part guard over the whole group. |
| E-1 | 5 | low | fixed | The head is pushed: the PR head and `origin/refactor/pillars-screen` are both `01f0471b`. |
| E-2 | 5 | low | fixed | `file` and `group` assert "module of the root". The doc names the private `version` and the nested group `look`. The mutants below confirm it. |

## Findings

| ID  | Severity | Location | Finding | Requirement | Outcome |
| --- | -------- | -------- | ------- | ----------- | ------- |

No new finding.

Remark (no finding): in `pillars_tests.rs:310-313`, the doc comment of
`a_name_is_a_child_of_one_group_only` breaks a line early ("…a child only in the" and then
"folder of its parent…"). This is cosmetic. rustfmt does not touch comments, and the format
check passes.

## Fix review

| Finding | Fix | Critic | Verdict | Note |
| ------- | --- | ------ | ------- | ---- |
| E-2 | `01f0471b` | wrap-up critic with a new context | accepted | Each assertion of `file` and `group` pins `no_root_names` by its message. Mutants MR and MM fail it, and both pass the assertions of `8117dbee`. See Checks run. |

## Checks run

All checks ran in `git archive 01f0471b` at `/data0/tmp-s4/critic-363sw`, with `CARGO_TARGET_DIR`
in that folder and `CARGO_INCREMENTAL=0`.

- `cargo test --test governance -- pillars core_update app_graph core_source code_size`: 231
  passed, 0 failed.
- `cargo clippy --test governance -- -D warnings`: clean.
- `rustfmt +1.100.1 --check --edition 2024 tests/governance/pillars.rs` (with its test file):
  clean.
- Mutants of `pillars.rs`. Each was applied alone with the filter `pillars`. The file was restored
  afterwards and checked with `cmp`:
  - MR: drop `no_root_names(core, &kids)?`, and add each root module to `folders` as
    `core/<name>`. Only `groups_in_place` then fires for a root name, with its own message
    ("has the name of the group …, which is no child of that folder").
  - MM: keep `no_root_names`, but give it the message of `groups_in_place`.

| Mutant | Assertions at `01f0471b` | Assertions at `8117dbee` |
| ------ | ------------------------ | ------------------------ |
| MR, the full test | caught (`root` assertion, `:374`) | caught (`root` assertion, `:373`) |
| MR, without the `root` assertion | caught (`file`, child `version`) | **survives** |
| MR, without the `root` and `file` assertions | caught (`group`, child `look`) | n/a |
| MM, without the `root` assertion | caught (`file`) | **survives** |
| MM, without the `root` and `file` assertions | caught (`group`) | n/a |
| none (the original code), each variant | passes | passes |

- `tests/graph-baseline.toml` and `tests/app-graph.md` hold `tea_components_without_shape = 18`,
  as the body says. No baseline file and no snapshot changes in the range. Only
  `project-structure.toml` gains 8 lines, its two entries.

## PR description

The body matches the code at `01f0471b`:

- The visibilities match `src/core/screen/mod.rs`, `look/mod.rs` and `src/runtime/screen/mod.rs`.
- The flat guard lists the same 8 known modules as `KNOWN_FLAT`.
- The name rules hold, also the root-name rule with no group exemption.
- The private-part guard collects its models over the group's `mod.rs` and its parts.
- `tea_components_without_shape` stays 18, and no baseline changes.

"Five critic rounds and a wrap-up critic" holds once this report is committed.
"Full check of the head" is the implementer's claim, and I did not repeat it. `01f0471b` changes
only one test file against `b94cd75e`, and I ran that binary. When I looked, GitHub listed only
the `comment` check for the draft PR.
