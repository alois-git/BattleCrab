use super::*;
use crate::game_loop::abnormal::has_buff;

use crate::game_loop::skills::affect::{choose_meteor_places, targets_affected};
use crate::model::components::space::MeteorPlaces;
use crate::model::skill::Skill;
use crate::model::skill::effects::{SkillEffect, StatModifierEffect};
use crate::model::skill::target::{AffectObject, AffectScope, OperateType, TargetType};
use crate::model::stats::{Stat, StatModifierType};

const CASTER: i32 = 2001;
const CID: u32 = 1;

/// A skill template the tests reshape per case.
fn aoe_skill(id: i32, scope: AffectScope, object: AffectObject, range: i32) -> Skill {
    Skill {
        without_action: false,
        trait_type: model::skill::traits::TraitType::None,
        item_consume_id: 0,
        item_consume_count: 0,
        id,
        level: 1,
        name: format!("Test {id}"),
        operate_type: OperateType::Active,
        is_continuous: false,
        target_type: TargetType::Enemy,
        magic_type: 1,
        magic_level: 0,
        effect_point: -100, // bad skill
        cast_range: 900,
        effect_range: 1000,
        hit_time: 100,
        hit_cancel_time: 0.0,
        cool_time: 0,
        reuse_delay: 0,
        reuse_delay_group: -1,
        mp_consume: 0,
        mp_initial_consume: 0,
        hp_consume: 0,
        abnormal_time: 20,
        abnormal_level: 1,
        abnormal_type: "NONE".into(),
        activate_rate: -1,
        lvl_bonus_rate: 0,
        over_hit: false,
        abnormal_visuals: Vec::new(),
        affect_scope: scope,
        affect_object: object,
        affect_range: range,
        affect_limit: (0, 0),
        can_be_dispelled: true,
        is_debuff: true,
        stay_after_death: false,
        effects: vec![SkillEffect::StatModifier(StatModifierEffect {
            stat: Stat::PhysicalDefence,
            mode: StatModifierType::Per,
            amount: -10.0,
            armor_condition: 0,
            weapon_condition: 0,
            qualifier: None,
            two_handed: false,
            hp_percent: 0,
        })],
        ..Default::default()
    }
}

/// Put three monsters around the origin: two inside a 200-unit sweep, one far
/// outside it.
fn spawn_cluster(world: &mut World) -> (i32, i32, i32) {
    let (a, b, far) = (NPC_OID, NPC_OID + 1, NPC_OID + 2);
    add_test_npc(world, a, 20001, "Monster", 5, 0, 0, 0);
    add_test_npc(world, b, 20001, "Monster", 5, 100, 0, 0);
    add_test_npc(world, far, 20001, "Monster", 5, 5000, 0, 0);
    (a, b, far)
}

// ---------------------------------------------------------------------------
// Scope sweeps
// ---------------------------------------------------------------------------

/// A SINGLE skill resolves to exactly its primary target, untouched by the new
/// machinery.
#[test]
fn single_scope_affects_only_the_target() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let (a, _b, _far) = spawn_cluster(&mut world);
    let skill = aoe_skill(9001, AffectScope::Single, AffectObject::NotFriend, 200);

    assert_eq!(targets_affected(&mut world, CASTER, a, &skill), vec![a]);
}

#[test]
fn range_scope_sweeps_around_the_target() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let (a, b, far) = spawn_cluster(&mut world);
    let skill = aoe_skill(9002, AffectScope::Range, AffectObject::NotFriend, 200);

    let hit = targets_affected(&mut world, CASTER, a, &skill);
    assert_eq!(hit.first(), Some(&a), "primary target comes first");
    assert!(hit.contains(&b), "the mob 100 units away is swept up");
    assert!(!hit.contains(&far), "the mob 5000 units away is not");
}

/// `affect_range` 0 (a scope with no radius in the XML) degenerates to the
/// primary target rather than sweeping the world.
#[test]
fn zero_affect_range_hits_only_the_target() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let (a, b, _far) = spawn_cluster(&mut world);
    let skill = aoe_skill(9003, AffectScope::Range, AffectObject::NotFriend, 0);

    let hit = targets_affected(&mut world, CASTER, a, &skill);
    assert_eq!(hit, vec![a]);
    assert!(!hit.contains(&b));
}

