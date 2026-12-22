# Critic: #210 end, round 2 (e52edc58, b3b75b51)

Read-only review in `.worktrees/4`; no cargo run.

## Verdict

**Changes needed (Low only).** Both commits are correct and keep behavior. The 14 graph items that
I traced are all real uses. Two Low findings should be fixed before the PR leaves draft: the test
has no nested alias case (F1), and the generic parameters of an alias are resolved as type names
(F2). The rest are Info.

## What was checked

1. **e52edc58 keeps behavior.**
   - `new::init` only reads `agent_env.off` and `.problems` (`src/core/app/new.rs:350,360`). So
     `cfg.agent_env` before init holds what `query::cfg(&app).agent_env` held after it.
   - `off` is a `BTreeMap`, so the order of its values is the same.
   - `held_notices()` still runs at the same point, after the `stats` load in `run::settings`.
     The red list is `off` values, then held notices (PROFILE-19, FAIL-6).
   - `start_notices` gets the same `problems` (ENV-7), and `flash_red` still comes before
     `flash_each`.
   - `main()` is not touched. `open_app` has 45 lines. `main.rs` has 223 code lines and
     `main_run.rs` 243.
2. **Graph fix.** `alias_types` holds the `Paths` of the alias type. `resolve_all` follows each
   alias in `seen`, resolves its paths in the module of the alias, and recurses with `done` as the
   cycle guard. I traced these items, and each is a real use through an alias:
   - `agent::acp::Shared → Pick`: `replies: …questions::Reply = Box<dyn FnOnce(Option<Vec<Pick>>)>`.
   - `core::shared::settings::Settings → KeySpec`: `KeyConfig::new()`.
   - `setup::config::UserConfig → KeySpec`: field `keys: KeyConfig`.
   - `core::app::App → Mode`: `rekey: Rekey<rekey::Active>`.
   - `core::app::msg::Msg → Mode`: `Rekey(rekey::Msg<Active>)`.
   - `core::docs::moves::Moves → text::shared::Shared`: `Vec<Waits>`, where `Waits` holds
     `HeldWrite`, which holds `shared::Shared`. This one is nested and works.
   - `core::ui::status_seq::fn → Pane`: `Hints`. The `use crate::keys::Pane` alone gave no edge.
   - `core::ui::read::fn` and `read_marks::fn → boxtable::Range`: `InTable`. The first goes
     through a `use` of the alias.
   - `runtime::perform_board::Cursor → board::journal::Place`: `at: Option<At>`.
   - `docs::delta::fn → Tone`: `ink::Piece = (String, Tone)`.
   - `core::codenav::msgs::Msg → Row`: `hover::Laid`.
   - `core::find::Find → agent_env::Sources`: `moves::Walked`.
   - Outside the keys: `runtime::sources::Sources → Seen/Scanned` (`Told`, `ToldTree`), and
     `tea_demo::core::board::Seeded → board::fn` (`Tiles = [Tile; TILES]`, a constant as a use).
     Both are the same as the code written out.
3. **False positives.**
   - A re-export gives no edge: top-level `use` items are not visited, and `syn` gives a
     `UseTree`, not a `Path`.
   - A doc comment gives no edge: an attribute gives only the path `doc`.
   - The definition of an alias gives no edge: `Builder::item` skips `Item::Type`. An alias
     inside a function body was already a path of that body.
   - Possible but unseen: F2 and F3.
4. **Coverage.**
   - Covered: `use … as U` (through `uses`, then `absolute`, then `seen`), `pub use`
     re-exports, globs, `super::`, `crate::` paths, and nested aliases.
   - `impl` blocks: method bodies and constants go through `named`, so they are covered.
     `implementation` resolves `self_ty` with `resolve`: `impl LocalTrait for TupleAlias` gives
     no edge from its body, the same as `impl LocalTrait for (A, B)` (F6).
   - Generic aliases: the arguments at the use site are paths of their own, so they count. The
     alias's own parameters are F2.
