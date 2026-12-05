//! Non-interactive subcommands for `cli-git`.
//!
//! All commands go through the `GitOps` port (`GitUseCase`) so the CLI
//! and the TUI share the same adapter layer.
//!
//! Command implementations live in [`cmds`]; this module owns argv
//! parsing, dispatch, and shared helpers.

mod cmds;

use std::path::PathBuf;

use cli_git::adapters::git::GitAdapter;
use cli_git::application::git::GitUseCase;

/// Result of dispatching CLI args.
pub enum Outcome {
    /// Launch the interactive TUI with this cwd + data dir.
    Interactive { cwd: PathBuf, data_dir: PathBuf },
    /// Command finished; process exit code.
    Done(i32),
}

struct Args {
    data_dir: Option<PathBuf>,
    dir: PathBuf,
    json: bool,
    positional: Vec<String>,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut a = Args {
        data_dir: None,
        dir: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        json: false,
        positional: vec![],
    };
    let mut i = 0;
    while i < args.len() {
        let s = &args[i];
        if let Some(v) = s.strip_prefix("--data-dir=") {
            a.data_dir = Some(PathBuf::from(v));
        } else if s == "--data-dir" {
            i += 1;
            a.data_dir = args.get(i).map(PathBuf::from);
            if a.data_dir.is_none() {
                return Err("--data-dir needs a value".into());
            }
        } else if let Some(v) = s.strip_prefix("--dir=") {
            a.dir = PathBuf::from(v);
        } else if s == "--dir" {
            i += 1;
            a.dir = args.get(i).map(PathBuf::from).ok_or("--dir needs a value")?;
        } else if s == "--json" || s == "-j" {
            a.json = true;
        } else {
            // Positional args AND command-level flags (`--staged`,
            // `--stat`, `-n`, `-f`, …) pass through verbatim — each
            // subcommand parses its own flags.
            a.positional.push(s.clone());
        }
        i += 1;
    }
    Ok(a)
}

/// Dispatch argv (after binary name). No args / `tui` → interactive.
pub fn dispatch(args: &[String]) -> Result<Outcome, String> {
    let a = parse(args)?;
    let data_dir = cli_git::application::paths::data_dir(a.data_dir.as_deref());

    // `cli-git` or `cli-git tui [path]` → TUI.
    if a.positional.is_empty() || a.positional[0] == "tui" {
        let mut cwd = a.dir.clone();
        if let Some(p) = a.positional.get(1) {
            cwd = PathBuf::from(p);
        }
        return Ok(Outcome::Interactive { cwd, data_dir });
    }

    let uc = GitUseCase::new(GitAdapter::new());
    let dir = a.dir.as_path();
    let cmd = a.positional[0].as_str();
    let rest = &a.positional[1..];
    let code = run(&uc, dir, cmd, rest, a.json);
    Ok(Outcome::Done(code))
}

fn run(
    uc: &GitUseCase<GitAdapter>,
    dir: &std::path::Path,
    cmd: &str,
    rest: &[String],
    json: bool,
) -> i32 {
    let r = match cmd {
        "status" => cmds::cmd_status(uc, dir, json),
        "diff" => cmds::cmd_diff(uc, dir, rest),
        "log" => cmds::cmd_log(uc, dir, rest),
        "show" => cmds::cmd_show(uc, dir, rest),
        "blame" => cmds::cmd_blame(uc, dir, rest, json),
        "restore" => cmds::cmd_restore(uc, dir, rest),
        "branch" => cmds::cmd_branch(uc, dir, rest, json),
        "checkout" => need(rest, "branch").and_then(|n| k(uc.checkout(dir, n))),
        "new-branch" | "branch-new" => {
            need(rest, "name").and_then(|n| k(uc.create_branch(dir, n)))
        }
        "commit" => {
            let msg = rest.join(" ");
            if msg.trim().is_empty() {
                Err("usage: cli-git commit <message>".into())
            } else {
                k(uc.commit(dir, msg.trim()))
            }
        }
        "push" => k(uc.push(dir)),
        "fetch" => k(uc.fetch(dir)),
        "pull" => k(uc.pull(dir)),
        "stash" => cmds::cmd_stash(uc, dir, rest),
        "tag" => cmds::cmd_tag(uc, dir, rest, json, false),
        "tags" => cmds::cmd_tag(uc, dir, rest, json, true),
        "remote" => cmds::cmd_remote(uc, dir, rest, json),
        "clean" => cmds::cmd_clean(uc, dir, rest),
        "bisect" => cmds::cmd_bisect(uc, dir, rest),
        "repo" => {
            return match uc.repo_root(dir) {
                Some(root) => {
                    println!("{}", root.display());
                    0
                }
                None => {
                    eprintln!("error: not inside a git repository");
                    2
                }
            };
        }
        _ => {
            eprintln!("unknown command: {cmd}\n");
            print_help();
            return 2;
        }
    };
    match r {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("error: {e}");
            1
        }
    }
}

/// Map kernel errors to CLI string errors.
pub(crate) fn k<T>(r: cli_git::shared::kernel::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.to_string())
}

pub(crate) fn need<'a>(rest: &'a [String], what: &str) -> Result<&'a str, String> {
    rest.iter()
        .find(|s| !s.starts_with('-'))
        .map(String::as_str)
        .ok_or_else(|| format!("missing {what}"))
}

/// Borrow `args` as `&str` slice for `run_git`.
pub(crate) fn refs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

pub fn print_help() {
    eprintln!(
        "cli-git — git dashboard (TUI + CLI)\n\
         \n\
         USAGE:\n    \
         cli-git [tui] [path] [--data-dir <dir>]   interactive TUI (default)\n    \
         cli-git [--dir <path>] [--data-dir <dir>] <cmd> [args] [--json]\n\
         \n\
         COMMANDS:\n    \
         status [--json]          branch + changed files\n    \
         diff [<rev>...] [--staged] [--stat] [path]\n    \
         log [n]                  recent commits (default 20)\n    \
         show <rev> [--stat]      commit message + diff\n    \
         blame <path> [--json]    per-line blame\n    \
         restore <path> [--staged] [--worktree]\n    \
         branch [new <name>]      list branches / create\n    \
         checkout <name>          switch branch\n    \
         commit <message>         commit staged changes\n    \
         push | fetch | pull      remote ops\n    \
         stash [list|push [msg]|pop|drop]\n    \
         tag [-l] [<name>]        list / create (lightweight)\n    \
         tag -a <name> [-m msg]   annotated tag\n    \
         tag -d <name>            delete tag\n    \
         remote [-v]              list remotes\n    \
         remote add <n> <url>     add remote\n    \
         remote remove <name>     remove remote\n    \
         clean [-n] [-f] [-d]     remove untracked (dry-run default, -f to delete)\n    \
         bisect start|good [rev]|bad [rev]|reset\n    \
         repo                     print repo root\n\
         \n\
         FLAGS:\n    \
         --data-dir <dir>         data dir (env CLI_GIT_HOME, default ~/cli-git)\n    \
         --dir <path>             repo dir (default: cwd)\n    \
         --json / -j              machine-readable output"
    );
}
