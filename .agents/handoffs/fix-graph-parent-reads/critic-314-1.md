# Critic review: #314, round 1 (86dcffe9, 5695ce42)

Range: `24acad9c..5695ce42` on `refactor/link-facts`. I reviewed it read-only: the diff, the code at
both ends, issue #314 and PR #382, and the check log `/tmp/s4-check-314a.log`. The log shows clippy,
4967 tests passed, doc tests, and format-check with and without `--base 24acad9c`, all ending
`EXIT-CORE 0`. I did not build anything myself.

## Verdict

**ACCEPT** for the two commits. They are a correct step that keeps behavior the same. Each of the
11 read sites keeps its meaning. The queries are real. The light model reaches the backups before
any click can happen. The baselines fell by the stated amounts, and no key rose.

**Do not close #314 with this PR.** The "Expected" section of the issue still does not hold (see
the judgement at the end).

## Behavior at the read sites

| Site | Before | After | Same? |
| --- | --- | --- | --- |
| `after::transcript_after` | `down` else `!ready && running` | `agent_down()` else `agent_starts()` = `running && name.is_none()` | yes |
| `wake::frame_wait` | `running && !ready` | `agent_starts()` | yes |
| `chat::send_input` | `!view.images` | `!takes_images()`: images only, not `running && images` | yes |
| `work_image_names::name_image` | `api.is_some()`, `running && images`, `naming_off` | `light_ready()`, `agent_running() && takes_images()`, `naming_off()` | yes |
| `forks::open_fork`, `side_chat::open_side` | `fork == Some(false)` | `cannot_fork()` = `fork == Some(false)`: unknown still allows | yes |
| `info::agent_short`, `info::names` | `name` (borrowed) | `agent_name()` (owned), same defaults | yes |
| `info::agent_late`, `agent_late_at` | `waits_since` | `agent_waits_since()`: same filter `running && name.is_none()` | yes |
| `ui::status::status_right` | `ready` | `agent_ready()` = `name.is_some()`, which stays true after `Down` | yes |
| `work_names::api_tick` | `api.is_some()` | `light_ready()` = `ApiState::Ready(Some)` | yes |
| `work_names::name_tick` | `api_pending \|\| naming_off` | `light_pending() \|\| naming_off()` | yes |
| `work_title::title_tick` | `naming_off` | `naming_off()` | yes |
| `conflict::explain` | `(api, api_pending)` at the click | `Light` held by the backups, set from `link::Out::Light` | yes, see below |
| `Agent::takes_worktree_recap`, `title_asked` | `view().ready`, scan of `view().asks` | `link.ready()`, `link.asks_title(opened)` | yes |

Where the facts differ, they stay apart. `ready` is the name told, and it stays after `Down`; the
new agent test pins this (`the told name stays`). `agent_starts` is running with no name yet.
`running && takes_images` (the image name in a session) and `takes_images` (the flash about file
links) are still two different conditions. The integration tests were converted one for one; the
diff of `tests/` shows only renames of the reads.

**The light model and the backups.** `ApiState` changes in only two places, `News::ApiFound` and
`News::ApiChecked`. Both now emit `Out::Light` from the state after the change. Both default to
"none": `ApiState::Ready(None)` maps to `Light::Missing`, the `#[default]`. `Agent::of` with the
naming off agrees too. The link news arrives as `step::update → events::agent_msg → agent_step →
agent_said`, and `agent_said` handles `AgentOut::Light`. The callers that drop outs of
`agent_update` (sides, transcript keys, CLI, chat) never send link news. `Docs`, and with it
`Conflicts`, is built once in `App::new` and never replaced, so the held `Light` is not lost.
`Explain` comes only from a click, which is always a later step than the news. So the backups
always hold the current model when a question shows, also when the model changes while a conflict
is open. `while_the_light_model_is_checked_the_button_waits` covers that case end to end.

**`AskApi` and `Unasked`.** Before, the root checked `api.is_some()` and either sent `AskApi` or
started the throwaway. Now the link asks while `self.api()` is `Some`, which is the same predicate.
Otherwise it returns `Unasked`, and `ask_light` hands the prompt back for the throwaway. The cases
behave the same:

- While the login is checked: before, `api` was `None`, so the throwaway ran; now `Unasked`, so the
  throwaway runs. `name_tick` returns early in this state anyway.
- With no model: the throwaway, as before.
- After a failed check (`ApiChecked(None)`): the throwaway, as before.
- An answer error (`api_failed`) never gated the ask, then or now.

The `asked` result of `names_said` and `titles_said` is unchanged, and `ask_light` drops the return
of `agent_said`, as `agent_msg` did. An image ask cannot come back unasked in the same step: the
root passes `light_ready()` into `image_pasted` right before.

## Findings

