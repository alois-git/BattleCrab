//! Unlock: which doors and chests it opens, the level bands, and the drop
//! tables a smashed and an unlocked chest do not share.

use super::*;

/// Unlock (27) can only open doors with `openMethod="BY_SKILL"`. Any other door refuses
/// with a different message than a failed roll.
#[test]
fn unlock_picks_a_by_skill_door_and_refuses_the_rest() {
    use crate::data::door_data::DoorOpenMethod;

    let (mut world, _db, _l) = cc2_world();
    let mut out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    world.data.skill_data.insert_for_test(cc_skill(
        9403,
        SkillEffect::OpenDoor {
            chance: 50,
            is_item: false,
        },
        "NONE",
    ));
    let pickable =
        model::door::spawn_door_for_test(&mut world, test_door(9901, DoorOpenMethod::BySkill));
    let mut plain = test_door(9902, DoorOpenMethod::ByClick);
    plain.x = 400;
    let plain_oid = model::door::spawn_door_for_test(&mut world, plain);

    // A `BY_CLICK` door: refused outright, with its own message, and the roll
    // is never reached.
    drain(&mut out);
    world.clear_forced_rolls();
    world.force_rolls([0; 4]);
    land(&mut world, 9403, plain_oid);
    let pkts = drain(&mut out);
    assert!(
        has_system_message(&pkts, server_packets::sm_ids::THIS_DOOR_CANNOT_BE_UNLOCKED),
        "a door that is not BY_SKILL cannot be picked at all"
    );
    assert!(!world.geo.doors.is_open(9902), "and it stays shut");

    // A `BY_SKILL` door with a failing roll: the softer message, still shut.
    world.clear_forced_rolls();
    world.force_rolls([50; 4]);
    land(&mut world, 9403, pickable);
    let pkts = drain(&mut out);
    assert!(
        has_system_message(
            &pkts,
            server_packets::sm_ids::YOU_HAVE_FAILED_TO_UNLOCK_THE_DOOR
        ),
        "a missed roll says so"
    );
    assert!(!world.geo.doors.is_open(9901), "and the door is still shut");

    // Same door, a roll under the chance: it opens.
    world.clear_forced_rolls();
    world.force_rolls([10; 4]);
    land(&mut world, 9403, pickable);
    assert!(world.geo.doors.is_open(9901), "a passing roll opens it");
}

/// Unlock opens a chest if the levels fit: the chest dies without exp and drops its own
/// list. Otherwise the chest attacks.
#[test]
fn unlocking_a_chest_depends_on_the_level_band() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    world
        .data
        .skill_data
        .insert_for_test(cc_skill(9404, SkillEffect::OpenChest, "NONE"));

    let in_band = NPC_OID;
    let out_of_band = NPC_OID + 1;
    // Both limits are relative to the level of the chest.
    add_test_npc(&mut world, in_band, 18265, "Chest", 25, 100, 0, 0);
    add_test_npc(&mut world, out_of_band, 18265, "Chest", 25, 150, 0, 0);
    let chest_level = effects::creature_level_for_test(&world, in_band);
    // Five levels below the chest: inside the 6-level band, so it opens.
    set_level(&mut world, CASTER, chest_level - 5);
    land(&mut world, 9404, in_band);
    assert!(
        world
            .objects
            .get_component::<Vitals>(&in_band)
            .is_some_and(|v| v.dead),
        "a box within the band is opened — which kills it"
    );
    let npc = world
        .objects
        .get_component::<model::npc::Npc>(&in_band)
        .expect("chest");
    assert!(npc.special_drop, "and it rolls its own drop list");
    assert!(!npc.must_reward_exp_sp, "but pays no exp/sp");

    // Twenty levels below: outside the band, so it refuses and aggroes.
    set_level(&mut world, CASTER, chest_level - 20);
    land(&mut world, 9404, out_of_band);
    assert!(
        world
            .objects
            .get_component::<Vitals>(&out_of_band)
            .is_some_and(|v| !v.dead),
        "a box outside the band is not opened"
    );
    assert!(
        world
            .objects
            .get_component::<AggroList>(&out_of_band)
            .and_then(|a| a.0.get(&CASTER).map(|i| i.hate))
            .unwrap_or(0.0)
            > 0.0,
        "it turns on the caster instead"
    );
}

/// An unlocked chest pays no exp and keeps its own drop list. A chest that was beaten to
/// death uses the list of another npc id, or its own if that id has no template.
#[test]
fn a_smashed_chest_and_an_unlocked_one_do_not_share_a_drop_table() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    world
        .data
        .skill_data
        .insert_for_test(cc_skill(9405, SkillEffect::OpenChest, "NONE"));
    // The test data has an empty experience table and its chest gives no exp, so both need
    // real values here.
    world.data.experience =
        crate::data::ExperienceData::from_table(vec![0, 0, 1000, 2000, 3000, 4000, 5000], 6);
    let chest = NPC_OID;
    add_test_npc(&mut world, chest, 18265, "Chest", 25, 100, 0, 0);
    {
        let mut t = world.data.npc_data.get(18265).cloned().expect("Chest");
        t.exp = 500.0;
        t.sp = 50.0;
        world.data.npc_data.insert_for_test(t);
    }
    let template = world
        .data
        .npc_data
        .get(18265)
        .cloned()
        .expect("18265 is a Chest on this dist");

    // A smashed chest 18265 uses the drops of npc 21801 (18265 + 3536). The test data has
    // no such npc yet.
    assert!(
        world.data.npc_data.get(21801).is_none(),
        "the remap target does not exist on this dist — recorded, not assumed"
    );
    assert!(
        crate::game_loop::death::chest_drop_template_for_test(&world, chest, &template).is_none(),
        "so a smashed chest falls back to its own list"
    );

    // With a template for 21801 the redirect becomes visible.
    register_npc_kind(&mut world, 21801, "Monster");
    assert_eq!(
        crate::game_loop::death::chest_drop_template_for_test(&world, chest, &template)
            .map(|t| t.id),
        Some(21801),
        "a chest that was not unlocked rolls 21801's drop list, not its own"
    );

    // Unlock it, and the swap stops applying at all.
    let exp_before = world
        .objects
        .get_component::<Player>(&CASTER)
        .map(|p| p.exp)
        .unwrap_or(0);
    let chest_level = effects::creature_level_for_test(&world, chest);
    set_level(&mut world, CASTER, chest_level);
    land(&mut world, 9405, chest);
    assert!(
        crate::game_loop::death::chest_drop_template_for_test(&world, chest, &template).is_none(),
        "an unlocked chest always rolls its own list"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&CASTER)
            .map(|p| p.exp)
            .unwrap_or(0),
        exp_before,
        "and pays no exp — `setMustRewardExpSp(false)`"
    );
}
