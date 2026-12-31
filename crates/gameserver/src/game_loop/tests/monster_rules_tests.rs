//! Ordinary monsters with the real NPC and skill data: the rules of the C4
//! scripts `warrior`, `wizard`, `party_leader` and `party_private`.

use super::*;

use crate::data::npc_ai_skills::NpcAiSkillIndex;
use crate::data::{CategoryData, NpcData, SkillData};
use crate::game_loop::npc::minions::{MinionOf, live_pack};
use crate::game_loop::npc::spawn_npc_at;
use crate::geo::distance::distance_2d;

const PLAYER: i32 = 2001;
const OTHER_PLAYER: i32 = 2002;
const SECOND: u64 = 10;

/// Level 17, aggressive, hates orcs more.
const VUKU_ORC_FIGHTER: i32 = 20017;
const LIREIN_ELDER: i32 = 20044;
const SKELETON_BOWMAN: i32 = 20051;
/// Level 23, without skills.
const OL_MAHUM_DESERTER: i32 = 20548;
const TANOR_SILENOS_CHIEFTAIN: i32 = 20941;
const TANOR_SILENOS_WARRIOR: i32 = 20939;
const OL_MAHUM_CHAMPION: i32 = 20165;
/// A pack leader with `ShoutTarget`.
const PYTAN: i32 = 20761;
/// Its two hounds come back after 20 seconds.
const TANUKIA: i32 = 27062;
const GUARD: i32 = 30039;

const HUMAN_FIGHTER_CLASS: i32 = 0;
const ORC_FIGHTER_CLASS: i32 = 44;

struct Field {
    world: World,
    rx: Vec<UnboundedReceiver<bytes::Bytes>>,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
}

/// A flat field with one sturdy player at the given x.
fn field(player_x: i32) -> Field {
    let (mut world, _db, _link) = combat_test_world();
    world.data.npc_data = NpcData::load_from(crate::data::DIST_GAME);
    world.data.skill_data = SkillData::load_from(crate::data::DIST_GAME);
    world.data.categories = CategoryData::load_from(crate::data::DIST_GAME);
    world.data.npc_ai_skills = NpcAiSkillIndex::build(&world.data.npc_data, &world.data.skill_data);
    // As in Npc.ini.
    world.cfg.npc.aggro_distance_check_enabled = false;
    let mut field = Field {
        world,
        rx: Vec::new(),
        _db,
        _link,
    };
    field.add_player(PLAYER, player_x);
    field
}

impl Field {
    fn add_player(&mut self, oid: i32, x: i32) {
        let client = self.rx.len() as u32 + 1;
        self.rx
            .push(ingame_player(&mut self.world, client, oid, x, 0, 0));
        self.make_sturdy(oid);
    }

    fn spawn(&mut self, npc_id: i32, x: i32) -> i32 {
        let oid = spawn_npc_at(&mut self.world, npc_id, x, 0, 0, 0).expect("a known monster");
        self.make_sturdy(oid);
        oid
    }

    fn make_sturdy(&mut self, oid: i32) {
        let vitals = self
            .world
            .objects
            .get_component_mut::<Vitals>(&oid)
            .unwrap();
        vitals.max_hp = 1_000_000;
        vitals.cur_hp = 1_000_000.0;
    }

    fn set_hp_fraction(&mut self, oid: i32, fraction: f64) {
        let vitals = self
            .world
            .objects
            .get_component_mut::<Vitals>(&oid)
            .unwrap();
        vitals.cur_hp = f64::from(vitals.max_hp) * fraction;
    }

    fn hit(&mut self, npc: i32, attacker: i32, damage: f64) {
        combat::npc_receive_damage(&mut self.world, npc, attacker, damage, false);
    }

    fn run(&mut self, ticks: u64) {
        advance_world(&mut self.world, ticks);
    }

    fn hate(&self, npc: i32, target: i32) -> f64 {
        hate_on(&self.world, npc, target)
    }

    fn move_to(&mut self, oid: i32, x: i32, z: i32) {
        set_position(&mut self.world, oid, (x, 0, z));
        visibility::update_npc_region(&mut self.world, oid);
    }

