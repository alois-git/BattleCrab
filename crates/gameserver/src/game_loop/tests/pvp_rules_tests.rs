//! The C4 rules for the PvP flag, karma, death and what comes after it, on the
//! real game data.

use super::*;
use crate::data::zone_data::ZoneKind;
use crate::game_loop::combat::death::{self, handle_revive_answer, player_do_die};
use crate::game_loop::combat::pvp;
use crate::game_loop::servitor::{servitor_of, summon_servitor};
use crate::game_loop::skills::effects::apply_skill_effects;
use crate::game_loop::tests::clans_tests::install_clan;
use crate::model::components::combat::PvpState;

const A: i32 = 3001;
const B: i32 = 3002;
const A_CLIENT: u32 = 1;
const PLAIN_MONSTER: i32 = 20001;
/// An Alligator, worth exp to a level 40 player.
const LEVEL_40_MONSTER: i32 = 20135;
/// Clear of the ids that summoned servitors get, which start at `NPC_OID`.
const MONSTER: i32 = NPC_OID + 50;
const PHANTOM_SERVITOR: i32 = 14799;
const WIND_STRIKE: i32 = 1177;
const HYDRO_BLAST: i32 = 1235;
const HEAL: i32 = 1015;
const SLEEP: i32 = 1069;
const RESURRECTION: (i32, i32) = (1016, 9);
const LUCKY: i32 = 194;

/// Two level 40 players on the real game data, 50 units apart.
fn real_world() -> World {
    let (mut world, ..) = combat_test_world();
    world.data = dist::game_data_owned();
    for (client_id, oid, x) in [(A_CLIENT, A, 0), (2, B, 50)] {
        let _rx = ingame_caster(&mut world, client_id, oid, x, 0);
        put_at_level(&mut world, oid, 40, 1_000_000);
        for (max, id) in [(1, WIND_STRIKE), (1, HEAL), (1, SLEEP)] {
            let book = world.objects.get_component_mut::<SkillBook>(&oid).unwrap();
            book.0.insert(id, max);
        }
    }
    world
}

fn put_at_level(world: &mut World, oid: i32, level: i32, exp_into_the_level: i64) {
    let exp = world.data.experience.exp_for_level(level) + exp_into_the_level;
    let p = world.objects.get_component_mut::<Player>(&oid).unwrap();
    (p.level, p.exp) = (level, exp);
}

fn player(world: &World, oid: i32) -> &Player {
    world.objects.get_component::<Player>(&oid).unwrap()
}

fn player_mut(world: &mut World, oid: i32) -> &mut Player {
    world.objects.get_component_mut::<Player>(&oid).unwrap()
}

fn flag(world: &World, oid: i32) -> PvpState {
    *world.objects.get_component::<PvpState>(&oid).unwrap()
}

fn flag_ticks_left(world: &World, oid: i32) -> u64 {
    flag(world, oid).expires_tick - world.tick
}

/// Asks for a cast as the client does. Whether it started.
fn try_cast(world: &mut World, target: i32, skill_id: i32, is_ctrl_pressed: bool) -> bool {
    combat::target::set_ref(world, A, Some(target));
    let vitals = world.objects.get_component_mut::<Vitals>(&A).unwrap();
    (vitals.max_mp, vitals.cur_mp) = (1000, 1000.0);
    use_magic(world, A_CLIENT, A, skill_id, is_ctrl_pressed, false);
    world.objects.has_component::<Casting>(&A)
}

fn summon_for(world: &mut World, owner: i32) -> i32 {
    summon_servitor(world, owner, PHANTOM_SERVITOR, 1, 1200, 0, 0).expect("a servitor")
}

// --- The flag ----------------------------------------------------------------

