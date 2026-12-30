//! Fishing (`game_loop::activities::fishing`): the cast, the bite, the
//! pumping/reeling fight, the catch or the monster, the Fisherman's skills,
//! the championship and the actions refused while fishing.

use super::*;
use crate::data::zone_data::{Zone, ZoneKind};
use crate::game_loop::activities::fishing::{self, championship, combat, fisherman};
use crate::model::components::combat::Immobilized;
use crate::model::inventory::PaperdollSlot;
use crate::network::server_packets::{opcodes, sm_ids};

const CID: u32 = 1;
const PLAYER: i32 = 100;
const ROD_OID: i32 = 9001;
const LURE_OID: i32 = 9002;
const SHOT_OID: i32 = 9003;
const ADENA_OID: i32 = 9004;
const BABY_DUCK_ROD: i32 = 6529;
const GREEN_LURE_LOW: i32 = 6519;
const FISHING_SHOT_NG: i32 = 6535;
const SMALL_NIMBLE_GREEN_FISH: i32 = 6411;
const WATER_SURFACE_Z: i32 = -100;
/// A game-time noon: the low-grade green lure is a day lure.
const NOON_MS: i64 = 720 * 10_000;
const MIDNIGHT_MS: i64 = 0;
/// Baby Duck Rod: damage 20 × (power 0.66 of the mastery + 0.66 of the move).
const PUMP_DAMAGE: i32 = 26;
/// 20 s, divided by the 1.1 of the low-grade lure.
const TICKS_UNTIL_BITE: u64 = 182;
/// The rolls of a cast: something bites, a swift fish, of the level of the mastery,
/// the first of the table, after the average wait.
const SWIFT_FISH_CAST: [i32; 5] = [0, 1140, 0, 0, 3];
const RESTS: i32 = 99;
const NOT_RESISTED: i32 = 50;
const NO_MONSTER: i32 = 50;

fn zone(kind: ZoneKind, name: &str, max_z: i32) -> Zone {
    Zone {
        id: 0,
        name: name.to_string(),
        kind,
        territory: Territory {
            form: crate::data::spawn_data::ZoneForm::Cuboid {
                x1: -2000,
                x2: 2000,
                y1: -2000,
                y2: 2000,
            },
            min_z: -1000,
            max_z,
        },
        castle_id: 0,
        clan_hall_id: 0,
        town_id: 0,
        effect: None,
        damage: None,
        swamp: None,
        condition: None,
        mother_tree: None,
        no_restart: None,
    }
}

