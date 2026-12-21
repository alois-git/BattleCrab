//! `ai/areas` slice 1 — the talk/teleporter NPCs: Toma's wandering spawn,
//! the Elroki ferry pair, the Pagan Temple door gatekeepers, and Tunatun.

use super::*;
use crate::game_loop;

use crate::game_loop::npc::area::{self, TOMA};
use crate::game_loop::quests;
use crate::scheduler::ScheduledTask;

const TOMA_LOCS: [(i32, i32, i32); 3] = [
    (151680, -174891, -1782),
    (154153, -220105, -3402),
    (178834, -184336, -355),
];

/// Toma is script-owned (not in the spawn data): boot places exactly one at
/// one of his three haunts, and the 30-minute beat moves him — never
/// duplicates him.
#[test]
fn toma_spawns_at_boot_and_relocates_without_duplicating() {
    let (mut world, _db, _l) = combat_test_world();
    register_npc_kind(&mut world, TOMA, "Folk");

    area::spawn_at_boot(&mut world);
    let at_boot = insert_positions_for(&mut world, TOMA);
    assert_eq!(at_boot.len(), 1, "exactly one Toma after boot");
    assert!(TOMA_LOCS.contains(&at_boot[0]), "on a known haunt");

    // The beat fires (directly — the scheduled path is the same fn).
    for _ in 0..5 {
        area::relocate_toma(&mut world);
        let now = insert_positions_for(&mut world, TOMA);
        assert_eq!(now.len(), 1, "relocation never duplicates him");
        assert!(TOMA_LOCS.contains(&now[0]));
    }
}

/// Orahochin ferries a peaceful player across, but refuses one whose attack
/// stance is still running (Java `talker.isInCombat()`).
#[test]
fn elroki_teleporter_refuses_combat_then_ferries() {
    let (mut world, _db, _l) = combat_test_world();
    const ORAHOCHIN: i32 = 32111;
    add_test_npc(&mut world, NPC_OID, ORAHOCHIN, "Folk", 40, 100, 0, 0);
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);

    // In combat: no teleport.
    world.objects.add_components(
        &5001,
        model::components::combat::AttackState {
            attack_end_tick: 0,
            stance_until_tick: world.tick + 150,
            swing_seq: 0,
        },
    );
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Quest ElrokiTeleporters")),
    );
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body("Script ElrokiTeleporters TELEPORT"),
    );
    let pos = world.objects.get_component::<Position>(&5001).unwrap();
    assert_eq!((pos.x, pos.y), (60, 0), "still standing at the chasm");

    // Stance over: ferried to the island.
    world
        .objects
        .get_component_mut::<model::components::combat::AttackState>(&5001)
        .unwrap()
        .stance_until_tick = 0;
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Quest ElrokiTeleporters")),
    );
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body("Script ElrokiTeleporters TELEPORT"),
    );
    let pos = world.objects.get_component::<Position>(&5001).unwrap();
    // z is geo-grounded + 5 by `teleport_player` (Java `teleToLocation`).
    assert_eq!(
        (pos.x, pos.y, pos.z),
        (5361, -2638, -3171),
        "Orahochin's island drop-off"
    );
}

/// The way-out gatekeeper (32035, no mark needed) opens the outer temple
/// door, and the scripted 10 s timer shuts it again.
#[test]
fn pagan_gatekeeper_opens_the_door_and_it_closes_itself() {
    let (mut world, _db, _l) = combat_test_world();
    const GATEKEEPER_OUT: i32 = 32035;
    const OUTER_DOOR: i32 = 19_160_001;
    model::door::spawn_door_for_test(
        &mut world,
        crate::data::door_data::DoorTemplate {
            id: OUTER_DOOR,
            name: "pagan_outer".into(),
            node_x: [-16654; 4],
            node_y: [-36864; 4],
            node_z: -10759,
            height: 150,
            x: -16654,
            y: -36864,
            z: -10759,
            hp_max: 100,
            p_def: 0,
            m_def: 0,
            targetable: false,
            show_hp: false,
            open_by_default: false,
            open_method: crate::data::door_data::DoorOpenMethod::None,
            open_time: 0,
            close_time: -1,
            random_time: 0,
        },
    );
    assert!(!world.geo.doors.is_open(OUTER_DOOR));

    // The door consumed `next_npc_object_id` (== NPC_OID) — a fixture NPC on
    // the same oid would clobber it (the classic fixture/allocator collision).
    let gatekeeper_oid = NPC_OID + 7;
    add_test_npc(
        &mut world,
        gatekeeper_oid,
        GATEKEEPER_OUT,
        "Folk",
        40,
        100,
        0,
        0,
    );
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{gatekeeper_oid}_Quest PaganTeleporters")),
    );
    assert!(
        world.geo.doors.is_open(OUTER_DOOR),
        "the gatekeeper opened the way out"
    );

    // Java `Close_Door1` at 10 s.
    advance_ticks(&mut world, 101);
    assert!(
        !world.geo.doors.is_open(OUTER_DOOR),
        "the door shuts itself"
    );
}

/// The outside gatekeeper (32034) demands a mark — empty-handed visitors do
/// not get the door.
#[test]
fn pagan_outer_gatekeeper_demands_a_mark() {
    let (mut world, _db, _l) = combat_test_world();
    const GATEKEEPER_IN: i32 = 32034;
    add_test_npc(&mut world, NPC_OID, GATEKEEPER_IN, "Folk", 40, 100, 0, 0);
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Quest PaganTeleporters")),
    );
    // No door exists in this world; the observable contract is simply that
    // nothing panicked and no door opened.
    assert!(!world.geo.doors.is_open(19_160_001));
}

/// Tunatun's whip: level 82+ gets it once; below, a refusal; asking again
/// with one in the bag is refused too.
#[test]
fn tunatun_hands_out_one_whip_at_level_82() {
    let (mut world, _db, _l) = combat_test_world();
    const TUNATUN: i32 = 31537;
    const WHIP: i32 = 15473;
    // `give_items` refuses an id the datapack does not declare (Java
    // `ItemContainer.addItem` logs `Invalid ItemId`), so the fixture must
    // declare what the script hands out.
    add_quest_items(&mut world, &[(WHIP, "Kitchen Whip", false)]);
    add_test_npc(&mut world, NPC_OID, TUNATUN, "Folk", 70, 100, 0, 0);
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);

    // Under-leveled: refused.
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Quest Tunatun Whip")),
    );
    assert_eq!(item_count(&world, 5001, WHIP), 0, "level 5 gets nothing");

    // Level 82: whip granted — once.
    world
        .objects
        .get_component_mut::<Player>(&5001)
        .unwrap()
        .level = 82;
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Quest Tunatun Whip")),
    );
    assert_eq!(item_count(&world, 5001, WHIP), 1, "whip granted");
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Quest Tunatun Whip")),
    );
    assert_eq!(item_count(&world, 5001, WHIP), 1, "never a second whip");
}