#[test]
fn an_attack_on_a_clean_player_keeps_the_flag_long() {
    let mut world = real_world();
    pvp::update_pvp_status_target(&mut world, A, B);
    assert_eq!(flag_ticks_left(&world, A), 400);

    world.tick += 100;
    pvp::update_pvp_status(&mut world, A);
    assert_eq!(
        flag_ticks_left(&world, A),
        400,
        "a later harmless act keeps it long"
    );

    world.tick += 400;
    pvp::pvp_flag_tick(&mut world);
    assert_eq!(flag(&world, A).flag, 0);
    pvp::update_pvp_status(&mut world, A);
    assert_eq!(flag_ticks_left(&world, A), 200, "a new flag starts short");
}

#[test]
fn karma_ends_the_flag_and_a_red_player_gets_none() {
    let mut world = real_world();
    pvp::update_pvp_status_target(&mut world, A, B);
    pvp::set_karma(&mut world, A, 240);
    assert_eq!(flag(&world, A).flag, 0);

    pvp::update_pvp_status_target(&mut world, A, B);
    assert_eq!(flag(&world, A).flag, 0);
}

#[test]
fn a_red_player_gets_no_karma_for_killing_a_flagged_one() {
    let mut world = real_world();
    pvp::set_karma(&mut world, A, 240);
    pvp_flag(&mut world, B);

    player_do_die(&mut world, B, A);

    let killer = player(&world, A);
    assert_eq!(
        (killer.karma, killer.pvp_kills, killer.pk_kills),
        (240, 1, 0)
    );
}

#[test]
fn leaving_an_arena_does_not_flag() {
    let (mut world, ..) = test_world();
    insert_zone(&mut world, ZoneKind::Pvp, -500, 500, -500, 500);
    let _rx = ingame_player(&mut world, 1, A, 0, 0, 0);
    zones::revalidate_zone(&mut world, A, true);
    assert!(pvp::in_pvp_zone(&world, A));

    world.objects.get_component_mut::<Position>(&A).unwrap().x = 1000;
    zones::revalidate_zone(&mut world, A, true);

    assert!(!pvp::in_pvp_zone(&world, A));
    assert_eq!(flag(&world, A).flag, 0);
}

#[test]
fn healing_the_servitor_of_a_flagged_player_flags() {
    let mut world = real_world();
    let servitor = summon_for(&mut world, B);
    pvp_flag(&mut world, B);
    assert!(try_cast(&mut world, servitor, HEAL, true));
    advance_ticks(&mut world, 100);
    assert_ne!(flag(&world, A).flag, 0);

    let mut world = real_world();
    let own_servitor = summon_for(&mut world, A);
    pvp::set_karma(&mut world, B, 240);
    assert!(try_cast(&mut world, own_servitor, HEAL, true));
    advance_ticks(&mut world, 100);
    assert_eq!(flag(&world, A).flag, 0, "helping one's own does not");
}

#[test]
fn a_servitor_that_helps_flags_its_owner() {
    let mut world = real_world();
    let servitor = summon_for(&mut world, A);
    pvp::update_pvp_status(&mut world, servitor);
    assert_eq!(flag(&world, A).flag, 1);
}

// --- Ctrl --------------------------------------------------------------------

#[test]
fn ctrl_opens_a_clean_player_to_damage_skills_only() {
    let start = |skill_id: i32, is_ctrl_pressed: bool| {
        let mut world = real_world();
        try_cast(&mut world, B, skill_id, is_ctrl_pressed)
    };
    assert!(!start(WIND_STRIKE, false));
    assert!(start(WIND_STRIKE, true));
    assert!(!start(SLEEP, true));
}

#[test]
fn a_heal_on_an_enemy_needs_ctrl() {
    let mut world = real_world();
    pvp_flag(&mut world, B);
    assert!(!try_cast(&mut world, B, HEAL, false));
    assert!(try_cast(&mut world, B, HEAL, true));
}

// --- Death -------------------------------------------------------------------

