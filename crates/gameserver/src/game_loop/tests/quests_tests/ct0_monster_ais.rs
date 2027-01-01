//! Tests of the monster behaviours in `scripts/monster_ais.rs`.

use super::ct0_q222_q263::{give, kill_with, quest_rows, said, set_level, setup};
use super::*;
use crate::game_loop::npc::minions::MinionOf;
use crate::game_loop::quests;
use crate::model::npc::{AggroList, Npc, NpcAi, NpcIntention};

/// A `Monster` template `id` of level 40 in `clans`.
fn monster_template(id: i32, clans: &[&str]) -> crate::data::npc_data::NpcTemplate {
    let mut t = crate::data::npc_data::default_template(id);
    t.type_name = "Monster".into();
    t.level = 40;
    t.clans = clans.iter().map(|c| c.to_string()).collect();
    t
}

fn add_monster(w: &mut World, oid: i32, t: crate::data::npc_data::NpcTemplate, x: i32, y: i32) {
    let id = t.id;
    w.data.npc_data.insert_for_test(t);
    add_test_npc(w, oid, id, "Monster", 40, x, y, 0);
}

fn script_value(w: &World, oid: i32) -> i32 {
    w.objects.get_component::<Npc>(&oid).unwrap().script_value
}

fn hate_on(w: &World, npc: i32, target: i32) -> f64 {
    w.objects
        .get_component::<AggroList>(&npc)
        .and_then(|a| a.0.get(&target).map(|i| i.hate))
        .unwrap_or(0.0)
}

fn set_hp_percent(w: &mut World, oid: i32, percent: f64) {
    let v = w.objects.get_component_mut::<Vitals>(&oid).unwrap();
    v.cur_hp = f64::from(v.max_hp) * percent / 100.0;
}

fn use_registry(w: &mut World, berserker_kill_ids: Vec<i32>) {
    w.quests = std::sync::Arc::new(crate::scripts::build_registry(
        Vec::new(),
        berserker_kill_ids,
    ));
}

#[test]
fn berserker_kill_ids_cover_every_clan_mate() {
    let data = crate::data::NpcData::from_templates(vec![
        monster_template(20086, &["ant"]),
        monster_template(5000, &["ant"]),
        monster_template(5001, &["orc"]),
    ]);
    assert_eq!(
        crate::scripts::monster_ais::berserker_kill_ids(&data),
        vec![5000, 20086]
    );
}

#[test]
fn berserkers_roar_for_clan_mates_up_to_their_cap() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    // Ant Guard roars three times at most; the orc is not of the ant clan.
    add_monster(
        &mut w,
        NPC_OID + 10,
        monster_template(20086, &["ant"]),
        100,
        0,
    );
    add_monster(
        &mut w,
        NPC_OID + 11,
        monster_template(20267, &["orc"]),
        100,
        20,
    );
    w.data
        .npc_data
        .insert_for_test(monster_template(5000, &["ant"]));
    use_registry(&mut w, vec![5000, 20086, 20267]);
    for _ in 0..4 {
        kill_with(&mut w, 5000, &[]);
    }
    assert_eq!(script_value(&w, NPC_OID + 10), 3);
    assert_eq!(script_value(&w, NPC_OID + 11), 0);
}

#[test]
fn see_through_silent_move_flags_the_monster_on_spawn() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    add_monster(&mut w, NPC_OID + 10, monster_template(18001, &[]), 100, 0);
    quests::notify_spawn(&mut w, NPC_OID + 10, 18001);
    assert!(
        w.objects
            .get_component::<Npc>(&(NPC_OID + 10))
            .unwrap()
            .see_through_silent_move
    );
}

#[test]
fn a_scout_strikes_a_player_who_turns_their_back() {
    let (mut w, mut rx, _) = setup(40, &[], &[]);
    let mut t = monster_template(20084, &[]);
    t.aggro_range = 500;
    // The player faces east (heading 0); the scout stands to their west.
    add_monster(&mut w, NPC_OID + 10, t, -50, 0);
    drain(&mut rx);
    w.force_rolls([0, 2]);
    quests::handle_creature_see_sweep(&mut w);
    assert!(said(&drain(&mut rx), "Your rear is practically unguarded!"));
    assert_eq!(hate_on(&w, NPC_OID + 10, PLAYER), 200.0);
}

