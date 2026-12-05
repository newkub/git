//! App state enums — git sub-tabs and mouse zones.

use ratatui::layout::Rect;

/// Git sub-views (gitui-style).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitTab {
    /// Working-tree status + stage/commit/push.
    Status,
    /// Commit form (message + staged summary).
    Commit,
    /// Branch list — checkout / create.
    Branch,
    /// Recent commit log.
    Log,
    /// Diff view — selected file or all changes.
    Diff,
    /// Stash list — push/pop/drop.
    Stash,
}

impl GitTab {
    /// All sub-tabs in order.
    pub const ALL: [GitTab; 6] = [
        GitTab::Status,
        GitTab::Commit,
        GitTab::Branch,
        GitTab::Log,
        GitTab::Diff,
        GitTab::Stash,
    ];
}

/// A clickable/scrollable region registered during render.
#[derive(Debug, Clone)]
pub struct MouseZone {
    /// Screen rect that activates this zone.
    pub area: Rect,
    /// What the zone does.
    pub kind: ZoneKind,
}

/// Zone behaviour — panel ids are local to the git layout.
#[derive(Debug, Clone, Copy)]
pub enum ZoneKind {
    /// Focus-only panel — click moves panel focus.
    Panel(u8),
    /// Scrollable content — wheel scrolls this panel's offset.
    Scroll(u8),
    /// Selectable list — click picks the row under the cursor.
    /// `content` is the inner rect whose first row maps to index 0.
    Item { panel: u8, content: Rect },
}