/// The target itself is not hit by a point blank skill.
#[test]
fn point_blank_rings_the_target_and_spares_it() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    // The target sits 400 off; `beside` hugs *it*, `near_caster` hugs the
    // caster instead. Only the first is inside a target-centred 200 ring.
    let (near_caster, target, beside) = (NPC_OID, NPC_OID + 1, NPC_OID + 2);
    add_test_npc(&mut world, near_caster, 20001, "Monster", 5, 50, 0, 0);
    add_test_npc(&mut world, target, 20001, "Monster", 5, 400, 0, 0);
    add_test_npc(&mut world, beside, 20001, "Monster", 5, 450, 0, 0);
    let skill = aoe_skill(9004, AffectScope::PointBlank, AffectObject::NotFriend, 200);

    let hit = targets_affected(&mut world, CASTER, target, &skill);
    assert!(hit.contains(&beside), "50 units from the target is inside");
    assert!(
        !hit.contains(&near_caster),
        "350 units from the target is outside — the ring is not caster-centred"
    );
    assert!(
        !hit.contains(&target),
        "the object at the centre is spared: PointBlank.java never re-adds it"
    );
}

/// With target type `SELF` the area lies around the monster that casts, no matter whom it
/// was fighting. The stun 4072 of some monsters works like this.
#[test]
fn self_point_blank_rings_the_caster_only_within_range() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let (adjacent, distant) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, adjacent, 20001, "Monster", 5, 120, 0, 0);
    add_test_npc(&mut world, distant, 20001, "Monster", 5, 400, 0, 0);
    let skill = aoe_skill(9014, AffectScope::PointBlank, AffectObject::NotFriend, 200);

    // `SELF` resolves target == caster.
    let hit = targets_affected(&mut world, CASTER, CASTER, &skill);
    assert!(hit.contains(&adjacent), "120 units is inside the 200 ring");
    assert!(!hit.contains(&distant), "400 units is not");
    assert!(!hit.contains(&CASTER), "the caster does not blast itself");
}

/// `affectLimit` caps how many extra targets a sweep may pick up. The primary
/// target counts toward the cap, so a limit of 1 means "the target only".
#[test]
fn affect_limit_caps_the_sweep() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let (a, b, _far) = spawn_cluster(&mut world);
    add_test_npc(&mut world, NPC_OID + 3, 20001, "Monster", 5, 120, 0, 0);

    let mut skill = aoe_skill(9005, AffectScope::Range, AffectObject::NotFriend, 300);
    skill.affect_limit = (1, 0); // min 1, no random spread
    assert_eq!(targets_affected(&mut world, CASTER, a, &skill).len(), 1);

    skill.affect_limit = (2, 0);
    assert_eq!(targets_affected(&mut world, CASTER, a, &skill).len(), 2);

    // Uncapped: the whole cluster inside 300 units.
    skill.affect_limit = (0, 0);
    let hit = targets_affected(&mut world, CASTER, a, &skill);
    assert!(
        hit.len() >= 3,
        "uncapped sweep picks up the cluster, got {}",
        hit.len()
    );
    assert!(hit.contains(&b));
}

/// A dead creature is never swept into an ordinary AoE.
#[test]
fn dead_creatures_are_skipped() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let (a, b, _far) = spawn_cluster(&mut world);
    world.objects.get_component_mut::<Vitals>(&b).unwrap().dead = true;

    let skill = aoe_skill(9006, AffectScope::Range, AffectObject::NotFriend, 300);
    let hit = targets_affected(&mut world, CASTER, a, &skill);
    assert!(
        !hit.contains(&b),
        "a corpse is not swept into a hostile AoE"
    );
}

/// Drop two players into one party directly — the invite/accept packet dance
/// is exercised in `social_tests`; here only the resulting state matters.
fn put_in_party(world: &mut World, leader: i32, member: i32) {
    use crate::model::components::social::PartyRef;
    use crate::model::party::{LootRule, Party};

    let party_id = world.next_party_id;
    world.next_party_id += 1;
    let mut party = Party::new(leader, LootRule::FindersKeepers, 0);
    party.members.push(member);
    world.parties.insert(party_id, party);
    world.objects.add_components(&leader, PartyRef(party_id));
    world.objects.add_components(&member, PartyRef(party_id));
}

