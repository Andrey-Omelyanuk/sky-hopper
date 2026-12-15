use sky_sim::{
    levels_dir, Bounds, Entity, InputFrame, ItemKind, Level, LevelWorld, Point, Sim, SpiderState,
    Vec2, Weapon, DEFAULT_DT, DROP_RADIUS,
};

const RIGHT: InputFrame = InputFrame {
    move_x: 1.0,
    jump: false,
    aim: None,
    shoot: false,
    interact: false,
    steal: false,
    weapon: Weapon::None,
};

fn steal() -> InputFrame {
    InputFrame {
        steal: true,
        ..InputFrame::default()
    }
}

fn fire_at(aim: Point) -> InputFrame {
    InputFrame {
        aim: Some(aim),
        shoot: true,
        weapon: Weapon::Laser,
        ..InputFrame::default()
    }
}

fn ground() -> Entity {
    Entity::Platform {
        name: "Ground".to_string(),
        pos: Point::new(900.0, 664.0),
        size: Point::new(2000.0, 48.0),
        casts_shadow: true,
    }
}

fn spider() -> Entity {
    Entity::Spider {
        name: "Spider".to_string(),
        pos: Point::new(400.0, 420.0),
        trigger_radius: 90.0,
        drop_delay: 0.06,
        fall_gravity: 4200.0,
        max_fall_speed: 1600.0,
        recover_delay: 1.4,
        climb_speed: 160.0,
    }
}

/// A flat test level: one long floor and `entities` on top of it.
fn flat_level(entities: Vec<Entity>) -> Level {
    let mut all = vec![ground()];
    all.extend(entities);
    Level {
        format: 1,
        name: "inventory_test".to_string(),
        world: LevelWorld {
            bounds: Bounds {
                min: Point::new(-200.0, -1000.0),
                max: Point::new(2200.0, 1050.0),
            },
            kill_plane_y: 800.0,
            gravity: 1500.0,
        },
        player_spawn: Point::new(100.0, 620.0),
        entities: all,
    }
}

fn load_level12() -> Level {
    let path = levels_dir().join("level12.json");
    Level::from_path(&path)
        .unwrap_or_else(|error| panic!("{} should load: {error}", path.display()))
}

#[test]
fn player_collects_coins_into_inventory() {
    let level = flat_level(vec![Entity::Coin {
        name: "Coin".to_string(),
        pos: Point::new(250.0, 605.0),
    }]);
    let mut sim = Sim::new(&level, DEFAULT_DT);
    assert!(sim.player().inventory.is_empty());

    for _ in 0..120 {
        sim.step_with_input(RIGHT);
    }

    assert_eq!(sim.gameplay().coins_taken, 1);
    assert_eq!(sim.player().inventory.count(ItemKind::Coin), 1);
}

#[test]
fn goblin_carries_a_torch_in_its_inventory() {
    let level = load_level12();
    let sim = Sim::new(&level, DEFAULT_DT);
    let goblin = &sim.goblins().all()[0];
    assert!(goblin.has_torch);
    assert_eq!(goblin.inventory.count(ItemKind::Torch), 1);
}

#[test]
fn spider_carries_poison_in_its_inventory() {
    let level = flat_level(vec![spider()]);
    let sim = Sim::new(&level, DEFAULT_DT);
    let spider = &sim.gameplay().spiders()[0];
    assert_eq!(spider.inventory.count(ItemKind::Poison), 1);
}

#[test]
fn stealing_from_a_living_goblin_moves_the_torch_to_the_player() {
    let level = load_level12();
    let mut sim = Sim::new(&level, DEFAULT_DT);
    let goblin_pos = sim.goblins().all()[0].pos;
    sim.set_player_position(goblin_pos + Vec2::new(-48.0, -16.0));
    sim.step();

    let prompt = sim.steal_prompt().expect("the goblin is in reach");
    assert_eq!(prompt.item, ItemKind::Torch);
    assert!(!prompt.loot, "a living goblin is robbed, not looted");

    sim.step_with_input(steal());

    assert_eq!(sim.player().inventory.count(ItemKind::Torch), 1);
    let goblin = &sim.goblins().all()[0];
    assert!(goblin.inventory.is_empty());
    assert!(
        !goblin.has_torch,
        "the stolen torch leaves the goblin's hand"
    );
    assert!(sim.steal_prompt().is_none());
}

