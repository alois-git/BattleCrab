//! CT_0 `ai/others` monster behaviours (`scripts/monster_ais.rs`).

use super::ct0_q222_q263::{give, kill_with, quest_rows, said, setup};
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
    w.quests = std::sync::Arc::new(crate::scripts::build_registry(Vec::new(), berserker_kill_ids));
}

#[test]
fn berserker_kill_ids_cover_every_clan_mate() {
    let data = crate::data::NpcData::from_templates(vec![
        monster_template(20086, &["ant"]),
        monster_template(5000, &["ant"]),
        monster_template(5001, &["orc"]),
    ]);
    assert_eq!(crate::scripts::monster_ais::berserker_kill_ids(&data), vec![5000, 20086]);
}

#[test]
fn berserkers_roar_for_clan_mates_up_to_their_cap() {
    let (mut w, _rx, _) = setup(40, &[], &[]);
    // Ant Guard roars three times at most; the orc is not of the ant clan.
    add_monster(&mut w, NPC_OID + 10, monster_template(20086, &["ant"]), 100, 0);
    add_monster(&mut w, NPC_OID + 11, monster_template(20267, &["orc"]), 100, 20);
    w.data.npc_data.insert_for_test(monster_template(5000, &["ant"]));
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
    assert!(w.objects.get_component::<Npc>(&(NPC_OID + 10)).unwrap().see_through_silent_move);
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
    assert!(!said(&drain(&mut rx), "I never thought I'd use this against a novice!"), "above 30% HP");
    set_hp_percent(&mut w, NPC_OID + 10, 20.0);
    w.force_rolls([0, 1]);
    quests::notify_attack(&mut w, PLAYER, NPC_OID + 10, 20270, None, false);
    assert!(said(&drain(&mut rx), "I never thought I'd use this against a novice!"));
}

#[test]
fn a_fighting_mob_turns_on_a_much_lower_level_player() {
    let (mut w, _rx, _) = setup(20, &[], &[]);
    let oid = NPC_OID + 10;
    add_monster(&mut w, oid, monster_template(20621, &[]), 50, 0);
    quests::notify_attack(&mut w, PLAYER, oid, 20621, None, false);
    let key = ("AttackLowLevelMonsters", "LOOK_AROUND".to_string(), oid, 0);
    let seq = *w.script_timers.get(&key).expect("the attack starts the look-around timer");

    w.objects.get_component_mut::<NpcAi>(&oid).unwrap().intention = NpcIntention::Attack;
    quests::handle_script_timer(&mut w, "AttackLowLevelMonsters", "LOOK_AROUND".into(), oid, 0, seq, 0);
    assert_eq!(hate_on(&w, oid, PLAYER), 700.0, "level 20 + 15 is below the mob's 40");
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
    w.objects.add_components(&leader, crate::game_loop::npc::minions::Minions(vec![partner]));
    crate::game_loop::npc::minions::add_hate(&mut w, leader, PLAYER, 5.0);
    npc::npc_do_die(&mut w, partner, PLAYER);
    assert_eq!(hate_on(&w, leader, PLAYER), 1000.0, "aggro cleared, then 1000 on its target");
}

#[test]
fn a_bandit_leader_shouts_on_spawn_and_as_it_dies() {
    let (mut w, mut rx, _) = setup(40, &[], &[]);
    let oid = NPC_OID + 10;
    let mut t = monster_template(20376, &[]);
    for (i, id) in [1000154, 1000155, 1000156, 1000157].into_iter().enumerate() {
        t.ai_params.insert(format!("ShoutMsg{}", i + 1), id.to_string());
    }
    add_monster(&mut w, oid, t, 50, 0);
    drain(&mut rx);
    quests::notify_spawn(&mut w, oid, 20376);
    assert!(said(&drain(&mut rx), "Hail Varika!!"));
    let key = ("WarriorShouts", "SHOUT".to_string(), oid, 0);
    assert!(w.script_timers.contains_key(&key), "ShoutMsg2/3 start the shout timer");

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
    assert!(quests::npc_hate_allows(&mut w, footman, 21324, PLAYER), "no mark: fair game");

    give(&mut w, MARK_2, 1);
    seed_started(&mut w, PLAYER, Q605, 2);
    assert!(!quests::npc_hate_allows(&mut w, footman, 21324, PLAYER), "an ally is left alone");

    kill_with(&mut w, 21324, &[]);
    assert_eq!(item_count(&w, PLAYER, MARK_2), 0);
    assert_eq!(item_count(&w, PLAYER, MARK_1), 1, "one level down");
    assert!(quest_of(&w, PLAYER, Q605).is_none(), "the alliance quest is dropped");
}
