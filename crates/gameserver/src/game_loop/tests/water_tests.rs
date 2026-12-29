//! Water: the swim speeds the *client* is told about, the drowning clock
//! (`WaterTask`), and `moveToLocation`'s water branch.

use super::*;
use crate::data::zone_data::ZoneKind;
use crate::game_loop::combat::death;
use crate::game_loop::space::water;
use crate::model::components::space::WaterTask;
use crate::model::components::stats::{Speeds, Vitals};

/// A `Speeds` with distinct land/swim values, so a slot mix-up is visible.
fn swim_speeds() -> Speeds {
    Speeds {
        swamp_multiplier: 1.0,
        run_spd: 120.0,
        walk_spd: 80.0,
        swim_run_spd: 50.0,
        swim_walk_spd: 30.0,
        move_multiplier: 1.0,
        base_run_spd: 120.0,
        base_walk_spd: 80.0,
        base_swim_run_spd: 50.0,
        base_swim_walk_spd: 50.0,
        running: true,
        swimming: false,
    }
}

/// `UserInfo` and `CharInfo` have one place for the running speed. In water it must contain
/// the swimming speed, because the client moves the character with it.
#[test]
fn client_speed_fields_switch_to_swim_speeds_underwater() {
    let mut s = swim_speeds();
    assert_eq!(
        s.client_speed_fields(),
        [120, 80, 50, 30],
        "on land: run/walk slots are the ground speeds"
    );

    s.swimming = true;
    // The multiplier is the speed divided by the base speed for swimming, here 50 / 50.
    assert!((s.client_move_multiplier() - 1.0).abs() < 1e-9);
    assert_eq!(
        s.client_speed_fields(),
        [50, 30, 50, 30],
        "underwater the run/walk slots carry the swim speeds (Java's \
         getRunSpeed()/getWalkSpeed() are water-aware); slots 3/4 are the raw \
         swim stats, which is why they duplicate 1/2 here"
    );
}

/// Each way of moving has its own base speed.
#[test]
fn move_multiplier_uses_the_base_for_the_current_mode() {
    let mut s = swim_speeds();
    s.base_swim_run_spd = 100.0; // make the swim base differ from swim speed
    s.swimming = true;
    // move_speed = swim_run 50, base = swim_run base 100 → half cadence.
    assert!((s.client_move_multiplier() - 0.5).abs() < 1e-9);
    s.swimming = false;
    assert!((s.client_move_multiplier() - 1.0).abs() < 1e-9);
}

