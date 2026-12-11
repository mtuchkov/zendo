---
status: "implemented"
approved: "2026-12-11"
revision: "1"
date: "2026-12-11"
parent: "zendo.md"
prev: "notes-tables.md"
next: "write.md"
level: "how zendo gets the syntax colors of a language that it does not know, with the help of the agent"
note: "The user approved SYNTAX-1 to SYNTAX-11 on 2026-12-11; they were proposed as NOTE-37 (SYNTAX-1), NOTE-38 (SYNTAX-2), NOTE-39 (SYNTAX-3, with SYNTAX-6), NOTE-40 (SYNTAX-4, with SYNTAX-10 and SYNTAX-11), NOTE-41 (SYNTAX-5), NOTE-42 (SYNTAX-7), NOTE-43 (SYNTAX-8), and SYNTAX-9 was approved with them. After the boyscout review of the pull request, the user approved on 2026-12-11 the new text of SYNTAX-1 and SYNTAX-10, and SYNTAX-12 to SYNTAX-15, and then the new text of SYNTAX-12 and SYNTAX-14 after the review of their critic."
---

# Syntaxes

[Notes](notes.md) shows code and whole files with syntax colors. A language is a plugin: a
`.sublime-syntax` file in `~/.zendo/syntaxes/` (NOTE-21). This document says how zendo gets the
plugins that a repository needs.

**The question at start.** While the agent is on, zendo looks in the background for the text files
of the repository whose extension no syntax covers. Binary files, hidden files, files that git ignores
and files of data do not count. After a pause of the keys, a popup asks once: "No syntax colors for `.proto`,
`.tf`. Ask the agent to find them?"

**Yes.** A new chat of the agent gets the instructions of zendo. The agent installs a ready syntax
with each syntax that it refers to, checks it with `zendo doctor`, or writes a syntax from the files
of the repository; it asks the user only when it cannot name the language. **No** adds the
extensions to `[highlight] declined`. **Esc** asks again at the next start.

**Without a restart.** zendo loads a syntax that comes into `~/.zendo/syntaxes/` while it runs.
`zendo doctor` names a syntax that refers to a syntax that zendo does not have.

## Architecturally significant requirements

| ID       | Pattern | Requirement | Source |
| -------- | ------- | ----------- | ------ |
| SYNTAX-1 | State   | While the agent is on, when zendo starts in a repository, the system shall find in the background, without a delay of the start, the extensions of the text files of the repository that no syntax of zendo covers and that `[highlight] declined` does not name. | User, 2026-12-11 |
| SYNTAX-2 | Event   | When the list of SYNTAX-1 is not empty, the system shall ask in a popup whether the agent may find syntaxes for the extensions of the list. | User, 2026-12-11 |
| SYNTAX-3 | Event   | When the user answers yes, the system shall open a new chat of the agent with the instructions of zendo to find syntaxes and the list of extensions. | User, 2026-12-11 |
| SYNTAX-4 | Event   | When the user answers no, the system shall add the extensions of the list to `[highlight] declined` and shall not ask about them again. | User, 2026-12-11 |
| SYNTAX-5 | Event   | When a `.sublime-syntax` file is added to `~/.zendo/syntaxes/` or changes there, the system shall show the colors of that syntax without a restart. | User, 2026-12-11 |

### Acceptance tests

**`uncovered_extensions_skip_binary_known_and_declined`** (unit test; verifies SYNTAX-1)

- Given a repository with `a.proto`, `b.rs`, `c.png` with binary content, `d.tf`, and `[highlight]
  declined = ["tf"]`.
- When zendo looks for the extensions without a syntax.
- Then the list is `proto`.

**`start_asks_once_about_uncovered_extensions`** (unit test; verifies SYNTAX-2, SYNTAX-4)

- Given the list `proto` from the background search.
- When the result comes to the app, and the user answers no.
- Then the popup asks about `.proto`, the config has `declined = ["proto"]`, and the same list
  brings no popup again.

**`yes_opens_a_chat_with_the_syntax_instructions`** (unit test; verifies SYNTAX-3)

- Given the popup about `proto`.
- When the user answers yes.
- Then zendo opens a new chat whose first message has the instructions and names `proto`.

**`a_new_syntax_file_shows_colors_without_restart`** (unit test; verifies SYNTAX-5)

- Given a plugin folder without a syntax for `proto`.
- When a `proto.sublime-syntax` file comes into the folder and zendo loads the folder again.
- Then a `proto` code block has colors.

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| SYNTAX-6 | Ubiquitous | The instructions of SYNTAX-3 shall tell the agent to install each syntax with the syntaxes that it refers to, to check each file with `zendo doctor`, and to remove a file that does not load. | User, 2026-12-11 |
| SYNTAX-7 | Ubiquitous | The instructions of SYNTAX-3 shall tell the agent, when it finds no syntax that loads, to find the structure of the language in the files of the repository with that extension and write the syntax, and to ask the user, with its guesses, only when it cannot name the language or has more than one candidate. | User, 2026-12-11 |
| SYNTAX-8 | Ubiquitous | The instructions of SYNTAX-3 shall tell the agent to add an extension to `[highlight] declined` when the user gives no answer to its question about that language. | User, 2026-12-11 |
| SYNTAX-9 | Event      | When the user runs `zendo doctor`, the system shall name each syntax that refers to a syntax that zendo does not have. | User, 2026-12-11 |
| SYNTAX-10 | Ubiquitous | The write of SYNTAX-4 shall change only `[highlight] declined` in the file that a change of the setting goes to (PROFILE-23), and keep the other content of that file. | User, 2026-12-11 |
| SYNTAX-11 | Unwanted   | If the write of SYNTAX-4 is not completed, then the system shall ask the question again when zendo starts next (CMD-33). | User, 2026-12-11 |
| SYNTAX-12 | Ubiquitous | The search of SYNTAX-1 shall not count a file that git ignores, a hidden file, or a file of data: a log, a lock file, a table, a checksum, or a leftover of a tool. | User, 2026-12-11 |
| SYNTAX-13 | Event      | When the list of SYNTAX-1 comes, the system shall show the popup only after one second with no key, paste or click, and while no other popup shows. | User, 2026-12-11 |
| SYNTAX-14 | Ubiquitous | The popup of SYNTAX-2 shall name at most six extensions, and the number of the others. | User, 2026-12-11 |
| SYNTAX-15 | Event      | When the user closes the popup with `esc`, the system shall write nothing and ask again when zendo starts next. | User, 2026-12-11 |

Tests that verify detailed requirements: `the_syntax_instructions_name_each_step` (SYNTAX-6,
SYNTAX-7, SYNTAX-8), `doctor_names_a_missing_referenced_syntax` (SYNTAX-9),
`declined_write_keeps_the_rest_of_the_config` (SYNTAX-10), `uncovered_extensions_skip_binary_known_and_declined`
(SYNTAX-12), `the_question_waits_for_a_pause_of_the_keys` (SYNTAX-13, SYNTAX-14),
`esc_closes_the_question_without_an_answer` (SYNTAX-15).
