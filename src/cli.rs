//! Non-interactive subcommands for `cli-git`.
//!
//! All commands go through the `GitOps` port (`GitUseCase`) so the CLI
//! and the TUI share the same adapter layer.

use std::path::{Path, PathBuf};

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
        } else if let Some(v) = s.strip_prefix("--") {
            return Err(format!("unknown flag --{v}"));
        } else {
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

fn run(uc: &GitUseCase<GitAdapter>, dir: &Path, cmd: &str, rest: &[String], json: bool) -> i32 {
    let r = match cmd {
        "status" => cmd_status(uc, dir, json),
        "diff" => cmd_diff(uc, dir, rest),
        "log" => cmd_log(uc, dir, rest),
        "branch" => cmd_branch(uc, dir, rest, json),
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
        "stash" => cmd_stash(uc, dir, rest),
        "tags" => match uc.tags(dir) {
            Ok(tags) => {
                for t in tags {
                    println!("{t}");
                }
                return 0;
            }
            Err(e) => Err(e.to_string()),
        },
        "repo" => match uc.repo_root(dir) {
            Some(root) => {
                println!("{}", root.display());
                return 0;
            }
            None => {
                eprintln!("error: not inside a git repository");
                return 2;
            }
        },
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
fn k<T>(r: cli_git::shared::kernel::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.to_string())
}

fn need<'a>(rest: &'a [String], what: &str) -> Result<&'a str, String> {
    rest.first()
        .map(String::as_str)
        .ok_or_else(|| format!("missing {what}"))
}

fn cmd_status(uc: &GitUseCase<GitAdapter>, dir: &Path, json: bool) -> Result<(), String> {
    let report = uc.status(dir).map_err(|e| e.to_string())?;
    if json {
        let entries: Vec<serde_json::Value> = report
            .entries
            .iter()
            .map(|e| {
                serde_json::json!({
                    "path": e.path,
                    "x": e.x,
                    "y": e.y,
                    "orig": e.orig_path,
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::json!({
                "branch": report.branch,
                "root": report.root,
                "ahead": report.ahead,
                "behind": report.behind,
                "entries": entries,
            })
        );
    } else {
        println!("{}", report.branch);
        for e in &report.entries {
            println!("{} {}", e.badge(), e.path);
        }
        println!("-- {} change(s)", report.entries.len());
    }
    Ok(())
}

fn cmd_diff(uc: &GitUseCase<GitAdapter>, dir: &Path, rest: &[String]) -> Result<(), String> {
    let path = rest.first().map(String::as_str);
    print!("{}", uc.diff(dir, path).map_err(|e| e.to_string())?);
    Ok(())
}

fn cmd_log(uc: &GitUseCase<GitAdapter>, dir: &Path, rest: &[String]) -> Result<(), String> {
    let n = rest
        .first()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(20);
    for line in uc.log(dir, n).map_err(|e| e.to_string())? {
        println!("{line}");
    }
    Ok(())
}

fn cmd_branch(
    uc: &GitUseCase<GitAdapter>,
    dir: &Path,
    rest: &[String],
    json: bool,
) -> Result<(), String> {
    match rest.first().map(String::as_str) {
        Some("new") => need(&rest[1..], "name").and_then(|n| k(uc.create_branch(dir, n))),
        _ => {
            let branches = uc.branches(dir).map_err(|e| e.to_string())?;
            if json {
                let v: Vec<serde_json::Value> = branches
                    .iter()
                    .map(|(n, h)| serde_json::json!({"name": n, "head": h}))
                    .collect();
                println!("{}", serde_json::Value::Array(v));
            } else {
                for (name, head) in branches {
                    println!("{}{name}", if head { "* " } else { "  " });
                }
            }
            Ok(())
        }
    }
}

fn cmd_stash(uc: &GitUseCase<GitAdapter>, dir: &Path, rest: &[String]) -> Result<(), String> {
    match rest.first().map(String::as_str) {
        None | Some("list") => {
            for s in uc.stash_list(dir).map_err(|e| e.to_string())? {
                println!("{s}");
            }
            Ok(())
        }
        Some("push") => {
            let msg = rest.get(1..).map(|r| r.join(" ")).unwrap_or_default();
            k(uc.stash_push(dir, &msg))
        }
        Some("pop") => k(uc.stash_pop(dir)),
        Some("drop") => k(uc.stash_drop(dir)),
        Some(other) => Err(format!("unknown stash subcommand: {other}")),
    }
}

pub fn print_help() {
    eprintln!(
        "cli-git — git dashboard (TUI + CLI)\n\
         \n\
         USAGE:\n    \
         cli-git [tui] [path] [--data-dir <dir>]   interactive TUI (default)\n    \
         cli-git <cmd> [args] [--dir <path>] [--json]\n\
         \n\
         COMMANDS:\n    \
         status [--json]          branch + changed files\n    \
         diff [path]              unified diff (path optional)\n    \
         log [n]                  recent commits (default 20)\n    \
         branch [new <name>]      list branches / create\n    \
         checkout <name>          switch branch\n    \
         commit <message>         commit staged changes\n    \
         push | fetch | pull      remote ops\n    \
         stash [list|push [msg]|pop|drop]\n    \
         tags                     list tags\n    \
         repo                     print repo root\n\
         \n\
         FLAGS:\n    \
         --data-dir <dir>         data dir (env CLI_GIT_HOME, default ~/cli-git)\n    \
         --dir <path>             repo dir (default: cwd)\n    \
         --json / -j              machine-readable output"
    );
}