// ---------------------------------------------------------------------------
// Affect-object filtering
// ---------------------------------------------------------------------------

/// NOT_FRIEND keeps the caster out of their own offensive AoE even when they
/// stand inside its radius.
#[test]
fn not_friend_excludes_the_caster() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let (a, _b, _far) = spawn_cluster(&mut world);
    let skill = aoe_skill(9007, AffectScope::Range, AffectObject::NotFriend, 500);

    let hit = targets_affected(&mut world, CASTER, a, &skill);
    assert!(
        !hit.contains(&CASTER),
        "the caster is not their own AoE victim"
    );
}

/// A party mate is a "friend": a NOT_FRIEND AoE skips them, while a FRIEND
/// scope picks them up. This is the filter that stops an AoE nuke from
/// shredding your own party.
#[test]
fn party_mates_are_friends() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let mate = 2002;
    let _out2 = ingame_caster(&mut world, 2, mate, 100, 0);
    let (a, _b, _far) = spawn_cluster(&mut world);

    put_in_party(&mut world, CASTER, mate);

    let hostile = aoe_skill(9008, AffectScope::Range, AffectObject::NotFriend, 500);
    let hit = targets_affected(&mut world, CASTER, a, &hostile);
    assert!(
        !hit.contains(&mate),
        "a party mate is not swept into a hostile AoE"
    );

    let helpful = aoe_skill(9009, AffectScope::Range, AffectObject::Friend, 500);
    let hit = targets_affected(&mut world, CASTER, mate, &helpful);
    assert!(
        hit.contains(&mate),
        "a FRIEND scope does reach the party mate"
    );
}

/// PARTY scope reaches the target's party regardless of who is nearby, and an
/// unpartied target is simply "a party of one".
#[test]
fn party_scope_covers_the_party() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let mate = 2002;
    let _out2 = ingame_caster(&mut world, 2, mate, 100, 0);

    let mut skill = aoe_skill(9010, AffectScope::Party, AffectObject::Friend, 1000);
    skill.effect_point = 100; // a party buff is a good skill

    // Unpartied: only the target.
    assert_eq!(
        targets_affected(&mut world, CASTER, CASTER, &skill),
        vec![CASTER]
    );

    put_in_party(&mut world, CASTER, mate);
    let hit = targets_affected(&mut world, CASTER, CASTER, &skill);
    assert!(
        hit.contains(&CASTER) && hit.contains(&mate),
        "the whole party is covered"
    );
}

// ---------------------------------------------------------------------------
// Toggles
// ---------------------------------------------------------------------------

fn toggle_skill(id: i32) -> Skill {
    let mut s = aoe_skill(id, AffectScope::Single, AffectObject::All, 0);
    s.operate_type = OperateType::Toggle;
    s.target_type = TargetType::None_;
    s.effect_point = 0;
    s.abnormal_time = 0; // toggles carry no duration — on until switched off
    s.abnormal_type = format!("TOGGLE{id}");
    s.is_debuff = false;
    s
}

#[test]
fn toggle_switches_on_and_off() {
    let (mut world, _db, _l) = cast_test_world();
    let skill = toggle_skill(9100);
    world.data.skill_data.insert_for_test(skill);
    let mut out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    world
        .objects
        .get_component_mut::<SkillBook>(&CASTER)
        .unwrap()
        .0
        .insert(9100, 1);
    drain(&mut out);

    // On: toggles are instant, so the buff is live without advancing any ticks.
    use_magic(&mut world, CID, CASTER, 9100, false, false);
    assert!(
        has_buff(&world, CASTER, 9100),
        "first use switches the toggle on"
    );
    assert!(
        !world.objects.has_component::<Casting>(&CASTER),
        "a toggle is an instant cast — it never occupies the cast bar"
    );

    // Off: the recast strips it.
    use_magic(&mut world, CID, CASTER, 9100, false, false);
    assert!(
        !has_buff(&world, CASTER, 9100),
        "second use switches it back off"
    );
}