/// A level-`level` player at the origin, facing east over a fishing pond,
/// rod in hand, ten low-grade green lures hooked, and the four fishing
/// skills at level 1.
fn fishing_world(level: i32) -> (World, UnboundedReceiver<bytes::Bytes>, db::CmdRx) {
    let (mut world, _tx, db_rx, _link) = test_world();
    world.data.root = crate::data::DIST_GAME.to_string();
    world.data.item_data = crate::data::dist::items_owned();
    world.data.skill_data = crate::data::dist::skills_owned();
    world.data.skill_trees = crate::data::dist::skill_trees_owned();
    world.data.interlude_fishing =
        crate::data::interlude_fishing_data::InterludeFishingData::load_from(
            crate::data::DIST_GAME,
        );
    world
        .data
        .zone_data
        .insert(zone(ZoneKind::Fishing, "fishing_place_1", 1000));
    world
        .data
        .zone_data
        .insert(zone(ZoneKind::Water, "pond", WATER_SURFACE_Z));
    world.forced_now_millis = Some(NOON_MS);
    let general = &mut world.cfg.general;
    general.alt_fish_championship_enabled = true;
    general.alt_fish_championship_reward_item = 57;
    general.alt_fish_championship_rewards = [800_000, 500_000, 300_000, 200_000, 100_000];
    // Item object ids for the catches and rewards.
    world.id_pool = 0x4300_0000..0x4300_0100;
    let rx = ingame_player(&mut world, CID, PLAYER, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = level;
    give_item(&mut world, PLAYER, ROD_OID, BABY_DUCK_ROD, 1);
    give_item(&mut world, PLAYER, LURE_OID, GREEN_LURE_LOW, 10);
    {
        let World { objects, data, .. } = &mut world;
        objects
            .get_component_mut::<Inventory>(&PLAYER)
            .unwrap()
            .equip_item(&data.item_data, ROD_OID);
    }
    assert!(fishing::hook_lure(&mut world, PLAYER, LURE_OID));
    {
        let book = &mut world
            .objects
            .get_component_mut::<SkillBook>(&PLAYER)
            .unwrap()
            .0;
        for id in [1312, 1313, 1314, 1315] {
            book.insert(id, 1);
        }
    }
    crate::game_loop::stats::passive_skills::recompute_conditioned_passives(&mut world, PLAYER);
    (world, rx, db_rx)
}

fn lures_left(world: &World) -> i64 {
    world
        .objects
        .get_component::<Inventory>(&PLAYER)
        .unwrap()
        .count_of(GREEN_LURE_LOW)
}

fn fish_hp(world: &World) -> Option<i32> {
    world
        .objects
        .get_component::<fishing::FishingSession>(&PLAYER)
        .and_then(|s| s.combat.as_ref().map(|c| c.cur_hp))
}

/// Cast for a Small Nimble Green Fish.
fn cast(world: &mut World) {
    world.force_rolls(SWIFT_FISH_CAST);
    fishing::cast_line(world, PLAYER);
}

/// Cast and wait for the bite of a resting fish.
fn hook_a_fish(world: &mut World) {
    cast(world);
    world.force_roll(RESTS);
    advance_ticks(world, TICKS_UNTIL_BITE);
    assert_eq!(fish_hp(world), Some(100), "the fight is on");
}

fn catch_the_fish(world: &mut World) {
    while fish_hp(world) > Some(PUMP_DAMAGE) {
        pump(world);
    }
    world.force_rolls([NOT_RESISTED, NO_MONSTER]);
    combat::apply_fishing_move(world, PLAYER, combat::FishingMove::Pumping, 0.66, 1);
    assert!(!fishing::is_fishing(world, PLAYER));
}

fn fish_caught(world: &World) -> i64 {
    let inv = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    inv.count_of(SMALL_NIMBLE_GREEN_FISH)
}

fn pump(world: &mut World) {
    world.force_roll(NOT_RESISTED);
    combat::apply_fishing_move(world, PLAYER, combat::FishingMove::Pumping, 0.66, 1);
}

#[test]
fn casting_puts_the_bob_on_the_water_and_spends_a_lure() {
    let (mut world, mut rx, _db) = fishing_world(10);
    drain(&mut rx);
    cast(&mut world);

    assert!(fishing::is_fishing(&world, PLAYER));
    assert!(world.objects.has_component::<Immobilized>(&PLAYER));
    assert_eq!(
        fishing::bait_location(&world, PLAYER),
        Some((300, 0, WATER_SURFACE_Z + 10))
    );
    assert_eq!(lures_left(&world), 9);
    let out = drain(&mut rx);
    assert!(has_sm(&out, sm_ids::YOU_CAST_YOUR_LINE_AND_START_TO_FISH));
    let start = out
        .iter()
        .find(|p| is_ex(p, opcodes::EX_FISHING_START))
        .expect("ExFishingStart");
    // object id, fish group 1 (swift), the bob, a day lure
    assert_eq!(&start[3..7], &PLAYER.to_le_bytes());
    assert_eq!(&start[7..11], &1i32.to_le_bytes());
    assert_eq!(&start[11..15], &300i32.to_le_bytes());
    assert_eq!(&start[19..23], &(WATER_SURFACE_Z + 10).to_le_bytes());
    assert_eq!(start[23], 0);
    assert_eq!(start[24], 1, "the ranking button");
}

#[test]
fn a_cast_needs_a_rod_a_lure_and_water() {
    let (mut world, mut rx, _db) = fishing_world(10);
    drain(&mut rx);
    // No water under the bob: the pond is replaced by dry land.
    world.data.zone_data = Default::default();
    world
        .data
        .zone_data
        .insert(zone(ZoneKind::Fishing, "fishing_place_1", 1000));
    cast(&mut world);
    assert!(has_sm(&drain(&mut rx), sm_ids::YOU_CAN_T_FISH_HERE));
    assert_eq!(lures_left(&world), 10, "nothing is spent");

    // Taking the rod off takes the lure with it (`BowCrossRodListener`).
    crate::game_loop::items::unequip_if_worn(&mut world, CID, PLAYER, ROD_OID);
    let inv = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    assert_eq!(inv.paperdoll_object_id(PaperdollSlot::LHand), 0);
    drain(&mut rx);
    fishing::cast_line(&mut world, PLAYER);
    assert!(has_sm(
        &drain(&mut rx),
        sm_ids::YOU_DO_NOT_HAVE_A_FISHING_POLE_EQUIPPED
    ));

    // Rod back on, no lure hooked.
    {
        let World { objects, data, .. } = &mut world;
        objects
            .get_component_mut::<Inventory>(&PLAYER)
            .unwrap()
            .equip_item(&data.item_data, ROD_OID);
    }
    fishing::cast_line(&mut world, PLAYER);
    assert!(has_sm(
        &drain(&mut rx),
        sm_ids::YOU_MUST_PUT_BAIT_ON_YOUR_HOOK_BEFORE_YOU_CAN_FISH
    ));
    assert!(!fishing::is_fishing(&world, PLAYER));
}

#[test]
fn casting_again_cancels_the_fishing() {
    let (mut world, mut rx, _db) = fishing_world(10);
    cast(&mut world);
    drain(&mut rx);
    fishing::cast_line(&mut world, PLAYER);
    let out = drain(&mut rx);
    assert!(has_sm(
        &out,
        sm_ids::YOUR_ATTEMPT_AT_FISHING_HAS_BEEN_CANCELLED
    ));
    assert!(out.iter().any(|p| is_ex(p, opcodes::EX_FISHING_END)));
    assert!(!fishing::is_fishing(&world, PLAYER));
    assert!(!world.objects.has_component::<Immobilized>(&PLAYER));
}

#[test]
fn pumping_a_resting_fish_wins_the_fight() {
    let (mut world, mut rx, _db) = fishing_world(10);
    hook_a_fish(&mut world);
    drain(&mut rx);

    pump(&mut world);
    assert_eq!(fish_hp(&world), Some(100 - PUMP_DAMAGE));
    let out = drain(&mut rx);
    assert!(has_sm(
        &out,
        sm_ids::YOUR_PUMPING_IS_SUCCESSFUL_CAUSING_S1_DAMAGE
    ));
    let regen = out
        .iter()
        .find(|p| is_ex(p, opcodes::EX_FISHING_HP_REGEN))
        .expect("ExFishingHpRegen");
    // good use 1 (success), animation 1 (pumping)
    assert_eq!((regen[15], regen[16], regen[17]), (0, 1, 1));

    catch_the_fish(&mut world);
    assert_eq!(fish_caught(&world), 1);
    let out = drain(&mut rx);
    assert!(has_sm(&out, sm_ids::YOU_CAUGHT_SOMETHING));
    let end = out
        .iter()
        .find(|p| is_ex(p, opcodes::EX_FISHING_END))
        .expect("ExFishingEnd");
    assert_eq!(end[7], 1, "won");
}

#[test]
fn reeling_a_resting_fish_heals_it() {
    let (mut world, mut rx, _db) = fishing_world(10);
    hook_a_fish(&mut world);
    drain(&mut rx);
    world.force_roll(NOT_RESISTED);
    combat::apply_fishing_move(&mut world, PLAYER, combat::FishingMove::Reeling, 0.66, 1);
    assert_eq!(fish_hp(&world), Some(100 + PUMP_DAMAGE));
    assert!(has_sm(
        &drain(&mut rx),
        sm_ids::YOU_FAILED_TO_REEL_THAT_FISH_IN_FURTHER_AND_IT_REGAINS_S1_HP
    ));
}

#[test]
fn a_fishing_shot_doubles_the_damage_once() {
    let (mut world, _rx, _db) = fishing_world(10);
    give_item(&mut world, PLAYER, SHOT_OID, FISHING_SHOT_NG, 5);
    hook_a_fish(&mut world);
    assert!(crate::game_loop::items::charge_fish_shot(
        &mut world,
        PLAYER,
        FISHING_SHOT_NG
    ));
    let inv = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    assert_eq!(inv.count_of(FISHING_SHOT_NG), 4);
    pump(&mut world);
    // 20 × 1.32 × 2 = 52.8.
    assert_eq!(fish_hp(&world), Some(100 - 52));
    let charged = world
        .objects
        .get_component::<Player>(&PLAYER)
        .unwrap()
        .is_charged_shot(crate::model::ShotType::FishSoulshots);
    assert!(!charged, "the shot is spent by the pump");
}

#[test]
fn the_fish_spits_the_hook_when_the_time_runs_out() {
    let (mut world, mut rx, _db) = fishing_world(10);
    hook_a_fish(&mut world);
    drain(&mut rx);
    // 24 s of fight, then the tick that finds the time spent.
    advance_ticks(&mut world, 26 * 10);
    assert!(!fishing::is_fishing(&world, PLAYER));
    let out = drain(&mut rx);
    assert!(has_sm(
        &out,
        sm_ids::THAT_FISH_IS_MORE_DETERMINED_THAN_YOU_ARE_IT_SPIT_THE_HOOK
    ));
    let end = out
        .iter()
        .find(|p| is_ex(p, opcodes::EX_FISHING_END))
        .expect("ExFishingEnd");
    assert_eq!(end[7], 0, "lost");
    let inv = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    assert_eq!(inv.count_of(SMALL_NIMBLE_GREEN_FISH), 0);
}

#[test]
fn below_level_six_a_won_fight_always_brings_in_the_fish() {
    let (mut world, _rx, _db) = fishing_world(5);
    hook_a_fish(&mut world);
    catch_the_fish(&mut world);
    assert_eq!(fish_caught(&world), 1);
}

#[test]
fn a_normal_lure_catches_fish_at_night() {
    let (mut world, _rx, _db) = fishing_world(10);
    world.forced_now_millis = Some(MIDNIGHT_MS);
    hook_a_fish(&mut world);
    catch_the_fish(&mut world);
    assert_eq!(fish_caught(&world), 1);
}

/// Swaps the lure on the hook.
fn hook(world: &mut World, lure: i32) {
    let object_id = LURE_OID + 100;
    give_item(world, PLAYER, object_id, lure, 100);
    assert!(fishing::hook_lure(world, PLAYER, object_id));
}

fn hooked_fish(world: &World) -> Option<&crate::data::interlude_fishing_data::Fish> {
    let session = world
        .objects
        .get_component::<fishing::FishingSession>(&PLAYER);
    session.unwrap().fish.as_ref()
}

#[test]
fn a_night_lure_catches_night_fish_and_nothing_by_day() {
    const GREEN_NIGHT_LURE: i32 = 8505;
    const HARD_FISH: i32 = 2;
    let (mut world, mut rx, _db) = fishing_world(10);
    hook(&mut world, GREEN_NIGHT_LURE);
    world.forced_now_millis = Some(MIDNIGHT_MS);
    world.force_roll(0);
    fishing::cast_line(&mut world, PLAYER);
    assert_eq!(hooked_fish(&world).unwrap().fish_grade, HARD_FISH);
    fishing::cast_line(&mut world, PLAYER);

    world.forced_now_millis = Some(NOON_MS);
    fishing::cast_line(&mut world, PLAYER);
    assert!(hooked_fish(&world).is_none());
    drain(&mut rx);
    advance_ticks(&mut world, 300);
    let reason = sm_ids::BAITS_HAVE_BEEN_LOST_BECAUSE_THE_FISH_GOT_AWAY;
    assert!(has_sm(&drain(&mut rx), reason));
    assert!(!fishing::is_fishing(&world, PLAYER));
}

#[test]
fn a_prize_lure_can_bring_in_a_fish_box() {
    const PRIZE_LURE: i32 = 6528;
    const FISH_BOX: i32 = 3;
    let (mut world, _rx, _db) = fishing_world(10);
    hook(&mut world, PRIZE_LURE);
    // The last of the 3 × 1330 + 101 chances.
    world.force_rolls([0, 4090, 0, 0, 3]);
    fishing::cast_line(&mut world, PLAYER);
    assert_eq!(hooked_fish(&world).unwrap().fish_group_id, FISH_BOX);
}

#[test]
fn a_spot_fished_too_often_gives_almost_nothing() {
    const NO_BITE_AT_FISHED_OUT_SPOT: i32 = 10;
    let (mut world, _rx, _db) = fishing_world(10);
    const GREEN_LURE: i32 = 6520;
    hook(&mut world, GREEN_LURE);
    for _ in 0..61 {
        cast(&mut world);
        assert!(hooked_fish(&world).is_some());
        fishing::cast_line(&mut world, PLAYER);
    }
    world.force_roll(NO_BITE_AT_FISHED_OUT_SPOT);
    fishing::cast_line(&mut world, PLAYER);
    assert!(hooked_fish(&world).is_none());
    fishing::cast_line(&mut world, PLAYER);

    // Another spot, more than 1000 units away.
    world
        .objects
        .get_component_mut::<Position>(&PLAYER)
        .unwrap()
        .x = -1500;
    cast(&mut world);
    assert!(hooked_fish(&world).is_some());
}

#[test]
fn death_and_teleport_end_the_fishing() {
    let is_free = |world: &World| {
        !fishing::is_fishing(world, PLAYER) && !world.objects.has_component::<Immobilized>(&PLAYER)
    };
    let (mut world, mut rx, _db) = fishing_world(10);
    hook_a_fish(&mut world);
    drain(&mut rx);
    crate::game_loop::death::teleport_player(&mut world, PLAYER, 5000, 5000, 0);
    assert!(is_free(&world));
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| is_ex(p, opcodes::EX_FISHING_END))
    );

    let (mut world, _rx, _db) = fishing_world(10);
    hook_a_fish(&mut world);
    crate::game_loop::death::player_do_die(&mut world, PLAYER, PLAYER);
    assert!(is_free(&world));
}

