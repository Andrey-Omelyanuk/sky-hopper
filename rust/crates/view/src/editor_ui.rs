//! Mouse/keyboard front end for the shared level editor.
//!
//! The editable model lives in `sky_sim::editor`; this module only maps
//! macroquad input to its operations and draws the editor overlay.

use macroquad::prelude::*;
use sky_sim::level::Point;
use sky_sim::{LevelEditor, PaletteKind};

use crate::camera::Camera;
use crate::draw;

pub enum EditorCommand {
    None,
    Save,
    Play,
    Menu,
}

#[derive(Clone, Copy)]
enum Drag {
    Move {
        offset: Vec2,
    },
    Resize {
        start_size: Vec2,
        start_handle: Vec2,
    },
    Spawn,
}

pub struct EditorUi {
    pub editor: LevelEditor,
    pub status: String,
    pub palette_active: bool,
    drag: Option<Drag>,
}

const MIN_ZOOM: f32 = 0.05;
const MAX_ZOOM: f32 = 8.0;
const ZOOM_STEP: f32 = 1.2;

impl EditorUi {
    pub fn new(editor: LevelEditor) -> Self {
        Self {
            editor,
            status: String::from("LMB select/move · RMB delete · S save"),
            palette_active: false,
            drag: None,
        }
    }

    pub fn update(&mut self, camera: &mut Camera) -> EditorCommand {
        if is_key_pressed(KeyCode::Escape) {
            return EditorCommand::Menu;
        }
        let center = camera.viewport * 0.5;
        let (_, wheel_y) = mouse_wheel();
        if wheel_y.abs() > f32::EPSILON {
            let (mouse_x, mouse_y) = mouse_position();
            camera.zoom_at(
                vec2(mouse_x, mouse_y),
                ZOOM_STEP.powf(wheel_y),
                MIN_ZOOM,
                MAX_ZOOM,
            );
        }
        if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
            camera.zoom_at(center, ZOOM_STEP, MIN_ZOOM, MAX_ZOOM);
        }
        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
            camera.zoom_at(center, 1.0 / ZOOM_STEP, MIN_ZOOM, MAX_ZOOM);
        }

        if is_key_pressed(KeyCode::S) {
            return EditorCommand::Save;
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::P) {
            return EditorCommand::Play;
        }
        if (is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace))
            && self.editor.delete_selected()
        {
            self.status = String::from("Object deleted");
        }

        if is_key_pressed(KeyCode::Key1) {
            self.select_palette(PaletteKind::Platform);
        }
        if is_key_pressed(KeyCode::Key2) {
            self.select_palette(PaletteKind::Coin);
        }
        if is_key_pressed(KeyCode::Key3) {
            self.select_palette(PaletteKind::Spike);
        }
        if is_key_pressed(KeyCode::Key4) {
            self.select_palette(PaletteKind::Goal);
        }

        let (mouse_x, mouse_y) = mouse_position();
        let world = camera.screen_to_world(vec2(mouse_x, mouse_y));
        let point = Point::new(world.x, world.y);

        if is_mouse_button_pressed(MouseButton::Left) {
            self.begin_drag(point);
        }
        if self.drag.is_some() && is_mouse_button_down(MouseButton::Left) {
            self.drag_to(point);
        }
        if is_mouse_button_released(MouseButton::Left) {
            self.drag = None;
        }
        if is_mouse_button_pressed(MouseButton::Right) && self.editor.delete_selected() {
            self.status = String::from("Object deleted");
        }

        EditorCommand::None
    }

    fn select_palette(&mut self, kind: PaletteKind) {
        self.editor.palette = kind;
        self.palette_active = true;
        self.status = format!("Palette: {} - click empty space", kind.label());
    }

    fn begin_drag(&mut self, point: Point) {
        if self.editor.select_spawn(point) {
            self.drag = Some(Drag::Spawn);
            return;
        }

        if let Some(index) = self.editor.selected {
            if let Some(entity) = self.editor.level.entities.get(index) {
                if let Some(size) = entity.size() {
                    let center = entity.position();
                    let handle = vec2(center.x + size.x * 0.5, center.y + size.y * 0.5);
                    if vec2(point.x, point.y).distance(handle) <= 22.0 {
                        self.drag = Some(Drag::Resize {
                            start_size: vec2(size.x, size.y),
                            start_handle: handle,
                        });
                        return;
                    }
                }
            }
        }

        if let Some(index) = self.editor.select_at(point) {
            if self.editor.is_editable(index) {
                let pos = self.editor.level.entities[index].position();
                self.drag = Some(Drag::Move {
                    offset: vec2(pos.x - point.x, pos.y - point.y),
                });
            } else {
                self.drag = None;
                self.status = String::from("This object cannot be edited");
            }
            return;
        }

        if self.palette_active {
            let kind = self.editor.palette;
            let index = self.editor.add_at(kind, point);
            let pos = self.editor.level.entities[index].position();
            self.drag = Some(Drag::Move {
                offset: vec2(pos.x - point.x, pos.y - point.y),
            });
            self.status = format!("Added: {}", self.editor.palette.label());
            return;
        }

        self.editor.selected = None;
        self.editor.spawn_selected = false;
        self.drag = None;
    }

    fn drag_to(&mut self, point: Point) {
        match self.drag {
            Some(Drag::Spawn) => {
                self.editor.move_spawn(point);
            }
            Some(Drag::Move { offset }) => {
                self.editor
                    .move_selected(Point::new(point.x + offset.x, point.y + offset.y));
            }
            Some(Drag::Resize {
                start_size,
                start_handle,
            }) => {
                let delta = vec2(point.x, point.y) - start_handle;
                let size = start_size + delta * 2.0;
                self.editor
                    .resize_selected(Point::new(size.x.max(8.0), size.y.max(8.0)));
            }
            None => {}
        }
    }
}