/// After 60 s under water, the player loses 1 % of the maximum HP per second. Leaving the
/// water ends this.
#[test]
fn breath_runs_out_then_drowning_damage_ticks_every_second() {
    let (mut world, ..) = cast_test_world();
    world.cfg.general.allow_water = true;
    insert_zone(&mut world, ZoneKind::Water, 5000, 6000, -500, 500);
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    {
        let v = world.objects.get_component_mut::<Vitals>(&3001).unwrap();
        v.max_hp = 500;
        v.cur_hp = 500.0;
    }
    zones::revalidate_zone(&mut world, 3001, true);
    drain(&mut rx);
    assert!(
        !world.objects.has_component::<WaterTask>(&3001),
        "dry land: no drowning clock"
    );

    // Wade in.
    world
        .objects
        .get_component_mut::<Position>(&3001)
        .unwrap()
        .x = 5500;
    zones::revalidate_zone(&mut world, 3001, true);
    assert!(world.objects.has_component::<WaterTask>(&3001));
    let gauge = drain(&mut rx)
        .into_iter()
        .find(|p| p[0] == server_packets::opcodes::SETUP_GAUGE)
        .expect("SetupGauge for the breath bar");
    // Color, current time and maximum time.
    assert_eq!(
        i32::from_le_bytes(gauge[1..5].try_into().unwrap()),
        2,
        "cyan"
    );
    assert_eq!(
        i32::from_le_bytes(gauge[5..9].try_into().unwrap()),
        60_000,
        "Stat.BREATH's 60 s default"
    );

    // 59 s under: still holding our breath.
    for _ in 0..590 {
        world.tick += 1;
        water::drown_tick(&mut world);
    }
    assert_eq!(
        world.objects.get_component::<Vitals>(&3001).unwrap().cur_hp,
        500.0,
        "no damage before the gauge empties"
    );

    // The 60 s mark, then two more seconds.
    for _ in 0..30 {
        world.tick += 1;
        water::drown_tick(&mut world);
    }
    let v = *world.objects.get_component::<Vitals>(&3001).unwrap();
    assert_eq!(v.cur_hp, 485.0, "3 beats × (500/100) HP");
    assert_eq!(
        world
            .objects
            .get_component::<PlayerVitals>(&3001)
            .unwrap()
            .cur_cp,
        100.0,
        "`directlyToHp` — CP does not soak drowning damage, or a full CP bar \
         would let you hold your breath forever"
    );
    let pkts = drain(&mut rx);
    let msgs = ids_after_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE);
    assert_eq!(
        msgs.iter()
            .filter(|&&id| id
                == server_packets::sm_ids::YOU_HAVE_TAKEN_S1_DAMAGE_BECAUSE_YOU_WERE_UNABLE_TO_BREATHE)
            .count(),
        3
    );
    // The player counts as their own attacker here, so the message "Bob hit you for 5
    // damage" must not appear.
    assert!(
        !msgs.contains(&server_packets::sm_ids::S1_HIT_YOU_FOR_S2_DAMAGE),
        "drowning is announced once, by its own message"
    );

    // Surface: the clock stops and the bar is blanked.
    world
        .objects
        .get_component_mut::<Position>(&3001)
        .unwrap()
        .x = 0;
    zones::revalidate_zone(&mut world, 3001, true);
    assert!(!world.objects.has_component::<WaterTask>(&3001));
    let gauge = drain(&mut rx)
        .into_iter()
        .find(|p| p[0] == server_packets::opcodes::SETUP_GAUGE)
        .expect("SetupGauge blanking the breath bar");
    assert_eq!(i32::from_le_bytes(gauge[5..9].try_into().unwrap()), 0);
    let hp = world.objects.get_component::<Vitals>(&3001).unwrap().cur_hp;
    for _ in 0..30 {
        world.tick += 1;
        water::drown_tick(&mut world);
    }
    assert_eq!(
        world.objects.get_component::<Vitals>(&3001).unwrap().cur_hp,
        hp,
        "no beats after surfacing"
    );
}

/// Death ends the drowning and removes the breath bar.
#[test]
fn death_stops_the_drowning_clock() {
    let (mut world, ..) = cast_test_world();
    world.cfg.general.allow_water = true;
    insert_zone(&mut world, ZoneKind::Water, -1000, 1000, -1000, 1000);
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    zones::revalidate_zone(&mut world, 3001, true);
    assert!(world.objects.has_component::<WaterTask>(&3001));
    drain(&mut rx);

    death::player_do_die(&mut world, 3001, 3001);
    assert!(
        !world.objects.has_component::<WaterTask>(&3001),
        "the drowning clock is cancelled on death"
    );
    // A dead player in water does not start to drown again.
    zones::revalidate_zone(&mut world, 3001, true);
    assert!(!world.objects.has_component::<WaterTask>(&3001));
}

/// `AllowWater` switches off only the drowning, not the lower speed.
#[test]
fn allow_water_off_still_slows_you_down() {
    let (mut world, ..) = cast_test_world();
    world.cfg.general.allow_water = false;
    insert_zone(&mut world, ZoneKind::Water, -1000, 1000, -1000, 1000);
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    {
        let s = world.objects.get_component_mut::<Speeds>(&3001).unwrap();
        s.run_spd = 120.0;
        s.swim_run_spd = 50.0;
    }
    zones::revalidate_zone(&mut world, 3001, true);
    let speeds = *world.objects.get_component::<Speeds>(&3001).unwrap();
    assert!(speeds.swimming);
    assert_eq!(speeds.move_speed(), 50.0);
    assert!(
        !world.objects.has_component::<WaterTask>(&3001),
        "no drowning with AllowWater off"
    );
}

/// In the moat of a castle, characters swim but still cannot walk through walls.
#[test]
fn castle_zone_is_the_exception_to_the_water_movement_branch() {
    let (mut world, ..) = cast_test_world();
    insert_zone(&mut world, ZoneKind::Water, -1000, 1000, -1000, 1000);
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    zones::revalidate_zone(&mut world, 3001, true);
    assert!(
        is_in_water(&world, 3001),
        "open water: the movement branch is on"
    );

    insert_zone(&mut world, ZoneKind::Castle, -1000, 1000, -1000, 1000);
    assert!(
        world
            .objects
            .get_component::<Speeds>(&3001)
            .unwrap()
            .swimming,
        "the speed branch has no castle exception"
    );
    assert!(
        !is_in_water(&world, 3001),
        "inside a castle the moat does not disable geodata"
    );
}