#[test]
fn the_wait_and_the_moods_come_from_the_fish() {
    let (mut world, _rx, _db) = fishing_world(10);
    hook_a_fish(&mut world);
    let mode = |world: &World| {
        let session = world
            .objects
            .get_component::<fishing::FishingSession>(&PLAYER);
        session.unwrap().combat.as_ref().unwrap().mode
    };
    // This fish changes its mind every 5 s, with a 50 % chance to fight.
    for _ in 0..5 {
        assert_eq!(mode(&world), 0);
        world.force_rolls([49, 0]);
        advance_ticks(&mut world, 10);
    }
    assert_eq!(mode(&world), 1);
    // It regains 4 HP each second.
    world.force_rolls([0, 0]);
    advance_ticks(&mut world, 10);
    assert_eq!(fish_hp(&world), Some(104));
}

/// Four levels above the mastery cost 10 %, and a rod above the player's grade half.
#[test]
fn a_move_above_the_mastery_and_a_rod_above_the_grade_do_less() {
    let hp_after_move = |move_level: i32, weapon_penalty: i32| {
        let (mut world, _rx, _db) = fishing_world(10);
        hook_a_fish(&mut world);
        let penalty = crate::model::components::stats::ExpertisePenalty {
            weapon: weapon_penalty,
            ..Default::default()
        };
        world.objects.add_components(&PLAYER, penalty);
        world.force_roll(NOT_RESISTED);
        combat::apply_fishing_move(
            &mut world,
            PLAYER,
            combat::FishingMove::Pumping,
            1.34,
            move_level,
        );
        fish_hp(&world)
    };
    // 20 × (0.66 + 1.34) = 40.
    assert_eq!(hp_after_move(3, 0), Some(100 - 40));
    assert_eq!(hp_after_move(5, 0), Some(100 - 36));
    assert_eq!(hp_after_move(3, 1), Some(100 - 20));
}