#[test]
fn a_red_player_restarts_outside_the_town() {
    const TALKING_ISLAND: (i32, i32, i32) = (-84318, 244579, -3730);
    let restart_with = |karma: i32, pk_kills: i32| {
        let mut world = real_world();
        let position = world.objects.get_component_mut::<Position>(&A).unwrap();
        (position.x, position.y, position.z) = TALKING_ISLAND;
        (
            player_mut(&mut world, A).karma,
            player_mut(&mut world, A).pk_kills,
        ) = (karma, pk_kills);
        world.objects.get_component_mut::<Vitals>(&A).unwrap().dead = true;
        world.force_rolls([0; 20]);
        handle_request_restart_point(&mut world, A_CLIENT, &0i32.to_le_bytes());
        advance_ticks(&mut world, 50);
        let arrival = world.objects.get_component::<Position>(&A).unwrap();
        (arrival.x, arrival.y)
    };
    let world = real_world();
    let points = |name: &str| {
        let region = world
            .data
            .map_region
            .region_by_name(name)
            .expect("a region");
        (region.respawn_points.clone(), region.chaotic_points.clone())
    };
    let (island_town, island_outskirts) = points("talking_island_town");
    let (_, floran_outskirts) = points("floran_town");
    let is_near = |(x, y): (i32, i32), points: &[(i32, i32, i32)]| {
        points
            .iter()
            .any(|p| (p.0 - x).abs() <= 100 && (p.1 - y).abs() <= 100)
    };

    assert!(
        is_near(restart_with(0, 9), &island_town),
        "without karma the PKs do not matter"
    );
    assert!(is_near(restart_with(240, 4), &island_outskirts));
    assert!(
        is_near(restart_with(240, 5), &floran_outskirts),
        "5 PKs are too many"
    );
}

#[test]
fn a_resurrection_gives_a_lost_level_back_but_no_extra_hp() {
    let mut world = real_world();
    put_at_level(&mut world, B, 40, 10);
    add_test_npc(&mut world, MONSTER, PLAIN_MONSTER, "Monster", 40, 100, 0, 0);
    player_do_die(&mut world, B, MONSTER);
    assert_eq!(player(&world, B).level, 39);
    let lost = player(&world, B).lost_exp_on_death;

    let skill = skill_by_id(&world, RESURRECTION.0, RESURRECTION.1).unwrap();
    apply_skill_effects(&mut world, A, B, &skill);
    assert!(handle_revive_answer(&mut world, B, true));

    let exp = world.data.experience.exp_for_level(40) + 10;
    let regained = player(&world, B).exp - (exp - lost);
    // 70 % by the skill, scaled by the low WIT of this fighter.
    let share = regained as f64 / lost as f64;
    assert!((share - 0.448).abs() < 0.001, "{regained} of {lost}");
    let level = player(&world, B).level;
    assert_eq!(
        level,
        if player(&world, B).exp >= exp - 10 {
            40
        } else {
            39
        }
    );
    let vitals = world.objects.get_component::<Vitals>(&B).unwrap();
    assert!(
        (vitals.cur_hp / f64::from(vitals.max_hp) - 0.7).abs() < 0.01,
        "70 % HP"
    );

    // The whole loss back gives the whole level back.
    let mut world = real_world();
    put_at_level(&mut world, B, 40, 10);
    add_test_npc(&mut world, MONSTER, PLAIN_MONSTER, "Monster", 40, 100, 0, 0);
    player_do_die(&mut world, B, MONSTER);
    death::do_revive_with(&mut world, B, 70, 0, 0, 100.0);
    assert_eq!((player(&world, B).level, player(&world, B).exp), (40, exp));
}

#[test]
fn a_free_death_leaves_nothing_of_an_older_one() {
    let mut world = real_world();
    player_mut(&mut world, B).lost_exp_on_death = 5000;
    player_mut(&mut world, B).charges = 3;
    let flags = world
        .objects
        .get_component_mut::<model::components::space::ZoneFlags>(&B);
    flags.unwrap().mask = ZoneKind::Pvp.bit();

    player_do_die(&mut world, B, A);

    assert_eq!(player(&world, B).lost_exp_on_death, 0);
    assert_eq!(player(&world, B).charges, 0);
}

