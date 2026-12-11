---
status: "approved"
approved: "2026-12-11"
date: "2026-12-10"
note: "From the requests of the user on 2026-12-10 in chat: code navigation as in VS Code through rust-analyzer, pluggable, with the choice of the repository from init and doctor, kept in the config with no command of its own; a failed server starts again at once, then after one minute each time; the type and the documentation of a name show on a pause of the pointer. The user approved on 2026-12-10 the programs rust-analyzer and rustup, and this optional feature as an exception to the rule of no utility. Approved by the user on 2026-12-10 in chat. A change of 2026-12-10 (request of the user): the server of the active checkout starts with zendo (LSP-20, LSP-21, LSP-15); the free memory sets the limit of the servers; approved by the user on 2026-12-11 in chat."
sources:
  - "Issue #157: code navigation through language servers; sub-issue #114"
  - "../../zendo/language-servers.md (LSP-1 to LSP-4, LSP-15 to LSP-17)"
  - "../../zendo/language-server-choice.md (LSP-6 to LSP-14)"
  - "../../zendo/panes/code-navigation.md (NAV-1 to NAV-10)"
  - "../../zendo/panes/code-hover.md (NAV-11 to NAV-17)"
  - "../../zendo/panes/code-keys.md (NAV-18 to NAV-21)"
  - "../../zendo/files/files-code-comments.md (FILES-111, FILES-112, FILES-114: comments with markdown, from the places that the server gives)"
  - "../../zendo/panes/tabs.md (TABS-6, TABS-21 to TABS-23)"
  - "AGENTS.md, Code: zendo needs no utility, and starts no new program without the approval of the user"
  - "ADR 0009, ADR 0028, ADR 0031"
---

# 0037 Language servers as plug-ins

## Context

The user wants to go from a name in code to its definition, its type, its implementations and its
uses, and to see its type and documentation on a pause of the pointer, as in VS Code. To know that `Store` in `main.rs` is the struct of `store.rs`, and not a trait
of the same name in a crate, a program must resolve modules, imports, traits and macros: the work
of a compiler.

Constraints:

- AGENTS.md: zendo needs no utility, and starts a new program only with the approval of the user.
  The user approved `rust-analyzer` and `rustup` for this feature, as an optional feature, on
  2026-12-10.
- ADR 0028: the core decides and has no IO; the runtime starts processes and talks to them.
- ADR 0031: a ctrl-click opens a link found on demand, a tab holds the target, a jump stack leads
  back. Navigation should take the same path.
- Each agent session has its own worktree, so the same file can have different code in two
  checkouts.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| Own index from the syntax (syntect scopes or a parser) | No program; works at once | Does not resolve imports, traits, generics or macros: wrong targets on the names that matter |
| A client of the Language Server Protocol for rust-analyzer only | Exact; one known server | A second language needs new code |
| A generic LSP client; each language is an entry of `[lsp]` with its command, its files and its install | Exact; a new language is a table of the config; rust is one built-in entry | A server process per checkout, with its memory and its start time |
| Servers in the daemon of the user (ADR 0022), shared by processes | One server for two windows of one checkout | One zendo process shows all sessions of a repository, so little is shared; the daemon gets a new job and a new failure |

## Decision

Proposal: the generic LSP client, in the zendo process.

- The **core** keeps, for each checkout, the state of its server (off, starting, reading the code
  with its progress, ready, failed) and the requests that wait, each with a ticket (ADR 0009). It
  decides what a ctrl-click does: a link first (ADR 0031), else a request of the definition.
- The **runtime** starts the program of the entry, one for each checkout of an agent session, with
  the checkout as its root, and talks JSON-RPC over its standard input and output. It asks for the
  position encoding `utf-8`, and converts from UTF-16 where the server does not give it.
- An answer becomes a place, and a place opens as a link does: a jump in the open document, else a
  tab (TABS-1, TABS-2). The tab of a file outside the checkout gets its color from the tab rules;
  navigation adds no rule of its own.
- The server of the active checkout starts with zendo and runs while zendo runs (LSP-20); a server
  of another checkout starts when its session is chosen; the free memory sets the limit, 10 or 5,
  and whether an idle server stops (LSP-15, LSP-21). zendo stops each server when it quits.
- The **choice** of the repository is two lists of the entry, `on` and `off`, with the paths of
  main checkouts, so all worktrees share it. It is a setting as any other: the user changes it in
  the config, a profile file can set it, and zendo needs no command for it.
- The **install** is the command of the entry, for rust `rustup component add rust-analyzer`, so the
  server fits the toolchain of the user. It runs only after a yes of the user: in `zendo init`, or
  by `zendo doctor --fix` for a repository in `on`.
- A server that ends or stops answering starts again: the first time at once, then one minute after
  each next failure. A fixed delay is simple to see and to test; a server that fails at its start
  costs one start in a minute.
- The **hover** is a request of the runtime on a pause of the pointer, with a ticket: an answer for a
  name that the pointer left is dropped. The core gets the pointer moves that the terminal sends
  already, and keeps the timer of the pause.

zendo shall work fully without any language server: this is the exception to the rule of no
utility, for an optional feature, that the user approved.

## Consequences

- `tests/external_programs.rs` gets the files that start `rust-analyzer` and `rustup`. The
  command of a user entry is named by the user, not by zendo.
- With `rustup`, `rust-analyzer` in `~/.cargo/bin` is a proxy that fails while the component is
  missing. The check of a server runs it with `--version`, not only looks for the file.
- A server takes about 1 to 3 GB in a large repository. The idle stop and the limit bound it.
- The places of the comments of documentation come from the semantic tokens of the server: a token
  `comment` with the modifier `documentation`. zendo keeps no table of comment forms, so a new
  language needs no code; a file whose server is off shows its comments as they are.
- The keymap gets the pane `code`, a layer over `read` that applies only while the server of the
  file is on, and keys of two strokes, as `g d`. The parser of the keymap, the help and the key
  hints learn both; a keymap without `code` keeps every key as it was.
- `[lsp]` becomes a known setting of the config and of a profile file (PROFILE-11, PROFILE-13).
- The tests need a mock language server: a small program of the tests with fixed places and a
  progress report, as the mock agent is for ACP.
- No new dependency: `serde_json` and `tokio` carry the protocol, and zendo defines its few message
  types itself.

## Verification

The acceptance tests of the sources run in `cargo test` with the mock language server. A terminal
check with real rust-analyzer: a ctrl-click on a struct, a trait and a variable opens each
definition.