/// "Make water move short": a swim click past 700 units is cut back to the
/// first 700 of the ray, all three axes scaled together.
#[test]
fn a_long_swim_click_is_clamped_to_700_units() {
    let (mut world, ..) = cast_test_world();
    insert_zone(
        &mut world,
        ZoneKind::Water,
        -10_000,
        10_000,
        -10_000,
        10_000,
    );
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    zones::revalidate_zone(&mut world, 3001, true);

    handle_move_backward_to_location(&mut world, 1, &move_body((3500, 0, -700), (0, 0, 0), 1));
    let mv = world
        .objects
        .get_component::<Movement>(&3001)
        .expect("the swim move started");
    assert_eq!(
        (mv.0.dest_x, mv.0.dest_y, mv.0.dest_z),
        (700, 0, -140),
        "clamped to 700/3500 of the requested vector, z included"
    );
}

/// The breath time is `60 s · multiplier + bonus`. Eva's Kiss (1073) gives 400 %, which
/// makes five minutes. Boost Breath (195) adds 180 s at level 1.
#[test]
fn the_breath_stat_extends_the_gauge() {
    use crate::model::stats::Stat;
    let (mut world, ..) = test_world();
    let oid = 6201;
    let _rx = ingame_player_access(&mut world, 1, oid, 0);

    assert_eq!(
        water::breath_ms(&world, oid),
        water::BREATH_BASE_MS,
        "60 s unbuffed"
    );

    let mut mods = world
        .objects
        .get_component::<model::components::stats::StatModifiers>(&oid)
        .cloned()
        .expect("stat modifiers");
    // Eva's Kiss level 2: `PER 600` → ×7.
    mods.mul.insert(Stat::Breath, 7.0);
    world.objects.add_components(&oid, mods.clone());
    assert_eq!(
        water::breath_ms(&world, oid),
        420_000,
        "a PER source multiplies the whole gauge"
    );

    // Boost Breath level 2 adds 300 s after the multiplication.
    mods.add.insert(Stat::Breath, 300.0);
    world.objects.add_components(&oid, mods);
    assert_eq!(water::breath_ms(&world, oid), 720_000, "7 × 60 s + 300 s");

    // The drowning itself must use the longer time too.
    water::start_water_task(&mut world, oid);
    let due = world
        .objects
        .get_component::<WaterTask>(&oid)
        .expect("task armed")
        .next_damage_tick;
    assert_eq!(
        due - world.tick,
        720_000 / 100,
        "the first drown tick is the buffed gauge, not the 60 s base"
    );
}

/// `UserInfo` and `CharInfo` contain a byte that is 1 in water, 2 on a flying mount and 0
/// otherwise.
#[test]
fn the_movement_byte_reports_a_player_in_water() {
    use crate::model::PlayerView;

    let (mut world, ..) = cast_test_world();
    insert_zone(&mut world, ZoneKind::Water, -1000, 1000, -1000, 1000);
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);

    // Dry first: outside the zone the byte must stay 0.
    if let Some(p) = world.objects.get_component_mut::<Position>(&3001) {
        p.x = 50_000;
        p.y = 50_000;
    }
    zones::revalidate_zone(&mut world, 3001, true);
    assert!(
        !PlayerView::of_world(&world, 3001).unwrap().in_water,
        "out of the zone the movement byte is 0"
    );

    // Back into the water.
    if let Some(p) = world.objects.get_component_mut::<Position>(&3001) {
        p.x = 0;
        p.y = 0;
    }
    zones::revalidate_zone(&mut world, 3001, true);
    assert!(
        is_in_water(&world, 3001),
        "fixture check: the player really is in water"
    );
    assert!(
        PlayerView::of_world(&world, 3001).unwrap().in_water,
        "and the movement byte now says so"
    );

    // `of` alone cannot know — the guard against a builder taking a shortcut.
    assert!(
        !PlayerView::of(&world.objects, 3001).unwrap().in_water,
        "the entity-store-only builder cannot answer a zone question"
    );
}
