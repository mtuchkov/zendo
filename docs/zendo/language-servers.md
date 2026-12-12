---
status: "implemented"
approved: "2026-12-11"
revision: "6"
date: "2026-12-10"
parent: "zendo.md"
prev: "files/files.md"
next: "language-server-choice.md"
level: "language servers: which program serves which language, when a server runs, what a failed server turns off"
note: "From the requests of the user on 2026-12-10 in chat: navigation in code as in VS Code through rust-analyzer; the support is pluggable; init and doctor find Rust code and suggest the install; the choice of the user stays for the repository, in the config, where the user can change it later, with no command of its own; doctor names a choice that is off only where cargo is found; the user approved the programs rust-analyzer and rustup, the exception to the rule of no utility for this optional feature, an install by init only after an explicit yes, and the network only for the install; a server that fails starts again at once the first time, then after one minute each time. Approved by the user on 2026-12-10 in chat. Revision 2 (2026-12-10): the key `extensions` of an entry names the files of the language, so that a language of the config, as `[lsp.toy]`, knows its files. Also in revision 2: a language server runs code of the repository, so it needs the trust of the folder (LSP-19), from the review of the code of stage 1. In revision 5 the user also approved in chat that LSP-19 names the `--version` of a server a probe, not a check, so that a check means the check of the code. The user approved revision 2 on 2026-12-10 in chat. Revision 3 (request of the user on 2026-12-10 in chat): a server starts when zendo starts, for the checkout of the active agent session (LSP-20); a server of another checkout starts when its session is chosen (LSP-21); the idle stop and the limit apply only to the servers of other checkouts (LSP-15); with enough free memory no server stops for want of requests and the limit is 10, else the limit is 5 (LSP-15, request of the user on 2026-12-10). The user approved revision 3, with the threshold of 4 GB, on 2026-12-11 in chat. Revision 4 (approved by the user on 2026-12-11 in chat): a name of `detect` can be a glob, as `*.proto` (LSP-22). Revision 5 (2026-12-11): on 2026-12-11 the user decided in chat that zendo turns the check of rust-analyzer after a save off, as zendo shows no diagnostics (issue #174), through the key `options` of an entry, the `initializationOptions` of its server (LSP-23), and that the first indexing ends when no work has been open for 3 s (NAV-50). The user approved revision 5 on 2026-12-11 in chat. Implemented in zendo 0.163.0. Revision 6: on 2026-12-11 the user approved in chat that LSP-2 names the settings with no list of their layers, and the new LSP-24 (a server and its programs stop when zendo quits or upgrades)."
---

# Language servers

Parent: [zendo](zendo.md). What the user does with a server is in
[Code navigation](panes/code-navigation.md). The decision is
[ADR 0037](../architecture/decisions/0037-language-servers-as-plugins.md).

A *language server* knows the code of one language: where a name is defined and used, its type
and documentation. zendo talks to it with the Language Server Protocol.
Only code navigation, the hover and [comments with markdown](files/files-code-comments.md) need
one (LSP-1).

## Plug-ins

A language is an entry of the table `[lsp]` of the config:

```toml
[lsp.rust]                                  # built into zendo; a table here changes it
command = ["rust-analyzer"]
extensions = ["rs"]                         # the files that the server serves
detect = ["Cargo.toml"]                     # a file name or a glob, as "*.proto", that git does not ignore
install = ["rustup", "component", "add", "rust-analyzer"]
options = { checkOnSave = false }           # the initializationOptions of the server (LSP-23)
```

A new entry, as `[lsp.proto]` with `protols` and `detect = ["*.proto"]`, adds a language with no
change of zendo (LSP-2, LSP-22). A profile
file can set `[lsp]` ([The file of a profile](profile-files.md), PROFILE-11).

## The choice of a repository

Each language of a repository has a *choice*: on, off, or not asked. zendo starts no server whose
choice is not on (LSP-3): [The choice of a language server](language-server-choice.md).

## The life of a server

The server of the active session's checkout starts with zendo (LSP-20); choosing a session starts
the server of its checkout (LSP-21). Free memory sets how many run and whether an idle server of
another checkout stops (LSP-15). Quit and upgrade stop each server and its programs (LSP-24). In
write mode a server gets the text of the note pane (LSP-17). A server runs code of the repository,
so an untrusted folder gets no server, probe or install ([Trusted folders](trust.md), LSP-19).

