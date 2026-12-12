---
status: "implemented"
approved: "2026-12-11"
revision: "3"
date: "2026-12-10"
parent: "zendo.md"
prev: "language-servers.md"
next: "work.md"
level: "the choice of a repository for a language server: where it is kept, how init writes it, how the user changes it, what doctor reports, the install"
note: "Split from language-servers.md to keep each document within two pages. From the requests of the user on 2026-12-10 in chat: init and doctor find Rust code and suggest the install; the choice stays for the repository and the user can change it later; the config is enough, with no command of its own; doctor names a choice that is off only where cargo is found; init installs only after an explicit yes; doctor --fix installs only after an earlier yes; the network only for the install. Approved by the user on 2026-12-10 in chat. Revision 2 (2026-12-10): doctor names `zendo init` or the line of the config as the fix of a choice that is not asked yet, and `zendo doctor --fix` only for a missing server, because `--fix` asks no question (CMD-15). The user approved revision 2 on 2026-12-10 in chat. Revision 3: on 2026-12-11 the user approved in chat that LSP-12 writes the choice into the file that a write of the entry goes to, with no list of the layers of the settings. Implemented in zendo 0.163.2."
---

# The choice of a language server

Parent: [zendo](zendo.md). Before: [Language servers](language-servers.md), which says what a
language server is and when it runs.

For each language that zendo finds in a repository, the repository has a *choice*: on, off, or not
asked yet. zendo starts no server of a language whose choice is not on (LSP-3).

## The choice is in the config

The choice is two lists of the entry of the language: the main checkouts where the server runs, and
the main checkouts where the user said no. A repository in neither list is not asked yet. The path
is the one of the main checkout, so every worktree of the repository has the same choice (LSP-8).

```toml
[lsp.rust]
on = ["~/src/zendo"]          # the server runs in these repositories
off = ["~/src/old-tool"]      # the user said no here
```

The user changes the choice later in the config: a path moves from `off` to `on`, or back. The
change counts at the next start of zendo. zendo has no command of its own for it.

## Who writes and reads it

- **`zendo init`** in a terminal asks once for each language that it finds and that has no choice:
  use the server, and install it if it is missing? It adds the main checkout to `on` or `off`
  (LSP-6). zendo itself does not ask at its start. Without a terminal, init prints the line to add to the config, records nothing, and
  waits for no input (LSP-7).
- **`zendo doctor`** reports, for each language that it finds: a server that is missing while the
  choice is on, with its fix `zendo doctor --fix`, and a choice that is not asked yet, with its
  fixes `zendo init` in a terminal, or the line to add to the config. A choice that is off is one quiet line, and no failure:
  `rust-analyzer: off in this repository ([lsp.rust] off in ~/.zendo/config.toml)`. Where doctor
  finds no file of the language, as no `Cargo.toml` for rust, it says nothing of it (LSP-9, LSP-10).
- **`zendo doctor --fix`** installs a missing server only where the choice is on: it asks no
  question (CMD-15, LSP-11).

**The write.** Init writes the choice into the file of the settings that a write of the entry of
the language goes to (PROFILE-23, REPO-3). It changes only the list of the choice
and keeps every other line, also the comments (CMD-19). If it cannot write the file, it says so,
and the choice stays not asked (LSP-12, LSP-18).

**The install.** The install is the only step that uses the network (LSP-13, ZENDO-5). It shows the
output of the install command. A failed install keeps the choice, and doctor reports the missing
server (LSP-14).

## Detailed requirements

| ID     | Pattern | Requirement | Source |
| ------ | ------- | ----------- | ------ |
| LSP-6  | Event   | When the user runs `zendo init` in a terminal in a repository with a language that has no choice, the system shall ask whether to use its server, install the server on yes when it is missing, and record the answer as the choice. | User, 2026-12-10 |
| LSP-7  | Event   | When `zendo init` runs without a terminal, the system shall print the line of the config that sets the choice of each such language, record nothing, and wait for no input. | User, 2026-12-10 |
| LSP-8  | Ubiquitous | The system shall read the choice of a repository from the lists `on` and `off` of `[lsp.<lang>]`, by the path of its main checkout, for every checkout of the repository. | User, 2026-12-10 |
| LSP-9  | Event   | When the user runs `zendo doctor` in a repository with a language whose choice is not asked or whose server is missing while the choice is on, the system shall report it with its fix. | User, 2026-12-10 |
| LSP-10 | Event   | When the user runs `zendo doctor` in a repository with a language whose choice is off, the system shall show one line that names the setting of the choice, and no failure; where it finds no file of the language, it shall show nothing of it. | User, 2026-12-10 |
| LSP-11 | Event   | When the user runs `zendo doctor --fix`, the system shall install a missing server only for a language whose choice is on. | User, 2026-12-10; CMD-15 |
| LSP-12 | Event   | When the system records a choice, the system shall write it into the file of the settings that a write of the entry of the language goes to, and keep every other line. | PROFILE-23; REPO-3; CMD-19; User, 2026-12-11 |
| LSP-13 | Ubiquitous | The system shall use the network for a language server only to install it. | ZENDO-5 |
| LSP-14 | Unwanted | If the install of a server fails, then the system shall show the output of the install command and keep the choice. | Design |
| LSP-18 | Unwanted | If the system cannot write the choice, then the system shall say so and leave the choice not asked. | FAIL-2 |
