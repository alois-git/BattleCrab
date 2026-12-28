//! CT_0 fishing (`game_loop::activities::fishing`): the cast, the bite, the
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
/// Baby Duck Rod (damage 20, level 20 → ×2.0) with Fishing Expertise 1
/// (`fishingExpertise` 1 + 0.66) and Pumping/Reeling 1 (power 0.66).
const PUMP_DAMAGE: i32 = 44;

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
    }
}

/// A level-`level` player at the origin, facing east over a fishing pond,
/// rod in hand, ten low-grade green lures hooked, and the four fishing
/// skills at level 1.
fn fishing_world(level: i32) -> (World, UnboundedReceiver<bytes::Bytes>, db::CmdRx) {
    let (mut world, _tx, db_rx, _link) = test_world();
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

/// Cast with every roll at its lowest: the bob 90 units out, a level-1
/// swift fish (Small Nimble Green Fish).
fn cast(world: &mut World) {
    // distance, fish level, fish group, fish pick
    world.force_rolls([0, 0, 0, 0]);
    fishing::cast_line(world, PLAYER);
}

/// Cast, wait the 10 s for the first bite check and take the bite, on a
/// resting fish (mode 0).
fn hook_a_fish(world: &mut World) {
    cast(world);
    // the bite check, then the fish's starting mode
    world.force_rolls([0, 0]);
    advance_ticks(world, 100);
    assert_eq!(fish_hp(world), Some(100), "the fight is on");
}

fn pump(world: &mut World) {
    world.force_roll(0); // not resisted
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
        Some((90, 0, WATER_SURFACE_Z))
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
    assert_eq!(&start[11..15], &90i32.to_le_bytes());
    assert_eq!(&start[19..23], &WATER_SURFACE_Z.to_le_bytes());
    assert_eq!(start[23], 0);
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
        sm_ids::BAITS_HAVE_BEEN_LOST_BECAUSE_THE_FISH_GOT_AWAY
    ));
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

    pump(&mut world);
    // The last pump: hp 0, the win, no monster (roll 50 > 5 %).
    world.force_rolls([0, 50]);
    combat::apply_fishing_move(&mut world, PLAYER, combat::FishingMove::Pumping, 0.66, 1);

    assert!(!fishing::is_fishing(&world, PLAYER));
    let inv = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    assert_eq!(
        inv.count_of(SMALL_NIMBLE_GREEN_FISH),
        1,
        "the fish is caught"
    );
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
    world.force_roll(0);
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
    // (20 + 1.66 + 0.66) × 2.0 × 2 = 89.28.
    assert_eq!(fish_hp(&world), Some(100 - 89));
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
fn below_level_six_a_won_fight_brings_in_nothing() {
    // CT_0 hands out the fish only inside the monster-table branch, and no
    // row covers levels 1 to 5 (kept).
    let (mut world, _rx, _db) = fishing_world(5);
    hook_a_fish(&mut world);
    pump(&mut world);
    pump(&mut world);
    pump(&mut world);
    assert!(!fishing::is_fishing(&world, PLAYER));
    let inv = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    assert_eq!(inv.count_of(SMALL_NIMBLE_GREEN_FISH), 0);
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
    pump(&mut world);
    pump(&mut world);
    // The last pump, then the monster roll (0 ≤ 5 %).
    world.force_rolls([0, 0]);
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
    advance_ticks(&mut world, 21);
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

#[test]
fn the_championship_ranks_catches_and_crowns_the_week() {
    let (mut world, mut rx, _db) = fishing_world(10);
    world.cfg.general.alt_fish_championship_enabled = true;
    world.cfg.general.alt_fish_championship_reward_item = 57;
    world.cfg.general.alt_fish_championship_rewards = [800000, 500000, 300000, 200000, 100000];
    drain(&mut rx);

    // 60 + 15 = 75, + 0.5: 75.5 cm.
    world.force_rolls([15, 500]);
    championship::new_fish(&mut world, PLAYER, GREEN_LURE_LOW);
    assert_eq!(world.fish_championship.tmp_players.len(), 1);
    assert_eq!(world.fish_championship.tmp_players[0].length, 75.5);
    assert!(has_sm(
        &drain(&mut rx),
        sm_ids::BECAUSE_OF_THE_SIZE_OF_FISH_CAUGHT_YOU_WILL_BE_REGISTERED_IN_THE_RANKING
    ));
    // A shorter catch does not replace the entry.
    world.force_rolls([0, 0]);
    championship::new_fish(&mut world, PLAYER, GREEN_LURE_LOW);
    assert_eq!(world.fish_championship.tmp_players[0].length, 75.5);

    let seq = world.fish_championship.finish_seq;
    world.fish_championship.end_date_ms = 1_797_935_415_123;
    championship::handle_finish(&mut world, seq);
    assert!(world.fish_championship.tmp_players.is_empty());
    assert_eq!(world.fish_championship.win_players[0].reward_type, 1);
    // Tuesday of the week six days on, 19:00 (UTC), the milliseconds kept.
    assert_eq!(world.fish_championship.end_date_ms, 1_798_570_800_123);
    assert!(world.fish_championship.is_winner("P100"));

    let npc = fisherman_beside(&mut world);
    let adena_before = world
        .objects
        .get_component::<Inventory>(&PLAYER)
        .unwrap()
        .count_of(57);
    assert!(fisherman::npc_bypass(
        &mut world,
        CID,
        PLAYER,
        npc,
        "FishingReward"
    ));
    let adena = world
        .objects
        .get_component::<Inventory>(&PLAYER)
        .unwrap()
        .count_of(57);
    assert_eq!(adena - adena_before, 800000);
    // Once only.
    fisherman::npc_bypass(&mut world, CID, PLAYER, npc, "FishingReward");
    let again = world
        .objects
        .get_component::<Inventory>(&PLAYER)
        .unwrap()
        .count_of(57);
    assert_eq!(again, adena);
}

#[test]
fn lengths_print_like_java_doubles() {
    assert_eq!(championship::java_double(75.0), "75.0");
    assert_eq!(championship::java_double(75.123), "75.123");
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
        world
            .objects
            .get_component::<fishing::FishingSession>(&PLAYER)
            .unwrap()
            .fish
            .fish_level
    };
    assert_eq!(caught_level(false), EXPERTISE_LEVEL);
    assert_eq!(caught_level(true), GREEN_FISH_LEVEL);
}