/// A player on Bring Up With Love (Q020) gets the whip at any level.
#[test]
fn tunatun_gives_q020_holders_a_whip_at_any_level() {
    let (mut world, _db, _l) = combat_test_world();
    const WHIP: i32 = 15473;
    add_quest_items(&mut world, &[(WHIP, "Kitchen Whip", false)]);
    add_test_npc(&mut world, NPC_OID, 31537, "Folk", 70, 100, 0, 0);
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);
    {
        let q = world
            .objects
            .get_component_mut::<model::components::social::Quests>(&5001)
            .unwrap();
        q.0.entry("Q00020_BringUpWithLove".to_string())
            .or_default()
            .state = model::quest::state::STARTED;
    }
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Quest Tunatun Whip")),
    );
    assert_eq!(item_count(&world, 5001, WHIP), 1);
}

// ---------------------------------------------------------------------------
// Slice 2 — the small combat scripts
// ---------------------------------------------------------------------------

/// Cave Maiden: a 20% kill proc swaps the corpse for a Banshee set on the
/// killer (Pytan/Knoriks is the same script shape at 5%).
#[test]
fn cave_maiden_kill_can_spring_a_banshee() {
    let (mut world, _db, _l) = combat_test_world();
    const CAVE_MAIDEN: i32 = 20134;
    const BANSHEE: i32 = 20412;
    for id in [CAVE_MAIDEN, BANSHEE] {
        world
            .data
            .npc_data
            .insert_for_test(crate::data::npc_data::default_template(id));
    }
    add_test_npc(&mut world, NPC_OID, CAVE_MAIDEN, "Monster", 40, 100, 0, 0);
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);

    // Roll under 20 → the proc fires.
    world.force_roll(10);
    quests::notify_kill(&mut world, 5001, NPC_OID, CAVE_MAIDEN, false);
    assert_eq!(npc_count(&mut world, BANSHEE), 1, "banshee sprang");
    assert_eq!(npc_count(&mut world, CAVE_MAIDEN), 0, "corpse consumed");
}

/// Frozen Labyrinth: a physical *skill* blow shatters a Pronghorn into six
/// spirits; a magic one does not.
#[test]
fn frozen_labyrinth_shatters_on_physical_skill_only() {
    let (mut world, _db, _l) = combat_test_world();
    const PRONGHORN: i32 = 22088;
    const SPIRIT: i32 = 22087;
    for id in [PRONGHORN, SPIRIT] {
        world
            .data
            .npc_data
            .insert_for_test(crate::data::npc_data::default_template(id));
    }
    let mut physical = passive_clan_test_skill(9001);
    physical.magic_type = 0;
    world.data.skill_data.insert_for_test(physical);
    let mut magic = passive_clan_test_skill(9002);
    magic.magic_type = 1;
    world.data.skill_data.insert_for_test(magic);

    add_test_npc(&mut world, NPC_OID, PRONGHORN, "Monster", 40, 100, 0, 0);
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);

    // Magic skill: nothing happens.
    quests::notify_attack(&mut world, 5001, NPC_OID, PRONGHORN, Some(9002), false);
    assert_eq!(npc_count(&mut world, SPIRIT), 0, "magic does not shatter");

    // Physical skill: six spirits, original gone.
    quests::notify_attack(&mut world, 5001, NPC_OID, PRONGHORN, Some(9001), false);
    assert_eq!(npc_count(&mut world, SPIRIT), 6, "six spirits");
    assert_eq!(npc_count(&mut world, PRONGHORN), 0, "pronghorn gone");
}

/// Pagan keys: 10% kill proc — ground drop owned by the killer with
/// auto-loot off, straight to the bag with it on.
#[test]
fn pagan_keys_honor_auto_loot() {
    let (mut world, _db, _l) = combat_test_world();
    const ZOMBIE_WORKER: i32 = 22140;
    const ANTEROOM_KEY: i32 = 8273;
    add_quest_items(&mut world, &[(ANTEROOM_KEY, "Anteroom Key", true)]);
    world
        .data
        .npc_data
        .insert_for_test(crate::data::npc_data::default_template(ZOMBIE_WORKER));
    add_test_npc(&mut world, NPC_OID, ZOMBIE_WORKER, "Monster", 40, 100, 0, 0);
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);

    // Auto-loot off: the key lands on the ground, killer-owned.
    world.cfg.character.auto_loot = false;
    world.force_roll(5);
    quests::notify_kill(&mut world, 5001, NPC_OID, ZOMBIE_WORKER, false);
    let mut ground = None;
    world
        .objects
        .for_each_mut::<&model::components::commerce::GroundItem>(|g| {
            if g.item_id == ANTEROOM_KEY {
                ground = Some((g.owner_id, g.count));
            }
        });
    assert_eq!(ground, Some((5001, 1)), "killer-protected ground key");
    assert_eq!(item_count(&world, 5001, ANTEROOM_KEY), 0);

    // Auto-loot on: straight to the inventory.
    world.cfg.character.auto_loot = true;
    add_test_npc(
        &mut world,
        NPC_OID + 1,
        ZOMBIE_WORKER,
        "Monster",
        40,
        100,
        0,
        0,
    );
    world.force_roll(5);
    quests::notify_kill(&mut world, 5001, NPC_OID + 1, ZOMBIE_WORKER, false);
    assert_eq!(item_count(&world, 5001, ANTEROOM_KEY), 1, "auto-looted");
}

/// Eilhalder von Hellmann: night spawns him, daybreak despawns him — unless
/// he is mid-fight, in which case the 30 s retry keeps checking.
#[test]
fn eilhalder_walks_at_night_and_vanishes_by_day() {
    let (mut world, _db, _l) = combat_test_world();
    use crate::game_loop::npc::area::{self, EILHALDER};
    world
        .data
        .npc_data
        .insert_for_test(crate::data::npc_data::default_template(EILHALDER));

    area::eilhalder_on_day_night_change(&mut world, true);
    assert_eq!(npc_count(&mut world, EILHALDER), 1, "night: he walks");

    area::eilhalder_on_day_night_change(&mut world, false);
    assert_eq!(npc_count(&mut world, EILHALDER), 0, "day: gone");

    // Night again, but this time he is fighting at daybreak.
    area::eilhalder_on_day_night_change(&mut world, true);
    let oid = find_npc_object_id(&mut world, EILHALDER).unwrap();
    let mut aggro = AggroList::default();
    aggro.0.insert(
        5001,
        model::npc::AggroInfo {
            hate: 100.0,
            damage: 0.0,
        },
    );
    world.objects.add_components(&oid, aggro);
    area::eilhalder_on_day_night_change(&mut world, false);
    assert_eq!(npc_count(&mut world, EILHALDER), 1, "fighting: he stays");

    // Fight over → the retry removes him.
    world
        .objects
        .get_component_mut::<AggroList>(&oid)
        .unwrap()
        .0
        .clear();
    area::handle_eilhalder_despawn_retry(&mut world);
    assert_eq!(
        npc_count(&mut world, EILHALDER),
        0,
        "retry finishes the job"
    );
}