#[test]
fn a_scout_in_front_of_the_player_leaves_them_alone() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    let mut t = monster_template(20084, &[]);
    t.aggro_range = 500;
    add_monster(&mut w, NPC_OID + 10, t, 50, 0);
    w.force_rolls([0, 2]);
    quests::handle_creature_see_sweep(&mut w);
    assert_eq!(hate_on(&w, NPC_OID + 10, PLAYER), 0.0);
}

#[test]
fn a_wounded_overlord_shouts_for_its_ultimate_buff() {
    let (mut w, mut rx, _) = setup(40, &[], &[]);
    add_monster(&mut w, NPC_OID + 10, monster_template(20270, &[]), 50, 0);
    set_hp_percent(&mut w, NPC_OID + 10, 50.0);
    drain(&mut rx);
    w.force_rolls([0, 1]);
    quests::notify_attack(&mut w, PLAYER, NPC_OID + 10, 20270, None, false);
    assert!(
        !said(
            &drain(&mut rx),
            "I never thought I'd use this against a novice!"
        ),
        "above 30% HP"
    );
    set_hp_percent(&mut w, NPC_OID + 10, 20.0);
    w.force_rolls([0, 1]);
    quests::notify_attack(&mut w, PLAYER, NPC_OID + 10, 20270, None, false);
    assert!(said(
        &drain(&mut rx),
        "I never thought I'd use this against a novice!"
    ));
}

#[test]
fn a_fighting_mob_turns_on_a_much_lower_level_player() {
    let (mut w, _rx, _) = setup(20, &[], &[]);
    let oid = NPC_OID + 10;
    add_monster(&mut w, oid, monster_template(20621, &[]), 50, 0);
    quests::notify_attack(&mut w, PLAYER, oid, 20621, None, false);
    let key = ("AttackLowLevelMonsters", "LOOK_AROUND".to_string(), oid, 0);
    let seq = *w
        .script_timers
        .get(&key)
        .expect("the attack starts the look-around timer");

    w.objects
        .get_component_mut::<NpcAi>(&oid)
        .unwrap()
        .intention = NpcIntention::Attack;
    quests::handle_script_timer(
        &mut w,
        "AttackLowLevelMonsters",
        "LOOK_AROUND".into(),
        oid,
        0,
        seq,
        0,
    );
    assert_eq!(
        hate_on(&w, oid, PLAYER),
        700.0,
        "level 20 + 15 is below the mob's 40"
    );
    assert!(w.script_timers.contains_key(&key), "and keeps looking");
}

#[test]
fn a_dying_stakato_calls_its_privates_on_the_killer() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    let mut t = monster_template(21652, &[]);
    t.ai_params.insert("SummonPrivateRate".into(), "100".into());
    t.minions = vec![crate::data::npc_data::MinionHolder {
        npc_id: 5001,
        count: 2,
        respawn_secs: 0,
        group: "Privates".into(),
    }];
    w.data.npc_data.insert_for_test(t);
    w.data.npc_data.insert_for_test(monster_template(5001, &[]));
    kill_with(&mut w, 21652, &[0]);
    let privates = w.npcs_by_id.get(&5001).cloned().unwrap_or_default();
    assert_eq!(privates.len(), 2);
    for private in privates {
        assert_eq!(hate_on(&w, private, PLAYER), 500.0);
    }
}

#[test]
fn a_beetle_avenges_its_fallen_partner() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    let leader = NPC_OID + 10;
    let partner = NPC_OID + 11;
    add_monster(&mut w, leader, monster_template(21432, &[]), 50, 0);
    add_monster(&mut w, partner, monster_template(21433, &[]), 60, 0);
    w.objects.add_components(&partner, MinionOf(leader));
    w.objects.add_components(
        &leader,
        crate::game_loop::npc::minions::Minions(vec![partner]),
    );
    crate::game_loop::npc::minions::add_hate(&mut w, leader, PLAYER, 5.0);
    npc::npc_do_die(&mut w, partner, PLAYER);
    assert_eq!(
        hate_on(&w, leader, PLAYER),
        1000.0,
        "aggro cleared, then 1000 on its target"
    );
}

