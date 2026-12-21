# Critic review: #314, round 2 (d8bfbfbe, a524498c)

Range: `5695ce42..a524498c` on `refactor/link-facts`. I reviewed it read-only: the diff, the code at
the head, the round-1 report `critic-314-1.md`, and the check log `/tmp/s4-check-314b.log`. The log
shows 4969 tests passed, including the three new or changed tests
(`the_link_tells_each_change_of_the_light_model`,
`an_image_that_no_light_model_takes_stays_in_the_group`,
`ask_light_asks_the_light_model_or_gives_the_prompt_back`). I did not build anything myself.

## Verdict

**ACCEPT.** Findings 3, 4, 5 and 8 are fixed. Behavior is the same. No graph key moved:
`tests/graph-baseline.toml` is not in the diff, and only the derived counts in `app-graph*.{md,dot}`
changed. No snapshot changed. Round-1 finding 1 still holds: use `Refs #314`, not `Closes`. Both
commits already write `Refs: #314`.

## Round-1 findings

| # | Status | Evidence |
| --- | --- | --- |
| 3 | fixed | `self.api` is written in one place only: `set_api` (`src/core/link.rs:329-335`), which returns `Out::Light`. I searched for `ApiState`, `.api =`, `&mut self.api`, `mem::take`/`replace` and `*self =` in `src/core/link*`, and for any replacement of `Agent.link`. Both `News::ApiFound` and `News::ApiChecked` go through `set_api`. Only the constructor sets the field otherwise: `with_name_model` with `..Self::default()` gives `ApiState::Ready(None)`, which matches the default `Light::Missing` of the backups, as round 1 found. `need.rs` and `reads.rs` only read the field. `Out::Light` depends only on `ApiState`, and `naming_off` is never written after construction. The test now covers each kind of change: Pending, Ready(Some), Ready(None) from a failed check, and Ready(None) from a search that found no model. `with_the_naming_off_no_light_model_names` covers the naming-off arm. |
| 4 | fixed | The link has its own queries `name`, `down`, `starting` and `waits_since` (`src/core/link/reads.rs:36-55`), and the four `Agent` queries call them directly. The values are the same as before: `starting = running && name.is_none()` and `waits_since = asked_at.filter(starting)`, the old `view()` body word for word. `view()` is now built from these four queries, so the two cannot drift apart. The test compares `view()` with an explicit `View`, and the single facts after `Down`. |
| 5 | fixed | `Agent::link_said` drops `link::Out::Unasked { question: Image(_), .. }` (`src/core/agent.rs:366-368`). Before this commit the group lifted it to `Out::Unasked`, and the root's arm did nothing. Now the group does nothing. Either way the image gets no name and nothing else happens, so behavior is the same. The root comment "Cannot be reached" is true. `link::Out::Unasked` comes only from `ask_api`, on `link::Msg::AskApi`, and only two places send that: the group's `image_said` (the Image route, now dropped in the group) and the root's `ask_light`, which partitions off `Unasked` before `agent_said`. No other root call site builds `link::Msg::AskApi` (I searched `src/core/app`, `src/core/agent*` and `src/runtime`). The new group test checks that an unasked image gives no out. |
| 8 | fixed | `src/core/app/events_tests.rs` tests both routes of `ask_light`. With no light model, the prompt comes back and no link command goes out. After `ApiChecked(Some)` arrives as a message through `step::update`, `ask_light` returns `None`, and exactly one `link::Cmd::AskApi` with that prompt is queued. The test names NAMES-15 and NAMES-16. |

## New findings

| # | Location | Severity | Rule | Finding | Suggested fix | Outcome |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `src/core/agent.rs:368`, `src/core/app/events.rs:27-33` | low | COMP-3 (clarity) | The group drops an unasked question by its kind (`Question::Image`), not by who asked it. If a root caller ever passed `Question::Image` to `ask_light` with no light model, `ask_light` would return `None` ("asked") although nothing was asked, and the caller would not fall back to a throwaway. No caller does this today: `work_names` and `work_title` pass `Name` and `Title` only. | Optional: say in the doc of `ask_light` that it takes a name or a title question. This goes away when the image route moves fully into the group (round-1 finding 2). | no change needed |
| 2 | `src/core/link/reads.rs:25-34` | low | COMP-1 | `AgentLink::view()` has no production reader now; only `link_tests.rs` calls it. It stays so that the link keeps the shape of a component, and the commit message says so. It is a true projection of the link's state, built from the same queries, so it is not a fake that games the check. Dropping it would raise `tea_components_without_shape`, which the rules forbid. | None. | no change needed |
| 3 | `src/core/app/events_tests.rs`, `tests/app-graph.md` (`tea_components_without_alone_test`) | low | COMP-4 | The new root test runs the whole app (root, group and link). It adds `core::link::cmd::Question` to the list of foreign types that the root's tests name. The root was already in that key, so the count did not change. The test cannot avoid the type while `ask_light` takes a `link::Question` (round-1 finding 1). | None now. This goes away with round-1 findings 1 and 2. | no change needed |

## Rules

- Core and runtime: no IO added; the model is still data only; the change of `ApiState` still
  happens only in `update` (through `set_api`).
- Code: there is no new nested loop, and governance passed. `link.rs` (364 lines) and `agent.rs`
  (439 lines) are long only in comments, as round 1 noted. The diff adds only 6 lines to them,
  3 of which are comments.
- Tests: the new tests name their requirements (NAMES-15/16, NAMES-21, WRITE-20, CLAUDE-37,
  COMP-7) and keep no shared state.
- Commits: the headers are 63 and 69 characters, the type is `refactor(link)`, and the bodies
  explain the change. There is no attribution line. Neither commit changes the version, which is
  correct: in this branch, AGENTS.md (ADR 0041) changes the version only in a release commit.
