use sky_sim::level::levels_dir;
use sky_sim::{Level, LevelManifest};

#[test]
fn all_versions_show_the_same_level_list() {
    let manifest = LevelManifest::from_default().expect("levels/index.json should load");
    manifest.validate().expect("manifest should be valid");

    let ids: Vec<&str> = manifest
        .levels
        .iter()
        .map(|entry| entry.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "level1", "level2", "level3", "level4", "level5", "level6", "level7", "level8",
            "level9", "level10", "level11", "level12", "level13",
        ]
    );

    let root = levels_dir();
    for entry in &manifest.levels {
        let path = entry.path(&root);
        assert!(path.exists(), "missing level file {}", path.display());
        let level = Level::from_path(&path).expect("level should load");
        level.validate().expect("level should validate");
        assert_eq!(level.name, entry.name);
    }
}

#[test]
fn level2_is_loaded_from_the_shared_json_cave() {
    let level = Level::from_path(levels_dir().join("level2.json")).expect("level2 loads");
    assert_eq!(level.name, "level2_cave");
    assert_eq!(level.coin_count(), 14);
    assert_eq!(
        level
            .entities
            .iter()
            .filter(|entity| entity.kind() == "cave")
            .count(),
        6
    );
    assert_eq!(level.player_spawn.x, 120.0);
    assert_eq!(level.player_spawn.y, 600.0);
}

#[test]
fn saving_a_level_round_trips_through_the_shared_contract() {
    let source = levels_dir().join("level1.json");
    let level = Level::from_path(&source).expect("level1 loads");
    let path = std::env::temp_dir().join(format!(
        "sky-hopper-level-roundtrip-{}.json",
        std::process::id()
    ));
    level.save_to_path(&path).expect("save level");

    let reloaded = Level::from_path(&path).expect("reload level");
    assert_eq!(reloaded.name, level.name);
    assert_eq!(reloaded.entity_count(), level.entity_count());
    assert_eq!(reloaded.coin_count(), level.coin_count());
    assert_eq!(reloaded.player_spawn, level.player_spawn);
}