    fn intention(&self, npc: i32) -> NpcIntention {
        self.world
            .objects
            .get_component::<NpcAi>(&npc)
            .unwrap()
            .intention
    }

    fn distance(&self, a: i32, b: i32) -> f64 {
        distance_2d(&self.world, a, b).unwrap()
    }

    fn level(&self, npc: i32) -> f64 {
        f64::from(
            game_loop::npc::npc_template(&self.world, npc)
                .unwrap()
                .level,
        )
    }

    fn casting(&self, npc: i32) -> Option<i32> {
        self.world
            .objects
            .get_component::<Casting>(&npc)
            .map(|c| c.0.skill_id)
    }

    /// The skills that the monster starts within the given time.
    fn casts_within(&mut self, npc: i32, ticks: u64) -> Vec<i32> {
        let mut casts = Vec::new();
        let mut last = self.casting(npc);
        for _ in 0..ticks {
            self.run(1);
            let now = self.casting(npc);
            if now != last
                && let Some(skill) = now
            {
                casts.push(skill);
            }
            last = now;
        }
        casts
    }
}

#[test]
fn a_monster_does_not_give_up_while_it_hits_its_target() {
    let mut field = field(50);
    let monster = field.spawn(OL_MAHUM_DESERTER, 0);
    field.hit(monster, PLAYER, 5000.0);
    field.run(150 * SECOND);
    assert_eq!(field.intention(monster), NpcIntention::Attack);
    let aggro = field
        .world
        .objects
        .get_component::<AggroList>(&monster)
        .unwrap();
    assert_eq!(
        aggro.0[&PLAYER].damage, 5000.0,
        "the damage still counts for the loot"
    );
}

#[test]
fn an_idle_monster_answers_a_hit_at_once() {
    let mut field = field(400);
    let monster = field.spawn(OL_MAHUM_DESERTER, 0);
    field.run(1);
    field.world.tick += 10 - field.world.tick % 10 + 1;
    field.hit(monster, PLAYER, 10.0);
    field.run(2);
    assert!(field.world.objects.has_component::<Movement>(&monster));
}

#[test]
fn an_aggressive_monster_attacks_a_summon_and_then_its_master() {
    let mut field = field(1500);
    let summon =
        game_loop::servitor::summon_servitor(&mut field.world, PLAYER, 14799, 1, 1200, 0, 0)
            .expect("the servitor");
    field.make_sturdy(summon);
    field.move_to(summon, 300, 0);
    let monster = field.spawn(VUKU_ORC_FIGHTER, 0);
    field.run(2 * SECOND);
    assert!(field.hate(monster, summon) > 0.0);
    assert_eq!(field.hate(monster, PLAYER), 0.0);

    game_loop::npc::npc_do_die(&mut field.world, summon, monster);
    assert_eq!(field.hate(monster, PLAYER), 500.0);
}

#[test]
fn an_archer_backs_off_two_seconds_after_a_hit_from_close_by() {
    let mut field = field(50);
    field.add_player(OTHER_PLAYER, 900);
    let archer = field.spawn(SKELETON_BOWMAN, 0);
    field.hit(archer, PLAYER, 10.0);
    field.run(15);
    assert_eq!(field.distance(archer, PLAYER), 50.0);
    field.run(7);
    assert_eq!(field.intention(archer), NpcIntention::MoveTo);
    field.hit(archer, OTHER_PLAYER, 1.0);
    field.run(5 * SECOND);
    assert_eq!(
        field.distance(archer, PLAYER),
        170.0,
        "a hit does not stop the walk"
    );
    assert_eq!(
        field.intention(archer),
        NpcIntention::Attack,
        "then it shoots again"
    );
}

#[test]
fn an_archer_shoots_from_1100() {
    let mut field = field(1050);
    let archer = field.spawn(SKELETON_BOWMAN, 0);
    field.hit(archer, PLAYER, 10.0);
    field.run(2 * SECOND);
    assert_eq!(field.distance(archer, PLAYER), 1050.0);
    let attack = field
        .world
        .objects
        .get_component::<model::components::combat::AttackState>(&archer);
    assert!(attack.unwrap().attack_end_tick > 0);
}