#[test]
fn a_bandit_leader_shouts_on_spawn_and_as_it_dies() {
    let (mut w, mut rx, _) = setup(40, &[], &[]);
    let oid = NPC_OID + 10;
    let mut t = monster_template(20376, &[]);
    for (i, id) in [1000154, 1000155, 1000156, 1000157].into_iter().enumerate() {
        t.ai_params
            .insert(format!("ShoutMsg{}", i + 1), id.to_string());
    }
    add_monster(&mut w, oid, t, 50, 0);
    drain(&mut rx);
    quests::notify_spawn(&mut w, oid, 20376);
    assert!(said(&drain(&mut rx), "Hail Varika!!"));
    let key = ("WarriorShouts", "SHOUT".to_string(), oid, 0);
    assert!(
        w.script_timers.contains_key(&key),
        "ShoutMsg2/3 start the shout timer"
    );

    w.force_rolls([0]);
    npc::npc_do_die(&mut w, oid, PLAYER);
    assert!(said(&drain(&mut rx), "Varika! Go first!"));
    assert!(!w.script_timers.contains_key(&key));
}

#[test]
fn ketra_spares_its_allies_and_punishes_a_traitor() {
    const MARK_1: i32 = 7211;
    const MARK_2: i32 = 7212;
    const Q605: &str = "Q00605_AllianceWithKetraOrcs";
    let (mut w, _rx, _) = setup(74, &quest_rows([MARK_1, MARK_2]), &[]);
    let footman = NPC_OID + 10;
    add_monster(&mut w, footman, monster_template(21324, &[]), 50, 0);
    assert!(
        quests::npc_hate_allows(&mut w, footman, 21324, PLAYER),
        "no mark: fair game"
    );

    give(&mut w, MARK_2, 1);
    seed_started(&mut w, PLAYER, Q605, 2);
    assert!(
        !quests::npc_hate_allows(&mut w, footman, 21324, PLAYER),
        "an ally is left alone"
    );

    kill_with(&mut w, 21324, &[]);
    assert_eq!(item_count(&w, PLAYER, MARK_2), 0);
    assert_eq!(item_count(&w, PLAYER, MARK_1), 1, "one level down");
    assert!(
        quest_of(&w, PLAYER, Q605).is_none(),
        "the alliance quest is dropped"
    );
    assert!(
        quests::npc_hate_allows(&mut w, footman, 21324, PLAYER),
        "the traitor is an enemy now"
    );
    kill_with(&mut w, 21324, &[]);
    assert_eq!(
        item_count(&w, PLAYER, MARK_1),
        1,
        "who is no ally loses nothing more"
    );
}

#[test]
fn only_allied_party_members_pay_for_killing_an_ally_and_bosses_cost_nothing() {
    const MARK_1: i32 = 7211;
    const Q605: &str = "Q00605_AllianceWithKetraOrcs";
    const Q606: &str = "Q00606_BattleAgainstVarkaSilenos";
    const STRANGER: i32 = 3002;
    const HEKATON: i32 = 25299;
    let (mut w, _rx, _) = setup(74, &quest_rows([MARK_1]), &[]);
    let _rx2 = ingame_player(&mut w, 2, STRANGER, 10, 0, 0);
    make_party(&mut w, &[PLAYER, STRANGER], LootRule::FindersKeepers);
    give(&mut w, MARK_1, 1);
    seed_started(&mut w, PLAYER, Q605, 2);
    seed_started(&mut w, STRANGER, Q606, 1);
    kill_with(&mut w, HEKATON, &[]);
    assert_eq!(item_count(&w, PLAYER, MARK_1), 1);
    kill_with(&mut w, 21324, &[]);
    assert_eq!(item_count(&w, PLAYER, MARK_1), 0);
    assert!(quest_of(&w, PLAYER, Q605).is_none());
    assert!(quest_of(&w, STRANGER, Q606).is_some());
}

