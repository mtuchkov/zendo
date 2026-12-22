# Critic review, round 2: the fixes of round 1 (feb089af)

## Verdict

**ACCEPT, with two small changes.** Findings 1, 3 and 4 are fixed and finding 2 is fixed in the
code. Behavior is unchanged at each changed site. Keys only went down:
`tea_edges_past_the_parent` 343 -> 342, `graph_foreign_reads` 566 -> 563,
`graph_core_cross_edges` 721 -> 714 and `graph_cross_edges` 1052 -> 1050. No snapshot changed.
Two points need a change (findings 5 and 6). Neither one hides a read, and neither changes
behavior.

## Round 1 findings

| # | Outcome | Check |
|---|---|---|
| 1 | fixed | `add_line_to_chat` uses the facts. `edit_cursor().0` is `e.row`. `edit_selection` and `edit_selected_text` are `e.selection()` and `e.selected_text()`. `edit_path` is `writer.path()`. The old `e.lines[e.row]` would panic if the row were out of range. The new code gives `""` and then "nothing to add here". The editor keeps `row < lines.len()`, so this is the same behavior. |
| 2 | fixed in code, reason wrong | `steps` and `fit::active` now read `writing()`, which is `mode() == Write`. `work_title` reads `edit_text` and `edit_path`. `find_seed` keeps its order: look open, then write, then table, then read. The table check still reads the reader, and it uses the rows of the screen. `float().opened` still stays, and the reason given for it is not true (finding 5). |
| 3 | fixed, with one gap | The three group tests reach all 26 relays. Values that are numbers, places, texts or paths differ from relay to relay. Some bools can still be swapped with no test failing (finding 6). |
| 4 | fixed | `edit_line(row)` is `lines.get(row).map(String::as_str)`. Each caller gets the same line. `code_nav` and `code_occurrences` still get an `Option<String>`, and `link_open` and `click_write` still get `""` when the line is missing. `tasks`: the second read was `edit_lines()[line]`. It is now `edit_line(line).unwrap_or_default()`, and the line is `Some` from the `let ... else` above it. Only `cursor_map` and `say` borrow all the lines. |

## Special question: `writes: bool` in place of `Mode`

**This is an honest design change. It does not hide a dependency.**

- **Source of the bool.** The bool comes from `Docs::writing()`, a query of the direct child. It
  relays `Writer::writing()`, an editor fact (ACTIVE-2). The old value came from
  `app.docs.writer().mode()`, which reads past the child. The read did not move into a form the
  graph cannot type. It moved to the channel that step 4 allows. §11 rejects a parameter that
  "becomes a tuple of numbers" because the callee then reads the same data. Here no read of the
  writer is left at these sites.
- **What the root uses it for.** `View` and `Active` are used only for equality. `View` is
  compared at the click and at the answer (`PartialEq`). `Rekey<A>` needs only
  `A: Copy + PartialEq` (`core/rekey.rs:121`, `rekey/change.rs:10`): the key button goes back to
  text when the active panel changes. No code matches on the mode or shows it. `Mode` has exactly
  two variants (`kinds.rs:6`), so "the mode changed" and "write mode changed" are the same test.
  The edges that dropped (`App`, `Msg` and `query` have `Mode`) were real. The root held a copy
  of an editor type inside `Rekey<(Focus, Mode, ..)>`. It now holds a std fact, and a third mode
  in the editor would not break the root.
- **Is it a type moved only to drop a number?** No. Nothing moved. The root now takes the fact
  it needs from a query. The root still names `Mode` as a payload of `editor::Msg::Mode`, which
  is part of the message interface. So the type is not hidden. It is just no longer held as
  state.
- **Readability.** `View.writes` is named and documented. The `bool` inside the tuple
  `Active` is bare, and only the doc comment says what it means. This is acceptable, because
  `Active` is built in one place (`fit::active`) and only compared. A struct
  `Active { focus, writes, overlay }` would read better. This is optional and not a finding.

## New findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| 5 | commit body "Still stays"; `work_title.rs:39-42,52,63,100-103` | Low | The body says `float().opened` stays because a `DateTime` "is no fact of a query". Step 4 of `.skills/tea-component/SKILL.md` names "a time, a date" as facts, and `agent::reads::title_asked(opened: DateTime<Local>)` already takes it as a query parameter. A query `float_opened() -> Option<DateTime<Local>>` (editor, then docs) fits. | Add `float_opened()` and move the four sites to it. If that is out of scope, name the site in "Still stays" with a true reason. | open |
| 6 | `src/core/docs/editor_queries_tests.rs` | Low | Some bool relays can be swapped with no test failing. `asks_external` is checked only while `writing()` is also true. `float_open` is true only while `writing()` is true, and false only while `writing()` is false. `float_failed` is never true. The test comment claims that "two answers that crossed fail", and that is not true for these. | Check `!d.asks_external()` once while `writing()` is true. Check `!d.float_open()` while `writing()` is true. Open a float with `error: Some(..)` and check `float_failed()`. | open |
| 7 | `src/core/app/fit.rs:155-158` `reached` | Info | It reads `writer().reader().row()` and `writer().document()`. These are reads past the child. They are not named in "Still stays", and they are not a `Pass` read. Round 1 did not list them. | Name them in "Still stays", or give them a fact in a later step. | no change needed in this commit |