/// Runs a skill with affect scope `RANGE` through the whole cast.
#[test]
fn aoe_nuke_damages_the_whole_cluster() {
    let (mut world, _db, _l) = cast_test_world();

    let mut nuke = aoe_skill(9200, AffectScope::Range, AffectObject::NotFriend, 300);
    nuke.effects = vec![SkillEffect::MagicalAttack { power: 50.0 }];
    nuke.hit_time = 100;
    world.data.skill_data.insert_for_test(nuke);

    let mut out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    world
        .objects
        .get_component_mut::<SkillBook>(&CASTER)
        .unwrap()
        .0
        .insert(9200, 1);

    // Two mobs inside the 300 sweep of the primary target, one far outside.
    let (a, b, far) = spawn_cluster(&mut world);
    world
        .objects
        .get_component_mut::<TargetRef>(&CASTER)
        .unwrap()
        .0 = Some(a);
    let hp_before = |w: &World, oid: i32| w.objects.get_component::<Vitals>(&oid).unwrap().cur_hp;
    let (a0, b0, far0) = (
        hp_before(&world, a),
        hp_before(&world, b),
        hp_before(&world, far),
    );
    drain(&mut out);

    use_magic(&mut world, CID, CASTER, 9200, true, false);
    // The cast is phased (not a toggle), so let it run to the finish.
    advance_ticks(&mut world, 60);

    assert!(hp_before(&world, a) < a0, "the primary target took damage");
    assert!(
        hp_before(&world, b) < b0,
        "the mob inside the sweep took damage too"
    );
    assert_eq!(
        hp_before(&world, far),
        far0,
        "the mob outside the sweep was untouched"
    );
}

/// The Bishop's Mass Resurrection affects only the corpses of the caster's clan members in
/// range.
#[test]
fn dead_pledge_scope_gathers_only_the_clans_corpses() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let dead_mate = 2002;
    let live_mate = 2003;
    let dead_outsider = 2004;
    let _o2 = ingame_caster(&mut world, 2, dead_mate, 100, 0);
    let _o3 = ingame_caster(&mut world, 3, live_mate, 150, 0);
    let _o4 = ingame_caster(&mut world, 4, dead_outsider, 200, 0);
    for oid in [CASTER, dead_mate, live_mate] {
        world
            .objects
            .get_component_mut::<Player>(&oid)
            .unwrap()
            .clan_id = 77;
    }
    world
        .objects
        .get_component_mut::<Player>(&dead_outsider)
        .unwrap()
        .clan_id = 88;
    for oid in [dead_mate, dead_outsider] {
        world
            .objects
            .get_component_mut::<Vitals>(&oid)
            .unwrap()
            .dead = true;
    }

    let mut skill = aoe_skill(1254, AffectScope::DeadPledge, AffectObject::All, 1000);
    skill.target_type = TargetType::Self_;
    skill.effect_point = 290; // a good skill

    let hit = targets_affected(&mut world, CASTER, CASTER, &skill);
    assert_eq!(
        hit,
        vec![dead_mate],
        "only the dead clan mate: the caster is alive, the live mate is alive, \
         and the outsider's corpse is another clan's problem"
    );

    // Out of range → nothing at all, and the caster is still not in the list.
    world
        .objects
        .get_component_mut::<Position>(&dead_mate)
        .unwrap()
        .x = 5000;
    assert!(
        targets_affected(&mut world, CASTER, CASTER, &skill).is_empty(),
        "a corpse beyond affect_range is out of reach"
    );
}

// ---------------------------------------------------------------------------
// The four narrow affect objects
// ---------------------------------------------------------------------------

fn mark_dead(world: &mut World, oid: i32) {
    world
        .objects
        .get_component_mut::<Vitals>(&oid)
        .unwrap()
        .dead = true;
}

/// Festive Sweeper (444) finds corpses only, because of its affect object
/// `OBJECT_DEAD_NPC_BODY`.
#[test]
fn dead_npc_body_point_blank_sweeps_only_corpses() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let (corpse, _alive, far) = spawn_cluster(&mut world);
    let dead_player = 2002;
    let _o2 = ingame_caster(&mut world, 2, dead_player, 50, 0);
    for oid in [corpse, far, dead_player] {
        mark_dead(&mut world, oid);
    }

    let mut skill = aoe_skill(444, AffectScope::PointBlank, AffectObject::DeadNpcBody, 200);
    skill.target_type = TargetType::Self_;

    assert_eq!(
        targets_affected(&mut world, CASTER, CASTER, &skill),
        vec![corpse],
        "the live mob, the dead player and the corpse out of range all stay out"
    );

    // In a `RANGE` sweep only the corpse target types keep the dead.
    skill.affect_scope = AffectScope::Range;
    assert_eq!(
        targets_affected(&mut world, CASTER, CASTER, &skill),
        vec![CASTER],
        "RANGE still drops the dead, and the live mob fails the filter"
    );
}

