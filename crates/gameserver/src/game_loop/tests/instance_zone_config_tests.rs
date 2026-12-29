//! The settings of `General.ini` for instances and zones.

use super::*;
use crate::data::instance_data::{ExitType, InstanceTemplate};
use crate::data::zone_data::ZoneKind;
use crate::game_loop::space::instances;
use crate::model::components::stats::Vitals;

/// A minimal instance template: no spawns, no doors, ORIGIN exit.
const TEST_TEMPLATE: i32 = 920;

fn instance_world() -> (
    World,
    db::CmdTx,
    db::CmdRx,
    UnboundedReceiver<LoginLinkCommand>,
) {
    let (mut world, tx, db_rx, link) = test_world();
    world
        .data
        .instance_templates
        .insert_for_test(InstanceTemplate {
            id: TEST_TEMPLATE,
            name: Some("Config Test".into()),
            max_worlds: -1,
            duration_min: 0,
            empty_destroy_min: 5,
            enter: Some((5000, 5000, 100)),
            exit: ExitType::Origin,
            doors: vec![],
            groups: vec![],
        });
    (world, tx, db_rx, link)
}

/// `PeaceZoneMode` 0 is the normal one, 1 ends the protection for members of a siege, and 2
/// ends it for everyone.
#[test]
fn peace_zone_mode_two_switches_peace_zones_off_entirely() {
    let (mut world, ..) = test_world();
    let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);

    for (mode, expect_peace) in [(0, true), (2, false)] {
        world.cfg.general.peace_zone_mode = mode;
        // Put the player in a peace zone by asserting the mask directly: the
        // fixture has no zone geometry, so the config branch is what is under
        // test, not the lookup.
        let masked = crate::game_loop::space::zones::apply_zone_config_for_test(
            &world,
            100,
            (0, 0, 0),
            ZoneKind::Peace.bit(),
        );
        assert_eq!(
            masked & ZoneKind::Peace.bit() != 0,
            expect_peace,
            "PeaceZoneMode = {mode}"
        );
    }
}

/// In mode 1 a registered clan member can be attacked in a town for the whole siege.
/// Everyone else stays protected.
#[test]
fn peace_zone_mode_one_exempts_only_siege_participants() {
    let (mut world, ..) = test_world();
    world.cfg.general.peace_zone_mode = 1;
    let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);

    let masked = crate::game_loop::space::zones::apply_zone_config_for_test(
        &world,
        100,
        (0, 0, 0),
        ZoneKind::Peace.bit(),
    );
    assert!(
        masked & ZoneKind::Peace.bit() != 0,
        "a player in no siege keeps the peace flag under mode 1"
    );
}

/// `JailIsPvp` makes the jail a combat zone.
#[test]
fn jail_is_pvp_adds_the_pvp_flag_only_when_set() {
    let (mut world, ..) = test_world();
    world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
    let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    // A point inside `gm_room.xml`, which is uniformly JailZone.
    let jail = jail_point(&world).expect("the dist ships a jail zone");

    for key in [false, true] {
        world.cfg.general.jail_is_pvp = key;
        let masked =
            crate::game_loop::space::zones::apply_zone_config_for_test(&world, 100, jail, 0);
        assert_eq!(
            masked & ZoneKind::Pvp.bit() != 0,
            key,
            "JailIsPvp = {key} inside the prison"
        );
    }

    // …and never outside it.
    world.cfg.general.jail_is_pvp = true;
    let masked =
        crate::game_loop::space::zones::apply_zone_config_for_test(&world, 100, (0, 0, 0), 0);
    assert_eq!(
        masked & ZoneKind::Pvp.bit(),
        0,
        "somewhere that is not the jail stays unflagged"
    );
}

/// A point inside the jail.
fn jail_point(world: &World) -> Option<(i32, i32, i32)> {
    // The inside of the zone in `gm_room.xml`.
    let candidates = [(-114_356, -249_645, -2_984), (-114_400, -249_500, -2_984)];
    candidates
        .into_iter()
        .find(|&(x, y, z)| world.data.zone_data.in_jail_zone(x, y, z))
}