fn add_chest(w: &mut World, oid: i32, id: i32) {
    let mut t = monster_template(id, &[]);
    t.type_name = "Chest".into();
    w.data.npc_data.insert_for_test(t);
    add_test_npc(w, oid, id, "Chest", 40, 50, 0, 0);
}

fn npc_var(w: &World, oid: i32, key: &str) -> i32 {
    w.objects
        .get_component::<Npc>(&oid)
        .unwrap()
        .vars
        .get(key)
        .copied()
        .unwrap_or(0)
}

#[test]
fn a_treasure_box_blows_up_on_the_first_touch_and_then_vanishes() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    let chest = NPC_OID + 10;
    add_chest(&mut w, chest, 18265);
    // A skill that merely sees the box, aimed elsewhere, does not set it off.
    quests::notify_skill_see(&mut w, PLAYER, chest, 18265, 1177, false);
    assert_eq!(npc_var(&w, chest, "interacted"), 0);
    quests::notify_attack(&mut w, PLAYER, chest, 18265, None, false);
    assert_eq!(npc_var(&w, chest, "interacted"), 1);

    quests::notify_spell_finished(&mut w, chest, 18265, 4143, 0);
    assert!(
        w.objects.get_component::<Npc>(&chest).is_none(),
        "the box is gone after its blast"
    );
}

#[test]
fn a_mimic_is_left_to_the_monster_ai() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    let mimic = NPC_OID + 10;
    add_chest(&mut w, mimic, 21671);
    quests::notify_skill_see(&mut w, PLAYER, mimic, 21671, 1177, true);
    quests::notify_attack(&mut w, PLAYER, mimic, 21671, None, false);
    quests::notify_spell_finished(&mut w, mimic, 21671, 4143, 0);
    assert_eq!(npc_var(&w, mimic, "interacted"), 0);
    assert!(w.objects.get_component::<Npc>(&mimic).is_some());
}

fn area_page(dir: &str, file: &str, oid: i32) -> String {
    crate::data::htm_cache::read_htm(format!(
        "{}data/scripts/ai/areas/{dir}/{file}",
        crate::data::DIST_GAME
    ))
    .unwrap_or_else(|| panic!("missing {dir}/{file}"))
    .replace("%objectId%", &oid.to_string())
}

#[test]
fn mozella_lets_only_level_55_and_below_into_cruma_tower() {
    let (mut w, mut rx, n) = setup(60, &[], &[30483]);
    drain(&mut rx);
    assert!(quests::notify_first_talk(&mut w, 1, PLAYER, n[0], 30483));
    assert_eq!(
        last_html(&drain(&mut rx)),
        Some(area_page("CrumaTower", "30483.html", n[0]))
    );
    w.objects.add_components(&PLAYER, LastFolkNpc(n[0]));
    assert_eq!(
        event(&mut w, &mut rx, "CrumaTower", "ENTER"),
        Some(area_page("CrumaTower", "30483-1.html", n[0]))
    );

    set_level(&mut w, 55);
    event(&mut w, &mut rx, "CrumaTower", "ENTER");
    let pos = *w.objects.get_component::<Position>(&PLAYER).unwrap();
    assert!(
        [17776, 17680].contains(&pos.x) && pos.y == 113968,
        "teleported into the tower: {pos:?}"
    );
}

#[test]
fn the_corpse_of_deadman_spawns_dead() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    add_monster(&mut w, NPC_OID + 10, monster_template(18119, &[]), 50, 0);
    quests::notify_spawn(&mut w, NPC_OID + 10, 18119);
    assert!(
        w.objects
            .get_component::<Vitals>(&(NPC_OID + 10))
            .unwrap()
            .dead
    );
}

#[test]
fn the_altar_gatekeeper_announces_once_per_30_seconds() {
    let (mut w, mut rx, _) = setup(40, &[], &[32051, 32051]);
    let line = "The door to the 3rd floor of the altar is now open.";
    drain(&mut rx);
    quests::notify_spawn(&mut w, NPC_OID, 32051);
    assert!(said(&drain(&mut rx), line));
    quests::notify_spawn(&mut w, NPC_OID + 1, 32051);
    assert!(
        !said(&drain(&mut rx), line),
        "the second gatekeeper keeps quiet"
    );
}

