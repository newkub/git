//! Mouse zone registration for the git layout. Click handling is
//! deferred — zones are recorded for future mouse support.

use ratatui::layout::Rect;

use super::state::{MouseZone, ZoneKind};

/// Register click/scroll zones for a view's panels — called from render.
impl super::app::GitApp {
    /// Three-panel layout — `mid_item` true makes the middle an Item zone.
    pub(crate) fn zones3(&mut self, a: Rect, b: Rect, c: Rect, mid_item: bool) {
        self.push_item(a, 0);
        if mid_item {
            self.push_item(b, 1);
        } else {
            self.mouse_zones.push(MouseZone {
                area: b,
                kind: ZoneKind::Panel(1),
            });
        }
        self.push_item(c, 2);
    }

    fn push_item(&mut self, area: Rect, panel: u8) {
        let content = Rect::new(
            area.x,
            area.y + 1,
            area.width,
            area.height.saturating_sub(2),
        );
        self.mouse_zones.push(MouseZone {
            area,
            kind: ZoneKind::Item { panel, content },
        });
    }
}