// ---------------------------------------------------------------------------
// The seven narrow scopes
// ---------------------------------------------------------------------------

/// Caster partied with `mate`, clanned with `clannie`, and a `stranger` who is
/// neither.
fn party_and_clan(world: &mut World) -> (i32, i32, i32) {
    let (mate, clannie, stranger) = (2002, 2003, 2004);
    for (cid, oid, x) in [(2, mate, 50), (3, clannie, 100), (4, stranger, 150)] {
        // The receiver is dropped: nothing here reads the packets.
        let _ = ingame_caster(world, cid, oid, x, 0);
    }
    put_in_party(world, CASTER, mate);
    for oid in [CASTER, clannie] {
        world
            .objects
            .get_component_mut::<Player>(&oid)
            .unwrap()
            .clan_id = 88;
    }
    (mate, clannie, stranger)
}

#[test]
fn party_pledge_ally_scope_adds_the_alliance() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let (mate, clannie, stranger) = party_and_clan(&mut world);
    let (ally, outsider) = (2005, 2006);
    let _ = ingame_caster(&mut world, 5, ally, 60, 0);
    let _ = ingame_caster(&mut world, 6, outsider, 70, 0);
    for (clan_id, ally_id) in [(88, 7), (89, 7), (90, 0)] {
        let mut clan = test_clan(clan_id, CASTER);
        clan.ally_id = ally_id;
        world.clans.insert(clan_id, clan);
    }
    for (oid, clan_id) in [(ally, 89), (outsider, 90)] {
        world
            .objects
            .get_component_mut::<Player>(&oid)
            .unwrap()
            .clan_id = clan_id;
    }

    let mut skill = aoe_skill(1004, AffectScope::PartyPledgeAlly, AffectObject::All, 1000);
    skill.target_type = TargetType::Self_;

    let mut hit = targets_affected(&mut world, CASTER, CASTER, &skill);
    hit.sort_unstable();
    assert_eq!(hit, vec![CASTER, mate, clannie, ally]);
    assert!(!hit.contains(&stranger) && !hit.contains(&outsider));

    // Allies are friends, and `ALLIANCE` leaves out party members of other clans.
    skill.affect_scope = AffectScope::Alliance;
    skill.affect_object = AffectObject::Friend;
    let mut hit = targets_affected(&mut world, CASTER, CASTER, &skill);
    hit.sort_unstable();
    assert_eq!(hit, vec![CASTER, clannie, ally]);
}

/// Seal of Disease hits the target and the clan and allies of the target, not the caster's.
#[test]
fn seal_of_disease_spreads_to_the_clan_of_the_target() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let (target, clan_mate, bystander) = (2002, 2003, 2004);
    for (cid, oid, x) in [(2, target, 50), (3, clan_mate, 100), (4, bystander, 120)] {
        let _ = ingame_caster(&mut world, cid, oid, x, 0);
        crate::game_loop::combat::pvp::update_pvp_flag(&mut world, oid, 1);
    }
    for oid in [target, clan_mate] {
        world
            .objects
            .get_component_mut::<Player>(&oid)
            .unwrap()
            .clan_id = 88;
    }
    let seal = skill_from_dist(1367);
    let hit = targets_affected(&mut world, CASTER, target, &seal);
    assert_eq!(hit, vec![target, clan_mate]);
}