#[test]
fn a_won_fight_can_pull_out_a_monster_that_attacks_the_fisher() {
    let (mut world, mut rx, _db) = fishing_world(10);
    let mut frog = crate::data::npc_data::default_template(18319);
    frog.type_name = "Monster".into();
    frog.level = 10;
    world.data.npc_data.insert_for_test(frog);
    world.quests = std::sync::Arc::new(crate::scripts::build_registry(Vec::new(), Vec::new()));
    hook_a_fish(&mut world);
    for _ in 0..3 {
        pump(&mut world);
    }
    const MONSTER: i32 = 4;
    world.force_rolls([NOT_RESISTED, MONSTER]);
    combat::apply_fishing_move(&mut world, PLAYER, combat::FishingMove::Pumping, 0.66, 1);
    assert!(has_sm(
        &drain(&mut rx),
        sm_ids::YOU_CAUGHT_SOMETHING_SMELLY_AND_SCARY_MAYBE_YOU_SHOULD_THROW_IT_BACK
    ));
    let frog = npcs_of(&mut world, 18319);
    assert_eq!(frog.len(), 1, "a Caught Frog surfaces");
    let frog = frog[0];
    let inv = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    assert_eq!(inv.count_of(SMALL_NIMBLE_GREEN_FISH), 0);

    // WarriorFishingBlock: two seconds on, the frog taunts and attacks.
    drain(&mut rx);
    advance_ticks(&mut world, 21);
    let words: Vec<String> = drain(&mut rx)
        .iter()
        .filter(|p| p[0] == opcodes::NPC_SAY)
        .map(|p| String::from_utf16_lossy(&utf16_units(&p[13..])))
        .collect();
    assert_eq!(words.len(), 1);
    assert!(words[0].contains("P100"), "{words:?}");
    assert!(!words[0].contains("$s1"), "{words:?}");
    assert_eq!(hate_on(&world, frog, PLAYER), 2000.0);
}

