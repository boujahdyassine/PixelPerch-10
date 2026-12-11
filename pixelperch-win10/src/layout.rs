//! Pure island and glass-dock geometry (DPI-independent DIPs to physical pixels).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RectI {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl RectI {
    pub fn width(self) -> i32 {
        self.right - self.left
    }
    pub fn height(self) -> i32 {
        self.bottom - self.top
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IslandState {
    Slim,
    Collapsed,
    Expanded,
}

pub fn island_size_dip(state: IslandState) -> (f32, f32) {
    match state {
        IslandState::Slim => (124.0, 6.0),
        IslandState::Collapsed => (176.0, 32.0),
        IslandState::Expanded => (540.0, 224.0),
    }
}

pub fn island_rect(screen_w: i32, screen_top: i32, scale: f32, state: IslandState, floating: bool) -> RectI {
    let (w_dip, h_dip) = island_size_dip(state);
    let w = (w_dip * scale).round() as i32;
    let h = (h_dip * scale).round() as i32;
    let left = (screen_w - w) / 2;
    let top = match (state, floating) {
        (IslandState::Slim, _) => screen_top,
        (_, true) => screen_top + (8.0 * scale).round() as i32,
        (_, false) => screen_top,
    };
    RectI { left, top, right: left + w, bottom: top + h }
}

pub fn dock_rect(screen_w: i32, screen_h: i32, scale: f32, item_count: usize) -> RectI {
    let w_dip = (item_count.max(4) as f32 * 48.0 + 24.0).min(screen_w as f32 / scale - 32.0);
    let h_dip = 54.0;
    let w = (w_dip * scale).round() as i32;
    let h = (h_dip * scale).round() as i32;
    let left = (screen_w - w) / 2;
    let bottom = screen_h - (10.0 * scale).round() as i32;
    RectI { left, top: bottom - h, right: left + w, bottom }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_centers_horizontally_across_dpi_scales() {
        let r = island_rect(1920, 0, 1.25, IslandState::Collapsed, true);
        assert_eq!(r.width(), 220);
        assert_eq!(r.height(), 40);
        assert_eq!(r.top, 10);
        assert_eq!(r.left, (1920 - 220) / 2);
    }

    #[test]
    fn dock_centers_at_bottom_edge() {
        let d = dock_rect(2560, 1440, 1.0, 6);
        assert_eq!(d.height(), 54);
        assert_eq!(d.bottom, 1430);
        assert_eq!(d.left, (2560 - d.width()) / 2);
    }
}
