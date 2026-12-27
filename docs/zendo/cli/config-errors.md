---
status: "draft"
revision: "1"
date: "2026-11-30"
parent: "cli.md"
prev: "upgrade.md"
level: "how zendo reads and writes a config file with an error: what a typo costs, which forms are read as TOML reads them, which forms are not clear"
note: "Detailed requirements under CMD-17, CMD-18 and CMD-19, from the request of the user on 2026-11-30 to capture them and to check them with property tests. Not reviewed by the user."
---

# A config file with an error

[Commands](cli.md) says that a line with an error costs only its own setting (CMD-17), that
`zendo doctor` shows each error with its line (CMD-18), and that a save changes only the lines of
its setting (CMD-19). This document says what that means line by line.

## The settings of a file

**Blocks.** A table header, as `[notes]` or `[[trusted_dirs]]`, starts a block; the lines before
the first header are the first block. zendo reads each block alone and puts the blocks together as
TOML does: a header under a table of a list, as `[trusted_dirs.meta]` after `[[trusted_dirs]]`,
goes into the last table of that list.

**A setting.** A setting starts at a line of a block and ends where its lists, its tables in
braces and its texts close. A text in quotes, a comment, or a line of a list that is a value of
TOML, as `[2]`, starts no block.

**A typo.** A line that is no setting of TOML is a typo. A list, a table in braces or a text over
several lines that does not close before the next header or the end of the file is a typo of its
first line, and the next line starts a setting. A text over several lines whose end has code after
it, which TOML does not allow, is a typo of its first line too.

## What is not clear

In a list that a typo left open, a line in brackets that is a value of TOML, as `[true]` or
`["notes"]`, after a `,` or a `[`, is an element of the list: TOML reads it so too. A typo that
opens a text over several lines takes the lines up to the next end of such a text, as TOML does.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| CMD-23 | Ubiquitous | The system shall read a config file that is valid TOML as a TOML reader reads it, and shall show no problem. | CMD-17 |
| CMD-24 | Unwanted   | If a config file holds one typo, then the system shall read every setting of the file without the typo as it reads that file, except the forms of "What is not clear" and a strict setting whose lines hold the typo, which has an error (PROFILE-14). | CMD-17 |
| CMD-25 | Unwanted   | If a config file holds a typo, then the system shall show the line of the typo. | CMD-18 |
| CMD-26 | Unwanted   | If two blocks give a setting of one name in a way that TOML does not allow, as `[x]` after `[[x]]`, then the system shall show it as written twice and shall use the last. | CMD-18 |
| CMD-27 | Event      | When zendo saves a setting in a config file, valid or with a typo, the system shall read the file after the save with the new value and every other setting as before, and shall keep each line of the other settings, the line end at the end of the file and a byte order mark; a list of tables, as `[[trusted_dirs]]`, is out of this requirement: the trust writes its records itself (TRUST-5). | CMD-19 |
| CMD-28 | Ubiquitous | The system shall read a config file in a time that grows at most in step with its length, and shall give up the look ahead for the end of a setting only in a file with thousands of typos. | CMD-17 |

Property tests check CMD-23 to CMD-27 on thousands of generated files
(`crates/zendo-runtime/src/setup/config/properties_tests.rs`); `a_long_file_with_many_typos_is_read_fast` and
`a_deep_list_is_read_fast` check CMD-28.
