//! World/screen transform and the platformer camera clamp.
//!
//! The numbers start from `scenes/player.tscn`: `Camera2D` zoom 1.1, offset
//! `(0, -50)`, and limits `left=0, top=-300, right=3800`. The Rust camera
//! reaches lower than Godot's current scene so the underground cave is visible.

use macroquad::prelude::{vec2, Vec2};

/// Design resolution shared with Godot's `project.godot`.
pub const DESIGN_WIDTH: f32 = 1280.0;
pub const DESIGN_HEIGHT: f32 = 720.0;

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub min: Vec2,
    pub max: Vec2,
}

impl Limits {
    pub const GODOT_LEVEL1: Self = Self {
        min: Vec2::new(0.0, -300.0),
        max: Vec2::new(3800.0, 1000.0),
    };
}

#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub center: Vec2,
    pub zoom: f32,
    pub viewport: Vec2,
    pub limits: Limits,
    pub offset: Vec2,
}

impl Camera {
    pub fn new(zoom: f32, viewport: Vec2, limits: Limits) -> Self {
        let mut camera = Self {
            center: Vec2::ZERO,
            zoom,
            viewport,
            limits,
            offset: vec2(0.0, -50.0),
        };
        camera.snap_to(Vec2::ZERO);
        camera
    }

    /// Follow the player immediately. Interactive mode adds smoothing on top;
    /// screenshots call this directly so the frame is deterministic.
    pub fn snap_to(&mut self, player: Vec2) {
        self.center = self.clamped_center(player + self.offset);
    }

    /// Exponential smoothing with a frame-rate independent factor.
    pub fn follow(&mut self, player: Vec2, dt: f32, speed: f32) {
        let target = self.clamped_center(player + self.offset);
        let k = 1.0 - (-speed * dt).exp();
        self.center += (target - self.center) * k;
    }

    pub fn clamped_center(&self, desired: Vec2) -> Vec2 {
        let half_view = self.viewport * 0.5 / self.zoom;
        vec2(
            clamp_axis(desired.x, self.limits.min.x, self.limits.max.x, half_view.x),
            clamp_axis(desired.y, self.limits.min.y, self.limits.max.y, half_view.y),
        )
    }

    pub fn world_to_screen(&self, world: Vec2) -> Vec2 {
        (world - self.center) * self.zoom + self.viewport * 0.5
    }

    pub fn screen_to_world(&self, screen: Vec2) -> Vec2 {
        (screen - self.viewport * 0.5) / self.zoom + self.center
    }

    /// Zoom while keeping the world point under `screen` fixed, then re-clamp
    /// the center to the level limits.
    pub fn zoom_at(&mut self, screen: Vec2, factor: f32, min_zoom: f32, max_zoom: f32) {
        let anchor = self.screen_to_world(screen);
        self.zoom = (self.zoom * factor).clamp(min_zoom, max_zoom);
        let moved = self.screen_to_world(screen);
        self.center += anchor - moved;
        self.center = self.clamped_center(self.center);
    }

    /// World-space rectangle currently visible through the camera.
    pub fn visible_world(&self) -> (Vec2, Vec2) {
        let half = self.viewport * 0.5 / self.zoom;
        (self.center - half, self.center + half)
    }

    /// Logical-to-design scale. Macroquad reports logical pixels, which may be
    /// smaller than the framebuffer on HiDPI displays; UI sizes and
    /// screen-space decoration use this factor to stay at the Godot scale.
    pub fn ui_scale(&self) -> f32 {
        (self.viewport.x / DESIGN_WIDTH)
            .min(self.viewport.y / DESIGN_HEIGHT)
            .max(0.01)
    }
}

fn clamp_axis(value: f32, min: f32, max: f32, half_view: f32) -> f32 {
    if min + half_view >= max - half_view {
        (min + max) * 0.5
    } else {
        value.clamp(min + half_view, max - half_view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: Vec2 = Vec2::new(1280.0, 720.0);

    fn camera() -> Camera {
        Camera::new(1.1, VIEWPORT, Limits::GODOT_LEVEL1)
    }

    #[test]
    fn clamps_to_level_limits_on_each_side() {
        let mut camera = camera();

        camera.snap_to(vec2(-5000.0, -5000.0));
        let (min, max) = camera.visible_world();
        assert!((min.x - 0.0).abs() < 0.01, "min={min:?}");
        assert!((min.y - (-300.0)).abs() < 0.01, "min={min:?}");
        assert!(max.x <= 3800.0, "max={max:?}");
        assert!(max.y <= 1000.0, "max={max:?}");

        camera.snap_to(vec2(5000.0, 5000.0));
        let (min, max) = camera.visible_world();
        assert!((max.x - 3800.0).abs() < 0.01, "max={max:?}");
        assert!((max.y - 1000.0).abs() < 0.01, "max={max:?}");
        assert!(min.x >= 0.0, "min={min:?}");
        assert!(min.y >= -300.0, "min={min:?}");
    }

    #[test]
    fn applies_camera_offset_before_clamping() {
        let mut camera = camera();
        camera.snap_to(vec2(1000.0, 300.0));
        assert!((camera.center.x - 1000.0).abs() < 0.01);
        assert!((camera.center.y - (300.0 - 50.0)).abs() < 0.01);
    }

    #[test]
    fn design_scale_follows_the_logical_viewport() {
        let camera = camera();
        assert!((camera.ui_scale() - 1.0).abs() < 0.001);

        let half = Camera::new(0.55, vec2(640.0, 360.0), Limits::GODOT_LEVEL1);
        assert!((half.ui_scale() - 0.5).abs() < 0.001);
    }

    #[test]
    fn world_screen_round_trip() {
        let mut camera = camera();
        camera.snap_to(vec2(1200.0, 600.0));
        let world = vec2(1234.5, 567.25);
        let round_trip = camera.screen_to_world(camera.world_to_screen(world));
        assert!((round_trip - world).length() < 0.001);
    }

    #[test]
    fn zoom_keeps_the_anchor_under_the_cursor() {
        let mut camera = camera();
        camera.snap_to(vec2(1200.0, 550.0));
        let cursor = vec2(900.0, 180.0);
        let before = camera.screen_to_world(cursor);

        camera.zoom_at(cursor, 1.8, 0.05, 8.0);
        let after = camera.screen_to_world(cursor);

        assert!((after - before).length() < 0.01, "{before:?} -> {after:?}");
        assert!((camera.zoom - 1.98).abs() < 0.001);
    }

    #[test]
    fn handles_viewports_larger_than_limits() {
        let mut camera = Camera::new(
            0.1,
            VIEWPORT,
            Limits {
                min: vec2(0.0, 0.0),
                max: vec2(100.0, 100.0),
            },
        );
        camera.snap_to(vec2(1000.0, 1000.0));
        assert!(camera.center.x.is_finite());
        assert!((camera.center.x - 50.0).abs() < 0.001);
        assert!((camera.center.y - 50.0).abs() < 0.001);
    }
}