#[test]
fn lucky_saves_the_exp_of_a_newbie() {
    for (level, loses) in [(9, false), (10, true)] {
        let mut world = real_world();
        put_at_level(&mut world, B, level, 1000);
        let book = world.objects.get_component_mut::<SkillBook>(&B).unwrap();
        book.0.insert(LUCKY, 1);
        add_test_npc(&mut world, MONSTER, PLAIN_MONSTER, "Monster", 40, 100, 0, 0);
        player_do_die(&mut world, B, MONSTER);
        assert_eq!(
            player(&world, B).lost_exp_on_death > 0,
            loses,
            "level {level}"
        );
    }
}

#[test]
fn a_death_works_off_karma_by_the_exp_it_costs() {
    let karma_after = |is_arena: bool| {
        let mut world = real_world();
        player_mut(&mut world, B).karma = 10_000;
        if is_arena {
            let flags = world
                .objects
                .get_component_mut::<model::components::space::ZoneFlags>(&B);
            flags.unwrap().mask = ZoneKind::Pvp.bit();
        }
        player_do_die(&mut world, B, A);
        let lost_exp = player(&world, B).lost_exp_on_death as f64;
        let expected = 10_000 - (lost_exp / world.data.karma.multiplier(40).unwrap() / 15.0) as i32;
        assert_eq!(player(&world, B).karma, expected);
        expected
    };
    assert!(karma_after(false) < 10_000);
    assert_eq!(
        karma_after(true),
        10_000,
        "a death without a loss works nothing off"
    );
}

#[test]
fn a_raid_charm_guards_a_player_whom_a_raid_boss_kills() {
    const RAID_BOSS: i32 = 25001;
    const FORTUNE_OF_NOBLESSE: (i32, i32) = (1325, 1);
    const RAID_BLESSING: (i32, i32) = (2168, 4);
    const NOBLESSE_BLESSING: (i32, i32) = (1323, 1);
    let die_with = |charm: Option<(i32, i32)>, killer_id: i32| {
        let mut world = real_world();
        // With this setting an item in the bag of a killed player always falls.
        world.cfg.rates.monster_kill_death_drops = crate::config::rates::DeathDropRates {
            max_items: 5,
            ..world.cfg.rates.red_player_death_drops
        };
        world.cfg.character.death_penalty_chance = 100;
        if let Some((id, level)) = charm {
            let skill = skill_by_id(&world, id, level).unwrap();
            apply_skill_effects(&mut world, B, B, &skill);
            assert!(crate::game_loop::abnormal::has_buff(&world, B, id));
        }
        let World { objects, data, .. } = &mut world;
        let bag = objects.get_component_mut::<Inventory>(&B).unwrap();
        // A Broadsword in the bag.
        bag.add_item(&data.item_data, 0x6000_0001, 3, 1);
        add_test_npc(&mut world, MONSTER, killer_id, "Monster", 40, 100, 0, 0);
        // Every roll is the worst one: the item falls, the penalty comes.
        world.force_rolls([0; 20]);
        player_do_die(&mut world, B, MONSTER);
        let bag = world.objects.get_component::<Inventory>(&B).unwrap();
        let keeps_the_sword = bag.items().iter().any(|i| i.object_id == 0x6000_0001);
        let has_buff = |id| crate::game_loop::abnormal::has_buff(&world, B, id);
        assert!(
            charm.is_none_or(|(id, _)| !has_buff(id)),
            "the charm is used up"
        );
        (death::death_penalty::level(&world, B), keeps_the_sword)
    };
    for charm in [FORTUNE_OF_NOBLESSE, RAID_BLESSING] {
        assert_eq!(die_with(Some(charm), RAID_BOSS), (0, true), "{charm:?}");
        assert_eq!(
            die_with(Some(charm), PLAIN_MONSTER),
            (1, false),
            "{charm:?}"
        );
    }
    assert_eq!(die_with(None, RAID_BOSS), (1, false));
    assert_eq!(die_with(Some(NOBLESSE_BLESSING), RAID_BOSS), (1, false));
}