/// A corpse is sent out of the instance after a while. The task checks again whether the
/// player is dead, so nobody has to cancel it.
#[test]
fn a_corpse_in_an_instance_is_ejected_unless_it_is_raised_first() {
    let (mut world, ..) = instance_world();
    let iid = instances::create_from_template(&mut world, TEST_TEMPLATE).expect("instance");
    let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    instances::enter(&mut world, 100, iid);
    assert_eq!(instances::instance_of_for_test(&world, 100), iid);

    // Die inside.
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&100) {
        v.dead = true;
    }
    instances::arm_eject_on_death(&mut world, 100);
    assert!(
        !world.scheduler.pending_ticks_for_test().is_empty(),
        "the eject clock is armed"
    );

    // Still dead when it fires → expelled.
    instances::handle_eject_dead(&mut world, 100);
    assert_eq!(
        instances::instance_of_for_test(&world, 100),
        0,
        "a corpse is expelled"
    );

    // Now the resurrection case: re-enter, die, be raised, and the same task
    // finds a live player and does nothing.
    instances::enter(&mut world, 100, iid);
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&100) {
        v.dead = true;
    }
    instances::arm_eject_on_death(&mut world, 100);
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&100) {
        v.dead = false;
    }
    instances::handle_eject_dead(&mut world, 100);
    assert_eq!(
        instances::instance_of_for_test(&world, 100),
        iid,
        "a resurrected player stays — the task re-reads the death state \
         rather than being cancelled"
    );
}

#[test]
fn a_zero_eject_time_arms_nothing() {
    let (mut world, ..) = instance_world();
    world.cfg.general.eject_dead_player_time_seconds = 0;
    let iid = instances::create_from_template(&mut world, TEST_TEMPLATE).expect("instance");
    let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    instances::enter(&mut world, 100, iid);
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&100) {
        v.dead = true;
    }
    instances::arm_eject_on_death(&mut world, 100);
    assert!(world.scheduler.pending_ticks_for_test().is_empty());
}

/// With `RestorePlayerInstance` off the player appears at the exit of the instance instead.
#[test]
fn the_instance_is_remembered_across_a_logout_only_when_the_key_is_set() {
    for key in [true, false] {
        let (mut world, ..) = instance_world();
        world.cfg.general.restore_player_instance = key;
        let iid = instances::create_from_template(&mut world, TEST_TEMPLATE).expect("instance");
        let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
        instances::enter(&mut world, 100, iid);

        instances::on_player_logout(&mut world, 100);
        let remembered = world
            .objects
            .get_component::<crate::model::components::player::PlayerVariables>(&100)
            .and_then(|v| v.0.get("INSTANCE_RESTORE").cloned());
        assert_eq!(
            remembered.is_some(),
            key,
            "RestorePlayerInstance = {key}: the variable"
        );
        assert_eq!(
            instances::instance_of_for_test(&world, 100) != 0,
            key,
            "RestorePlayerInstance = {key}: membership is kept only to restore it"
        );

        // The login half only re-enters when the instance is still running.
        instances::restore_on_login(&mut world, 100);
        assert_eq!(
            instances::instance_of_for_test(&world, 100) != 0,
            key,
            "RestorePlayerInstance = {key}: after the login restore"
        );
        assert!(
            world
                .objects
                .get_component::<crate::model::components::player::PlayerVariables>(&100)
                .is_none_or(|v| !v.0.contains_key("INSTANCE_RESTORE")),
            "the variable is consumed either way, as Java's unconditional \
             `vars.remove` does"
        );
    }
}

/// A remembered instance that has since been destroyed is discarded, not
/// retried — otherwise the variable would strand the player on every login.
#[test]
fn a_stale_instance_id_is_consumed_and_ignored() {
    let (mut world, ..) = instance_world();
    let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    world.objects.add_components(
        &100,
        crate::model::components::player::PlayerVariables(
            [("INSTANCE_RESTORE".to_string(), "999999".to_string())]
                .into_iter()
                .collect(),
        ),
    );
    instances::restore_on_login(&mut world, 100);
    assert_eq!(instances::instance_of_for_test(&world, 100), 0);
    assert!(
        !world
            .objects
            .get_component::<crate::model::components::player::PlayerVariables>(&100)
            .unwrap()
            .0
            .contains_key("INSTANCE_RESTORE"),
        "consumed, so it cannot be retried forever"
    );
}
