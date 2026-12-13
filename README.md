# cli-git

A git dashboard — interactive ratatui TUI plus a scriptable CLI over the shared `wrikka-git` crate. Clean architecture.

[API References](#api-references) · [Development](#development) · [License](#license)

## Introduction

Status, diff, log, branches, remotes, stash, tags, bisect — from TUI or one-shot commands.

`cli-git` wraps `wrikka-git` (a shared git CLI wrapper) behind clean-architecture ports: bare `cli-git` opens a ratatui dashboard, subcommands emit text or `--json` for scripting. Requires `git` on PATH.

## Features

The capability set of the crate.

| Feature | Description | Concept | Principle |
|---|---|---|---|
| Git Dashboard TUI | Branch, changes, log, diff browsing in ratatui | `presentation::tui` | Keyboard-first git UI |
| Read Ops | `status`, `diff`, `log`, `show`, `blame`, `repo` | `GitOps` port reads | Scriptable inspection |
| Write Ops | `commit`, `checkout`, `new-branch`, `restore`, `push`, `fetch`, `pull` | `GitOps` port writes | Same ops as the TUI |
| Refs & Remotes | `branch`, `tag`/`tags`, `remote`, `stash`, `clean`, `bisect` | ref/remote command surface | Full daily-driver coverage |
| Clean Architecture | `domain → application → adapters → presentation` | `GitOps` port + `GitAdapter` | `wrikka-git` swappable |

## How it Works

`cli` parses argv into an `Outcome` (Interactive/Done); the TUI or `cli::cmds` call `GitUseCase`, which delegates every operation through the `GitOps` port to `GitAdapter` → `wrikka-git` → the `git` binary.

```text
argv ──► cli::dispatch ──► Outcome::Interactive → presentation::tui (ratatui)
                     └──► Outcome::Done         → cli::cmds → GitUseCase
                                                              │ port GitOps
                                                              ▼
                                                    adapters::git → wrikka-git → git CLI
data dir: settings.json   (CLI_GIT_HOME, default ~/cli-git)
```

## Get Started

Prerequisites — Rust 1.70+ (`rustup`), `git` on PATH; verify with `cargo --version` and `git --version`.

```bash
git clone https://github.com/wrikka/cli-git && cd cli-git
cargo build --release
./target/release/cli-git status --json
```

Expected: JSON status of the current repository (run inside a git repo).

## Usage

Subcommands for scripting; bare invocation for the TUI.

### TUI

```bash
cli-git              # interactive dashboard
cli-git tui [path]   # start at a repo path
```

### CLI

```bash
cli-git status [--json]
cli-git diff [<rev>...] [--staged] [--stat] [path]
cli-git log [n]                     # default 20
cli-git show <rev> [--stat]
cli-git blame <path> [--json]
cli-git restore <path> [--staged] [--worktree]
cli-git branch [new <name>]
cli-git checkout <name>
cli-git commit <message>
cli-git push | fetch | pull
cli-git stash [list|push [msg]|pop|drop]
cli-git tag [-l] [<name>] | tag -a <name> [-m msg] | tag -d <name>
cli-git remote [-v] | remote add <n> <url> | remote remove <name>
cli-git clean [-n] [-f] [-d]        # dry-run default, -f to delete
cli-git bisect start|good [rev]|bad [rev]|reset
cli-git repo                        # print repo root
```

## Configuration

Global flags and the data dir.

| Variable / file | Required | Purpose |
|---|---|---|
| `--data-dir <dir>` / `CLI_GIT_HOME` | no | Data directory (default `~/cli-git`) |
| `--dir <path>` | no | Repository directory for commands |
| `<data>/settings.json` | no | Key→value settings |
| `--json` | no | Machine-readable output (global) |

## For Agents

Agent-facing contract for contributors.

- `src/application/ports.rs` — `GitOps` port trait
- `src/cli/mod.rs` `print_help` — canonical command surface
- `wrikka-git` path dep (`../packages/packages/rs-lib-git`) — shared git wrapper

## API References

Subcommands and flags.

### `cli-git <command>`

| API | Option | Description |
|---|---|---|
| `cli-git <command>` | `--` | `tui`, `status`, `diff`, `log`, `show`, `blame`, `restore`, `branch`, `checkout`, `commit`, `push`, `fetch`, `pull`, `stash`, `tag`, `tags`, `remote`, `clean`, `bisect`, `repo` |
| | `--data-dir <dir>` | Data dir (env `CLI_GIT_HOME`, default `~/cli-git`) |
| | `--dir <path>` | Repository directory |
| | `--json` | Machine-readable output (global) |
| | `diff <rev>...` | Diff; `--staged`, `--stat`, optional path |
| | `log [n]` | Recent commits (default 20) |
| | `show <rev> [--stat]` | Commit message + diff |
| | `blame <path> [--json]` | Per-line blame |
| | `restore <path>` | Restore; `--staged` / `--worktree` |
| | `branch [new <name>]` | List branches / create |
| | `checkout <name>` / `commit <message>` | Switch branch / commit staged changes |
| | `push` / `fetch` / `pull` | Remote ops |
| | `stash` | `list`/`push [msg]`/`pop`/`drop` |
| | `tag` / `tags` | List/create (`-a` annotated, `-m` msg, `-d` delete) |
| | `remote` | `-v` list, `add <n> <url>`, `remove <name>` |
| | `clean [-n] [-f] [-d]` | Remove untracked (dry-run default) |
| | `bisect` | `start`/`good [rev]`/`bad [rev]`/`reset` |
| | `repo` | Print repo root |

## Resources

Documentation and project files.

- `Cargo.toml` — crate metadata; `wrikka-git` path dependency
- `src/cli/mod.rs` — dispatch and canonical help text
- `src/application/ports.rs` — `GitOps` port contract

## Development

```bash
git clone https://github.com/wrikka/cli-git && cd cli-git
cargo check
cargo test
cargo clippy --all-targets
cargo run            # TUI (inside a git repo)
cargo run -- status --json
```

| Task | Command |
|---|---|
| Check | `cargo check` |
| Tests | `cargo test` |
| Lint | `cargo clippy --all-targets` |
| Run TUI | `cargo run` |
| Run CLI | `cargo run -- <cmd>` |

## License

MIT — declared in `Cargo.toml` (`license = "MIT"`).