#[test]
fn an_escort_follows_its_leader() {
    let mut field = field(1000);
    set_position(&mut field.world, PLAYER, (1000, 1500, 0));
    let leader = field.spawn(TANOR_SILENOS_CHIEFTAIN, 500);
    let escort = live_pack(&field.world, leader);
    assert_eq!(escort.len(), 3);
    let mut template = field
        .world
        .data
        .npc_data
        .get(TANOR_SILENOS_CHIEFTAIN)
        .unwrap()
        .clone();
    template.random_walk = false;
    field.world.data.npc_data.insert_for_test(template);
    field.move_to(leader, 1400, 0);
    if let Some(npc) = field
        .world
        .objects
        .get_component_mut::<model::npc::Npc>(&leader)
    {
        npc.spawn_loc = (1400, 0, 0);
    }
    field.run(60 * SECOND);
    for minion in &escort {
        assert!(field.distance(*minion, leader) <= 220.0);
    }

    field.move_to(leader, 3400, 0);
    if let Some(npc) = field
        .world
        .objects
        .get_component_mut::<model::npc::Npc>(&leader)
    {
        npc.spawn_loc = (3400, 0, 0);
    }
    for &minion in &escort {
        add_test_root(&mut field.world, minion);
    }
    field.run(125 * SECOND);
    for minion in &escort {
        assert!(
            field.distance(*minion, leader) <= 220.0,
            "a lost one is teleported"
        );
    }
}

fn add_test_root(world: &mut World, oid: i32) {
    give_flag_buff(world, oid, 1, model::skill::effect_flag::ROOTED);
}

#[test]
fn a_monster_hates_a_disliked_race_more() {
    let mut field = field(50);
    let monster = field.spawn(VUKU_ORC_FIGHTER, 0);
    let hate_for_class = |field: &mut Field, class_id: i32| {
        field
            .world
            .objects
            .get_component_mut::<Player>(&PLAYER)
            .unwrap()
            .class_id = class_id;
        ai::clear_aggro(&mut field.world, monster);
        field.hit(monster, PLAYER, 240.0);
        field.hate(monster, PLAYER)
    };
    assert_eq!(
        hate_for_class(&mut field, HUMAN_FIGHTER_CLASS).round(),
        1000.0
    );
    assert_eq!(
        hate_for_class(&mut field, ORC_FIGHTER_CLASS).round(),
        1100.0
    );
}

#[test]
fn every_hit_angers_the_clan_mates_that_are_already_fighting() {
    let mut field = field(50);
    field.add_player(OTHER_PLAYER, 60);
    let victim = field.spawn(OL_MAHUM_DESERTER, 0);
    let mate = field.spawn(OL_MAHUM_DESERTER, 100);
    field.hit(victim, PLAYER, 300.0);
    assert_eq!(
        field.hate(mate, PLAYER),
        0.0,
        "it helps from its eighth second on"
    );

    field.world.tick += 80;
    add_hate(&mut field.world, mate, OTHER_PLAYER, 10.0, 0.0);
    ai::set_attack_intention(&mut field.world, mate);
    field.hit(victim, PLAYER, 300.0);
    field.hit(victim, PLAYER, 300.0);
    assert_eq!(
        field.hate(mate, PLAYER),
        2.0 * 300.0 * 30.0 / (field.level(mate) + 7.0)
    );
}

#[test]
fn a_hit_does_not_anger_clan_mates_in_another_instance() {
    let mut field = field(50);
    let victim = field.spawn(OL_MAHUM_DESERTER, 0);
    let mate = field.spawn(OL_MAHUM_DESERTER, 100);
    field
        .world
        .objects
        .add_components(&mate, crate::model::components::space::InstanceId(7));
    field.world.tick += 80;
    field.hit(victim, PLAYER, 300.0);
    assert_eq!(field.hate(mate, PLAYER), 0.0);
}

#[test]
fn a_monster_drops_a_target_that_is_too_far_or_too_high() {
    for (x, z, is_kept) in [
        (1900, 0, true),
        (2100, 0, false),
        (50, 450, true),
        (50, 550, false),
    ] {
        let mut field = field(2040);
        let monster = field.spawn(OL_MAHUM_DESERTER, 2000);
        field.hit(monster, PLAYER, 100.0);
        field.move_to(monster, 2040 - x, -z);
        ai::think_now(&mut field.world, monster);
        assert_eq!(
            field.hate(monster, PLAYER) > 0.0,
            is_kept,
            "{x} away, {z} high"
        );
    }
}