#[test]
fn stealing_requires_the_player_to_be_near() {
    let level = load_level12();
    let mut sim = Sim::new(&level, DEFAULT_DT);
    for _ in 0..10 {
        sim.step();
    }
    assert!(sim.steal_prompt().is_none());

    sim.step_with_input(steal());

    assert!(sim.player().inventory.is_empty());
    assert_eq!(sim.goblins().all()[0].inventory.count(ItemKind::Torch), 1);
}

#[test]
fn stealing_from_a_living_spider_takes_its_poison() {
    let level = flat_level(vec![spider()]);
    let mut sim = Sim::new(&level, DEFAULT_DT);
    for _ in 0..30 {
        sim.step();
    }
    assert_eq!(sim.gameplay().spiders()[0].state, SpiderState::Hanging);

    // Beside the spider, not below it, so it does not drop on the thief.
    sim.set_player_position(Vec2::new(430.0, 420.0));
    sim.step_with_input(steal());

    assert_eq!(sim.player().inventory.count(ItemKind::Poison), 1);
    assert!(sim.gameplay().spiders()[0].inventory.is_empty());
    assert!(sim.player().alive);
}

#[test]
fn killing_a_spider_drops_its_poison_to_the_ground() {
    let level = flat_level(vec![spider()]);
    let mut sim = Sim::new(&level, DEFAULT_DT);
    for _ in 0..30 {
        sim.step();
    }
    sim.step_with_input(fire_at(Point::new(400.0, 420.0)));
    assert_eq!(sim.gameplay().spiders()[0].state, SpiderState::Dead);
    assert!(
        sim.gameplay().spiders()[0].inventory.is_empty(),
        "the spider's items must leave the body"
    );
    assert_eq!(sim.gameplay().dropped_items().len(), 1);
    let start_y = sim.gameplay().dropped_items()[0].pos.y;

    for _ in 0..120 {
        sim.step();
    }

    let drop = &sim.gameplay().dropped_items()[0];
    assert_eq!(drop.item, ItemKind::Poison);
    assert!(drop.landed, "the poison should fall and land on the floor");
    assert!(
        drop.pos.y > start_y + 150.0,
        "the poison must fall instead of staying at the spider's height"
    );
    assert!(
        (drop.pos.y - (640.0 - DROP_RADIUS)).abs() < 1.0,
        "the poison should rest on top of the floor, y = {}",
        drop.pos.y
    );
}

#[test]
fn looting_a_dead_spider_picks_up_its_poison() {
    let level = flat_level(vec![spider()]);
    let mut sim = Sim::new(&level, DEFAULT_DT);
    for _ in 0..30 {
        sim.step();
    }
    sim.step_with_input(fire_at(Point::new(400.0, 420.0)));
    assert_eq!(sim.gameplay().spiders()[0].state, SpiderState::Dead);
    for _ in 0..120 {
        sim.step();
    }
    let drop_pos = sim.gameplay().dropped_items()[0].pos;

    sim.set_player_position(drop_pos - Vec2::new(30.0, 8.0));
    let prompt = sim.steal_prompt().expect("the fallen poison is in reach");
    assert_eq!(prompt.item, ItemKind::Poison);
    assert!(prompt.loot, "a dropped item is picked up, not stolen");

    sim.step_with_input(steal());
    assert_eq!(sim.player().inventory.count(ItemKind::Poison), 1);
    assert!(sim.gameplay().dropped_items().is_empty());

    // A second press has nothing left to take.
    sim.step_with_input(steal());
    assert_eq!(sim.player().inventory.count(ItemKind::Poison), 1);
}

#[test]
fn spider_bite_poisons_the_player_before_it_kills() {
    let level = flat_level(vec![spider()]);
    let mut sim = Sim::new(&level, DEFAULT_DT);

    let mut poisoned = false;
    let mut died = false;
    for _ in 0..240 {
        sim.step_with_input(RIGHT);
        if sim.player().is_poisoned() {
            poisoned = true;
        }
        if !sim.player().alive {
            died = true;
            break;
        }
    }

    assert!(poisoned, "a spider bite should poison the player");
    assert!(died, "the poison should eventually kill the player");
    assert_eq!(sim.gameplay().deaths, 1);
}