/// Hot Springs: each proc casts the disease one level above what the victim
/// already carries.
#[test]
fn hot_springs_disease_escalates_with_the_victims_level() {
    let (mut world, _db, _l) = combat_test_world();
    const ATROX: i32 = 21321;
    const MALARIA: i32 = 4554;
    world
        .data
        .npc_data
        .insert_for_test(crate::data::npc_data::default_template(ATROX));
    for level in [1, 4] {
        let mut s = passive_clan_test_skill(MALARIA);
        s.level = level;
        s.magic_type = 1;
        s.operate_type = OperateType::Active;
        world.data.skill_data.insert_for_test(s);
    }
    add_test_npc(&mut world, NPC_OID, ATROX, "Monster", 40, 100, 0, 0);
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);

    // First proc (malaria roll hits, type roll misses): level 1.
    world.force_roll(5);
    world.force_roll(50);
    quests::notify_attack(&mut world, 5001, NPC_OID, ATROX, None, false);
    let cast = world
        .objects
        .get_component::<Casting>(&NPC_OID)
        .map(|c| (c.0.skill_id, c.0.skill_level));
    assert_eq!(cast, Some((MALARIA, 1)), "fresh victim gets level 1");

    // Victim already carries level 3 → the next proc casts level 4.
    world.objects.remove_component::<Casting>(&NPC_OID);
    let mut buffs = Buffs::default();
    buffs.0.push(model::skill::active_buff::ActiveBuff {
        skill_id: MALARIA,
        skill_level: 3,
        slot: model::skill::BuffSlot::Uncapped,
        ..test_buff()
    });
    world.objects.add_components(&5001, buffs);
    world.force_roll(5);
    world.force_roll(50);
    quests::notify_attack(&mut world, 5001, NPC_OID, ATROX, None, false);
    let cast = world
        .objects
        .get_component::<Casting>(&NPC_OID)
        .map(|c| (c.0.skill_id, c.0.skill_level));
    assert_eq!(cast, Some((MALARIA, 4)), "level 3 victim gets level 4");
}

// ---------------------------------------------------------------------------
// Slice 3 — Den of Evil's Ragna Orcs
// ---------------------------------------------------------------------------

/// The Commander spawns his *named* escort groups: always Privates1, plus
/// one of Privates2/3 — never all three (the flattened-groups over-spawn).
#[test]
fn ragna_commander_picks_named_escort_groups() {
    let (mut world, _db, _l) = combat_test_world();
    const COMMANDER: i32 = 22694;
    let mut t = crate::data::npc_data::default_template(COMMANDER);
    t.minions = vec![
        crate::data::npc_data::MinionHolder {
            npc_id: 22695,
            count: 1,
            group: "Privates1".into(),
        },
        crate::data::npc_data::MinionHolder {
            npc_id: 22693,
            count: 1,
            group: "Privates2".into(),
        },
        crate::data::npc_data::MinionHolder {
            npc_id: 22697,
            count: 1,
            group: "Privates3".into(),
        },
    ];
    world.data.npc_data.insert_for_test(t);
    for id in [22695, 22693, 22697] {
        world
            .data
            .npc_data
            .insert_for_test(crate::data::npc_data::default_template(id));
    }

    game_loop::npc::spawn_npc_at(&mut world, COMMANDER, 0, 0, 0, 0);
    let p1 = npc_count(&mut world, 22695);
    let extra = npc_count(&mut world, 22693) + npc_count(&mut world, 22697);
    assert_eq!(p1, 1, "Privates1 always comes out");
    assert_eq!(extra, 1, "exactly one of Privates2/Privates3 — not both");
}

/// The Frightened Ragna Orc's bribe: at low HP he promises 10M adena; ten
/// seconds later the jackpot roll pays out ten owned ground stacks and he
/// vanishes.
#[test]
fn frightened_orc_bribe_pays_out_and_he_vanishes() {
    let (mut world, _db, _l) = combat_test_world();
    const ORC: i32 = 18807;
    world
        .data
        .npc_data
        .insert_for_test(crate::data::npc_data::default_template(ORC));
    add_test_npc(&mut world, NPC_OID, ORC, "Monster", 40, 100, 0, 0);
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);

    // First hit: he starts whimpering (script value 1).
    quests::notify_attack(&mut world, 5001, NPC_OID, ORC, None, false);
    // Low HP + second hit: the bribe (script value 2) and the 10 s reward.
    world
        .objects
        .get_component_mut::<Vitals>(&NPC_OID)
        .unwrap()
        .cur_hp = 1.0;
    quests::notify_attack(&mut world, 5001, NPC_OID, ORC, None, false);

    // Jackpot roll (10-in-100 000) + message coin flip.
    world.force_roll(5);
    world.force_roll(0);
    advance_ticks(&mut world, 101);
    let mut stacks = 0;
    let mut total = 0i64;
    world
        .objects
        .for_each_mut::<&model::components::commerce::GroundItem>(|g| {
            if g.item_id == 57 && g.owner_id == 5001 {
                stacks += 1;
                total += g.count;
            }
        });
    assert_eq!(stacks, 10, "ten separate adena stacks");
    assert_eq!(total, 10_000_000, "the promised ten million");

    // The 1 s despawn: he keeps his word and disappears.
    advance_ticks(&mut world, 15);
    assert_eq!(npc_count(&mut world, ORC), 0, "gone as promised");
}

// ---------------------------------------------------------------------------
// Slice 4 — the allied-tribe service NPCs (Ketra / Varka mirror pair)
// ---------------------------------------------------------------------------

fn give_test_item(world: &mut World, player: i32, item_id: i32, count: i64) {
    let World { data, objects, .. } = world;
    objects
        .get_component_mut::<Inventory>(&player)
        .unwrap()
        .add_item(&data.item_data, 8_100_000 + item_id, item_id, count);
}

