//! Subcommand implementations — each takes the parsed positional args
//! (command name already stripped) plus the global `--json` flag.

use std::path::Path;

use cli_git::adapters::git::GitAdapter;
use cli_git::application::git::GitUseCase;

use super::{k, need, refs};

type Uc = GitUseCase<GitAdapter>;

/// `run_git` mapped to CLI string errors.
fn git_out(uc: &Uc, dir: &Path, args: &[&str]) -> Result<String, String> {
    k(uc.run_git(dir, args))
}

/// `status [--json]` — branch + changed files.
pub(super) fn cmd_status(uc: &Uc, dir: &Path, json: bool) -> Result<(), String> {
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

/// `diff [<rev>...] [--staged] [--stat] [path]` — revs/ranges like
/// `HEAD~1`, `main...HEAD`; a non-rev arg is treated as `path`.
pub(super) fn cmd_diff(uc: &Uc, dir: &Path, rest: &[String]) -> Result<(), String> {
    let mut staged = false;
    let mut stat = false;
    let mut revs: Vec<String> = vec![];
    let mut path: Option<String> = None;

    for a in rest {
        match a.as_str() {
            "--staged" | "--cached" => staged = true,
            "--stat" => stat = true,
            s if s.starts_with('-') => return Err(format!("unknown diff flag {s}")),
            s => {
                if is_rev(uc, dir, s) {
                    revs.push(s.to_string());
                } else if path.is_none() {
                    path = Some(s.to_string());
                } else {
                    return Err(format!("ambiguous diff arg {s} (not a rev, path already set)"));
                }
            }
        }
    }

    let mut args: Vec<String> = vec!["diff".into()];
    if staged {
        args.push("--cached".into());
    }
    if stat {
        args.push("--stat".into());
    }
    args.extend(revs);
    args.push("--".into());
    if let Some(p) = path {
        args.push(p);
    }
    print!("{}", git_out(uc, dir, &refs(&args))?);
    Ok(())
}

/// `log [n]` — recent commits.
pub(super) fn cmd_log(uc: &Uc, dir: &Path, rest: &[String]) -> Result<(), String> {
    let n = rest
        .iter()
        .find(|s| !s.starts_with('-'))
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(20);
    for line in uc.log(dir, n).map_err(|e| e.to_string())? {
        println!("{line}");
    }
    Ok(())
}

/// `show <rev> [--stat]` — commit message + diff for one rev.
pub(super) fn cmd_show(uc: &Uc, dir: &Path, rest: &[String]) -> Result<(), String> {
    let mut stat = false;
    let mut rev: Option<String> = None;
    for a in rest {
        match a.as_str() {
            "--stat" => stat = true,
            s if s.starts_with('-') => return Err(format!("unknown show flag {s}")),
            s => {
                if rev.is_some() {
                    return Err(format!("unexpected extra arg {s}"));
                }
                rev = Some(s.to_string());
            }
        }
    }
    let rev = rev.ok_or("usage: cli-git show <rev> [--stat]")?;
    let mut args = vec!["show".to_string()];
    if stat {
        args.push("--stat".into());
    }
    args.push(rev);
    print!("{}", git_out(uc, dir, &refs(&args))?);
    Ok(())
}

/// `blame <path> [--json]` — per-line blame.
pub(super) fn cmd_blame(uc: &Uc, dir: &Path, rest: &[String], json: bool) -> Result<(), String> {
    let path = need(rest, "path")?;
    let lines = k(uc.blame_lines(dir, path))?;
    if json {
        let v: Vec<serde_json::Value> = lines
            .iter()
            .map(|l| {
                serde_json::json!({
                    "hash": l.hash,
                    "line": l.line_no,
                    "author": l.author,
                    "summary": l.summary,
                    "text": l.text,
                })
            })
            .collect();
        println!("{}", serde_json::Value::Array(v));
    } else {
        for l in &lines {
            let short = &l.hash[..l.hash.len().min(8)];
            println!("{:>4} {:<8} {:<16} {}", l.line_no, short, l.author, l.text);
        }
    }
    Ok(())
}

/// `restore <path> [--staged] [--worktree]` — file-level restore.
/// Neither flag = worktree only (git default); both = staged + worktree.
pub(super) fn cmd_restore(uc: &Uc, dir: &Path, rest: &[String]) -> Result<(), String> {
    let mut staged = false;
    let mut worktree = false;
    let mut path: Option<String> = None;
    for a in rest {
        match a.as_str() {
            "--staged" => staged = true,
            "--worktree" => worktree = true,
            s if s.starts_with('-') => return Err(format!("unknown restore flag {s}")),
            s => {
                if path.is_some() {
                    return Err(format!("unexpected extra arg {s}"));
                }
                path = Some(s.to_string());
            }
        }
    }
    let path = path.ok_or("usage: cli-git restore <path> [--staged] [--worktree]")?;
    let mut args = vec!["restore".to_string()];
    if staged {
        args.push("--staged".into());
    }
    if worktree {
        args.push("--worktree".into());
    }
    args.push("--".into());
    args.push(path);
    git_out(uc, dir, &refs(&args)).map(|_| ())
}

/// `branch [new <name>]` — list branches / create.
pub(super) fn cmd_branch(
    uc: &Uc,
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

/// `stash [list|push [msg]|pop|drop]`.
pub(super) fn cmd_stash(uc: &Uc, dir: &Path, rest: &[String]) -> Result<(), String> {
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

/// `tag` — `tag [-l] [pattern]`, `tag <name>`,
/// `tag -a <name> [-m msg]`, `tag -d <name>`.
/// `force_list` (legacy `tags` command) is list-only.
pub(super) fn cmd_tag(
    uc: &Uc,
    dir: &Path,
    rest: &[String],
    json: bool,
    force_list: bool,
) -> Result<(), String> {
    if force_list {
        let mut args = vec!["tag".to_string(), "-l".into()];
        args.extend(rest.iter().filter(|s| !s.starts_with('-')).cloned());
        let out = git_out(uc, dir, &refs(&args))?;
        print!("{out}");
        return Ok(());
    }
    let mut list = false;
    let mut delete = false;
    let mut annotate = false;
    let mut message: Option<String> = None;
    let mut pos: Vec<String> = vec![];

    let mut i = 0;
    while i < rest.len() {
        let a = &rest[i];
        match a.as_str() {
            "-l" | "--list" => list = true,
            "-d" | "--delete" => delete = true,
            "-a" | "--annotate" => annotate = true,
            "-m" | "--message" => {
                i += 1;
                message = Some(rest.get(i).cloned().ok_or("-m/--message needs a value")?);
            }
            s if s.starts_with("--message=") => {
                message = Some(s["--message=".len()..].to_string());
            }
            s if s.starts_with('-') => return Err(format!("unknown tag flag {s}")),
            s => pos.push(s.to_string()),
        }
        i += 1;
    }

    if delete && pos.is_empty() {
        return Err("tag -d needs a tag name".into());
    }
    if !list && !delete && pos.is_empty() {
        // Bare `tag` lists.
        list = true;
    }

    let mut args = vec!["tag".to_string()];
    if list {
        args.push("-l".into());
    }
    if delete {
        args.push("-d".into());
    }
    if annotate {
        args.push("-a".into());
    }
    if let Some(m) = &message {
        args.push("-m".into());
        args.push(m.clone());
    }
    args.extend(pos);

    let out = git_out(uc, dir, &refs(&args))?;
    if json && list {
        let v: Vec<serde_json::Value> = out
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::json!({"name": l.trim()}))
            .collect();
        println!("{}", serde_json::Value::Array(v));
    } else {
        print!("{out}");
        if !out.ends_with('\n') && !out.is_empty() {
            println!();
        }
    }
    Ok(())
}

/// `remote [-v]` / `remote add <name> <url>` / `remote remove <name>`.
pub(super) fn cmd_remote(uc: &Uc, dir: &Path, rest: &[String], json: bool) -> Result<(), String> {
    match rest.first().map(String::as_str) {
        None | Some("-v") | Some("--verbose") => {
            let out = git_out(uc, dir, &["remote", "-v"])?;
            if json {
                // Lines look like: `origin\thttps://… (fetch)`.
                let v: Vec<serde_json::Value> = out
                    .lines()
                    .filter_map(|l| {
                        let (name, rest) = l.split_once('\t')?;
                        let (url, kind) = rest
                            .rsplit_once(' ')
                            .map(|(u, k)| (u, k.trim_matches(|c| c == '(' || c == ')')))
                            .unwrap_or((rest, ""));
                        Some(serde_json::json!({"name": name, "url": url, "kind": kind}))
                    })
                    .collect();
                println!("{}", serde_json::Value::Array(v));
            } else {
                print!("{out}");
            }
            Ok(())
        }
        Some("add") => {
            let name = rest.get(1).ok_or("remote add needs <name> <url>")?;
            let url = rest.get(2).ok_or("remote add needs <name> <url>")?;
            git_out(uc, dir, &["remote", "add", name, url]).map(|_| ())
        }
        Some("remove") | Some("rm") => {
            let name = rest.get(1).ok_or("remote remove needs <name>")?;
            git_out(uc, dir, &["remote", "remove", name]).map(|_| ())
        }
        Some(other) => Err(format!("unknown remote subcommand: {other}")),
    }
}

/// `clean [-n|--dry-run] [-f] [-d]` — remove untracked files.
/// Dry-run is the default; `-f` is required to actually delete.
pub(super) fn cmd_clean(uc: &Uc, dir: &Path, rest: &[String]) -> Result<(), String> {
    let mut dry_flag = false;
    let mut force = false;
    let mut dirs = false;
    for a in rest {
        match a.as_str() {
            "-n" | "--dry-run" => dry_flag = true,
            "-f" | "--force" => force = true,
            "-d" => dirs = true,
            s => return Err(format!("unknown clean flag {s}")),
        }
    }
    let deleting = force && !dry_flag;
    let mode = if deleting { "-f" } else { "-n" };
    let mut args = vec!["clean".to_string(), mode.to_string()];
    if dirs {
        args.push("-d".into());
    }
    let out = git_out(uc, dir, &refs(&args))?;
    print!("{out}");
    if !deleting && !out.is_empty() {
        eprintln!("(dry-run — pass -f to delete)");
    }
    Ok(())
}

/// `bisect start|good [rev]|bad [rev]|reset` — wrap `git bisect` state.
pub(super) fn cmd_bisect(uc: &Uc, dir: &Path, rest: &[String]) -> Result<(), String> {
    match rest.first().map(String::as_str) {
        Some("start") | Some("good") | Some("bad") | Some("reset") => {
            let mut args = vec!["bisect".to_string()];
            args.extend(rest.iter().cloned());
            git_out(uc, dir, &refs(&args)).map(|_| ())
        }
        Some(other) => Err(format!("unknown bisect subcommand: {other}")),
        None => Err("usage: cli-git bisect start|good [rev]|bad [rev]|reset".into()),
    }
}

/// Heuristic: does `s` resolve as a git revision (or range)?
fn is_rev(uc: &Uc, dir: &Path, s: &str) -> bool {
    if s.contains("..") {
        return true;
    }
    let spec = format!("{s}^{{commit}}");
    uc.run_git(dir, &["rev-parse", "--verify", "--quiet", spec.as_str()])
        .is_ok()
}
