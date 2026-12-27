use std::{thread, time::Duration};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::{
    services::island_window::{self, AreaRect, AreaState, IslandRect},
    ISLAND_WINDOW_LABEL,
};

pub const CURSOR_MOVED_EVENT: &str  = "cursor-moved";
pub const ISLAND_ZONE_EVENT: &str   = "island-zone-changed";

const POLL_INTERVAL: Duration = Duration::from_millis(33);
// Only hidden at rest, where the zone is a strip 2 px deep: pushing the cursor against the edge is enough.
// What is seen reacts exactly where it is seen.
const HIDDEN_MARGIN: f64      = 8.0;

#[derive(Clone, Copy, PartialEq, Serialize)]
pub struct CursorPosition {
    pub x: i32,
    pub y: i32,
}

pub fn read(app: &AppHandle) -> Option<CursorPosition> {
    let position = app.cursor_position().ok()?;

    Some(CursorPosition {
        x: position.x.round() as i32,
        y: position.y.round() as i32,
    })
}

pub fn spawn(app: AppHandle) {
    thread::spawn(move || {
        let mut last: Option<CursorPosition> = None;
        let mut was_inside                   = false;

        loop {
            let current = read(&app);

            if current.is_some() && current != last {
                last = current;
                let _ = app.emit(CURSOR_MOVED_EVENT, current);
            }

            let inside = match (current, app.get_webview_window(ISLAND_WINDOW_LABEL)) {
                (Some(cursor), Some(window)) => zone_contains(&window, cursor),
                _                            => false,
            };

            if inside != was_inside {
                was_inside = inside;
                let _ = app.emit(ISLAND_ZONE_EVENT, inside);
            }

            thread::sleep(POLL_INTERVAL);
        }
    });
}

pub struct ZoneParams {
    // The window's top-left corner on the desktop and its scale.
    pub window : (i32, i32),
    pub scale  : f64,
    // The island's area in physical pixels of the window (a thin strip at the edge when hidden).
    pub area   : AreaRect,
    // CSS pixels around it that count too, sideways and in height (see margin_of).
    pub margin : (f64, f64),
    pub cursor : CursorPosition,
}

// Only into the screen, not along the edge: past the ends of the strip there is no pill to come out.
pub fn margin_of(area: &AreaState) -> (f64, f64) {
    if area.shape.clickable {
        return (0.0, 0.0);
    }
    let IslandRect { width, height, .. } = area.zone;
    (if width > height { 0.0 } else { HIDDEN_MARGIN }, if height > width { 0.0 } else { HIDDEN_MARGIN })
}

// The cursor is over the island's zone.
pub fn zone_hit(params: ZoneParams) -> bool {
    let across = (params.margin.0 * params.scale).round() as i32;
    let deep   = (params.margin.1 * params.scale).round() as i32;
    let left   = params.window.0 + params.area.left - across;
    let top    = params.window.1 + params.area.top - deep;
    let right  = params.window.0 + params.area.right + across;
    let bottom = params.window.1 + params.area.bottom + deep;
    let cursor = params.cursor;

    cursor.x >= left && cursor.x <= right && cursor.y >= top && cursor.y <= bottom
}

// The zone always matches what the island is now (the pill, the open panel, or hidden at rest the strip
// where the pill would be), and while it opens or closes, what it is going to be.
fn zone_contains(window: &WebviewWindow, cursor: CursorPosition) -> bool {
    if !window.is_visible().unwrap_or(false) {
        return false;
    }

    let (Ok(position), Ok(scale), Some(area)) = (window.outer_position(), window.scale_factor(), island_window::stored_state(window)) else {
        return false;
    };

    zone_hit(ZoneParams { window: (position.x, position.y), scale, area: island_window::area_rect(area.zone, scale), margin: margin_of(&area), cursor })
}

#[cfg(test)]
mod tests {
    use super::*;

    // A window on top in the middle of a 1920 x 1080 screen, its strip 184 px along and 2 deep.
    fn on_strip(x: i32, y: i32, scale: f64) -> bool {
        let strip = island_window::area_rect(IslandRect { x: 508.0, y: 0.0, width: 184.0, height: 2.0 }, scale);
        zone_hit(ZoneParams { window: (360, 0), scale, area: strip, margin: (0.0, HIDDEN_MARGIN), cursor: CursorPosition { x, y } })
    }

    #[test]
    fn pushing_the_cursor_against_the_edge_where_the_pill_would_be_reveals_it() {
        assert!(on_strip(960, 0, 1.0));
        assert!(on_strip(960, 9, 1.0));
    }

    #[test]
    fn a_bit_further_in_or_beside_it_does_not() {
        assert!(!on_strip(960, 12, 1.0));
        assert!(!on_strip(500, 0, 1.0));
        assert!(!on_strip(1300, 0, 1.0));
    }

    #[test]
    fn while_it_closes_only_the_spot_of_the_pill_counts_and_with_no_margin() {
        // The region is still the whole panel; the zone is already the pill.
        let panel   = IslandRect { x: 62.0, y: 0.0, width: 1076.0, height: 640.0 };
        let pill    = IslandRect { x: 513.0, y: 0.0, width: 174.0, height: 38.0 };
        let closing = AreaState { rect: panel, shape: island_window::PLAIN_AREA, zone: pill };
        let on      = |x: i32, y: i32| {
            zone_hit(ZoneParams { window: (360, 0), scale: 1.0, area: island_window::area_rect(closing.zone, 1.0), margin: margin_of(&closing), cursor: CursorPosition { x, y } })
        };

        assert!(on(960, 0));
        assert!(on(960, 38));
        assert!(!on(960, 40));
        assert!(!on(960, 300));
        assert!(!on(700, 10));
    }

    #[test]
    fn the_margin_of_a_hidden_island_goes_only_into_the_screen() {
        let margin = |width: f64, height: f64, clickable: bool| {
            let zone  = IslandRect { x: 0.0, y: 0.0, width, height };
            let shape = island_window::AreaShape { clickable, round: false };
            margin_of(&AreaState { rect: zone, shape, zone })
        };

        assert_eq!(margin(174.0, 2.0, false), (0.0, HIDDEN_MARGIN));
        assert_eq!(margin(2.0, 136.0, false), (HIDDEN_MARGIN, 0.0));
        assert_eq!(margin(24.0, 24.0, false), (HIDDEN_MARGIN, HIDDEN_MARGIN));
        assert_eq!(margin(174.0, 38.0, true), (0.0, 0.0));
    }

    #[test]
    fn the_margin_grows_with_the_scale() {
        // The same strip at the window's corner, at 100 % and at 150 %.
        let hit = |y: i32, scale: f64| {
            let strip = island_window::area_rect(IslandRect { x: 0.0, y: 0.0, width: 184.0, height: 2.0 }, scale);
            zone_hit(ZoneParams { window: (0, 0), scale, area: strip, margin: (0.0, HIDDEN_MARGIN), cursor: CursorPosition { x: 90, y } })
        };

        assert!(!hit(12, 1.0));
        assert!(hit(12, 1.5));
    }
}