#[test]
fn a_monster_goes_home_after_a_long_fight_outside_its_territory() {
    let mut field = field(1550);
    let monster = field.spawn(OL_MAHUM_DESERTER, 0);
    let npc = field
        .world
        .objects
        .get_component_mut::<model::npc::Npc>(&monster)
        .unwrap();
    npc.spawn_template = Some(usize::MAX);
    field.set_hp_fraction(monster, 0.5);
    field.move_to(monster, 1500, 0);
    field.hit(monster, PLAYER, 100_000.0);
    field.run(80 * SECOND);
    assert!(field.distance(monster, PLAYER) < 100.0);
    field.run(15 * SECOND);
    assert!(field.distance(monster, PLAYER) > 1000.0);
    assert_eq!(field.hate(monster, PLAYER), 0.0);
    assert!(
        field
            .world
            .objects
            .get_component::<Vitals>(&monster)
            .unwrap()
            .cur_hp
            < 500_000.0
    );
}

#[test]
fn a_monster_stays_on_its_target_until_another_is_clearly_ahead() {
    let mut field = field(50);
    field.add_player(OTHER_PLAYER, 60);
    let monster = field.spawn(OL_MAHUM_DESERTER, 0);
    field.hit(monster, PLAYER, 300.0);
    field.run(SECOND);
    let target = |field: &Field| {
        let aggro = field.world.objects.get_component::<AggroList>(&monster);
        aggro.unwrap().most_hated()
    };
    field.hit(monster, OTHER_PLAYER, 320.0);
    field.run(SECOND);
    assert_eq!(target(&field), Some(PLAYER));
    field.hit(monster, OTHER_PLAYER, 100.0);
    assert_eq!(target(&field), Some(OTHER_PLAYER));
}

#[test]
fn hate_fades() {
    let mut field = field(50);
    let monster = field.spawn(OL_MAHUM_DESERTER, 0);
    field.hit(monster, PLAYER, 300.0);
    field.run(10);
    let before = field.hate(monster, PLAYER);
    field.run(100);
    assert!((before - field.hate(monster, PLAYER) - 13.2).abs() < 0.01);
}

#[test]
fn a_wizard_casts_until_its_mana_is_gone_and_then_hits() {
    const WIND_STRIKE: i32 = 4151;
    const AURA_BURN: i32 = 4160;
    let mut field = field(500);
    let wizard = field.spawn(LIREIN_ELDER, 0);
    field.hit(wizard, PLAYER, 10.0);
    let casts = field.casts_within(wizard, 30 * SECOND);
    assert!(casts.len() >= 5, "{casts:?}");
    assert!(casts.iter().all(|&skill| skill == WIND_STRIKE));
    assert_eq!(
        field.distance(wizard, PLAYER),
        500.0,
        "it does not walk up to its target"
    );

    field.move_to(wizard, 450, 0);
    field.casts_within(wizard, 6 * SECOND);
    let casts = field.casts_within(wizard, 10 * SECOND);
    assert!(
        !casts.is_empty() && casts.iter().all(|&skill| skill == AURA_BURN),
        "{casts:?}"
    );

    field
        .world
        .objects
        .get_component_mut::<Vitals>(&wizard)
        .unwrap()
        .cur_mp = 0.0;
    field.move_to(wizard, 0, 0);
    field.run(20 * SECOND);
    assert!(
        field.distance(wizard, PLAYER) < 100.0,
        "it fights hand to hand"
    );
}

