//! Editor model for the shared level JSON.
//!
//! This module deliberately has no rendering or input code: the macroquad
//! front end maps mouse/keyboard events onto these operations, while the same
//! behavior stays testable headless.

use std::path::{Path, PathBuf};

use crate::level::{Entity, Level, Point, Result};

pub const PICK_RADIUS: f32 = 6.0;
pub const SPAWN_RADIUS: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteKind {
    Platform,
    Coin,
    Spike,
    Goal,
}

impl PaletteKind {
    pub const ALL: [PaletteKind; 4] = [
        PaletteKind::Platform,
        PaletteKind::Coin,
        PaletteKind::Spike,
        PaletteKind::Goal,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PaletteKind::Platform => "Platform",
            PaletteKind::Coin => "Coin",
            PaletteKind::Spike => "Spikes",
            PaletteKind::Goal => "Goal",
        }
    }
}

/// Mutable editor state for one level file.
#[derive(Debug, Clone)]
pub struct LevelEditor {
    pub level: Level,
    pub path: PathBuf,
    pub selected: Option<usize>,
    pub spawn_selected: bool,
    pub palette: PaletteKind,
    pub dirty: bool,
}

impl LevelEditor {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let level = Level::from_path(&path)?;
        level.validate()?;
        Ok(Self {
            level,
            path,
            selected: None,
            spawn_selected: false,
            palette: PaletteKind::Platform,
            dirty: false,
        })
    }

    pub fn entities(&self) -> &[Entity] {
        &self.level.entities
    }

    pub fn selected_entity(&self) -> Option<&Entity> {
        self.selected
            .and_then(|index| self.level.entities.get(index))
    }

    pub fn is_editable(&self, index: usize) -> bool {
        self.level
            .entities
            .get(index)
            .map(Entity::editable)
            .unwrap_or(false)
    }

    /// Pick the topmost entity under the cursor and select it.
    pub fn select_at(&mut self, world: Point) -> Option<usize> {
        for (index, entity) in self.level.entities.iter().enumerate().rev() {
            let Some((min, max)) = entity.aabb() else {
                continue;
            };
            if world.x >= min.x - PICK_RADIUS
                && world.x <= max.x + PICK_RADIUS
                && world.y >= min.y - PICK_RADIUS
                && world.y <= max.y + PICK_RADIUS
            {
                self.selected = Some(index);
                self.spawn_selected = false;
                return Some(index);
            }
        }
        self.selected = None;
        self.spawn_selected = false;
        None
    }

    /// Select the player spawn when the click is close enough.
    pub fn select_spawn(&mut self, world: Point) -> bool {
        if distance(self.level.player_spawn, world) <= SPAWN_RADIUS {
            self.spawn_selected = true;
            self.selected = None;
            true
        } else {
            false
        }
    }

    pub fn move_selected(&mut self, world: Point) -> bool {
        let Some(index) = self.selected else {
            return false;
        };
        if !self.is_editable(index) {
            return false;
        }
        self.level.entities[index].set_position(world);
        self.dirty = true;
        true
    }

    pub fn resize_selected(&mut self, size: Point) -> bool {
        let Some(index) = self.selected else {
            return false;
        };
        if !self.is_editable(index) || self.level.entities[index].size().is_none() {
            return false;
        }
        self.level.entities[index].set_size(size);
        self.dirty = true;
        true
    }

    pub fn delete_selected(&mut self) -> bool {
        let Some(index) = self.selected else {
            return false;
        };
        if !self.is_editable(index) {
            return false;
        }
        self.level.entities.remove(index);
        self.selected = None;
        self.dirty = true;
        true
    }

    /// Add a palette object at the click point and select it.
    pub fn add_at(&mut self, kind: PaletteKind, world: Point) -> usize {
        let entity = match kind {
            PaletteKind::Platform => Entity::Platform {
                name: self.unique_name("Platform"),
                pos: world,
                size: Point::new(160.0, 24.0),
                casts_shadow: true,
            },
            PaletteKind::Coin => Entity::Coin {
                name: self.unique_name("Coin"),
                pos: world,
            },
            PaletteKind::Spike => Entity::Spike {
                name: self.unique_name("Spike"),
                pos: world,
            },
            PaletteKind::Goal => Entity::Goal {
                name: self.unique_name("Goal"),
                pos: world,
            },
        };

        self.level.entities.push(entity);
        let index = self.level.entities.len() - 1;
        self.selected = Some(index);
        self.spawn_selected = false;
        self.dirty = true;
        index
    }

    pub fn move_spawn(&mut self, world: Point) {
        self.level.player_spawn = world;
        self.dirty = true;
    }

    /// Save into the shared JSON file.
    pub fn save(&mut self) -> Result<()> {
        self.level.save_to_path(&self.path)?;
        self.dirty = false;
        Ok(())
    }

    pub fn save_as(&mut self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref().to_path_buf();
        self.level.save_to_path(&path)?;
        self.path = path;
        self.dirty = false;
        Ok(())
    }

    fn unique_name(&self, prefix: &str) -> String {
        let mut number = 1;
        loop {
            let candidate = format!("{prefix}{number}");
            if !self
                .level
                .entities
                .iter()
                .any(|entity| entity.name() == candidate)
            {
                return candidate;
            }
            number += 1;
        }
    }
}

