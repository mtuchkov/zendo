# Installation

This page tells you how to install zendo, connect it to Claude, upgrade it, and remove it.

## One line

Install and upgrade use the same line:

```sh
curl -fsSL https://raw.githubusercontent.com/mtuchkov/zendo/main/install.sh | sh
```

The script:

1. Downloads the archive of the latest GitHub release for your machine (Linux or macOS, x86_64 or arm64) and `SHA256SUMS`. A Mac with Apple silicon gets the arm64 program, also from a shell that runs under Rosetta.
2. Checks the sum of the archive against its line in `SHA256SUMS`, and runs `zendo --version` of the archive. Then it installs `zendo` and `zendo-mock-agent` into `~/.cargo/bin`. If the sum is wrong, it stops and keeps your old zendo.
3. If there is no release program for your machine, or it does not start (for example, a Linux with a glibc older than 2.35), it builds zendo from source: it installs Rust with rustup (minimal profile) if `cargo` is missing, updates Rust if it is older than 1.89, and builds `main` over HTTPS. If HTTPS does not work, it tries SSH (your key). Only this step needs git and Rust.
4. Adds `~/.cargo/bin` to `PATH` in your shell rc file, if it is not there.
5. Runs `zendo setup`: the Claude adapter, the login check, the handshake.

Run from a clone of zendo (`./install.sh`), the script builds **that clone** and does not go to GitHub. It checks that its folder is the zendo repository: a git work tree with the `zendo` package and `src/bin/zendo-mock-agent/main.rs`. Piped (`| sh`), it takes the latest release.

You can run it again at any time. Settings: `ZENDO_REPO` (build from another git URL, no release), `ZENDO_NO_SETUP=1`, `ZENDO_NO_RC=1`.

**macOS.** The macOS programs of a release are not signed. `curl` sets no quarantine mark, so the
line above installs and starts zendo with no Gatekeeper dialog. An archive that you download with a
browser gets the mark, and Gatekeeper blocks the program: use the line, or run
`xattr -d com.apple.quarantine zendo` on the program. `SHA256SUMS` shows that the download is
whole; it does not show who made it.

Once zendo is installed, upgrade from inside:

```sh
zendo upgrade            # builds only when main has a newer commit, then runs setup
zendo upgrade --force    # build again even when you have the newest commit
```

The rest of this page has the manual steps.

## Requirements