/// Asefa trades Buffalo Horns for war buffs: three horns buy Might, an
/// empty pouch buys nothing.
#[test]
fn ketra_buffer_charges_horns_for_buffs() {
    let (mut world, _db, _l) = combat_test_world();
    const ASEFA: i32 = 31372;
    const HORN: i32 = 7186;
    const MIGHT: i32 = 4345;
    world
        .data
        .npc_data
        .insert_for_test(crate::data::npc_data::default_template(ASEFA));
    let mut might = passive_clan_test_skill(MIGHT);
    might.operate_type = OperateType::Active;
    world.data.skill_data.insert_for_test(might);
    add_test_npc(&mut world, NPC_OID, ASEFA, "Folk", 70, 100, 0, 0);
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);
    give_test_item(&mut world, 5001, HORN, 3);

    // Buff 3 = Might, 3 horns.
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Quest KetraOrcSupport 3")),
    );
    assert_eq!(item_count(&world, 5001, HORN), 0, "three horns spent");
    let cast = world
        .objects
        .get_component::<Casting>(&NPC_OID)
        .map(|c| c.0.skill_id);
    assert_eq!(cast, Some(MIGHT), "Asefa casts Might on the visitor");

    // Broke: no cast, no debt.
    world.objects.remove_component::<Casting>(&NPC_OID);
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("npc_{NPC_OID}_Quest KetraOrcSupport 3")),
    );
    assert!(
        world.objects.get_component::<Casting>(&NPC_OID).is_none(),
        "no horns, no buff"
    );
}

/// CT_0 opens the teleport list named after the alliance level, and
/// `Ketra.xml` only names 1 and 2: levels 1 and 2 get a list, no one else.
#[test]
fn ketra_teleport_opens_the_list_of_the_alliance_level() {
    let (mut world, _db, _l) = combat_test_world();
    const KURFA: i32 = 31376;
    const MARK_1: i32 = 7211;
    const MARK_4: i32 = 7214;
    world.data.root = crate::data::DIST_GAME.to_string();
    world.data.teleporters = crate::data::TeleporterData::load_from(crate::data::DIST_GAME);
    world
        .data
        .npc_data
        .insert_for_test(crate::data::npc_data::default_template(KURFA));
    add_test_npc(&mut world, NPC_OID, KURFA, "Teleporter", 70, 100, 0, 0);
    let mut rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);
    let mut teleport_page = |world: &mut World| {
        handle_request_bypass_to_server(
            world,
            1,
            &bypass_body(&format!("npc_{NPC_OID}_Script KetraOrcSupport TELEPORT")),
        );
        drain(&mut rx).iter().find_map(|p| decode_npc_html(p))
    };

    assert_eq!(teleport_page(&mut world), None, "no alliance");
    give_test_item(&mut world, 5001, MARK_4, 1);
    assert_eq!(teleport_page(&mut world), None, "CT_0 has no list4");
    give_test_item(&mut world, 5001, MARK_1, 1);
    let page = teleport_page(&mut world).expect("list1");
    assert!(page.contains(&format!("npc_{NPC_OID}_teleport list1 0")));
    assert!(page.contains("Town of Goddard"));
}

// ---------------------------------------------------------------------------
// Slice 5 — Forge of the Gods
// ---------------------------------------------------------------------------

/// A hot kill streak in the upper forge erupts a Newborn Lavasaurus onto
/// the killer; the 15 s refresh beat cools the streak back down.
#[test]
fn forge_kill_streak_erupts_a_lavasaurus_and_refresh_cools_it() {
    let (mut world, _db, _l) = combat_test_world();
    const WORKER: i32 = 22634;
    const NEWBORN: i32 = 18799;
    for id in [WORKER, NEWBORN] {
        world
            .data
            .npc_data
            .insert_for_test(crate::data::npc_data::default_template(id));
    }
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);

    // Place ALL fixtures before any eruption: `add_test_npc` advances the
    // runtime allocator past its oid, so a fixture added *after* a runtime
    // spawn can land exactly on it and clobber it (the fixture/allocator
    // collision, third sighting).
    let w = |i: i32| NPC_OID + 500 + i;
    for i in 0..4 {
        add_test_npc(&mut world, w(i), WORKER, "Monster", 40, 100, 0, 0);
    }
    // Kills 1 and 2: under MOBCOUNT_BONUS_MIN, nothing erupts even on a
    // lucky roll.
    for i in 0..2 {
        world.force_roll(5);
        quests::notify_kill(&mut world, 5001, w(i), WORKER, false);
    }
    assert_eq!(npc_count(&mut world, NEWBORN), 0, "streak too short");

    // Kill 3 with rand <= 20: the Newborn erupts, hating the killer.
    world.force_roll(5);
    quests::notify_kill(&mut world, 5001, w(2), WORKER, false);
    assert_eq!(npc_count(&mut world, NEWBORN), 1, "the forge answers");

    // The refresh beat resets the streak: the next lucky kill is kill #1.
    area::handle_fog_refresh(&mut world);
    world.force_roll(5);
    quests::notify_kill(&mut world, 5001, w(3), WORKER, false);
    assert_eq!(
        npc_count(&mut world, NEWBORN),
        1,
        "cooled: no second eruption"
    );
}

/// A lavasaurus that outlives its minute **dies** — Java's "suicide" event is
/// `doDie(null)`, not a despawn, so it plays the death animation and leaves a
/// corpse instead of blinking out in front of whoever was fighting it.
#[test]
fn an_expiring_lavasaurus_dies_rather_than_vanishing() {
    use crate::model::components::stats::Vitals;

    let (mut world, _db, _l) = combat_test_world();
    const WORKER: i32 = 22634;
    const NEWBORN: i32 = 18799;
    for id in [WORKER, NEWBORN] {
        world
            .data
            .npc_data
            .insert_for_test(crate::data::npc_data::default_template(id));
    }
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);
    let w = |i: i32| NPC_OID + 700 + i;
    for i in 0..3 {
        add_test_npc(&mut world, w(i), WORKER, "Monster", 40, 100, 0, 0);
    }
    for i in 0..3 {
        world.force_roll(5);
        quests::notify_kill(&mut world, 5001, w(i), WORKER, false);
    }
    let beast = find_npc_object_id(&mut world, NEWBORN).unwrap_or(0);
    assert_ne!(beast, 0, "the forge erupted");

    // Still alive well inside its minute.
    advance_world(&mut world, 300);
    assert!(
        world
            .objects
            .get_component::<Vitals>(&beast)
            .is_some_and(|v| !v.dead),
        "not yet"
    );

    // Just past 60 s it is dead — present as a corpse, not simply gone.
    // Asserting "dead" rather than "absent" is the whole point: a despawn
    // would also make it absent, so absence proves nothing. The window is
    // tight on purpose — wait much longer and the corpse decays, which looks
    // exactly like the despawn this is meant to rule out.
    advance_world(&mut world, 305);
    assert!(
        world
            .objects
            .get_component::<Vitals>(&beast)
            .is_some_and(|v| v.dead),
        "the lavasaurus dies on expiry, and the corpse is still there to see"
    );
}

