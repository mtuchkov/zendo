---
status: "implemented"
approved: "2026-11-20"
revision: "2"
date: "2026-11-30"
parent: "zendo.md"
prev: "agent-env.md"
next: "agent-profiles.md"
level: "how zendo reads the `.envrc` file: the lines that it takes, the values, the line where it stops"
note: "Split from agent-env.md on 2026-11-20, after the code review of the agent environment. ENV-4 and ENV-7 are as the user approved them on 2026-11-20; ENV-8 is the decision of the user of 2026-11-20 in chat; ENV-9 comes from the code review. The user approved the document on 2026-11-20 in chat. Revision 2, the decision of the user on 2026-11-30 in chat, after three code reviews found wrong values behind skipped lines: zendo stops at the first line that is no variable line (ENV-7, ENV-9 changed)."
---

# The `.envrc` file

The `.envrc` at the root of the main checkout is one source of the
[agent environment](agent-env.md). Many repositories have the file for `direnv`, so it is a shell
script. zendo does not run it.

## The reading

Design (User, 2026-11-19): zendo reads `.envrc` itself and uses no other program for it. So a
repository cannot run code through the text of the file.

**Variable lines.** zendo takes only the lines `export NAME=value` and `NAME=value`, one
variable in a line. A comment can follow the value. Empty lines and comment lines can stand
between them.

**Values.** A value in single quotes counts as it is written. In a value in double quotes or
without quotes, zendo puts the value of each `$NAME` and `${NAME}` itself: the variable of a line
above, else the variable of the environment of zendo, else an empty text. `$PWD` is the folder of
the file, and `~` at the start of a path is the `HOME` of that line. So the common line
`export PATH="$HOME/bin:$PATH"` works. A value that needs the shell makes the line no variable
line: `$(…)`, `${NAME:-x}`, `~name`, a text in backquotes, a list in braces as `a{b,c}`, a control
char as the carriage return of a Windows line end, and a variable that the shell sets itself, as
`UID` or `HOSTNAME`, used or set, or a
variable of the environment whose value is no text. Only a space and a tab are blanks.

**The first other line.** zendo stops at the first line that is not empty, no comment and no
variable line, and takes no line below it. Such a line is a command of the shell: it can give
another value to every variable, as `source`, `unset` or a function of `direnv` do, or end the
script, and a line below it can stand in a condition. zendo cannot know that without a run of
the file. So the variables for the agents stand at the top of `.envrc`; a variable that cannot
stand there goes into a [profile](agent-profiles.md).

**The message.** zendo shows the file and the number of the line where it stopped once, at its
start and in `zendo doctor`. The messages of the start show one after another.

## Architecturally significant requirements

| ID    | Pattern    | Requirement | Source |
| ----- | ---------- | ----------- | ------ |
| ENV-4 | Ubiquitous | The system shall take from `.envrc` only the lines `export NAME=value` and `NAME=value`, and shall not run the file or any other program to read it. | User, 2026-11-19 |

### Acceptance tests

**`envrc_is_read_not_run`** (unit test; verifies ENV-4, ENV-7, ENV-8, ENV-9)

- Given a `.envrc` with `export A=1`, `B='two words'`, a comment, `C="$HOME/c"`, `D='$HOME ~'`,
  then the line `touch marker`, then `export E=5`.
- When zendo builds the agent environment.
- Then the environment has `A=1`, `B=two words`, `C` in the home folder and `D` as written, and
  no `E`; the file `marker` does not exist, and zendo shows once that it stopped at line 7 of
  `.envrc`.

## Detailed requirements

| ID    | Pattern    | Requirement | Source |
| ----- | ---------- | ----------- | ------ |
| ENV-7 | Unwanted   | If a line of `.envrc` is not empty, not a comment, and not a variable line, then the system shall take no variable of that line or of a line below it, and shall show the file and the line number once. | User, 2026-11-30 |
| ENV-8 | Ubiquitous | The system shall put into a value of `.envrc` that is not in single quotes the value of each `$NAME` and `${NAME}`, and the home folder for `~` at the start of a path, and shall not count a line whose value needs the shell as a variable line. | User, 2026-11-20 |
| ENV-9 | Ubiquitous | The system shall take the variable lines of `.envrc` only above the first line that is not empty, no comment and no variable line. | User, 2026-11-30 |