#[test]
fn only_fishing_skills_and_shots_while_fishing() {
    let (mut world, mut rx, _db) = fishing_world(10);
    world
        .objects
        .get_component_mut::<SkillBook>(&PLAYER)
        .unwrap()
        .0
        .insert(1177, 1);
    cast(&mut world);
    drain(&mut rx);

    use_magic(&mut world, CID, PLAYER, 1177, false, false);
    assert!(has_sm(
        &drain(&mut rx),
        sm_ids::ONLY_FISHING_SKILLS_MAY_BE_USED_AT_THIS_TIME
    ));

    // Pumping before the bite: refused before the reuse delay.
    use_magic(&mut world, CID, PLAYER, 1313, false, false);
    assert!(has_sm(
        &drain(&mut rx),
        sm_ids::YOU_MAY_ONLY_USE_THE_PUMPING_SKILL_WHILE_YOU_ARE_FISHING
    ));

    // Items: only the fishing shots.
    items::handle_use_item(&mut world, CID, &use_item_body(LURE_OID));
    assert!(has_sm(
        &drain(&mut rx),
        sm_ids::YOU_CANNOT_DO_THAT_WHILE_FISHING_3
    ));

    assert_eq!(
        crate::game_loop::combat::duel::can_duel(&world, PLAYER),
        Err(sm_ids::S1_CANNOT_DUEL_BECAUSE_S1_IS_CURRENTLY_FISHING)
    );
}