fn distance(a: Point, b: Point) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx + dy * dy).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL1: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../levels/level1.json");

    fn temp_copy(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "sky-hopper-editor-{}-{name}.json",
            std::process::id()
        ));
        std::fs::copy(LEVEL1, &path).expect("copy level1");
        path
    }

    fn editor(name: &str) -> LevelEditor {
        LevelEditor::load(temp_copy(name)).expect("load editor")
    }

    fn entity_named<'a>(editor: &'a LevelEditor, name: &str) -> &'a Entity {
        editor
            .level
            .entities
            .iter()
            .find(|entity| entity.name() == name)
            .expect("entity by name")
    }

    #[test]
    fn editor_moves_resizes_and_deletes_editable_objects() {
        let mut editor = editor("move");
        let start = Point::new(380.0, 664.0);
        let index = editor.select_at(start).expect("ground selected");
        assert_eq!(editor.level.entities[index].name(), "Ground1");

        assert!(editor.move_selected(Point::new(420.0, 664.0)));
        assert_eq!(editor.level.entities[index].position().x, 420.0);

        let old_size = editor.level.entities[index].size().unwrap();
        assert!(editor.resize_selected(Point::new(old_size.x + 40.0, old_size.y)));
        assert!(editor.level.entities[index].size().unwrap().x > old_size.x);

        let before = editor.level.entities.len();
        assert!(editor.delete_selected());
        assert_eq!(editor.level.entities.len(), before - 1);
    }

    #[test]
    fn editor_does_not_edit_houses_caves_or_drips() {
        let mut editor = editor("preserved");
        let house = editor
            .level
            .entities
            .iter()
            .position(|entity| entity.kind() == "house")
            .expect("house");
        editor.selected = Some(house);
        let before = editor.level.entities[house].position();
        assert!(!editor.move_selected(Point::new(0.0, 0.0)));
        assert!(!editor.delete_selected());
        assert_eq!(editor.level.entities[house].position(), before);
    }

    #[test]
    fn editor_adds_palette_objects_at_the_click_point() {
        let mut editor = editor("add");
        let before = editor.level.entities.len();
        let point = Point::new(100.0, 120.0);
        let index = editor.add_at(PaletteKind::Coin, point);
        assert_eq!(index, before);
        assert_eq!(editor.level.entities.len(), before + 1);
        assert_eq!(editor.level.entities[index].position(), point);
        assert_eq!(editor.level.entities[index].kind(), "coin");
    }

    #[test]
    fn editor_moves_the_player_spawn() {
        let mut editor = editor("spawn");
        editor.move_spawn(Point::new(640.0, 500.0));
        assert_eq!(editor.level.player_spawn, Point::new(640.0, 500.0));
        assert!(editor.dirty);
    }

    #[test]
    fn saving_writes_changes_to_the_shared_json_and_reloads() {
        let path = temp_copy("save");
        let mut editor = LevelEditor::load(&path).expect("load editor");
        let start = Point::new(380.0, 664.0);
        editor.select_at(start).expect("ground selected");
        assert!(editor.move_selected(Point::new(420.0, 664.0)));
        editor.save().expect("save");

        let reloaded = LevelEditor::load(&path).expect("reload");
        assert_eq!(
            entity_named(&reloaded, "Ground1").position(),
            Point::new(420.0, 664.0)
        );
    }

    #[test]
    fn unsaved_changes_do_not_reach_the_file() {
        let path = temp_copy("unsaved");
        let mut editor = LevelEditor::load(&path).expect("load editor");
        let start = Point::new(380.0, 664.0);
        editor.select_at(start).expect("ground selected");
        editor.move_selected(Point::new(900.0, 664.0));

        let reloaded = LevelEditor::load(&path).expect("reload");
        assert_eq!(entity_named(&reloaded, "Ground1").position(), start);
    }

    #[test]
    fn saving_keeps_houses_caves_and_drips_unchanged() {
        let path = temp_copy("preserve-save");
        let mut editor = LevelEditor::load(&path).expect("load editor");
        let preserved_before: Vec<String> = editor
            .level
            .entities
            .iter()
            .filter(|entity| !entity.editable())
            .map(|entity| serde_json::to_string(entity).unwrap())
            .collect();

        editor.select_at(Point::new(380.0, 664.0));
        editor.move_selected(Point::new(400.0, 664.0));
        editor.save().expect("save");

        let reloaded = LevelEditor::load(&path).expect("reload");
        let preserved_after: Vec<String> = reloaded
            .level
            .entities
            .iter()
            .filter(|entity| !entity.editable())
            .map(|entity| serde_json::to_string(entity).unwrap())
            .collect();
        assert_eq!(preserved_before, preserved_after);
    }
}
