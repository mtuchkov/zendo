---
status: "implemented"
approved: "2026-11-30"
revision: "1"
date: "2026-11-30"
parent: "zendo.md"
prev: "trust.md"
next: "questions.md"
level: "the records of the trusted folders: what a record holds, whose trust it is, what zendo says when it finds one"
note: "From the request of the user on 2026-11-30 in chat: the trust belongs to the user, and zendo says in its logs which folder is trusted, by which user and since when. Approved by the user on 2026-11-30 in chat, with TRUST-9, TRUST-10 and TRUST-11."
---

# Records of the trust

[Trusted folders](trust.md) says when zendo asks about a folder. This document says what zendo
keeps of the answer.

**The record.** The trust belongs to the user who gave it. A record of `trusted_dirs` in
`~/.zendo/config.toml` holds the folder, the name of the user, and the time of the answer:

```toml
trusted_dirs = [{ dir = "/home/u/src/zendo", user = "u", since = "2026-11-30T12:04:10+01:00" }]
```

**The user.** The name of the user is the variable `USER`, else `LOGNAME`. A record counts only
for its user: with a record of another user, zendo asks, and adds a record of this user beside
it. Without a name, zendo cannot say whose trust it is: no record counts, and the answer `y`
counts for that run. So it is with a home folder that is not there: zendo cannot know which
folders hold it.

**The home folder.** The config file is in the home folder. Without a full path in `HOME`, the
config file and the data folder of zendo would be in the current folder, where a repository can
write them. So every command of zendo that reads them stops then.

**By hand.** The user can write a record by hand, also without a time. A record without a user,
as a plain folder, belongs to nobody: it trusts nothing, and `zendo doctor` names it. So does
an entry that is no record. A new record comes in the form that the list has, a table or a
line of the list, and changes no other char of the file: the comments stay. zendo
adds a record only to a list that it read whole: in a config file with an error, or with a list
in a form that zendo does not read, the answer `y` counts for that run, and the file stays.

**The found record.** When a record of the user covers a folder of the location, zendo asks
nothing and says what it found: the folder, the user, the time, and the folder of the record
when it is a folder above.

```text
/home/u/src/zendo is trusted by u, since 2026-11-30T12:04:10+01:00
```

`zendo doctor` and `zendo setup` show the line as `✓ trust`. `zendo` writes it into
`.zendo/agent.log` of the repository, because its screen has no place for it.

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| TRUST-9  | Ubiquitous | A record of `trusted_dirs` shall hold the folder, the name of the user who answered and the time of the answer, and shall count only for that user. | User, 2026-11-30 |
| TRUST-10 | Event      | When zendo finds a record of the user for a folder of the location, the system shall say which folder is trusted, by which user and since when: in the output of `zendo doctor` and `zendo setup`, and in `.zendo/agent.log` for `zendo`. | User, 2026-11-30 |
| TRUST-11 | Unwanted  | If `HOME` is not set or is no full path, then each command that reads the config file or the data folder shall stop before it reads them, and shall name the variable. | Design, 2026-11-30 |

The tests `the_trust_belongs_to_the_user`, `a_record_without_a_user_trusts_nothing`,
`a_new_record_keeps_the_list`, `a_list_that_zendo_did_not_read_whole_stays`,
`zendo_needs_a_home_folder` and
`the_found_trust_goes_to_the_log` verify them.