| Tool | Version | Why |
|---|---|---|
| Rust (`cargo`) | 1.89 or newer | To build zendo, when no release program runs on your machine. Install it with [rustup](https://rustup.rs). |
| Node.js | 22 LTS (18 or newer works) | To run the Claude adapter. Node 22.15 or newer can use the system certificate store. |
| Claude Code | current | zendo uses your Claude Code login. |
| git | any | For the delta against `HEAD`, and to build and upgrade zendo from source. |

Optional: `wl-copy`, `xclip` or `xsel` on Linux, so that a mouse selection goes to the clipboard. On macOS, zendo uses `pbcopy`.

## Install by hand

1. Get the code:

   ```sh
   git clone git@github.com:mtuchkov/zendo.git
   cd zendo
   ```

2. Build and install `zendo` and `zendo-mock-agent` into `~/.cargo/bin`:

   ```sh
   cargo install --path . --locked
   ```

3. Make sure that `~/.cargo/bin` is on your `PATH`:

   ```sh
   zendo --version
   ```

   If your shell shows `command not found`, add this line to `~/.zshrc` (or `~/.bashrc`) and open a new shell:

   ```sh
   export PATH="$HOME/.cargo/bin:$PATH"
   ```

4. Log in to Claude Code, if you did not do it before:

   ```sh
   claude auth login
   ```

5. Install the Claude adapter and check every step:

   ```sh
   zendo setup
   ```

   `zendo setup` installs the adapter once, with a fixed version, in `~/.local/share/zendo/agent`. Then it runs all the checks of `zendo doctor`.

6. Start zendo in a repository:

   ```sh
   cd ~/your-repo
   zendo
   ```

   zendo opens only when Claude works. If a check fails, zendo prints the failed step and its fix.

## Codex in place of Claude

```sh
zendo setup --agent-cmd codex  # installs @agentclientprotocol/codex-acp once; `agent = "codex"` in the config
codex login                    # or set OPENAI_API_KEY
```

Everything works the same, except the hand-off to the command line (`ctrl-o`): it is off with Codex.
`zendo setup --agent-cmd claude` goes back to Claude. Any other ACP agent works with
`--agent-cmd "<command>"`.

## Keys

Every key of every pane is in the keymap; `alt-?` (or `f1`, and `?` in read mode) shows the keys of the pane or mode you are in; GNOME Terminal takes `f1` for its own help unless you turn that shortcut off. zendo
ships its default keys as a file. To make your own keymap, start from it and name it in the config:

```sh
zendo keymap > ~/.zendo/keymap.toml
```

```toml
# ~/.zendo/config.toml
keymap = "~/.zendo/keymap.toml"
```

An action that your file leaves out keeps its default keys. To change one key without a file, name
the action in `~/.zendo/config.toml`; these keys go after the file:

```toml
[keys.read]
add_to_chat = ["+", "m"]
split = "ctrl-s"

[keys.write]
italic = "alt-i"
```

`zendo doctor` and the status bar at start tell you about a key that has two actions in one pane.

Panes: `global`, `read`, `write`, `chat`, `tree`, `delta`, `notes`. A key is `j`, `J`, `+`, `ctrl-b`, `ctrl-shift-b`,
`alt-i`, `shift-down`, `ctrl-shift-left`, `enter`, `esc`, `tab`, `space`, `pageup`, `f1`… `zendo doctor`
reports unknown panes, actions and keys. In terminals with the kitty keyboard protocol (kitty, Ghostty,
WezTerm, iTerm2 with CSI u) `ctrl-i` is italic; elsewhere it is Tab, so `alt-i` is italic too. The
same holds for `shift-enter` in the chat: without the protocol, use `alt-enter`, `ctrl-j`, or `\` and
`enter` for a new line. `ctrl-shift-b` (the file tree) and `ctrl-shift-h j k l` (select) also need
the protocol; elsewhere use `ctrl-b` or `e` in read mode, `H J K L`, or Shift and the arrows.

## Text width and font size

Read mode wraps the text at 76 chars, and write mode breaks a line that gets longer. Set another
width in `~/.zendo/config.toml`:

```toml
width = 90
```

`alt-=` and `alt--` change the width for one repository. The font size belongs to the terminal:
most terminals change it with `ctrl-+` and `ctrl--`.

## Fonts

The terminal draws the font, not zendo. zendo recommends eight monospace fonts: JetBrains Mono,
Atkinson Hyperlegible Mono, IBM Plex Mono, Iosevka, Iosevka Term, Fira Code, Cascadia Code, and iA
Writer Mono. Get them with one command:

```sh
zendo setup fonts
```

It downloads Regular, Bold, Italic and Bold Italic of each font from the releases of its project,
checks each file against a pinned checksum, and installs the files with their licenses in your font
folder (`~/Library/Fonts` on macOS, `~/.local/share/fonts` on Linux). It needs no `sudo`, and a
second run changes nothing.

zendo cannot set its own font: the terminal draws it. So, in a terminal without a font recipe,
`zendo setup fonts` then asks whether it may start your agent (`claude`, or `codex` for Codex). The
agent finds how your terminal sets its font, asks you before each change, and writes the recipe to
`~/.zendo/terminal-fonts.toml`. End the session when it is ready.

After that, `t` in zendo opens the theme picker, and `f` opens its font list: a font that you pick
there goes to your terminal by the recipe, without the agent. If the recipe stops to work, for
example after an update of the terminal, `zendo doctor` says so, and `zendo doctor --fix --agent`
starts the agent again to repair it.

## Sound

When an answer of the agent, a turn of Claude Code, or a command in a terminal ends while you are
elsewhere, zendo rings the terminal bell and the button of the session blinks. Click `[sound]` left
of the branch name to turn the bell off or on; zendo saves it in `~/.zendo/config.toml`:

```toml
sound = false
```

The terminal decides what you hear: turn on its audible bell if it is silent. In tmux, set
`focus-events on` so that zendo knows when you look at it.

## Usage counts

zendo counts how often you do each action of the keymap, by pane and by key or mouse, to show which
key hints help. The counts stay on your disk, in `~/.local/share/zendo/usage/`, one file for each
run; zendo sends them nowhere and writes no text, file name or path. To turn the counting off, set
in `~/.zendo/config.toml`:

```toml
usage = false
```

## Code highlighting

Code blocks and the front matter show in colors. `sh`, `rust`, `java`, `python`, `go`, `yaml` and `json`
are on. Every language is a plugin, a Sublime syntax definition:

```toml
[highlight]
languages = ["sh", "rust", "java", "python", "go", "yaml", "json", "ruby", "sql"]
```

- zendo ships many more definitions; add their names to `languages` to turn them on.
- For any other language, put its `.sublime-syntax` file into `~/.zendo/syntaxes/`. It is on at once.
- `zendo doctor` lists the languages that are on, and the plugin files that do not load.

## A private notes repo

By default, zendo keeps the notes of a repository in its `docs/notes`. To keep all your notes in one
private git repository instead:

```sh
zendo setup --notes-repo git@github.com:you/notes.git   # zendo clones it into ~/.local/share/zendo/notes
zendo setup --notes-repo ~/notes                         # or use a clone you already have
```

- zendo keeps the notes of each repository in `<machine>/<path from your home>/` in the notes repo,
  and the scratchpad in `<machine>/~/`. It shows only the folder of this machine and repository.
- It commits and pushes every 15 seconds, in the background. To change the interval, set
  `sync_seconds` in the `[notes]` table of `~/.zendo/config.toml`.
- When you turn it on in a repository with notes in `docs/notes`, Claude moves them into the notes
  repo. Run `zendo notes move` to do that in another repository.
- `zendo notes consolidate` merges the folders of one project from all machines and clones, by its
  git origin. Claude does the merge.
- `zendo doctor` checks the notes repo. `zendo setup --notes-repo off` turns it off.

## Network: when zendo needs npm

zendo needs npm only once, to install the Claude adapter. After that, `zendo setup`, `zendo doctor` and the start of zendo do not use npm, also on a VPN. A new zendo version that pins a new adapter version needs npm once more.

If npm cannot reach its registry on your VPN, run `zendo setup` once off the VPN.

## If npm fails with a certificate error

On a company network, npm can fail with `UNABLE_TO_VERIFY_LEAF_SIGNATURE` or `SELF_SIGNED_CERT_IN_CHAIN`. A proxy replaces the certificates, and Node does not trust the proxy's CA.

- `zendo setup` installs the adapter again with `NODE_OPTIONS=--use-system-ca`. If that works, it saves the setting in `~/.zendo/config.toml`. You do not have to do more.
- If the system store does not have the CA either, get the CA file from your IT team and point Node at it:

  ```sh
  export NODE_EXTRA_CA_CERTS=/path/to/company-ca.pem   # add this to ~/.zshrc
  zendo setup
  ```

## Upgrade

### See which version you have

```sh
zendo --version
```

### Upgrade with one command

```sh
zendo upgrade
```

`zendo upgrade` compares the commit you installed with `main` on GitHub. It builds only when `main` is newer. Then it runs `zendo doctor --fix`, which also installs a new adapter version when the new zendo needs one, and brings the files of zendo on the machine and in the repository up to date.

### Upgrade a release build

A release build comes from an archive of a GitHub release. It does not build itself again:
`zendo upgrade` shows the line of `install.sh` (`U` says to run `zendo upgrade`), and you run it:

```sh
curl -fsSL https://raw.githubusercontent.com/mtuchkov/zendo/main/install.sh | sh
```

A release build suggests no update from the commits of `main`.

### Upgrade a build from your clone

When zendo was built from your clone (`./install.sh` or `cargo install --path .`), `zendo upgrade` and `U` run `git pull --ff-only` in that clone and build it again. They do not switch you to a build from GitHub. If the pull cannot fast-forward (local commits or changes), zendo says so and builds nothing.

The update suggestion for such a build appears only when `main` on GitHub has a commit that your clone does not have. When your clone is ahead of `main`, there is no suggestion.

### Upgrade from the git repository by hand

1. Get the new code:

   ```sh
   cd path/to/zendo
   git pull
   ```

2. Build and install it over the old version:

   ```sh
   cargo install --path . --locked --force
   ```

   `--force` replaces the installed binaries, also when the version number did not change.

3. Check the result:

   ```sh
   zendo --version
   zendo doctor
   ```

4. If `zendo doctor` shows `adapter … zendo expects …` or files that are not up to date, repair them:

   ```sh
   zendo doctor --fix
   ```

### Upgrade without a local clone

Cargo can build straight from GitHub:

```sh
cargo install --git https://github.com/mtuchkov/zendo.git --locked --force
zendo doctor
```

### What an upgrade keeps

An upgrade does not touch your data:

| Path | Content |
|---|---|
| `docs/notes/*.md` in each repository | Your notes |
| `.zendo/db.json` in each repository | Theme, layout, Claude thread ids, visits, delta bases, recaps, the history of the chat messages |
| `.zendo/instructions_on_session_start.md` in each repository | Your instructions for the agent, given at the start of each session |
| `~/.zendo/config.toml` | Agent command and environment from `zendo setup` |
| `~/.local/share/zendo/agent` | The installed Claude adapter |
| `~/.cache/zendo/target` | The build folder; it makes the next upgrade faster. You can delete it. |

zendo migrates old files itself. For example, 0.3 reads `.zendo/state.json` from 0.2 and writes `.zendo/db.json` from then on.

### Version notes

| Version | What to do after the upgrade |
|---|---|
| 0.116.0 | Scripts that pass `--agent CMD` pass `--agent-cmd CMD` now, also `zendo setup --agent-cmd codex`. `zendo doctor --fix --claude` is `zendo doctor --fix --agent`. Run `zendo setup fonts` once to get the font list of the theme picker. |
| 0.12.0 | Nothing. New: the keymap (`[keys.*]`), code highlighting (`[highlight]`), Codex (`zendo setup --agent codex`). The top-bar buttons are gone: every action has a key. |
| 0.11.1 | Nothing. The config moves from `~/.config/zendo/config.json` to `~/.zendo/config.toml` on the first run. |
| 0.4.x | Nothing. From now on, use `zendo upgrade`. |
| 0.3.x | Nothing. `.zendo/db.json` replaces `.zendo/state.json` on the first start. |
| 0.2.x | Run `zendo setup` once. Before 0.2, zendo used `npx` at each start. |

## Uninstall

```sh
cargo uninstall zendo
rm -rf ~/.zendo ~/.local/share/zendo ~/.cache/zendo
```

The `.zendo/` folder in each repository holds local state. Delete it if you do not want it. Your notes stay where they are.