fn fisherman_beside(world: &mut World) -> i32 {
    add_test_npc(world, NPC_OID, 31562, "Fisherman", 70, 0, 0, 0);
    world.objects.add_components(&PLAYER, LastFolkNpc(NPC_OID));
    NPC_OID
}

fn acquire_body(id: i32, level: i32, kind: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(id);
    w.write_i32(level);
    w.write_i32(kind);
    w.into_bytes()
}

#[test]
fn the_fisherman_teaches_the_fishing_tree() {
    let (mut world, mut rx, _db) = fishing_world(1);
    world
        .objects
        .get_component_mut::<SkillBook>(&PLAYER)
        .unwrap()
        .0
        .clear();
    give_item(&mut world, PLAYER, ADENA_OID, 57, 5000);
    let npc = fisherman_beside(&mut world);
    drain(&mut rx);

    assert!(fisherman::npc_bypass(
        &mut world,
        CID,
        PLAYER,
        npc,
        "FishSkillList"
    ));
    let out = drain(&mut rx);
    assert!(
        out.iter().any(|p| p[0] == opcodes::ACQUIRE_SKILL_LIST),
        "the fishing skill list"
    );

    let fishing_type = crate::network::enter_world::acquire_skill_type::FISHING;
    handle_request_acquire_skill(&mut world, CID, &acquire_body(1312, 1, fishing_type));
    assert!(knows(&world, 1312, PLAYER));
    let inv = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    assert_eq!(inv.count_of(57), 4000, "the 1000 adena fee");
    assert!(has_sm(&drain(&mut rx), sm_ids::YOU_HAVE_EARNED_S1_2));

    // A level the player has not reached, and a level skipped: refused.
    handle_request_acquire_skill(&mut world, CID, &acquire_body(1315, 2, fishing_type));
    handle_request_acquire_skill(&mut world, CID, &acquire_body(1313, 3, fishing_type));
    assert!(!knows(&world, 1315, PLAYER));
    assert!(!knows(&world, 1313, PLAYER));

    // Expand Dwarven Craft is for Dwarves only.
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = 10;
    give_item(&mut world, PLAYER, ADENA_OID + 1, 7609, 2000);
    handle_request_acquire_skill(&mut world, CID, &acquire_body(1368, 1, fishing_type));
    assert!(!knows(&world, 1368, PLAYER));
}

