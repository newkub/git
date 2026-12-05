//! Top-level key handling — global chords, then delegate to the git tab.

use crossterm::event::{KeyCode, KeyEvent};

use super::app::GitApp;

impl GitApp {
    /// Route one key event.
    pub(crate) fn handle_key(&mut self, key: KeyEvent) {
        if self.help_open {
            match key.code {
                KeyCode::Char('?') | KeyCode::Esc | KeyCode::Char('q') => {
                    self.help_open = false;
                }
                _ => {}
            }
            return;
        }
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('?') => self.help_open = true,
            KeyCode::Char('R') => self.refresh_git(),
            _ => self.git_key(key),
        }
    }
}