// --- Servitors ---------------------------------------------------------------

#[test]
fn a_servitor_costs_its_lone_owner_exp_but_no_sp() {
    const SUMMON_KAT_THE_CAT: (i32, i32) = (1111, 1);
    let reward = |has_servitor: bool| {
        let mut world = real_world();
        let mut share = 1.0;
        if has_servitor {
            let skill = skill_by_id(&world, SUMMON_KAT_THE_CAT.0, SUMMON_KAT_THE_CAT.1).unwrap();
            share = skill
                .effects
                .iter()
                .find_map(|e| match e {
                    model::skill::effects::SkillEffect::Summon {
                        owner_exp_share, ..
                    } => Some(*owner_exp_share),
                    _ => None,
                })
                .expect("a summoning skill");
            apply_skill_effects(&mut world, A, A, &skill);
            assert!(servitor_of(&world, A).is_some());
        }
        add_test_npc(
            &mut world,
            MONSTER,
            LEVEL_40_MONSTER,
            "Monster",
            40,
            100,
            0,
            0,
        );
        let (exp, sp) = (player(&world, A).exp, player(&world, A).sp);
        combat::npc_receive_damage(&mut world, MONSTER, A, 1_000_000.0, false);
        let killer = player(&world, A);
        ((killer.exp - exp) as f64, (killer.sp - sp) as f64, share)
    };
    let (exp_alone, sp_alone, _) = reward(false);
    let (exp, sp, share) = reward(true);
    assert!(
        exp_alone > 0.0 && share < 1.0,
        "{exp_alone} exp, share {share}"
    );
    assert!(
        (exp - exp_alone * share).abs() <= 1.0,
        "{exp} of {exp_alone}"
    );
    assert_eq!(sp, sp_alone);
}

#[test]
fn a_hit_on_a_servitor_puts_its_owner_in_combat() {
    use crate::game_loop::client::user_commands::in_combat;
    let mut world = real_world();
    let servitor = summon_for(&mut world, A);
    add_test_npc(&mut world, MONSTER, PLAIN_MONSTER, "Monster", 40, 100, 0, 0);
    assert!(!in_combat(&world, A) && !in_combat(&world, servitor));

    combat::npc_receive_damage(&mut world, servitor, MONSTER, 1.0, false);

    assert!(in_combat(&world, A) && in_combat(&world, servitor));
}

#[test]
fn a_new_attack_order_ends_the_old_one() {
    let mut world = real_world();
    let servitor = summon_for(&mut world, A);
    let monsters = [MONSTER, MONSTER + 1];
    for monster in monsters {
        add_test_npc(&mut world, monster, PLAIN_MONSTER, "Monster", 40, 100, 0, 0);
        combat::target::set_ref(&mut world, A, Some(monster));
        crate::game_loop::servitor::summon_do_attack(&mut world, A_CLIENT, servitor, monster);
    }
    let hate = &world
        .objects
        .get_component::<AggroList>(&servitor)
        .unwrap()
        .0;
    assert_eq!(hate.get(&monsters[0]).map_or(0.0, |info| info.hate), 0.0);
    assert!(hate[&monsters[1]].hate > 0.0);
}