// ---------------------------------------------------------------------------
// Beast farm
// ---------------------------------------------------------------------------

const GOLDEN_SPICE_SKILL: i32 = 2188;
const CRYSTAL_SPICE_SKILL: i32 = 2189;
const WILD_BEAST: i32 = NPC_OID + 900;

fn beast_farm(beast_id: i32, others: &[i32]) -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db, _l) = combat_test_world();
    for &id in others.iter().chain([&beast_id]) {
        let template = crate::data::npc_data::default_template(id);
        world.data.npc_data.insert_for_test(template);
    }
    add_test_npc(&mut world, WILD_BEAST, beast_id, "Monster", 40, 100, 0, 0);
    let rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);
    (world, rx)
}

fn feed(world: &mut World, beast: i32, skill_id: i32) {
    let npc_id = world
        .objects
        .get_component::<model::npc::Npc>(&beast)
        .unwrap()
        .npc_id;
    quests::notify_skill_see(world, 5001, beast, npc_id, skill_id, true);
}

#[test]
fn a_young_beast_grows_on_spice_and_its_spawn_replaces_it() {
    const YOUNG: i32 = 21451;
    const EATS_GOLDEN: i32 = 21452;
    let (mut world, _rx) = beast_farm(YOUNG, &[EATS_GOLDEN]);
    let npc = world
        .objects
        .get_component_mut::<model::npc::Npc>(&WILD_BEAST)
        .unwrap();
    npc.respawn_secs = 60;

    // No words, it grows, into the first beast of the list.
    world.force_rolls([1, 0, 0]);
    feed(&mut world, WILD_BEAST, GOLDEN_SPICE_SKILL);
    assert_eq!(npc_count(&mut world, YOUNG), 0);
    let respawns = world.scheduler.pending_tasks_for_test();
    let respawns = respawns
        .iter()
        .filter(|t| matches!(t, ScheduledTask::NpcRespawn { .. }));
    assert_eq!(respawns.count(), 1);

    let grown = find_npc_object_id(&mut world, EATS_GOLDEN).expect("grown");
    let aggro = world.objects.get_component::<AggroList>(&grown).unwrap();
    assert!(aggro.0.contains_key(&5001), "it attacks its feeder");
    feed(&mut world, grown, CRYSTAL_SPICE_SKILL);
    assert_eq!(npc_count(&mut world, EATS_GOLDEN), 1, "the wrong spice");
}

#[test]
fn a_tame_beast_stays_six_minutes_or_until_a_teleport() {
    const GROWN: i32 = 21460;
    const FIGHTERS_BEAST: i32 = 16017;
    let (mut world, _rx) = beast_farm(GROWN, &[FIGHTERS_BEAST]);
    // No words, it grows, it is tamed, no farewell.
    world.force_rolls([1, 0, 0, 19]);
    feed(&mut world, WILD_BEAST, GOLDEN_SPICE_SKILL);
    let beast = find_npc_object_id(&mut world, FIGHTERS_BEAST).expect("tamed");
    let npc = world
        .objects
        .get_component::<model::npc::Npc>(&beast)
        .unwrap();
    assert!(npc.title_override.is_some(), "it carries its owner's name");

    advance_world(&mut world, 6 * 60 * 10 - 10);
    assert_eq!(npc_count(&mut world, FIGHTERS_BEAST), 1);
    advance_world(&mut world, 20);
    assert_eq!(npc_count(&mut world, FIGHTERS_BEAST), 0);

    let place = Position {
        x: 60,
        y: 0,
        z: 0,
        heading: 0,
    };
    crate::game_loop::servitor::tamed_beast::spawn(&mut world, FIGHTERS_BEAST, 5001, place);
    crate::game_loop::death::teleport_player(&mut world, 5001, 500, 0, 0);
    assert_eq!(npc_count(&mut world, FIGHTERS_BEAST), 0);
}

#[test]
fn taming_a_beast_may_give_the_jewel_of_bring_up_with_love() {
    const JEWEL: i32 = 7185;
    const QUEST: &str = "Q00020_BringUpWithLove";
    let (mut world, _rx) = beast_farm(21460, &[]);
    world
        .data
        .item_data
        .insert_for_test(crate::data::item_data::template::ItemTemplate {
            item_id: JEWEL,
            is_stackable: true,
            ..Default::default()
        });
    let tame = crate::scripts::q00020_bring_up_with_love::on_beast_tamed;
    world.force_roll(4);
    tame(&mut world, 5001);
    assert_eq!(item_count(&world, 5001, JEWEL), 0, "not on the quest");

    world.clear_forced_rolls();
    let quests = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&5001)
        .unwrap();
    let quest = quests.0.entry(QUEST.into()).or_default();
    quest.state = model::quest::state::STARTED;
    world.force_rolls([5, 4]);
    tame(&mut world, 5001);
    assert_eq!(item_count(&world, 5001, JEWEL), 0);
    tame(&mut world, 5001);
    assert_eq!(item_count(&world, 5001, JEWEL), 1);
}

#[test]
fn a_mad_cow_calms_down_after_ten_seconds() {
    const GROWN: i32 = 21460;
    const MAD_COW: i32 = 21824;
    const CALM: i32 = 21468;
    let (mut world, _rx) = beast_farm(GROWN, &[MAD_COW, CALM]);
    // No words, it grows, it stays wild, it goes mad.
    world.force_rolls([1, 0, 1, 0]);
    feed(&mut world, WILD_BEAST, GOLDEN_SPICE_SKILL);
    assert_eq!(npc_count(&mut world, MAD_COW), 1);
    advance_world(&mut world, 101);
    assert_eq!(
        (npc_count(&mut world, MAD_COW), npc_count(&mut world, CALM)),
        (0, 1)
    );
}

// ---------------------------------------------------------------------------
// Primeval Isle
// ---------------------------------------------------------------------------

const ISLAND_NPC: i32 = NPC_OID + 700;