pub fn draw(ui: &EditorUi, camera: &Camera) {
    draw::draw_editor_world(&ui.editor.level, camera);

    if let Some(index) = ui.editor.selected {
        if let Some(entity) = ui.editor.level.entities.get(index) {
            if let Some((min, max)) = entity.aabb() {
                let a = camera.world_to_screen(vec2(min.x, min.y));
                let b = camera.world_to_screen(vec2(max.x, max.y));
                let x = a.x.min(b.x) - 4.0;
                let y = a.y.min(b.y) - 4.0;
                let width = (b.x - a.x).abs() + 8.0;
                let height = (b.y - a.y).abs() + 8.0;
                draw_rectangle_lines(x, y, width, height, 3.0, Color::new(1.0, 0.85, 0.35, 1.0));

                if let Some(size) = entity.size() {
                    let center = entity.position();
                    let handle = camera
                        .world_to_screen(vec2(center.x + size.x * 0.5, center.y + size.y * 0.5));
                    draw_circle(handle.x, handle.y, 7.0, Color::new(1.0, 0.85, 0.35, 1.0));
                }
            }
        }
    }

    let scale = camera.ui_scale();
    let bar_height = 70.0 * scale;
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        bar_height,
        Color::new(0.035, 0.071, 0.114, 0.95),
    );
    draw_text(
        format!("EDITOR: {}", ui.editor.level.name),
        16.0 * scale,
        28.0 * scale,
        22.0 * scale,
        Color::new(1.0, 0.792, 0.6, 1.0),
    );

    let mut x = 16.0 * scale;
    for (index, kind) in PaletteKind::ALL.iter().enumerate() {
        let selected = ui.palette_active && *kind == ui.editor.palette;
        let color = if selected {
            Color::new(1.0, 0.85, 0.35, 1.0)
        } else {
            Color::new(0.741, 0.851, 0.949, 0.8)
        };
        let label = format!("{}. {}", index + 1, kind.label());
        draw_text(&label, x, 56.0 * scale, 18.0 * scale, color);
        x += 140.0 * scale;
    }

    draw_text(
        "S save · Enter play · Esc menu · 1-4 palette · wheel/+/- zoom",
        16.0 * scale,
        screen_height() - 40.0 * scale,
        17.0 * scale,
        Color::new(0.741, 0.851, 0.949, 0.85),
    );
    draw_text(
        &ui.status,
        16.0 * scale,
        screen_height() - 16.0 * scale,
        17.0 * scale,
        Color::new(0.85, 0.92, 1.0, 0.9),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use sky_sim::Point;
    use std::path::PathBuf;

    const LEVEL1: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../levels/level1.json");

    fn temp_copy(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "sky-hopper-editor-ui-{}-{name}.json",
            std::process::id()
        ));
        std::fs::copy(LEVEL1, &path).expect("copy level1");
        path
    }

    fn ui(name: &str) -> EditorUi {
        EditorUi::new(LevelEditor::load(temp_copy(name)).expect("load editor"))
    }

    fn entity_index(ui: &EditorUi, name: &str) -> usize {
        ui.editor
            .level
            .entities
            .iter()
            .position(|entity| entity.name() == name)
            .expect("entity by name")
    }

    #[test]
    fn palette_click_adds_an_object_at_the_click_point() {
        let mut ui = ui("palette");
        ui.select_palette(PaletteKind::Coin);
        assert!(ui.palette_active);
        assert_eq!(ui.editor.palette, PaletteKind::Coin);

        let before = ui.editor.level.entities.len();
        let click = Point::new(100.0, 120.0);
        ui.begin_drag(click);

        assert_eq!(ui.editor.level.entities.len(), before + 1);
        let selected = ui.editor.selected.expect("new object is selected");
        assert_eq!(ui.editor.level.entities[selected].kind(), "coin");
        assert_eq!(ui.editor.level.entities[selected].position(), click);
        assert!(ui.editor.dirty);
    }

    #[test]
    fn dragging_moves_the_selected_editable_object() {
        let mut ui = ui("move");
        let start = Point::new(380.0, 664.0);
        ui.begin_drag(start);
        let index = ui.editor.selected.expect("ground is selected");
        assert_eq!(ui.editor.level.entities[index].name(), "Ground1");

        ui.drag_to(Point::new(420.0, 664.0));
        assert_eq!(
            ui.editor.level.entities[index].position(),
            Point::new(420.0, 664.0)
        );
        assert!(ui.editor.dirty);
    }

    #[test]
    fn dragging_the_handle_resizes_the_selected_platform() {
        let mut ui = ui("resize");
        let start = Point::new(380.0, 664.0);
        ui.begin_drag(start);
        let index = ui.editor.selected.expect("ground is selected");
        let before = ui.editor.level.entities[index]
            .size()
            .expect("platform size");
        let pos = ui.editor.level.entities[index].position();
        let handle = Point::new(pos.x + before.x * 0.5, pos.y + before.y * 0.5);

        ui.begin_drag(handle);
        ui.drag_to(Point::new(handle.x + 20.0, handle.y + 10.0));

        let after = ui.editor.level.entities[index]
            .size()
            .expect("platform size");
        assert!((after.x - (before.x + 40.0)).abs() < 0.01);
        assert!((after.y - (before.y + 20.0)).abs() < 0.01);
    }

    #[test]
    fn preserved_house_cannot_be_moved_or_deleted() {
        let mut ui = ui("preserved");
        let index = entity_index(&ui, "House");
        let (min, max) = ui.editor.level.entities[index]
            .aabb()
            .expect("house bounds");
        let center = Point::new((min.x + max.x) * 0.5, (min.y + max.y) * 0.5);
        let before = ui.editor.level.entities[index].position();

        ui.begin_drag(center);
        assert!(ui.drag.is_none());
        assert_eq!(ui.status, "This object cannot be edited");

        ui.drag_to(Point::new(0.0, 0.0));
        assert_eq!(ui.editor.level.entities[index].position(), before);
        assert!(!ui.editor.delete_selected());
        assert_eq!(ui.editor.level.entities[index].position(), before);
    }

    #[test]
    fn dragging_near_the_spawn_moves_it() {
        let mut ui = ui("spawn");
        let start = ui.editor.level.player_spawn;
        ui.begin_drag(start);
        assert!(ui.editor.spawn_selected);

        ui.drag_to(Point::new(700.0, 520.0));
        assert_eq!(ui.editor.level.player_spawn, Point::new(700.0, 520.0));
        assert!(ui.editor.dirty);
    }
}