#[test]
fn a_hit_in_a_pack_angers_the_whole_pack() {
    let mut field = field(50);
    let leader = field.spawn(TANOR_SILENOS_CHIEFTAIN, 0);
    let escort = live_pack(&field.world, leader);
    for &minion in &escort {
        field.make_sturdy(minion);
    }
    field.hit(leader, PLAYER, 500.0);
    let unit = 500.0 / (field.level(escort[0]) + 7.0);
    assert_eq!(
        field.hate(escort[0], PLAYER).round(),
        (unit * 500.0 * 100.0).round()
    );

    ai::clear_aggro(&mut field.world, escort[1]);
    ai::clear_aggro(&mut field.world, leader);
    field.hit(escort[0], PLAYER, 500.0);
    assert_eq!(
        field.hate(escort[1], PLAYER).round(),
        (unit * 500.0 * 10.0).round()
    );
    let leader_unit = 500.0 / (field.level(leader) + 7.0);
    assert_eq!(
        field.hate(leader, PLAYER).round(),
        (leader_unit * 500.0 * 10.0).round()
    );
}

#[test]
fn a_leader_sends_its_pack_after_a_weak_target() {
    let mut field = field(50);
    field.add_player(OTHER_PLAYER, 60);
    let leader = field.spawn(PYTAN, 0);
    let private = live_pack(&field.world, leader)[0];
    field.make_sturdy(private);
    field.hit(leader, PLAYER, 10.0);
    ai::clear_aggro(&mut field.world, private);
    field.set_hp_fraction(PLAYER, 0.3);

    let mut has_obeyed = false;
    for _ in 0..40 {
        ai::clear_aggro(&mut field.world, private);
        add_hate(&mut field.world, private, OTHER_PLAYER, 9_000_000.0, 7.0);
        field.hit(leader, PLAYER, 1.0);
        has_obeyed |=
            field.hate(private, OTHER_PLAYER) == 0.0 && field.hate(private, PLAYER) >= 2000.0;
    }
    assert!(has_obeyed);
}

#[test]
fn a_warrior_answers_hits_with_its_special_attack() {
    let mut field = field(50);
    let warrior = field.spawn(OL_MAHUM_CHAMPION, 0);
    let &(special_attack, _) = game_loop::npc::npc_template(&field.world, warrior)
        .unwrap()
        .ai_skill_params
        .get("PhysicalSpecial")
        .expect("the skill");
    field.hit(warrior, PLAYER, 10.0);
    let casts_without_hits = field.casts_within(warrior, 60 * SECOND);
    assert!(casts_without_hits.is_empty(), "no dice roll each second");
    for _ in 0..30 {
        field.hit(warrior, PLAYER, 10.0);
    }
    assert_eq!(
        field.casts_within(warrior, 3 * SECOND),
        vec![special_attack]
    );
}

#[test]
fn a_leader_keeps_its_special_attack_for_the_end() {
    let mut field = field(50);
    let leader = field.spawn(TANOR_SILENOS_CHIEFTAIN, 0);
    field.hit(leader, PLAYER, 10.0);
    for _ in 0..30 {
        field.hit(leader, PLAYER, 10.0);
    }
    assert!(field.casts_within(leader, 3 * SECOND).is_empty());
    field.set_hp_fraction(leader, 0.15);
    // Every hit is one more roll, so that it hardly ever fails by bad luck.
    for _ in 0..200 {
        field.hit(leader, PLAYER, 0.1);
    }
    assert_eq!(field.casts_within(leader, 3 * SECOND).len(), 1);
}

#[test]
fn a_fresh_monster_picks_a_target_after_three_to_seven_seconds() {
    const LANGK_LIZARDMAN_WARRIOR: i32 = 20024;
    let mut field = field(200);
    let calm = field.spawn(LANGK_LIZARDMAN_WARRIOR, 0);
    let hasty = field.spawn(VUKU_ORC_FIGHTER, 0);
    field.run(2 * SECOND);
    assert_eq!(field.hate(calm, PLAYER), 0.0);
    assert!(
        field.hate(hasty, PLAYER) > 0.0,
        "its script has `SetAggressiveTime` 0"
    );
    field.run(6 * SECOND);
    assert!(field.hate(calm, PLAYER) > 0.0);
}

#[test]
fn a_monster_picks_targets_by_sight_only_at_home() {
    let mut field = field(1700);
    let monster = field.spawn(VUKU_ORC_FIGHTER, 0);
    let npc = field
        .world
        .objects
        .get_component_mut::<model::npc::Npc>(&monster)
        .unwrap();
    npc.spawn_template = Some(usize::MAX);
    field.move_to(monster, 1500, 0);
    field.run(2 * SECOND);
    assert_eq!(field.hate(monster, PLAYER), 0.0);
}