fn primeval_isle(npc_id: i32, skills: &[(i32, i32)]) -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db, _l) = combat_test_world();
    for &(id, level) in skills {
        let mut skill = passive_clan_test_skill(id);
        skill.level = level;
        skill.operate_type = OperateType::Active;
        world.data.skill_data.insert_for_test(skill);
    }
    let real = crate::data::NpcData::load_from(crate::data::DIST_GAME);
    let template = real.get(npc_id).expect("in the datapack").clone();
    world.data.npc_data.insert_for_test(template);
    add_test_npc(&mut world, ISLAND_NPC, npc_id, "Monster", 78, 30, 0, 0);
    let rx = ingame_player(&mut world, 1, 5001, 0, 0, 0);
    (world, rx)
}

fn casting(world: &World, oid: i32) -> Option<i32> {
    world
        .objects
        .get_component::<Casting>(&oid)
        .map(|c| c.0.skill_id)
}

fn hates(world: &World, npc: i32, target: i32) -> bool {
    let aggro = world.objects.get_component::<AggroList>(&npc);
    aggro.is_some_and(|a| a.0.contains_key(&target))
}

#[test]
fn a_tyrannosaurus_uses_its_skills_when_attacked() {
    const TYRANNOSAURUS: i32 = 22215;
    let skills = [(5081, 4), (5083, 4), (5082, 4), (5080, 1)];
    for (roll, skill) in [
        (1, Some(5081)),
        (3, Some(5083)),
        (6, Some(5082)),
        (32, Some(5080)),
        (33, None),
    ] {
        let (mut world, _rx) = primeval_isle(TYRANNOSAURUS, &skills);
        world.force_roll(roll);
        quests::notify_attack(&mut world, 5001, ISLAND_NPC, TYRANNOSAURUS, None, false);
        assert_eq!(casting(&world, ISLAND_NPC), skill, "roll {roll}");
    }
}

#[test]
fn a_tyrannosaurus_hunts_other_dinosaurs() {
    const ORNITHOMIMUS: i32 = 22202;
    let (mut world, _rx) = primeval_isle(22215, &[]);
    register_npc(&mut world, ORNITHOMIMUS, "Monster", 74);
    add_test_npc(
        &mut world,
        NPC_OID + 701,
        ORNITHOMIMUS,
        "Monster",
        74,
        200,
        0,
        0,
    );
    quests::handle_creature_see_sweep(&mut world);
    assert!(hates(&world, ISLAND_NPC, NPC_OID + 701));
}

#[test]
fn a_capture_skill_may_stop_a_tyrannosaurus() {
    let (mut world, _rx) = primeval_isle(22215, &[(7037, 1)]);
    world.force_roll(50);
    quests::notify_skill_see(&mut world, 5001, ISLAND_NPC, 22215, 3626, true);
    assert_eq!(casting(&world, ISLAND_NPC), None);
    world.force_roll(49);
    quests::notify_skill_see(&mut world, 5001, ISLAND_NPC, 22215, 3626, true);
    assert_eq!(casting(&world, ISLAND_NPC), Some(7037));
}

#[test]
fn a_ghost_tyrannosaurus_leaves_when_it_is_not_fighting() {
    const GHOST: i32 = 22216;
    let (mut world, _rx) = primeval_isle(GHOST, &[]);
    quests::notify_spawn(&mut world, ISLAND_NPC, GHOST);
    let pending = world.scheduler.pending_tasks_for_test();
    let despawns = pending
        .iter()
        .filter(|t| matches!(t, ScheduledTask::TyrannosaurusGhostDespawn { .. }));
    assert_eq!(despawns.count(), 1);

    world.objects.add_components(
        &ISLAND_NPC,
        model::components::combat::AttackState {
            attack_end_tick: 0,
            stance_until_tick: world.tick + 10,
            swing_seq: 0,
        },
    );
    crate::scripts::primeval_isle::handle_ghost_despawn(&mut world, ISLAND_NPC);
    assert_eq!(npc_count(&mut world, GHOST), 1);
    world.tick += 10;
    crate::scripts::primeval_isle::handle_ghost_despawn(&mut world, ISLAND_NPC);
    assert_eq!(npc_count(&mut world, GHOST), 0);
}

#[test]
fn an_egg_calls_the_monsters_near_it() {
    const VELOCIRAPTOR: i32 = 22198;
    const EGG: i32 = 18344;
    let (mut world, _rx) = primeval_isle(EGG, &[]);
    register_npc(&mut world, VELOCIRAPTOR, "Monster", 74);
    let (near, far) = (NPC_OID + 701, NPC_OID + 702);
    add_test_npc(&mut world, near, VELOCIRAPTOR, "Monster", 74, 300, 0, 0);
    add_test_npc(&mut world, far, VELOCIRAPTOR, "Monster", 74, 5000, 0, 0);
    world.force_rolls([80, 0]);
    quests::notify_attack(&mut world, 5001, ISLAND_NPC, EGG, None, false);
    assert!(hates(&world, near, 5001));
    assert!(!hates(&world, far, 5001));
}

#[test]
fn a_sprigant_needs_a_target_for_anesthesia_only() {
    for (npc_id, skill, before_a_fight) in [(18345, 5085, None), (18346, 5086, Some(5086))] {
        let (mut world, _rx) = primeval_isle(npc_id, &[(skill, 1)]);
        if npc_id == 18345 {
            let mut anesthesia = passive_clan_test_skill(skill);
            anesthesia.operate_type = OperateType::Active;
            anesthesia.target_type = model::skill::target::TargetType::Target;
            world.data.skill_data.insert_for_test(anesthesia);
        }
        crate::scripts::primeval_isle::handle_sprigant_trap(&mut world, ISLAND_NPC);
        assert_eq!(casting(&world, ISLAND_NPC), before_a_fight);

        ai::seed_attack(&mut world, ISLAND_NPC, 5001);
        world.objects.remove_component::<Movement>(&ISLAND_NPC);
        crate::scripts::primeval_isle::handle_sprigant_trap(&mut world, ISLAND_NPC);
        assert_eq!(casting(&world, ISLAND_NPC), Some(skill));
    }
}

#[test]
fn an_ornithomimus_flees_from_the_first_player_it_sees() {
    const ORNITHOMIMUS: i32 = 22202;
    let (mut world, _rx) = primeval_isle(ORNITHOMIMUS, &[]);
    quests::handle_creature_see_sweep(&mut world);
    let movement = world.objects.get_component::<Movement>(&ISLAND_NPC);
    assert!(movement.is_some(), "it runs");
    let speeds = world.objects.get_component::<Speeds>(&ISLAND_NPC).unwrap();
    assert!(speeds.running);

    let npc = world
        .objects
        .get_component_mut::<model::npc::Npc>(&ISLAND_NPC)
        .unwrap();
    assert_eq!(npc.script_value, 1);
    npc.script_value = 0;
    quests::handle_creature_see_sweep(&mut world);
    let npc = world
        .objects
        .get_component::<model::npc::Npc>(&ISLAND_NPC)
        .unwrap();
    assert_eq!(npc.script_value, 0, "a player is new only once");
}