A missing or failed server turns off only its language's navigation; zendo says so once (LSP-4). It
starts again at once, then one minute after each next failure; the tab row shows
`rust-analyzer: starts again in 42 s` (LSP-16).

## Architecturally significant requirements

| ID    | Pattern    | Requirement | Source |
| ----- | ---------- | ----------- | ------ |
| LSP-1 | Ubiquitous | The system shall need a language server for code navigation, the hover and the comments with markdown only, and shall do every other feature without one. | User, 2026-12-10 |
| LSP-2 | Optional   | Where the settings have a table `[lsp.<lang>]`, the system shall use its program as the server of that language and its files to find the language, with no change of zendo. | User, 2026-12-10; User, 2026-12-11 |
| LSP-3 | State      | While the choice of a repository for a language is not on, the system shall start no server of that language in any checkout of the repository. | User, 2026-12-10 |
| LSP-4 | Unwanted   | If the server of a language is missing, does not answer or fails, then the system shall turn off the code navigation of that language only, say so once, and keep every other feature. | FAIL-1 |

### Acceptance tests

The tests use a mock language server with fixed answers.

**`a_repository_with_the_choice_off_starts_no_server`** (mock agent; verifies LSP-3)

- Given a repository with `Cargo.toml`, the choice of `rust` off, and the mock server as `rust`.
- When the user opens `src/main.rs` and ctrl-clicks a name.
- Then the mock server does not start; nothing opens.

**`a_new_language_comes_from_the_config`** (mock agent; verifies LSP-1, LSP-2)

- Given a config with `[lsp.toy]` whose `command` is the mock server, `extensions` is `toy` and
  `detect` is `toy.json`, a
  repository with `toy.json` and `a.toy`, and the choice of `toy` on.
- When the user ctrl-clicks a name in `a.toy`.
- Then zendo opens the place that the mock server gives.

**`a_failed_server_turns_off_only_navigation`** (mock agent; verifies LSP-4)

- Given the choice of `rust` on and a `command` that does not exist.
- When the user ctrl-clicks a name in `src/main.rs`, then asks the agent.
- Then the flash line says once that the server is missing; the agent gets the question.

## Detailed requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| LSP-15 | State | While the free memory of the machine is less than 4 GB, the system shall stop a server of another checkout that got no request for 10 minutes and keep at most 5 servers; while it is 4 GB or more, the system shall stop no server for want of requests and keep at most 10; above the limit, it shall stop the server of another checkout that was used the longest time ago. | User, 2026-12-10; Design (4 GB, 10 minutes) |
| LSP-20 | Event | When zendo starts in a repository whose choice of a language is on, in a trusted location, the system shall start the server of that language for the checkout of the active agent session. | User, 2026-12-10 |
| LSP-21 | Event | When the user chooses an agent session whose checkout has a file of a language whose choice is on and no server of it, the system shall start that server. | Design; LSP-20 |
| LSP-16 | Unwanted | If a server ends or stops answering, then the system shall start it again at once the first time, and one minute after each next failure, and show the time of the next start at the right end of the tab row. | User, 2026-12-10 |
| LSP-17 | State | While a file is in write mode, the system shall give its server the text of the note pane in place of the file on disk. | Design |
| LSP-22 | Ubiquitous | The system shall read each name of `detect` as a glob of a file name, as `*.proto`, and find the language when a file that matches it and that git does not ignore is in the checkout. | User, 2026-12-11 |
| LSP-23 | Optional | Where the entry of a language has the table `options`, the system shall give it, merged key by key over the table of the built-in entry, to the server as its `initializationOptions`; the entry `rust` that zendo builds in has `checkOnSave = false`; options with a date or a number that is not finite are an error of `[lsp]`. | User, 2026-12-11 |
| LSP-19 | State | While a location is not trusted, the system shall start no language server, no probe of a server (its `--version`) and no install of a server in its folders. | Design; TRUST-1 |
| LSP-24 | Event | When zendo quits or upgrades, the system shall stop each language server and the programs that it started. | User, 2026-12-11 |