#[test]
fn a_guard_hates_by_hits_and_returns_to_its_exact_place() {
    let mut field = field(3000);
    let guard = field.spawn(GUARD, 0);
    let template = game_loop::npc::npc_template(&field.world, guard).unwrap();
    assert_eq!(template.type_name, "Guard");
    field.hit(guard, PLAYER, 10.0);
    assert_eq!(field.hate(guard, PLAYER), 2000.0);

    ai::clear_aggro(&mut field.world, guard);
    ai::set_active(&mut field.world, guard);
    field.move_to(guard, 150, 0);
    field.run(20 * SECOND);
    let place = field
        .world
        .objects
        .get_component::<Position>(&guard)
        .unwrap();
    assert_eq!((place.x, place.y), (0, 0));
}

#[test]
fn a_guard_sees_chaotic_players_at_450() {
    for (x, is_seen) in [(440, true), (480, false)] {
        let mut field = field(x);
        field
            .world
            .objects
            .get_component_mut::<Player>(&PLAYER)
            .unwrap()
            .karma = 100;
        let guard = field.spawn(GUARD, 0);
        if let Some(ai) = field.world.objects.get_component_mut::<NpcAi>(&guard) {
            ai.global_aggro = 0;
        }
        field.run(SECOND);
        assert_eq!(field.hate(guard, PLAYER) >= 1500.0, is_seen, "at {x}");
    }
}

#[test]
fn a_monster_may_turn_to_a_weak_attacker() {
    const ANT_GUARD: i32 = 20086;
    let mut field = field(50);
    field.add_player(OTHER_PLAYER, 60);
    let monster = field.spawn(ANT_GUARD, 0);
    field.hit(monster, OTHER_PLAYER, 200_000.0);
    field.hit(monster, PLAYER, 1.0);
    field.set_hp_fraction(PLAYER, 0.25);
    for _ in 0..100 {
        field.hit(monster, PLAYER, 1.0);
    }
    assert_eq!(field.hate(monster, OTHER_PLAYER), 0.0);
    assert!(field.hate(monster, PLAYER) >= 100.0);
}

#[test]
fn a_moody_monster_decides_once_for_each_player_in_sight() {
    const TIMAK_ORC_TROOP_LEADER: i32 = 20767;
    let mut field = field(200);
    let monsters: Vec<i32> = (0..40)
        .map(|_| field.spawn(TIMAK_ORC_TROOP_LEADER, 0))
        .collect();
    field.run(30 * SECOND);
    let attacks = monsters
        .iter()
        .filter(|&&monster| field.hate(monster, PLAYER) > 0.0)
        .count();
    assert!((3..=25).contains(&attacks), "{attacks} of 40 at 30 %");
}

#[test]
fn the_monsters_that_attack_on_sight_are_those_of_c4() {
    let field = field(50);
    let is_aggressive = |id: i32| field.world.data.npc_data.get(id).unwrap().is_aggressive;
    for id in [20118, 20217, 20367, 20751, 20939, 21036, 21408, 21409] {
        assert!(is_aggressive(id), "{id}");
    }
    assert!(!is_aggressive(21400) && !is_aggressive(21424));
}

#[test]
fn a_poison_counts_for_the_reward_but_provokes_nobody() {
    const POISON: i32 = 129;
    let mut field = field(1500);
    let victim = field.spawn(OL_MAHUM_DESERTER, 0);
    let mate = field.spawn(OL_MAHUM_DESERTER, 100);
    field.world.tick += 80;
    let mut poison = skill_by_id(&field.world, POISON, 1).expect("the skill");
    poison.activate_rate = -1;
    effects::apply_skill_effects(&mut field.world, PLAYER, victim, &poison);
    field.run(20 * SECOND);

    let aggro = field
        .world
        .objects
        .get_component::<AggroList>(&victim)
        .unwrap();
    assert!(aggro.0[&PLAYER].damage > 0.0);
    assert_eq!(aggro.0[&PLAYER].hate, 0.0);
    assert_eq!(field.hate(mate, PLAYER), 0.0);
    let ai = field.world.objects.get_component::<NpcAi>(&victim).unwrap();
    assert_eq!(ai.intention, NpcIntention::Active);
    assert_eq!(ai.attack_timeout_tick, 0, "the fight timer did not start");
}