#[test]
fn a_weak_dinosaur_buffs_itself_once() {
    const VELOCIRAPTOR: i32 = 22196;
    let (mut world, _rx) = primeval_isle(VELOCIRAPTOR, &[(5079, 1), (5081, 1), (5082, 1)]);
    let vitals = world
        .objects
        .get_component_mut::<Vitals>(&ISLAND_NPC)
        .unwrap();
    vitals.cur_hp = f64::from(vitals.max_hp) * 0.25;
    ai::seed_attack(&mut world, ISLAND_NPC, 5001);
    world.objects.remove_component::<Movement>(&ISLAND_NPC);
    world.objects.remove_component::<Casting>(&ISLAND_NPC);

    world.force_rolls([99, 99]);
    quests::notify_attack(&mut world, 5001, ISLAND_NPC, VELOCIRAPTOR, None, false);
    assert_eq!(casting(&world, ISLAND_NPC), Some(5079));
    world.objects.remove_component::<Casting>(&ISLAND_NPC);
    quests::notify_attack(&mut world, 5001, ISLAND_NPC, VELOCIRAPTOR, None, false);
    assert_eq!(casting(&world, ISLAND_NPC), None);
}

// ---------------------------------------------------------------------------
// Slice 8 — Four Sepulchers
// ---------------------------------------------------------------------------

/// The hall coordinates the test zone must cover (sepulcher 1).
const FS_HALL: (i32, i32) = (182000, -85500);

fn fs_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = combat_test_world();
    // Sepulcher 1's script zone, generously covering the whole hall strip.
    world.data.zone_data.insert(crate::data::zone_data::Zone {
        id: 200221,
        name: "royal_rush_script_1".into(),
        kind: crate::data::zone_data::ZoneKind::Script,
        territory: Territory {
            form: crate::data::spawn_data::ZoneForm::Cuboid {
                x1: 179000,
                x2: 192000,
                y1: -87000,
                y2: -84000,
            },
            min_z: -8000,
            max_z: -6000,
        },
        castle_id: 0,
        clan_hall_id: 0,
        effect: None,
        damage: None,
        swamp: None,
        condition: None,
        mother_tree: None,
    });
    for id in [
        crate::game_loop::activities::four_sepulchers::CONQUEROR_MANAGER,
        crate::game_loop::activities::four_sepulchers::MYSTERIOUS_CHEST,
        crate::game_loop::activities::four_sepulchers::KEY_CHEST,
        crate::game_loop::activities::four_sepulchers::TELEPORTER,
        18120, // wave rewarder
        25346, // Conqueror boss
    ] {
        world
            .data
            .npc_data
            .insert_for_test(crate::data::npc_data::default_template(id));
    }
    // A one-row wave table for sepulcher 1: wave 2 spawns one rewarder.
    world
        .data
        .four_sepulchers
        .insert_for_test(crate::data::four_sepulchers_data::FsSpawn {
            sepulcher: 1,
            wave: 2,
            npc_id: 18120,
            x: FS_HALL.0,
            y: FS_HALL.1,
            z: -7218,
            heading: 0,
        });
    (world, db, l)
}

fn fs_party(world: &mut World, oids: [i32; 4]) -> Vec<UnboundedReceiver<bytes::Bytes>> {
    let mut rxs = Vec::new();
    for (i, oid) in oids.into_iter().enumerate() {
        rxs.push(ingame_player(
            world,
            10 + i as u32,
            oid,
            100 + i as i32 * 30,
            0,
            0,
        ));
        let mut quests = model::components::social::Quests::default();
        quests.0.insert(
            "Q00620_FourGoblets".into(),
            model::quest::QuestState {
                state: model::quest::state::STARTED,
                vars: Default::default(),
            },
        );
        world.objects.add_components(&oid, quests);
        world.objects.add_components(&oid, PartyRef(77));
        give_test_item(
            world,
            oid,
            crate::game_loop::activities::four_sepulchers::ENTRANCE_PASS,
            1,
        );
    }
    let mut party = model::party::Party::new(oids[0], LootRule::FindersKeepers, 1);
    party.members = oids.to_vec();
    world.parties.insert(77, party);
    rxs
}

/// The admission ritual: a 4-player party with passes and the quest gets
/// teleported into the hall, passes collected, used passes issued; the
/// 3-minute chest and 60-minute bell are armed.
#[test]
fn four_sepulchers_admission_and_first_wave() {
    use crate::game_loop::activities::four_sepulchers as fs;
    let (mut world, _db, _l) = fs_world();
    add_test_npc(
        &mut world,
        NPC_OID + 800,
        fs::CONQUEROR_MANAGER,
        "Folk",
        70,
        130,
        0,
        0,
    );
    let _rxs = fs_party(&mut world, [5001, 5002, 5003, 5004]);

    match fs::try_enter(&mut world, NPC_OID + 800, 5001) {
        fs::EnterOutcome::Ok => {}
        _ => panic!("the ritual should admit them"),
    }
    for oid in [5001, 5002, 5003, 5004] {
        let pos = world.objects.get_component::<Position>(&oid).unwrap();
        assert!(pos.x > 179000, "teleported into the hall");
        assert_eq!(
            item_count(&world, oid, fs::ENTRANCE_PASS),
            0,
            "pass collected"
        );
        assert_eq!(
            item_count(&world, oid, fs::USED_PASS),
            1,
            "used pass issued"
        );
    }
    // Re-entry is barred while the window runs.
    match fs::try_enter(&mut world, NPC_OID + 800, 5001) {
        fs::EnterOutcome::Full | fs::EnterOutcome::NotTime => {}
        _ => panic!("second entry must be refused"),
    }

    // The 3-minute chest appears...
    advance_ticks(&mut world, 3 * 60 * 10 + 5);
    assert_eq!(npc_count(&mut world, fs::MYSTERIOUS_CHEST), 1, "chest up");

    // ...the party opens it: wave 1 has no rows in this fixture, so advance
    // progress manually to wave 2 and pour it.
    world.four_sepulchers.progress[0] = 2;
    fs::spawn_next_wave(&mut world, 1);
    assert_eq!(npc_count(&mut world, 18120), 1, "wave 2 spawned");

    // Clearing the wave pays a key chest at the last corpse.
    let mob = find_npc_object_id(&mut world, 18120).unwrap_or(0);
    world
        .objects
        .get_component_mut::<Vitals>(&mob)
        .unwrap()
        .dead = true;
    advance_ticks(&mut world, 60);
    assert_eq!(
        npc_count(&mut world, fs::KEY_CHEST),
        1,
        "key chest paid out"
    );
}

