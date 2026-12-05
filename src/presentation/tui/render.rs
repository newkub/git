//! Frame rendering — git dashboard + footer hints + toasts + help overlay.

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Clear, Paragraph, Widget};
use ratatui::Frame;

use super::app::GitApp;

const FOOTER: &str =
    " ?:help · q:quit · Tab/1-6:sub-tab · j/k:move · Space:stage · c:commit · p:push · R:refresh";

impl GitApp {
    /// Draw the whole frame.
    pub(crate) fn render(&mut self, frame: &mut Frame<'_>) {
        self.mouse_zones.clear();
        let area = frame.area();
        let v = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(1)])
            .split(area);
        self.render_git(v[0], frame);
        Paragraph::new(Line::styled(FOOTER, Style::new().fg(self.theme.muted)))
            .render(v[1], frame.buffer_mut());
        self.render_toasts(frame);
        if self.help_open {
            self.render_help(frame);
        }
    }

    fn render_toasts(&self, frame: &mut Frame<'_>) {
        let mgr = self.toast_manager();
        mgr.render(frame.area(), frame.buffer_mut());
    }

    fn render_help(&self, frame: &mut Frame<'_>) {
        let area = centered(frame.area(), 64, 18);
        Clear.render(area, frame.buffer_mut());
        let block = ratatui::widgets::Block::bordered()
            .title(" cli-git help ")
            .border_style(Style::new().fg(self.theme.border));
        let inner = block.inner(area);
        block.render(area, frame.buffer_mut());
        let lines = vec![
            Line::from("Sub-tabs: 1 status · 2 commit · 3 branch · 4 log · 5 diff · 6 stash"),
            Line::from("Status : Space stage/unstage · s stash · d drop · x restore · f fetch"),
            Line::from("        p push · P pull · a stage-all"),
            Line::from("Commit : type message · Enter commit · A amend · Esc back"),
            Line::from("Branch : j/k select · Enter checkout · n new · t tag · D delete"),
            Line::from("        r rebase onto selected"),
            Line::from("Log    : j/k select · c cherry-pick · v revert"),
            Line::from("Diff   : j/k select · a all-diff · f follow status selection"),
            Line::from("Stash  : s push · p pop · d drop"),
            Line::from("Global : Tab/Shift-Tab cycle sub-tab · ←/→ panel focus · R refresh"),
            Line::from("        q quit · ? help"),
        ];
        Paragraph::new(lines).render(inner, frame.buffer_mut());
    }
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect::new(
        area.x + area.width.saturating_sub(w) / 2,
        area.y + area.height.saturating_sub(h) / 2,
        w,
        h,
    )
}
