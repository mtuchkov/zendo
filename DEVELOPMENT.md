# Development

This page tells you how to set up a machine to change zendo: the tools, the git hooks, the full
check, and the development build. To install zendo as a user, read
[INSTALLATION.md](INSTALLATION.md). The rules for changes are in [AGENTS.md](AGENTS.md).

## Tools

| Tool | Version | Why |
|---|---|---|
| Rust (`cargo`, `clippy`) | 1.89 or newer | To build and check zendo. CI uses the newest stable Rust. |
| cargo-nextest | current | To run the tests, as CI does. |
| actionlint | 1.7.12, as CI | To check a change of `.github/workflows/` before the commit. |
| git | any | For the hooks and the worktrees. |
| GitHub CLI (`gh`) | 2.99.0 or newer | For issues and pull requests, `.githooks/pr-requirements.sh`, and the pictures of the screen (`--attach`, `.githooks/evidence-comment.sh`). |
| Node.js and Claude Code | as in [INSTALLATION.md](INSTALLATION.md) | Only to run zendo with real Claude. The tests use the mock agent. |

## 1. Rust

Install Rust with [rustup](https://rustup.rs), then add clippy:

```sh
rustup update stable
rustup component add clippy
```

## 2. cargo-nextest

```sh
cargo install cargo-nextest --locked
```

## 3. actionlint

Install the same version as CI (`.github/workflows/workflows.yml`). The commands download the
release from GitHub, check its checksum, and put the binary in `~/.local/bin`. Make sure that
`~/.local/bin` is on `PATH`. On another system or CPU, use the archive of the release for it, for
example `darwin_arm64`.

```sh
v=1.7.12
os=linux_amd64
dir=$(mktemp -d)
cd "$dir"
curl -fsSLO "https://github.com/rhysd/actionlint/releases/download/v$v/actionlint_${v}_${os}.tar.gz"
curl -fsSLO "https://github.com/rhysd/actionlint/releases/download/v$v/actionlint_${v}_checksums.txt"
grep " actionlint_${v}_${os}.tar.gz\$" "actionlint_${v}_checksums.txt" | sha256sum -c -
tar -xzf "actionlint_${v}_${os}.tar.gz" actionlint
mkdir -p ~/.local/bin
install -m 755 actionlint ~/.local/bin/actionlint
cd - && rm -r "$dir"
actionlint -version
```

On macOS, use `shasum -a 256 -c -` in place of `sha256sum -c -`.

To check the workflows, run `actionlint` at the root of the repository. No output means no
finding.

## 4. The git hooks

Turn on the hooks of the repository in each clone:

```sh
git config core.hooksPath .githooks
```

`commit-msg` checks the commit message. `pre-commit` checks `project-structure.toml` when a commit
changes it or deletes or renames a file.

## 5. The full check

Run the same check as CI before each commit:

```sh
cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo test --doc
```

The build folder of a clean full check takes about 3 GB: the `dev` and `test` builds keep only the
line tables of the debug information, so the trace of a failed test has its line numbers. For the
full debug information of a test, such as for a debugger, build that test again with
`CARGO_PROFILE_DEV_DEBUG=2` in the environment. Do not change the profile in `Cargo.toml`.

## 6. The development build

Build this checkout and install it as `zendo-dev`, beside the installed `zendo`:

```sh
./install-dev.sh
./run-dev.sh
```

`zendo-dev` uses your usual config, data and Claude Code profile. It does not upgrade itself: run
`./install-dev.sh` again after a change.
