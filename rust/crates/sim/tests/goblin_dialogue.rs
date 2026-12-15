use sky_sim::{levels_dir, GoblinMode, InputFrame, Level, Sim, Vec2, DEFAULT_DT};

fn load_level12() -> Level {
    let path = levels_dir().join("level12.json");
    Level::from_path(&path)
        .unwrap_or_else(|error| panic!("{} should load: {error}", path.display()))
}

fn talk(interact: bool) -> InputFrame {
    InputFrame {
        interact,
        ..InputFrame::default()
    }
}

fn place_player_near_goblin(sim: &mut Sim) {
    let goblin_pos = sim.goblins().all()[0].pos;
    sim.set_player_position(goblin_pos + Vec2::new(-48.0, -16.0));
}

#[test]
fn goblin_cave_level_is_a_cave_with_a_torch_bearing_goblin() {
    let level = load_level12();
    level.validate().expect("level12 should be valid");

    assert!(
        level
            .entities
            .iter()
            .any(|entity| entity.kind() == "cave_tunnel"),
        "the dialog test should happen inside a cave"
    );
    let goblin = level
        .entities
        .iter()
        .find(|entity| entity.kind() == "goblin")
        .expect("level12 should have a goblin");

    let sim = Sim::new(&level, DEFAULT_DT);
    assert_eq!(sim.goblins().all().len(), 1);
    let state = &sim.goblins().all()[0];
    assert!(state.has_torch, "the goblin should carry a torch");
    assert!(
        state.dialogue.len() >= 4,
        "the goblin should have a real dialogue"
    );
    assert_eq!(state.dialogue[0], {
        let sky_sim::Entity::Goblin { dialogue, .. } = goblin else {
            unreachable!()
        };
        dialogue[0].clone()
    });
}

#[test]
fn goblin_walks_periodically_and_stops_to_look_around() {
    let level = load_level12();
    let mut sim = Sim::new(&level, DEFAULT_DT);

    let start_x = sim.goblins().all()[0].pos.x;
    let mut walked = false;
    for _ in 0..240 {
        sim.step();
        if sim.goblins().all()[0].pos.x > start_x + 20.0 {
            walked = true;
            break;
        }
    }
    assert!(walked, "the goblin should walk along its patrol route");

    let mut stopped = false;
    for _ in 0..240 {
        sim.step();
        if sim.goblins().all()[0].mode == GoblinMode::Standing {
            stopped = true;
            break;
        }
    }
    assert!(stopped, "the goblin should periodically stop walking");

    let fixed_x = sim.goblins().all()[0].pos.x;
    let mut facings: Vec<f32> = vec![sim.goblins().all()[0].facing];
    let mut resumed = false;
    for _ in 0..360 {
        sim.step();
        let goblin = &sim.goblins().all()[0];
        if goblin.mode == GoblinMode::Walking {
            resumed = true;
            break;
        }
        assert!(
            (goblin.pos.x - fixed_x).abs() < 0.001,
            "a standing goblin should not drift"
        );
        if facings.last().copied() != Some(goblin.facing) {
            facings.push(goblin.facing);
        }
    }

    assert!(
        facings.len() >= 3,
        "a standing goblin should look around by turning: {facings:?}"
    );
    assert!(resumed, "the goblin should start walking again");
}

#[test]
fn goblin_can_be_talked_to_only_when_the_player_is_near() {
    let level = load_level12();
    let mut sim = Sim::new(&level, DEFAULT_DT);

    // Default spawn is far away: pressing interact must not start a dialogue.
    for _ in 0..10 {
        sim.step();
    }
    assert!(!sim.goblins().all()[0].can_talk);
    sim.step_with_input(talk(true));
    assert!(!sim.goblins().is_talking());

    place_player_near_goblin(&mut sim);
    sim.step();
    assert!(
        sim.goblins().all()[0].can_talk,
        "approaching the goblin should allow talking"
    );
    sim.step_with_input(talk(true));
    assert!(sim.goblins().is_talking());
    let line = sim
        .goblins()
        .active_line()
        .expect("the first dialogue line should be active");
    assert_eq!(line.speaker, "Goblin");
    assert!(line.text.contains("spider"));
}

#[test]
fn dialogue_advances_on_presses_without_repeating_while_held() {
    let level = load_level12();
    let line_count = match level
        .entities
        .iter()
        .find(|entity| entity.kind() == "goblin")
        .expect("goblin")
    {
        sky_sim::Entity::Goblin { dialogue, .. } => dialogue.clone(),
        _ => unreachable!(),
    };

    let mut sim = Sim::new(&level, DEFAULT_DT);
    place_player_near_goblin(&mut sim);
    sim.step();
    sim.step_with_input(talk(true));
    assert_eq!(sim.goblins().active_line_index(), 0);

    // Holding interact must not skip lines.
    for _ in 0..5 {
        sim.step_with_input(talk(true));
    }
    assert_eq!(sim.goblins().active_line_index(), 0);

    for (index, expected) in line_count.iter().enumerate().skip(1) {
        sim.step_with_input(talk(false));
        sim.step_with_input(talk(true));
        assert!(sim.goblins().is_talking());
        assert_eq!(sim.goblins().active_line_index(), index);
        assert_eq!(sim.goblins().active_line().expect("active line"), expected);
    }

    // One more press closes the conversation after the last line.
    sim.step_with_input(talk(false));
    sim.step_with_input(talk(true));
    assert!(
        !sim.goblins().is_talking(),
        "the dialogue should close after the last line"
    );
}

#[test]
fn goblin_stops_and_faces_the_hero_while_talking() {
    let level = load_level12();
    let mut sim = Sim::new(&level, DEFAULT_DT);

    place_player_near_goblin(&mut sim);
    sim.step();
    sim.step_with_input(talk(true));
    let before = sim.goblins().all()[0].pos;
    for _ in 0..120 {
        let goblin_pos = sim.goblins().all()[0].pos;
        sim.set_player_position(goblin_pos + Vec2::new(-48.0, -16.0));
        sim.step();
        let goblin = &sim.goblins().all()[0];
        assert_eq!(goblin.mode, GoblinMode::Standing);
        assert!(
            (goblin.pos.x - before.x).abs() < 0.001,
            "the goblin should stand still during dialogue"
        );
        assert!(
            goblin.facing < 0.0,
            "the goblin should face the hero on the left"
        );
    }
}