#[test]
fn transfer_pain_needs_a_servitor_nearby_and_never_kills_it() {
    let hit = |servitor_hp: f64, distance: i32, is_dot: bool| {
        let mut world = real_world();
        let servitor = summon_for(&mut world, B);
        world
            .objects
            .get_component_mut::<Position>(&servitor)
            .unwrap()
            .x = distance;
        world
            .objects
            .get_component_mut::<Vitals>(&servitor)
            .unwrap()
            .cur_hp = servitor_hp;
        let stats = world
            .objects
            .get_component_mut::<model::components::stats::StatModifiers>(&B);
        stats
            .unwrap()
            .add
            .insert(Stat::TransferDamageSummonPercent, 50.0);
        world
            .objects
            .get_component_mut::<PlayerVitals>(&B)
            .unwrap()
            .cur_cp = 0.0;
        let vitals = world.objects.get_component_mut::<Vitals>(&B).unwrap();
        (vitals.max_hp, vitals.cur_hp) = (5000, 5000.0);
        add_test_npc(&mut world, MONSTER, PLAIN_MONSTER, "Monster", 40, 100, 0, 0);

        combat::apply_attack_damage(&mut world, MONSTER, B, 100.0, is_dot, None);

        (
            5000.0 - hp_of(&world, B),
            servitor_hp - hp_of(&world, servitor),
        )
    };
    assert_eq!(hit(200.0, 800, false), (50.0, 50.0));
    assert_eq!(hit(200.0, 800, true), (50.0, 50.0), "poison counts too");
    assert_eq!(hit(200.0, 1000, false), (100.0, 0.0), "too far");
    assert_eq!(
        hit(31.0, 800, false),
        (70.0, 30.0),
        "it keeps one hit point"
    );
}

// --- War ---------------------------------------------------------------------

/// `real_world` with A and B in two clans that have declared war on each other.
fn world_at_war() -> World {
    const CLANS: [(i32, i32); 2] = [(500, A), (700, B)];
    let mut world = real_world();
    for (clan_id, leader) in CLANS {
        install_clan(&mut world, clan_id, &[leader]);
    }
    for (declarer_id, target_id) in [(500, 700), (700, 500)] {
        let war = model::clan::ClanWarDeclaration {
            declarer_id,
            target_id,
        };
        world.clan_wars.push(war);
    }
    world
}

#[test]
fn an_enemy_of_a_war_needs_ctrl() {
    for skill_id in [WIND_STRIKE, SLEEP] {
        let start = |is_ctrl_pressed: bool| {
            let mut world = world_at_war();
            assert!(!pvp::is_player_auto_attackable(&world, A, B));
            try_cast(&mut world, B, skill_id, is_ctrl_pressed)
        };
        assert!(!start(false), "skill {skill_id}");
        assert!(start(true), "skill {skill_id}");
    }
}

#[test]
fn a_noble_hits_the_enemies_of_his_war_a_tenth_harder() {
    let damage_of = |is_noble: bool, is_at_war: bool| {
        let mut world = world_at_war();
        if !is_at_war {
            world.clan_wars.clear();
        }
        player_mut(&mut world, A).is_noble = is_noble;
        world
            .objects
            .get_component_mut::<CombatStats>(&A)
            .unwrap()
            .m_atk = 5000.0;
        world
            .objects
            .get_component_mut::<PlayerVitals>(&B)
            .unwrap()
            .cur_cp = 0.0;
        let vitals = world.objects.get_component_mut::<Vitals>(&B).unwrap();
        (vitals.max_hp, vitals.cur_hp) = (50_000, 50_000.0);
        // The same middling luck for every cast.
        world.force_rolls([50; 20]);
        let skill = skill_by_id(&world, HYDRO_BLAST, 1).unwrap();
        apply_skill_effects(&mut world, A, B, &skill);
        50_000.0 - hp_of(&world, B)
    };
    let normal = damage_of(false, true);
    assert!(normal > 100.0, "{normal}");
    assert_eq!(damage_of(true, false), normal, "no war, no bonus");
    let noble = damage_of(true, true);
    assert!(
        (noble - normal * 1.1).abs() <= 1.0,
        "{noble} against {normal}"
    );
}
