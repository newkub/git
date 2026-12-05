//! Port traits — the boundary between application logic and adapters.

use std::path::{Path, PathBuf};

use crate::domain::git::{BlameLine, GitReport};
use crate::shared::kernel::Result;

/// Git repository operations for the Git dashboard.
pub trait GitOps: Send + Sync {
    /// Absolute root of the repo containing `dir`, if any.
    fn repo_root(&self, dir: &Path) -> Option<PathBuf>;

    /// Branch + status snapshot for the repo containing `dir`.
    fn status(&self, dir: &Path) -> Result<GitReport>;

    /// Stage (`staged = true`) or unstage `path` (repo-relative).
    fn set_staged(&self, dir: &Path, path: &str, staged: bool) -> Result<()>;

    /// List tags (`git tag -l`).
    fn tags(&self, dir: &Path) -> Result<Vec<String>>;
    /// Create an annotated-lightweight tag at HEAD.
    fn tag_create(&self, dir: &Path, name: &str) -> Result<()>;

    /// Rebase current branch onto `target` (`git rebase <target>`).
    fn rebase(&self, dir: &Path, target: &str) -> Result<()>;

    /// Cherry-pick a commit (`git cherry-pick <rev>`).
    fn cherry_pick(&self, dir: &Path, rev: &str) -> Result<()>;

    /// Revert a commit by its hash (`git revert --no-edit <rev>`).
    fn revert(&self, dir: &Path, rev: &str) -> Result<()>;

    /// Amend the last commit keeping its message.
    fn commit_amend(&self, dir: &Path) -> Result<()>;

    /// Stage every change (`git add -A`).
    fn stage_all(&self, dir: &Path) -> Result<()>;

    /// Commit staged changes with `message`.
    fn commit(&self, dir: &Path, message: &str) -> Result<()>;

    /// Fetch all remotes (`git fetch --all --prune`).
    fn fetch(&self, dir: &Path) -> Result<()>;

    /// Pull fast-forward only (`git pull --ff-only`).
    fn pull(&self, dir: &Path) -> Result<()>;

    fn push(&self, dir: &Path) -> Result<()>;

    /// Local branches as `(name, is_head)`.
    fn branches(&self, dir: &Path) -> Result<Vec<(String, bool)>>;

    /// Switch to branch `name`.
    fn checkout(&self, dir: &Path, name: &str) -> Result<()>;

    /// Create and switch to a new branch.
    fn create_branch(&self, dir: &Path, name: &str) -> Result<()>;

    /// Recent commits as display lines (`hash subject (age)`).
    fn log(&self, dir: &Path, count: usize) -> Result<Vec<String>>;

    /// `git diff` output — `path` scopes to one file, `None` = all.
    fn diff(&self, dir: &Path, path: Option<&str>) -> Result<String>;

    /// Top contributors for `path` (`count name` lines via shortlog).
    fn contributors(&self, dir: &Path, path: &str, count: usize) -> Result<Vec<String>>;

    /// Last commits touching `path` (`hash subject (age)` lines).
    fn file_history(&self, dir: &Path, path: &str, count: usize) -> Result<Vec<String>>;

    /// Per-line blame: `author │ content` for the first ~300 lines.
    fn blame(&self, dir: &Path, path: &str) -> Result<Vec<String>>;

    /// Per-line blame entries (`git blame --porcelain`, parsed).
    fn blame_lines(&self, dir: &Path, path: &str) -> Result<Vec<BlameLine>>;

    /// Raw `git` invocation returning stdout — for arg-shaped commands
    /// (tag/remote/bisect/clean/show/diff variants) that don't warrant a
    /// dedicated port method.
    fn run_git(&self, dir: &Path, args: &[&str]) -> Result<String>;

    /// Discard worktree changes for `path` (`git restore`).
    fn restore(&self, dir: &Path, path: &str) -> Result<()>;

    /// Stash list entries.
    fn stash_list(&self, dir: &Path) -> Result<Vec<String>>;

    /// `git stash push -m msg`.
    fn stash_push(&self, dir: &Path, msg: &str) -> Result<()>;

    /// `git stash pop`.
    fn stash_pop(&self, dir: &Path) -> Result<()>;

    /// `git stash drop` latest stash.
    fn stash_drop(&self, dir: &Path) -> Result<()>;
}

/// Settings backend port.
pub trait SettingsOps {
    /// All `(key, label, current)` rows.
    fn rows(&self) -> Vec<(String, String, String)>;
    /// Current value.
    fn get(&self, key: &str, default: &str) -> String;
    /// Persist a value.
    fn set(&mut self, key: &str, value: &str);
}