#[test]
fn the_fishing_tree_lists_the_next_levels_only() {
    let trees = crate::data::dist::skill_trees();
    let known: std::collections::HashMap<i32, i32> = [(1315, 1)].into_iter().collect();
    let human = Some(crate::enums::Race::Human);
    let ids: Vec<(i32, i32)> = trees
        .available_fishing_skills(human, 4, &known)
        .iter()
        .map(|s| (s.skill_id, s.skill_level))
        .collect();
    assert!(ids.contains(&(1312, 1)));
    assert!(ids.contains(&(1315, 2)));
    assert!(ids.contains(&(1313, 1)));
    assert!(!ids.contains(&(1315, 1)), "known already");
    assert!(!ids.iter().any(|&(id, _)| id == 1368), "Dwarves only");
    assert_eq!(trees.min_level_for_new_fishing_skill(4), 5);
    let dwarf = trees.available_fishing_skills(Some(crate::enums::Race::Dwarf), 5, &known);
    assert!(dwarf.iter().any(|s| s.skill_id == 1368));
}

fn small_green_fish(world: &World) -> crate::data::interlude_fishing_data::Fish {
    world.data.interlude_fishing.fish_for(1, 1)[0].clone()
}

fn adena(world: &World) -> i64 {
    let inv = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    inv.count_of(57)
}

fn html_text(packets: &[Vec<u8>]) -> String {
    packets
        .iter()
        .filter_map(|packet| decode_any_html(packet))
        .collect()
}

fn utf16_units(bytes: &[u8]) -> Vec<u16> {
    let units = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|unit_bytes| u16::from_le_bytes(*unit_bytes));
    units.take_while(|&unit| unit != 0).collect()
}

/// One fish in ten counts, three in ten with a prize lure, which also adds 3 cm.
#[test]
fn few_fish_count_for_the_championship() {
    const PRIZE_LURE: i32 = 8484;
    let (mut world, _rx, _db) = fishing_world(10);
    let fish = small_green_fish(&world);
    world.force_roll(10);
    championship::new_fish(&mut world, PLAYER, GREEN_LURE_LOW, &fish);
    assert!(world.fish_championship.this_week.is_empty());
    world.force_rolls([9, 15_500]);
    championship::new_fish(&mut world, PLAYER, GREEN_LURE_LOW, &fish);
    world.force_rolls([29, 15_500]);
    championship::new_fish(&mut world, PLAYER, PRIZE_LURE, &fish);
    let lengths: Vec<f64> = world
        .fish_championship
        .this_week
        .iter()
        .map(|f| f.length)
        .collect();
    assert_eq!(lengths, [78.5, 75.5]);
}