fn player_pos(w: &World) -> (i32, i32, i32) {
    let p = w.objects.get_component::<Position>(&PLAYER).unwrap();
    (p.x, p.y, p.z)
}

#[test]
fn porta_pulls_its_attacker_in_when_the_summon_lands() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    let porta = NPC_OID + 10;
    add_monster(&mut w, porta, monster_template(20213, &[]), 400, 0);
    w.objects
        .get_component_mut::<Npc>(&porta)
        .unwrap()
        .vars
        .insert("attacked".into(), 1);
    quests::notify_spell_finished(&mut w, porta, 20213, 4161, PLAYER);
    assert_eq!(player_pos(&w).0, 400);
    assert_eq!(npc_var(&w, porta, "attacked"), 0);
}

#[test]
fn the_pagan_gatekeeper_sends_unmarked_low_levels_to_rune() {
    let (mut w, _rx, _) = setup(60, &quest_rows([8067]), &[]);
    let mut t = monster_template(22136, &[]);
    t.aggro_range = 500;
    add_monster(&mut w, NPC_OID + 10, t, 50, 0);
    give(&mut w, 8067, 1);
    quests::handle_creature_see_sweep(&mut w);
    assert_eq!(
        player_pos(&w),
        (0, 0, 0),
        "a Pagan's Mark lets them through"
    );

    let (mut w, _rx, _) = setup(60, &[], &[]);
    let mut t = monster_template(22136, &[]);
    t.aggro_range = 500;
    add_monster(&mut w, NPC_OID + 10, t, 50, 0);
    quests::handle_creature_see_sweep(&mut w);
    let (x, y, _) = player_pos(&w);
    assert_eq!((x, y), (43797, -48141), "sent to Rune Township");
}

#[test]
fn pasture_raiders_flee_when_a_clan_mate_falls() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    let raider = NPC_OID + 10;
    add_monster(&mut w, raider, monster_template(21443, &[]), 130, 0);
    w.data
        .npc_data
        .insert_for_test(monster_template(21444, &[]));
    kill_with(&mut w, 21444, &[]);
    let ai = w.objects.get_component::<NpcAi>(&raider).unwrap();
    assert_eq!(ai.intention, NpcIntention::MoveTo);
}

#[test]
fn a_struck_splendor_ninja_splits_off_its_other_self() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    let ninja = NPC_OID + 10;
    add_monster(&mut w, ninja, monster_template(21524, &[]), 50, 0);
    w.data
        .npc_data
        .insert_for_test(monster_template(21525, &[]));
    quests::notify_spawn(&mut w, ninja, 21524);
    assert!(
        w.script_timers
            .contains_key(&("SplendorNinjas", "TELEPORT".to_string(), ninja, 0))
    );
    assert!(
        !w.script_timers
            .contains_key(&("SplendorNinjas", "DESPAWN".to_string(), ninja, 0)),
        "the main form stays"
    );

    w.force_rolls([0, 5, 5]);
    quests::notify_attack(&mut w, PLAYER, ninja, 21524, None, false);
    let selves = w.npcs_by_id.get(&21525).cloned().unwrap_or_default();
    assert_eq!(selves.len(), 1);
    assert_eq!(hate_on(&w, selves[0], PLAYER), 999.0);
    quests::notify_attack(&mut w, PLAYER, ninja, 21524, None, false);
    assert_eq!(w.npcs_by_id.get(&21525).map_or(0, Vec::len), 1, "only once");
}