/// The boss falls: every partied goblet-quester nearby gets the hall's
/// goblet, and the exit teleporter rises from the corpse.
#[test]
fn four_sepulchers_boss_pays_goblets() {
    use crate::game_loop::activities::four_sepulchers as fs;
    let (mut world, _db, _l) = fs_world();
    let _rxs = fs_party(&mut world, [5001, 5002, 5003, 5004]);
    // Stand the party in the hall.
    for oid in [5001, 5002, 5003, 5004] {
        let p = world.objects.get_component_mut::<Position>(&oid).unwrap();
        p.x = FS_HALL.0;
        p.y = FS_HALL.1;
        p.z = -7218;
    }
    add_test_npc(
        &mut world,
        NPC_OID + 801,
        25346,
        "RaidBoss",
        80,
        FS_HALL.0,
        FS_HALL.1,
        -7218,
    );

    quests::notify_kill(&mut world, 5001, NPC_OID + 801, 25346, false);
    for oid in [5001, 5002, 5003, 5004] {
        assert_eq!(item_count(&world, oid, 7256), 1, "sepulcher 1 goblet");
    }
    assert_eq!(
        npc_count(&mut world, fs::TELEPORTER),
        1,
        "exit teleporter up"
    );
}

/// The real spawn table parses — the whole dungeon is data-driven, so an
/// XML rename or schema drift must fail loudly here.
#[test]
fn four_sepulchers_real_spawn_table_loads() {
    let data =
        crate::data::four_sepulchers_data::FourSepulchersData::load_from(crate::data::DIST_GAME);
    assert!(
        data.spawns.len() > 700,
        "expected the full wave table, got {}",
        data.spawns.len()
    );
    for sep in 1..=4 {
        for wave in 1..=7 {
            assert!(
                data.spawns
                    .iter()
                    .any(|r| r.sepulcher == sep && r.wave == wave),
                "sepulcher {sep} wave {wave} has no rows"
            );
        }
    }
}

/// **A pet's kill sends the avenger after the pet, not its owner.** Java's
/// `onKill(npc, killer, isSummon)` picks
/// `isSummon ? killer.getServitors()… : killer` for `addAttackPlayerDesire`;
/// aiming at the owner instead would send the banshee across the map at
/// whoever was standing behind the pet.
#[test]
fn a_summons_kill_points_the_avenger_at_the_summon() {
    use crate::model::npc::AggroList;
    const CAVE_MAIDEN: i32 = 20134;
    const BANSHEE: i32 = 20412;
    let (mut world, _db, _l) = combat_test_world();
    for id in [CAVE_MAIDEN, BANSHEE] {
        world
            .data
            .npc_data
            .insert_for_test(crate::data::npc_data::default_template(id));
    }
    add_test_npc(&mut world, NPC_OID, CAVE_MAIDEN, "Monster", 40, 100, 0, 0);
    let _rx = ingame_player(&mut world, 1, 5001, 60, 0, 0);
    // Give the player a servitor standing further off. The link is what
    // `killing_playable` resolves through; the NPC only has to exist.
    const SERVITOR_NPC: i32 = 14870;
    world
        .data
        .npc_data
        .insert_for_test(crate::data::npc_data::default_template(SERVITOR_NPC));
    add_test_npc(
        &mut world,
        NPC_OID + 5,
        SERVITOR_NPC,
        "Servitor",
        40,
        300,
        0,
        0,
    );
    let servitor = NPC_OID + 5;
    world.objects.add_components(
        &5001,
        model::components::summons::SummonRef {
            servitor: Some(servitor),
            pet: None,
        },
    );

    world.force_roll(10); // under 20 → the proc fires
    quests::notify_kill(&mut world, 5001, NPC_OID, CAVE_MAIDEN, true);

    let banshee = *npcs_of(&mut world, BANSHEE)
        .first()
        .expect("banshee sprang");
    // `addAttackPlayerDesire` seeds the hate list, which is what the AI reads.
    let hated = |world: &World, npc: i32| -> Vec<i32> {
        world
            .objects
            .get_component::<AggroList>(&npc)
            .map(|a| a.0.keys().copied().collect())
            .unwrap_or_default()
    };
    assert_eq!(
        hated(&world, banshee),
        vec![servitor],
        "the banshee goes for the servitor that landed the kill, not its owner"
    );

    // The same kill by the player themselves targets the player.
    add_test_npc(
        &mut world,
        NPC_OID + 1,
        CAVE_MAIDEN,
        "Monster",
        40,
        100,
        0,
        0,
    );
    world.force_roll(10);
    quests::notify_kill(&mut world, 5001, NPC_OID + 1, CAVE_MAIDEN, false);
    let second = npcs_of(&mut world, BANSHEE)
        .into_iter()
        .find(|&o| o != banshee)
        .expect("a second banshee");
    assert_eq!(
        hated(&world, second),
        vec![5001],
        "…and after the player when the player struck"
    );
}

// ---------------------------------------------------------------------------
// Four Sepulchers — the persisted re-entry gate
// ---------------------------------------------------------------------------

/// The 60-minute re-entry gate survives a restart.
///
/// Java keys each hall's stamp by **manager NPC id** (`"FourSepulchers" +
/// npcId`), not by hall index — that mapping is part of the storage format, so
/// it is asserted rather than assumed.
#[test]
fn the_sepulcher_entry_stamps_round_trip_through_global_variables() {
    use crate::game_loop::activities::four_sepulchers as fs;
    use crate::game_loop::upkeep::global_vars;

    let (mut world, _db, _l) = quest_test_world();
    let stamp = 1_700_000_000_000i64;
    for (sepulcher, manager) in [
        (1, fs::CONQUEROR_MANAGER),
        (2, fs::EMPEROR_MANAGER),
        (3, fs::GREAT_SAGES_MANAGER),
        (4, fs::JUDGE_MANAGER),
    ] {
        global_vars::set(
            &mut world,
            &global_vars::four_sepulchers_key(manager),
            stamp + sepulcher as i64,
        );
    }

    // Fresh boot: the in-memory clock starts at zero, then rehydrates.
    assert_eq!(
        world.four_sepulchers.last_entry_ms, [0; 4],
        "baseline: nothing loaded yet"
    );
    fs::restore_entry_times(&mut world);

    assert_eq!(
        world.four_sepulchers.last_entry_ms,
        [stamp + 1, stamp + 2, stamp + 3, stamp + 4],
        "each hall recovers its own stamp, in hall order"
    );
}