#[test]
fn one_fisher_can_win_several_places_and_claims_them_once() {
    let (mut world, mut rx, mut db_rx) = fishing_world(10);
    let fish = small_green_fish(&world);
    for length_roll in [1000, 15_500, 0, 20_000, 3000, 2000] {
        world.force_rolls([0, length_roll]);
        championship::new_fish(&mut world, PLAYER, GREEN_LURE_LOW, &fish);
    }
    let lengths: Vec<f64> = world
        .fish_championship
        .this_week
        .iter()
        .map(|f| f.length)
        .collect();
    assert_eq!(lengths, [80.0, 75.5, 63.0, 62.0, 61.0]);

    // The button of the fishing window shows the table at once.
    drain(&mut rx);
    championship::show_this_week(&mut world, PLAYER);
    let page = html_text(&drain(&mut rx));
    assert!(page.contains("P100") && page.contains("80.0"));
    assert!(!page.contains("null") && !page.contains('%'));

    let seq = world.fish_championship.finish_seq;
    championship::handle_finish(&mut world, seq);
    assert!(world.fish_championship.this_week.is_empty());

    let npc = fisherman_beside(&mut world);
    drain(&mut rx);
    fisherman::npc_bypass(&mut world, CID, PLAYER, npc, "FishingChampionship");
    let page = html_text(&drain(&mut rx));
    let claim = format!("npc_{npc}_FishingReward");
    assert!(page.contains(&claim), "{page}");

    drain_db(&mut db_rx);
    handle_request_bypass_to_server(&mut world, CID, &bypass_body(&claim));
    assert_eq!(
        adena(&world),
        800_000 + 500_000 + 300_000 + 200_000 + 100_000
    );
    let saved = drain_db(&mut db_rx);
    let is_player_saved = |c: &db::DbCommand| matches!(c, db::DbCommand::StorePlayer { .. });
    assert!(saved.iter().any(is_player_saved), "the prize is saved");
    let is_claim_saved = |c: &db::DbCommand| matches!(c, db::DbCommand::SaveFishingChampionship { rows } if rows.iter().all(|r| r.2 == 2));
    assert!(saved.iter().any(is_claim_saved), "and so is the claim");

    fisherman::npc_bypass(&mut world, CID, PLAYER, npc, "FishingReward");
    assert_eq!(adena(&world), 1_900_000);
}

#[test]
fn lengths_always_show_a_decimal() {
    assert_eq!(championship::length_text(75.0), "75.0");
    assert_eq!(championship::length_text(75.123), "75.123");
}

/// The week ends on Monday at 12:00 on the server's own clock.
#[test]
fn the_championship_week_ends_on_monday_noon() {
    const HOUR: i64 = 3_600_000;
    /// 2026-12-28 12:00 UTC, a Monday.
    const MONDAY_NOON: i64 = 1_798_459_200_000;
    const WEEK: i64 = 7 * 24 * HOUR;
    let next = championship::next_end_of_week;
    assert_eq!(next(MONDAY_NOON - 1), MONDAY_NOON);
    assert_eq!(next(MONDAY_NOON), MONDAY_NOON + WEEK);
    assert_eq!(next(MONDAY_NOON + 6 * 24 * HOUR), MONDAY_NOON + WEEK);
    crate::game_loop::time::set_test_zone_offset(HOUR);
    assert_eq!(next(MONDAY_NOON), MONDAY_NOON + WEEK - HOUR);
}

#[test]
fn a_green_fishermans_potion_lowers_the_level_of_the_fish() {
    const GREEN_POTION: i32 = 8193;
    const POTION_OID: i32 = 9005;
    const POTION_SKILL: i32 = 2274;
    const EXPERTISE_LEVEL: i32 = 5;
    // The green potion's power.
    const GREEN_FISH_LEVEL: i32 = 2;

    let caught_level = |drinks_potion: bool| {
        let (mut world, _rx, _db) = fishing_world(20);
        world
            .objects
            .get_component_mut::<SkillBook>(&PLAYER)
            .unwrap()
            .0
            .insert(fishing::FISHING_EXPERTISE_SKILL_ID, EXPERTISE_LEVEL);
        if drinks_potion {
            give_item(&mut world, PLAYER, POTION_OID, GREEN_POTION, 1);
            on_packet(&mut world, CID, use_item_packet(POTION_OID));
            advance_world(&mut world, 30);
            let has_potion_buff = world
                .objects
                .get_component::<Buffs>(&PLAYER)
                .is_some_and(|buffs| buffs.0.iter().any(|b| b.skill_id == POTION_SKILL));
            assert!(has_potion_buff);
            let potions_left = world
                .objects
                .get_component::<Inventory>(&PLAYER)
                .unwrap()
                .count_of(GREEN_POTION);
            assert_eq!(potions_left, 0);
        }
        cast(&mut world);
        hooked_fish(&world).unwrap().fish_level
    };
    assert_eq!(caught_level(false), EXPERTISE_LEVEL);
    assert_eq!(caught_level(true), GREEN_FISH_LEVEL);
}
