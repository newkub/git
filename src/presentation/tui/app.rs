//! The `GitApp` — owns git UI state and drives the event loop.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ratatui_ui::toast::{Toast, ToastLevel};
use ratatui_ui::{Theme, ToastManager};

use crate::adapters::git::GitAdapter;
use crate::adapters::settings::Settings;
use crate::application::git::GitUseCase;
use crate::application::settings::SettingsUseCase;
use crate::domain::git::GitReport;
use crate::domain::models::{FileEntry, FileKind};
use crate::shared::kernel::Result;

pub use super::state::GitTab;

/// Concrete git use-case type used by the app.
pub type GitOps = GitUseCase<GitAdapter>;

/// Pending git background job (push/fetch/pull) result channel.
type JobRx = std::sync::mpsc::Receiver<(String, std::result::Result<(), String>)>;

/// The git dashboard application.
pub struct GitApp {
    /// Working directory the repo was opened at.
    pub(crate) cwd: PathBuf,
    pub(crate) input: String,
    pub(crate) should_quit: bool,
    pub(crate) help_open: bool,
    pub(crate) theme: Theme,
    pub(crate) toasts: Vec<(Toast<'static>, Instant)>,
    pub(crate) git: GitOps,
    pub(crate) settings: SettingsUseCase<Settings>,
    pub(crate) git_report: Option<GitReport>,
    pub(crate) git_dir: PathBuf,
    pub(crate) git_sel: usize,
    pub(crate) git_scroll: usize,
    pub(crate) git_tab: GitTab,
    pub(crate) git_branches: Vec<(String, bool)>,
    pub(crate) git_branch_sel: usize,
    pub(crate) git_branch_new: bool,
    /// Tag name input mode (`t` in branch tab).
    pub(crate) git_tag_new: bool,
    /// `git tag -l` output.
    pub(crate) git_tags: Vec<String>,
    pub(crate) git_log: Vec<String>,
    pub(crate) git_log_sel: usize,
    pub(crate) git_diff: String,
    pub(crate) git_diff_all: bool,
    /// Diff tab follows the status selection (`f` re-engages).
    pub(crate) git_diff_follow: bool,
    pub(crate) git_stash: Vec<String>,
    pub(crate) git_stash_sel: usize,
    pub(crate) git_stash_new: bool,
    /// Git panel focus: 0 = tabs, 1 = content, 2 = info.
    pub(crate) git_focus: usize,
    /// Last git status error (shown in the status pane).
    pub(crate) git_error: String,
    /// Pending git background job result channel.
    pub(crate) git_job_rx: Option<JobRx>,
    /// Mouse hit zones registered during the last render.
    pub(crate) mouse_zones: Vec<super::state::MouseZone>,
}

impl GitApp {
    /// Create the app rooted at `cwd`, settings from `data_dir`.
    pub fn new(cwd: impl AsRef<Path>, data_dir: &Path) -> Result<Self> {
        let cwd = cwd
            .as_ref()
            .canonicalize()
            .unwrap_or_else(|_| cwd.as_ref().to_path_buf());
        Ok(Self {
            cwd,
            input: String::new(),
            should_quit: false,
            help_open: false,
            theme: super::theme::github_dark_dimmed(),
            toasts: vec![],
            git: GitOps::new(GitAdapter::new()),
            settings: SettingsUseCase::new(Settings::load(data_dir)),
            git_report: None,
            git_dir: PathBuf::new(),
            git_sel: 0,
            git_scroll: 0,
            git_tab: GitTab::Status,
            git_branches: vec![],
            git_branch_sel: 0,
            git_branch_new: false,
            git_tag_new: false,
            git_tags: vec![],
            git_log: vec![],
            git_log_sel: 0,
            git_diff: String::new(),
            git_diff_all: false,
            git_diff_follow: false,
            git_stash: vec![],
            git_stash_sel: 0,
            git_stash_new: false,
            git_focus: 1,
            git_error: String::new(),
            git_job_rx: None,
            mouse_zones: vec![],
        })
    }

    /// Working directory.
    #[must_use]
    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    /// Push a toast that expires after a few seconds.
    pub(crate) fn toast(&mut self, message: impl Into<String>, level: ToastLevel) {
        let msg = message.into();
        self.toasts
            .push((Toast::new(msg, level, &self.theme), Instant::now()));
        if self.toasts.len() > 5 {
            self.toasts.remove(0);
        }
    }

    /// Per-tick housekeeping: drain the git job channel, expire toasts.
    pub(crate) fn tick(&mut self) {
        if let Some(rx) = &self.git_job_rx {
            if let Ok((label, res)) = rx.try_recv() {
                match res {
                    Ok(()) => {
                        self.toast(format!("{label} done"), ToastLevel::Success);
                        self.refresh_git();
                    }
                    Err(e) => {
                        self.toast(format!("{label}: {e}"), ToastLevel::Error);
                    }
                }
                self.git_job_rx = None;
            }
        }
        let now = Instant::now();
        self.toasts
            .retain(|(_, at)| now.duration_since(*at) < Duration::from_secs(4));
    }

    /// File the diff-follow mode points at — the selected status entry.
    pub(crate) fn preview_target(&self) -> Option<FileEntry> {
        let report = self.git_report.as_ref()?;
        let entry = report.entries.get(self.git_sel)?;
        Some(FileEntry {
            name: entry.path.clone(),
            path: self.git_dir.join(&entry.path),
            kind: FileKind::File,
            size: 0,
            modified: None,
            is_hidden: false,
        })
    }

    /// Active toast manager for rendering.
    pub(crate) fn toast_manager(&self) -> ToastManager<'static> {
        let active: Vec<Toast<'static>> = self.toasts.iter().map(|(t, _)| t.clone()).collect();
        ToastManager::new(&self.theme).toasts(active)
    }
}