#[test]
fn gordon_hunts_a_cursed_weapon_wielder() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    let mut t = monster_template(29095, &[]);
    t.aggro_range = 500;
    add_monster(&mut w, NPC_OID + 10, t, 50, 0);
    quests::notify_spawn(&mut w, NPC_OID + 10, 29095);
    assert!(
        !w.objects
            .get_component::<Npc>(&(NPC_OID + 10))
            .unwrap()
            .can_return_to_spawn_point
    );
    quests::handle_creature_see_sweep(&mut w);
    assert_eq!(
        hate_on(&w, NPC_OID + 10, PLAYER),
        0.0,
        "an ordinary player is ignored"
    );

    let (mut w, _rx, _) = setup(40, &[], &[]);
    let mut t = monster_template(29095, &[]);
    t.aggro_range = 500;
    add_monster(&mut w, NPC_OID + 10, t, 50, 0);
    w.objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .cursed_weapon_equipped_id = 8190;
    quests::handle_creature_see_sweep(&mut w);
    assert_eq!(hate_on(&w, NPC_OID + 10, PLAYER), 999.0);
}

const DELU_SUPPLIER: i32 = 21104;
const OTHER_DUELIST: i32 = 7777;

/// A Delu Lizardman already fighting someone else who is struck by a third
/// party cries foul: the idle monsters around join in on the intruder, and
/// the 20-second duel timer clears the flag.
#[test]
fn a_delu_duel_interrupted_calls_the_neighbours() {
    let (mut w, mut rx, _) = setup(40, &[], &[]);
    let delu = NPC_OID + 10;
    let neighbour = NPC_OID + 11;
    add_monster(&mut w, delu, monster_template(DELU_SUPPLIER, &[]), 50, 0);
    add_monster(&mut w, neighbour, monster_template(20001, &[]), 300, 0);
    crate::game_loop::npc::minions::add_hate(&mut w, delu, OTHER_DUELIST, 100.0);
    drain(&mut rx);
    w.force_rolls([3, 0]);
    quests::notify_attack(&mut w, PLAYER, delu, DELU_SUPPLIER, None, false);
    let pkts = drain(&mut rx);
    assert!(said(&pkts, "Foul! Kill the coward!"));
    assert!(said(&pkts, "Die, you coward!"));
    assert_eq!(hate_on(&w, neighbour, PLAYER), 999.0);
    assert_eq!(script_value(&w, delu), PLAYER);

    let key = ("PlainsOfDion", "DUEL_OVER".to_string(), delu, 0);
    let seq = *w.script_timers.get(&key).expect("the duel timer runs");
    quests::handle_script_timer(&mut w, "PlainsOfDion", "DUEL_OVER".into(), delu, 0, seq, 0);
    assert_eq!(script_value(&w, delu), 0, "the duel is over");
}

/// The opponent of the duel striking back is no interruption.
#[test]
fn a_delu_duel_opponent_is_no_intruder() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    let delu = NPC_OID + 10;
    add_monster(&mut w, delu, monster_template(DELU_SUPPLIER, &[]), 50, 0);
    crate::game_loop::npc::minions::add_hate(&mut w, delu, PLAYER, 100.0);
    quests::notify_attack(&mut w, PLAYER, delu, DELU_SUPPLIER, None, false);
    assert_eq!(script_value(&w, delu), 0);
}

/// A Delu Lizardman challenges a player within a level of its own on sight,
/// and ignores one two levels away.
#[test]
fn a_delu_challenges_a_player_of_its_level() {
    for (level, challenged) in [(41, true), (42, false)] {
        let (mut w, mut rx, _) = setup(level, &[], &[]);
        let delu = NPC_OID + 10;
        let mut t = monster_template(DELU_SUPPLIER, &[]);
        t.aggro_range = 500;
        add_monster(&mut w, delu, t, 50, 0);
        drain(&mut rx);
        w.force_rolls([2]);
        quests::handle_creature_see_sweep(&mut w);
        assert_eq!(
            said(&drain(&mut rx), "This is personal!"),
            challenged,
            "level {level}"
        );
        assert_eq!(
            hate_on(&w, delu, PLAYER) == 999.0,
            challenged,
            "level {level}"
        );
    }
}