#[test]
fn a_dead_escort_member_comes_back_to_a_living_leader() {
    let mut field = field(1800);
    let leader = field.spawn(TANUKIA, 0);
    let victim = live_pack(&field.world, leader)[0];
    field.hit(victim, PLAYER, 1_000_000.0);
    field.run(19 * SECOND);
    assert_eq!(live_pack(&field.world, leader).len(), 1);
    field.run(2 * SECOND);
    assert_eq!(live_pack(&field.world, leader).len(), 2);
}

#[test]
fn a_dead_escort_member_does_not_come_back_to_a_dead_leader() {
    const TANUKIAS_WARHOUND: i32 = 27063;
    let mut field = field(1800);
    let leader = field.spawn(TANUKIA, 0);
    let survivor = live_pack(&field.world, leader)[1];
    let victim = live_pack(&field.world, leader)[0];
    field.hit(victim, PLAYER, 1_000_000.0);
    field.hit(leader, PLAYER, 2_000_000.0);
    field.run(45 * SECOND);
    let hounds = npcs_of(&mut field.world, TANUKIAS_WARHOUND);
    assert!(hounds.iter().all(|&hound| hound == survivor), "{hounds:?}");
}

#[test]
fn an_escort_member_without_a_respawn_time_stays_dead() {
    let mut field = field(1800);
    let leader = field.spawn(PYTAN, 0);
    let victim = live_pack(&field.world, leader)[0];
    field.hit(victim, PLAYER, 1_000_000.0);
    field.run(310 * SECOND);
    assert_eq!(live_pack(&field.world, leader).len(), 1);
}

#[test]
fn a_wizard_forgets_a_distant_enemy_within_ten_seconds() {
    for (npc_id, distance, is_kept) in [
        (LIREIN_ELDER, 900, true),
        (LIREIN_ELDER, 1200, false),
        (OL_MAHUM_DESERTER, 1200, true),
    ] {
        let mut field = field(1900);
        let monster = field.spawn(npc_id, 1800);
        add_test_root(&mut field.world, monster);
        field.hit(monster, PLAYER, 1000.0);
        field.run(2 * SECOND);
        field.move_to(monster, 1900 - distance, 0);
        field.run(11 * SECOND);
        let is_hated = field.hate(monster, PLAYER) > 1000.0;
        assert_eq!(is_hated, is_kept, "{npc_id} from {distance}");
    }
}

#[test]
fn a_silenced_wizard_fights_hand_to_hand_until_it_can_cast_again() {
    let mut field = field(500);
    let wizard = field.spawn(LIREIN_ELDER, 0);
    give_flag_buff(
        &mut field.world,
        wizard,
        1,
        model::skill::effect_flag::MUTED,
    );
    field.hit(wizard, PLAYER, 10.0);
    assert!(field.casts_within(wizard, 15 * SECOND).is_empty());
    assert!(field.distance(wizard, PLAYER) < 100.0);

    let buffs = field.world.objects.get_component_mut::<Buffs>(&wizard);
    buffs.unwrap().0.clear();
    assert!(!field.casts_within(wizard, 5 * SECOND).is_empty());
}

/// The minions of raid bosses keep the rules of reviews 4 and 5.
#[test]
fn a_raid_minion_does_not_follow_the_rules_of_ordinary_monsters() {
    let mut field = field(50);
    let minion = field.spawn(TANOR_SILENOS_WARRIOR, 0);
    game_loop::npc::minions::make_raid_minion(&mut field.world, minion);
    let mate = field.spawn(TANOR_SILENOS_WARRIOR, 100);
    field.world.tick += 100;
    field.hit(minion, PLAYER, 300.0);
    assert_eq!(field.hate(mate, PLAYER), 0.0);
    assert!(!field.world.objects.has_component::<MinionOf>(&minion));
}