/// Mighty Haste of a monster helps the monsters of its own clan.
#[test]
fn a_monster_buff_for_the_clan_reaches_monsters_of_the_same_clan() {
    let (mut world, _db, _l) = cast_test_world();
    let (caster, same_clan, other_clan) = (9101, 9102, 9103);
    for (oid, npc_id, x) in [
        (caster, 29101, 0),
        (same_clan, 29102, 50),
        (other_clan, 29103, 60),
    ] {
        add_test_npc(&mut world, oid, npc_id, "Monster", 40, x, 0, 0);
    }
    for (npc_id, clan) in [(29101, "orc"), (29102, "orc"), (29103, "elf")] {
        let mut template = world.data.npc_data.get(npc_id).unwrap().clone();
        template.clans = vec![clan.into()];
        world.data.npc_data.insert_for_test(template);
    }
    let haste = skill_from_dist(5080);
    let hit = targets_affected(&mut world, caster, caster, &haste);
    assert_eq!(hit, vec![caster, same_clan]);
}

fn skill_from_dist(skill_id: i32) -> Skill {
    let skills = crate::data::SkillData::load_from(crate::data::DIST_GAME);
    skills.get(skill_id, 1).unwrap().clone()
}

/// Ten meteors fall 350 to 850 from Valakas, more than 400 apart, and hit what
/// stands within 300 of them but not Valakas himself.
#[test]
fn meteor_storm_hits_around_the_places_where_the_meteors_fall() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 600, 0);
    add_test_npc(&mut world, 9001, 20001, "Monster", 85, 0, 0, 0);
    let valakas = 9001;
    let places = choose_meteor_places(&mut world, valakas);
    assert!(places.len() >= 5, "{places:?}");
    for (i, &(x, y, _)) in places.iter().enumerate() {
        let distance = f64::from(x).hypot(f64::from(y));
        assert!((348.0..=851.0).contains(&distance), "{distance}");
        for &(ox, oy, _) in &places[..i] {
            assert!(f64::from(x - ox).hypot(f64::from(y - oy)) > 400.0);
        }
    }

    let meteor_storm = aoe_skill(4690, AffectScope::Balakas, AffectObject::All, 300);
    for (place, hits) in [((800, 0, 0), 1), ((-600, 0, 0), 0)] {
        world
            .objects
            .add_components(&valakas, MeteorPlaces(vec![place]));
        let affected = targets_affected(&mut world, valakas, valakas, &meteor_storm);
        assert_eq!(affected, vec![CASTER; hits]);
    }
}

#[test]
fn wyvern_breath_hits_hostile_players_but_no_monsters() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let (_monster, _b, _far) = spawn_cluster(&mut world);
    let (target, flagged, innocent) = (2002, 2003, 2004);
    for (cid, oid, x) in [(2, target, 50), (3, flagged, 100), (4, innocent, 150)] {
        let _ = ingame_caster(&mut world, cid, oid, x, 0);
    }
    crate::game_loop::combat::pvp::update_pvp_flag(&mut world, flagged, 1);
    let wyvern_breath = aoe_skill(4289, AffectScope::Wyvern, AffectObject::WyvernObject, 200);
    let mut affected = targets_affected(&mut world, CASTER, target, &wyvern_breath);
    affected.sort();
    assert_eq!(affected, vec![target, flagged]);
}

/// Boom Attack (4139): full damage next to the monster, 30 % at the edge of the area.
#[test]
fn an_explosion_is_weaker_at_its_edge() {
    let (mut world, _db, _l) = cast_test_world();
    let bomber = 9001;
    add_test_npc(&mut world, bomber, 20001, "Monster", 40, 0, 0, 0);
    let boom_attack = skill_from_dist(4139);
    let radius = boom_attack.affect_range;
    let mut damage_at = |client, player, x| {
        let _ = ingame_caster(&mut world, client, player, x, 0);
        let vitals = world.objects.get_component_mut::<Vitals>(&player).unwrap();
        (vitals.max_hp, vitals.cur_hp) = (100_000, 100_000.0);
        world.force_rolls([500; 10]);
        crate::game_loop::skills::effects::apply_skill_effects(
            &mut world,
            bomber,
            player,
            &boom_attack,
        );
        world.clear_forced_rolls();
        100_000.0
            - world
                .objects
                .get_component::<Vitals>(&player)
                .unwrap()
                .cur_hp
    };
    let (close, at_the_edge) = (damage_at(2, 2002, 0), damage_at(3, 2003, radius));
    assert!(close >= 10.0, "{close}");
    assert!(
        (at_the_edge / close - 0.3).abs() < 0.05,
        "{at_the_edge} {close}"
    );
}