/// Hot Springs monsters spread disease to a caster only when they are among
/// the spell's targets: an untargeted spell leaves the disease rolls unused.
#[test]
fn hot_springs_disease_needs_the_monster_as_a_target() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    let flava = NPC_OID + 10;
    add_monster(&mut w, flava, monster_template(21316, &[]), 50, 0);
    w.force_rolls([77, 78]);
    quests::notify_skill_see(&mut w, PLAYER, flava, 21316, 1177, false);
    assert_eq!(
        w.roll(100),
        77,
        "no disease roll for a spell aimed elsewhere"
    );
    w.clear_forced_rolls();
    w.force_rolls([77, 78, 79]);
    quests::notify_skill_see(&mut w, PLAYER, flava, 21316, 1177, true);
    assert_eq!(w.roll(100), 79, "a targeted spell rolls for two diseases");
}

/// The world has a player in a fight with a necromancer and a dead monster beside them.
fn necromancer_beside_corpse(necromancer_id: i32) -> (World, i32, i32) {
    const UNDEAD: i32 = 21548;
    let (mut w, _rx, _) = setup(40, &[], &[]);
    w.data.skill_data = dist::skills_owned();
    let mut necromancer = monster_template(necromancer_id, &[]);
    necromancer
        .ai_params
        .insert("SummonPrivate".into(), UNDEAD.to_string());
    necromancer
        .ai_skill_params
        .insert("ClearCorpse".into(), (4672, 1));
    w.data
        .npc_data
        .insert_for_test(monster_template(UNDEAD, &[]));
    let (raiser, corpse) = (NPC_OID + 10, NPC_OID + 11);
    add_monster(&mut w, raiser, necromancer, 50, 0);
    add_monster(&mut w, corpse, monster_template(5001, &[]), 80, 0);
    npc::npc_do_die(&mut w, corpse, PLAYER);
    quests::notify_spawn(&mut w, raiser, necromancer_id);
    (w, raiser, corpse)
}

fn raised_undead(w: &World) -> Vec<i32> {
    w.npcs_by_id.get(&21548).cloned().unwrap_or_default()
}

#[test]
fn a_necromancer_turns_a_corpse_into_an_undead_minion() {
    let (mut w, raiser, corpse) = necromancer_beside_corpse(21557);
    crate::game_loop::npc::minions::add_hate(&mut w, raiser, PLAYER, 5.0);
    w.force_rolls([0; 500]);
    advance_ticks(&mut w, 50);
    let undead = raised_undead(&w);
    assert_eq!(undead.len(), 1);
    assert!(hate_on(&w, undead[0], PLAYER) >= 1000.0);
    let leader = w.objects.get_component::<MinionOf>(&undead[0]);
    assert_eq!(leader.map(|minion| minion.0), Some(raiser));

    advance_ticks(&mut w, 50);
    assert_eq!(raised_undead(&w).len(), 1, "the corpse is used up");
    assert!(!w.objects.has_component::<Npc>(&corpse));
}

#[test]
fn a_necromancer_raises_the_dead_even_without_showing_the_spell() {
    let (mut w, raiser, corpse) = necromancer_beside_corpse(21557);
    crate::game_loop::npc::minions::add_hate(&mut w, raiser, PLAYER, 5.0);
    let mut without_spell = w.data.npc_data.get(21557).unwrap().clone();
    without_spell.ai_skill_params.clear();
    w.data.npc_data.insert_for_test(without_spell);
    w.force_rolls([0; 500]);
    advance_ticks(&mut w, 50);
    assert_eq!(raised_undead(&w).len(), 1);
    assert!(!w.objects.has_component::<Npc>(&corpse));
}

#[test]
fn a_necromancer_without_an_enemy_leaves_the_corpse_alone() {
    let (mut w, ..) = necromancer_beside_corpse(21557);
    w.force_rolls([0; 500]);
    advance_ticks(&mut w, 50);
    assert!(raised_undead(&w).is_empty());
}

#[test]
fn a_requiem_lord_needs_a_fallen_player() {
    let (mut w, raiser, _) = necromancer_beside_corpse(21596);
    crate::game_loop::npc::minions::add_hate(&mut w, raiser, PLAYER, 5.0);
    w.force_rolls([0; 500]);
    advance_ticks(&mut w, 50);
    assert!(raised_undead(&w).is_empty());
}