5. **Reads not changed is right.** `reads`, `returns`, `scopes`, `shapes` and `facts` know a type
   only through `inner_path` and `resolve`. A written-out tuple, `Vec<_>` or `Option<_>` gives no
   read either, and an alias of a struct or of `Box<struct>` was already resolved by `aliases`. The
   alias and the written-out code agree, so this is no alias blind spot. The commit did not change
   `graph_foreign_reads`, which agrees.
6. **Test.**
   - `a_type_alias_names_the_types_that_it_holds` fails without the fix. With the old code, a
     tuple alias has no `aliases` entry, so the local and imported cases give `[]`.
   - It covers the written-out, local and imported (`use`) cases. It does not cover a nested
     alias, an alias of a std generic alone, or the new stop before a `use` or a glob (F1).
7. **Commits.**
   - Both pass `.githooks/commit-msg`. The headers have 67 and 52 characters.
   - b3b75b51 names the defect and its cause: one `inner_path` per alias, which is none for a
     tuple and std for a generic.
   - The author is the user. There is no AI attribution and no Co-Authored-By.
   - The version is not raised, which is right by VERSION.md: only a release changes it.

## Findings

| # | Location | Severity | Problem | Suggested fix | Outcome |
|---|---|---|---|---|---|
| F1 | `tests/governance/app_graph.rs` `a_type_alias_names_the_types_that_it_holds` | Low | The test has no nested alias case (an alias that names another alias of another module), although the commit claims "also through an alias in it". It does not test an alias of a std generic alone (`type T = Vec<C>`): that path goes through `aliases` (`["Vec"]`), not the new stop. It does not test the stop itself: a tuple alias must not fall through to a glob or a `use` of the same name. | Add cases: `type U = (crate::core::e::T, crate::core::f::F)` in a third module, and `fn f() -> U`, expecting B, C, D, F; `type V = Vec<crate::core::c::C>`, expecting C; a module with a local tuple alias `T` and `use crate::core::g::*` where `g` declares `struct T`, expecting no edge to `g::T`. | open |
| F2 | `tests/governance/app_graph/nodes.rs` `Index::item`, `syn::Item::Type` branch | Low | `Paths` of the alias type include the alias's own type parameters (`Watched<T>`, `View<'a, T, R, F, G>`, `OnClick<M>`, `Effects<T>`, `Parse<'p, T>`). `resolve_all` resolves them in the alias module as type names. A parameter named like a type that the module sees (`Msg`, `Row`) would give a false edge. No current item comes from it. | Drop the single-segment paths that equal an ident of `t.generics.type_params()` before inserting into `alias_types`. Add a case to the test. | open |
| F3 | `nodes.rs` `resolve_all` / `aliases_in(seen)` | Info | `seen` also holds the places of the glob branches that failed. A tuple alias with the same name in an earlier glob module now returns `None`, and the search goes on to the next glob. The alias is still in `seen`, so its types are added beside the real target. This needs two globs that give one name, so it is rare. | None now. If F1's stop test is added, a variant with two globs would show it. Otherwise record only the alias that the lookup stops at, or the one that it resolves through. | no change needed |
| F4 | b3b75b51 message and the comment in `lookup_any` ("an alias of a tuple or of a type of std … stops") | Info | The stop applies only where `inner_path` is none: a tuple, `dyn`, a fn pointer, an array or a slice. An alias of a std generic (`Vec<C>`) still has an `aliases` entry and resolves `["Vec"]`, which finds no node. The behavior is right; the wording is wide. | Reword the comment to "an alias with no single path (a tuple, `dyn`, a fn pointer, an array)". The message stays. | open |
| F5 | `tests/governance/app_graph/nodes.rs` size | Info | 401 → 441 code lines. `code_size` checks only `src/`, and the file was already over 300. | None in this PR. | no change needed |
| F6 | `edges.rs` `implementation` | Info | `impl LocalTrait for TupleAlias` gives no edges from its body: `self_ty` resolves to none. The written-out `impl LocalTrait for (A, B)` gives none either, so the two agree. | None. | no change needed |