| # | Location | Severity | Rule | Finding | Suggested fix |
| --- | --- | --- | --- | --- | --- |
| 1 | #314, PR description | medium | AGENTS.md Commits (Feature/Task closing); issue "Expected" | The PR must not close #314. The issue expects that "the root names no type of the group's children". The root still names `link::Msg` in `events.rs` (`Send`, `Throwaway`, `AskApi`, `Down`) and in `new.rs` (`FindApi`), and `link::Question` in `events`, `work_names` and `work_title`. It also expects that "the link decides which ask goes where". The root still starts the throwaway job (`RecapJob`) and still chooses how a pasted image gets its name. | Write `Refs #314`, not `Closes`. Keep the issue open, or record the three remaining parts in its body (or #187) so the user can narrow it. Do not create a new ticket. |
| 2 | `src/core/app/work_image_names.rs:11-17` | medium | elm-refactoring §1 "Not: a root that decides what only one subtree needs"; COMP-7 | The root reads three facts of the agent group (`light_ready`, `agent_running`, `takes_images`) only to send them back into the same group (`agent::Msg::image_pasted(path, api, sessions)`). The decision belongs to the group, which owns all three facts. The commit message records the +1 that a move would cost; that is a reason to defer it, not a reason the current shape is right. | Defer as stated, and list it in #314 (finding 1). Later, `image_pasted(path)`, with the group asking `self.link` itself. |
| 3 | `src/core/link.rs:310-326` | low | elm-refactoring "one owner for each piece of state" | `Conflicts.light` is a copy of the link's `ApiState`. It is correct today only because both writes of `self.api` emit `light()`. A third write added later without the out would leave the backups stale, and no test would catch it. `the_link_tells_each_change_of_the_light_model` covers the two current writes only. | Route each change through one setter, e.g. `fn set_api(&mut self, s: ApiState) -> Out` that returns `self.light()`, so a change without the out cannot be written. |
| 4 | `src/core/agent/reads.rs:24-41`, `src/core/link/reads.rs:12-34` | low | Code clarity | `agent_starts`, `agent_name`, `agent_down` and `agent_waits_since` each build a whole `link::View`, cloning two strings, to return one field. They run on the per-frame path (`wake::frame_wait`, `after::transcript_after`, `ui::status`, `info::agent_short`). `View` says "what the screen shows", but no screen reads it now; only these four queries do. | Add link queries `starting()`, `name()`, `down()` and `waits_since()`, and drop `View`, or have one `Agent` query return the `View`. |
| 5 | `src/core/app/events.rs:116-118` | low | COMP-3 | `agent_said` has an arm for `Unasked` that does nothing, with a comment about images. A name or title question never reaches it, because `ask_light` partitions it off first. An image question cannot reach it either (see `AskApi`/`Unasked` above). The out is only meaningful when it comes back to `ask_light`. | Keep an image `Unasked` inside the group, in `Agent::lift`, matching `Question::Image`. Or say in the comment that the arm cannot be reached. |
| 6 | `src/core/agent.rs:213`, `src/core/app/events.rs:31` | low | none | `Unasked.question` is carried up, but the root reads only `prompt`. | No change needed: the answer names the request (elm-refactoring §3). Optionally, `ask_light` could check that the question matches. |
| 7 | `src/core/link/reads.rs:82` (new pair `Agent → AgentLink (reads)`) | low | graph honesty | The pair is honest. It replaces `Agent → link::View (reads, uses)`. A parent reads its own child through a query that takes the opening time of a float, `DateTime<Local>`, which the graph does not count as a fact. Passing a timestamp integer in its place would game the graph, not change the coupling. | No change needed. |
| 8 | `src/core/app/events.rs:27` | low | Tests (COMP-4, test first) | `ask_light` has no root unit test of its own. Both of its branches run in the integration tests: the light model in `session_names.rs` and `float.rs`, the throwaway as the default of the test app. The link and group tests follow COMP-4 and name their requirements. The commits do not show whether the tests came first, and the messages do not say. | Optional: a root test in which a due name with no light model starts a `recap name N` job, and with one sends `link::Cmd::AskApi`. |

The pairs that left are real. I counted 16 pairs out and 2 in, so 887 → 873:

- Out: 13 reads of `link::view::View`, the two uses of `link::Msg` in `work_names`/`work_title`
  (now one helper builds it), and `conflict::fn → Agent` and `image_names::fn → Agent`, whose reads
  are now facts.
- In: `Agent → AgentLink` (finding 7) and `events::fn → link::Question`.

No snapshot changed. No source file passes 300 lines of code by the count of `code_size.rs`;
`link.rs`, `agent.rs` and `conflicts.rs` are long only in comments, and the governance suite
passed. The commit headers are at most 72 characters, the bodies have Motivation, Modifications
and Result, and there are no attribution lines.

## Judgement on closing #314

**Do not close #314.** The two commits finish the reads of the link's view (all 22 sites listed
in #382). They also move one real decision into the link: whether the light model takes an ask.
`Unasked` is that decision, made by the owner of `ApiState`. It is not a disguised "is it open"
query, because it replaces the root's own check of `api.is_some()`.

Two of the three sentences of "Expected" do not hold yet:

- The root still names `link::Msg` and `link::Question`.
- The root still decides the fallback job and the route of a pasted image.

Use `Refs #314`, and record what is left in the issue so the user can decide whether to narrow
it.
