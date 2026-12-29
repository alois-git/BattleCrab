//! What a pet earns: the experience split with its owner, levelling and the
//! stats that come with it, and evolution.

use super::*;

/// A life time of 0 or less means that the servitor stays forever. Otherwise the end is
/// stored as a point in time.
#[test]
fn life_time_zero_means_no_expiry() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);

    let forever = summon_servitor(&mut world, OWNER, PANTHER, 283, 0, 0, 0).unwrap();
    assert_eq!(
        world
            .objects
            .get_component::<ServitorOf>(&forever)
            .unwrap()
            .expires_at_tick,
        u64::MAX
    );

    let timed = summon_servitor(&mut world, OWNER, PANTHER, 283, 1200, 0, 0).unwrap();
    let link = world.objects.get_component::<ServitorOf>(&timed).unwrap();
    assert_eq!(
        link.expires_at_tick,
        world.tick + 12_000,
        "1200 s at 10 ticks/s"
    );
    assert_eq!(link.life_time_secs, 1200);
}

/// The upkeep tick ends a servitor whose lifetime has run out.
#[test]
fn a_servitor_passes_away_when_its_lifetime_expires() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let oid = summon_servitor(&mut world, OWNER, PANTHER, 283, 60, 0, 0).unwrap();

    // Just before the deadline it survives.
    world.tick = world
        .objects
        .get_component::<ServitorOf>(&oid)
        .unwrap()
        .expires_at_tick
        - 1;
    handle_life_tick(&mut world, oid);
    assert_eq!(
        servitor_of(&world, OWNER),
        Some(oid),
        "still here a tick early"
    );

    world.tick += 1;
    handle_life_tick(&mut world, oid);
    assert_eq!(
        servitor_of(&world, OWNER),
        None,
        "gone once the lifetime ran out"
    );
}

/// The experience needed for a level may have changed since the pet was saved. The pet then
/// keeps its level.
#[test]
fn restored_exp_is_floored_at_the_level_cost() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    add_wolf_level_2(&mut world);
    // Level 2 now costs 5000 exp; this row predates that and holds only 100.
    put_saved(&mut world, saved_row(collar, 2, 100, 90, 42.0));
    park_collar(&mut world, collar);

    let pet_oid = summon_pet(&mut world, OWNER).unwrap();
    let pet = *world.objects.get_component::<PetOf>(&pet_oid).unwrap();
    assert_eq!(pet.level, 2, "the pet keeps its level");
    assert_eq!(pet.exp, 5_000, "exp is raised to the level's floor instead");
}

/// The share of the pet is taken from the experience of its owner.
#[test]
fn a_nearby_pet_takes_its_cut_from_the_owner() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    summoned_pet(&mut world);

    let (owner_ratio, pet_exp, pet_sp) = split_exp_with_pet(&world, OWNER, 1000.0, 100.0);
    assert_eq!(owner_ratio, 0.73, "the owner keeps get_exp_type percent");
    assert!(
        (pet_exp - 270.0).abs() < 0.001,
        "the pet takes the remaining 27% ({pet_exp})"
    );
    assert!((pet_sp - 27.0).abs() < 0.001);
}

/// Out of range, the pet earns nothing and the owner keeps the lot.
#[test]
fn a_distant_pet_earns_nothing() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let pet_oid = summoned_pet(&mut world);
    world
        .objects
        .get_component_mut::<Position>(&pet_oid)
        .unwrap()
        .x += 10_000;

    let (owner_ratio, pet_exp, _) = split_exp_with_pet(&world, OWNER, 1000.0, 100.0);
    assert_eq!(owner_ratio, 1.0, "the owner keeps everything");
    assert_eq!(pet_exp, 0.0);
}

/// With no pet at all the owner's award is untouched — the guard that keeps
/// this change invisible to every player without one.
#[test]
fn no_pet_means_no_split() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let (owner_ratio, pet_exp, pet_sp) = split_exp_with_pet(&world, OWNER, 1000.0, 100.0);
    assert_eq!((owner_ratio, pet_exp, pet_sp), (1.0, 0.0, 0.0));
}

#[test]
fn a_starving_pet_earns_no_exp() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let pet_oid = summoned_pet(&mut world);
    world
        .objects
        .get_component_mut::<PetOf>(&pet_oid)
        .unwrap()
        .fed = 0;

    add_pet_exp(&mut world, OWNER, 1000.0, 100.0);
    assert_eq!(
        world.objects.get_component::<PetOf>(&pet_oid).unwrap().exp,
        0,
        "starving pets do not learn"
    );
}

/// Crossing the level threshold levels the pet, and the food capacity moves
/// with it.
#[test]
fn a_pet_levels_when_it_earns_enough() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let pet_oid = summoned_pet(&mut world);
    assert_eq!(
        world
            .objects
            .get_component::<PetOf>(&pet_oid)
            .unwrap()
            .level,
        1
    );

    add_pet_exp(&mut world, OWNER, 6_000.0, 0.0);
    let pet = *world.objects.get_component::<PetOf>(&pet_oid).unwrap();
    assert_eq!(pet.level, 2, "crossed the 5000-exp threshold");
    assert_eq!(pet.max_fed, 300, "food capacity follows the level");
}

/// A pet cannot pass the top level its species table defines — every per-level
/// lookup would fall off the end.
#[test]
fn a_pet_stops_at_its_species_max_level() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let pet_oid = summoned_pet(&mut world);

    add_pet_exp(&mut world, OWNER, 10_000_000.0, 0.0);
    assert_eq!(
        world
            .objects
            .get_component::<PetOf>(&pet_oid)
            .unwrap()
            .level,
        3,
        "capped at the highest level the table defines"
    );
}

/// The enchant level of the collar shows the level of the pet.
#[test]
fn levelling_stamps_the_pets_level_onto_its_collar() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    wolf_with_exp_curve(&mut world);
    park_collar(&mut world, collar);
    summon_pet(&mut world, OWNER).unwrap();

    add_pet_exp(&mut world, OWNER, 6_000.0, 0.0);
    let enchant = enchant_level(&world, OWNER, collar).unwrap();
    assert_eq!(enchant, 2, "the collar reads +2 once the pet hits level 2");
}

/// End-to-end through the real reward path: the helper being right is not
/// enough if `add_exp_and_sp` never calls it. A pet out of range and a pet
/// beside its owner must produce *different* owner awards from the same kill.
#[test]
fn the_reward_path_actually_splits_with_the_pet() {
    let owner_exp_after = |pet_nearby: bool| {
        let (mut world, _db, _l) = servitor_world();
        let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
        let pet_oid = summoned_pet(&mut world);
        if !pet_nearby {
            world
                .objects
                .get_component_mut::<Position>(&pet_oid)
                .unwrap()
                .x += 10_000;
        }
        world
            .objects
            .get_component_mut::<Player>(&OWNER)
            .unwrap()
            .exp = 0;
        crate::game_loop::death::add_exp_and_sp(&mut world, OWNER, 1000.0, 100.0);
        (
            world.objects.get_component::<Player>(&OWNER).unwrap().exp,
            world.objects.get_component::<PetOf>(&pet_oid).unwrap().exp,
        )
    };

    let (owner_alone, pet_idle) = owner_exp_after(false);
    let (owner_shared, pet_fed) = owner_exp_after(true);

    assert_eq!(pet_idle, 0, "a distant pet learns nothing");
    assert_eq!(pet_fed, 270, "a nearby pet takes 27% of the kill");
    assert_eq!(
        owner_alone, 1000,
        "without a pet in range the owner keeps it all"
    );
    assert_eq!(
        owner_shared, 730,
        "with a pet in range the owner keeps only 73%"
    );
}

/// The wolf has 300 HP in its NPC template but 100 in the pet table.
#[test]
fn a_pets_stats_come_from_the_pet_table_not_the_npc_template() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let pet_oid = summoned_pet(&mut world);

    let max_hp = world
        .objects
        .get_component::<Vitals>(&pet_oid)
        .unwrap()
        .max_hp;
    let template_hp = world.data.npc_data.get(WOLF_NPC).unwrap().base_hp_max;
    assert_ne!(
        max_hp as f64, template_hp,
        "the NPC template's HP ({template_hp}) must not be what the pet uses"
    );
    assert!(max_hp > 0, "and the pet has real HP ({max_hp})");
}

#[test]
fn levelling_makes_the_pet_stronger() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let pet_oid = summoned_pet(&mut world);

    let before = combat(&world, pet_oid);
    let hp_before = world
        .objects
        .get_component::<Vitals>(&pet_oid)
        .unwrap()
        .max_hp;

    add_pet_exp(&mut world, OWNER, 6_000.0, 0.0);
    assert_eq!(
        world
            .objects
            .get_component::<PetOf>(&pet_oid)
            .unwrap()
            .level,
        2,
        "it levelled"
    );

    let after = combat(&world, pet_oid);
    let hp_after = world
        .objects
        .get_component::<Vitals>(&pet_oid)
        .unwrap()
        .max_hp;
    assert!(
        after.p_atk > before.p_atk,
        "p.atk grew ({} → {})",
        before.p_atk,
        after.p_atk
    );
    assert!(
        after.m_atk > before.m_atk,
        "m.atk grew ({} → {})",
        before.m_atk,
        after.m_atk
    );
    assert!(
        after.p_def > before.p_def,
        "p.def grew ({} → {})",
        before.p_def,
        after.p_def
    );
    assert!(
        hp_after > hp_before,
        "max HP grew ({hp_before} → {hp_after})"
    );
}

/// The share of HP stays the same, so a new level does not heal the pet.
#[test]
fn levelling_preserves_the_hp_fraction() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let pet_oid = summoned_pet(&mut world);
    {
        let v = world.objects.get_component_mut::<Vitals>(&pet_oid).unwrap();
        v.cur_hp = v.max_hp as f64 / 2.0;
    }

    add_pet_exp(&mut world, OWNER, 6_000.0, 0.0);
    let v = world.objects.get_component::<Vitals>(&pet_oid).unwrap();
    let frac = v.cur_hp / v.max_hp as f64;
    assert!(
        (frac - 0.5).abs() < 0.01,
        "still at half health after levelling ({frac})"
    );
}

/// A value missing in the pet table comes from the NPC template. Otherwise the pet could
/// have 0 maximum HP.
#[test]
fn a_missing_stat_row_falls_back_to_the_npc_template() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    // `give_collar`'s fixture carries no combat stats at all.
    let collar = give_collar(&mut world);
    park_collar(&mut world, collar);
    let pet_oid = summon_pet(&mut world, OWNER).unwrap();

    let max_hp = world
        .objects
        .get_component::<Vitals>(&pet_oid)
        .unwrap()
        .max_hp;
    assert!(
        max_hp > 0,
        "fell back to the template instead of zeroing the pet"
    );
}

/// Dying costs the pet experience — `percentLost = -0.07 × level + 6.5` of the
/// current level band.
#[test]
fn a_dying_pet_loses_experience() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let pet_oid = summoned_pet(&mut world);
    add_pet_exp(&mut world, OWNER, 6_000.0, 0.0);
    let before = pet_exp(&world, pet_oid);
    assert_eq!(
        world
            .objects
            .get_component::<PetOf>(&pet_oid)
            .unwrap()
            .level,
        2
    );

    crate::game_loop::npc::npc_do_die(&mut world, pet_oid, OWNER);
    let after = pet_exp(&world, pet_oid);
    assert!(after < before, "exp was lost on death ({before} → {after})");
    assert_eq!(
        world
            .objects
            .get_component::<PetOf>(&pet_oid)
            .unwrap()
            .exp_before_death,
        before,
        "the pre-death total is recorded for a later resurrection"
    );
}

#[test]
fn a_duel_death_costs_the_pet_no_experience() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let pet_oid = summoned_pet(&mut world);
    add_pet_exp(&mut world, OWNER, 6_000.0, 0.0);
    let before = pet_exp(&world, pet_oid);

    // A player with a `DuelRef` is in a duel.
    world
        .objects
        .add_components(&OWNER, model::components::social::DuelRef(1));
    crate::game_loop::npc::npc_do_die(&mut world, pet_oid, OWNER);

    assert_eq!(
        pet_exp(&world, pet_oid),
        before,
        "no exp lost to a duel death"
    );
}

/// Resurrection hands back a share of what death took, and consumes the
/// record so a second revive restores nothing.
#[test]
fn resurrection_restores_a_share_of_the_lost_experience() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let pet_oid = summoned_pet(&mut world);
    add_pet_exp(&mut world, OWNER, 6_000.0, 0.0);
    let before_death = pet_exp(&world, pet_oid);

    crate::game_loop::npc::npc_do_die(&mut world, pet_oid, OWNER);
    let after_death = pet_exp(&world, pet_oid);
    let lost = before_death - after_death;
    assert!(lost > 0);

    pet_restore_exp(&mut world, pet_oid, 100.0);
    assert_eq!(
        pet_exp(&world, pet_oid),
        before_death,
        "a full-power revive restores all of it"
    );

    // The record is spent.
    pet_restore_exp(&mut world, pet_oid, 100.0);
    assert_eq!(
        pet_exp(&world, pet_oid),
        before_death,
        "a second revive restores nothing more"
    );
}

/// Accepting revives the pet and restores its lost experience.
#[test]
fn accepting_revives_the_pet_and_restores_its_exp() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let pet_oid = summoned_pet(&mut world);
    add_pet_exp(&mut world, OWNER, 6_000.0, 0.0);
    let before_death = world.objects.get_component::<PetOf>(&pet_oid).unwrap().exp;
    crate::game_loop::npc::npc_do_die(&mut world, pet_oid, OWNER);
    let after_death = world.objects.get_component::<PetOf>(&pet_oid).unwrap().exp;
    assert!(after_death < before_death, "the penalty applied");

    let reviver = OWNER + 5;
    let _rx2 = ingame_caster(&mut world, CID + 5, reviver, 50, 0);
    crate::game_loop::death::revive_request(&mut world, reviver, pet_oid, 100, 70, 70, 0, 1016);
    assert!(crate::game_loop::death::handle_revive_answer(
        &mut world, OWNER, true
    ));

    let v = world.objects.get_component::<Vitals>(&pet_oid).unwrap();
    assert!(!v.dead, "the pet is alive again");
    assert!(v.cur_hp > 0.0, "with HP on the bar");
    let exp_now = world.objects.get_component::<PetOf>(&pet_oid).unwrap().exp;
    assert!(
        exp_now > after_death,
        "some of the lost exp came back ({after_death} → {exp_now})"
    );
}

/// An expired buff is not carried across — otherwise relogging would resurrect
/// buffs that had already run out.
#[test]
fn an_expired_servitor_buff_is_not_saved() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let servitor = summon_servitor(&mut world, OWNER, PANTHER, 1111, 1200, 0, 0).unwrap();
    let buff = servitor_wind_walk(10);
    effects::apply_continuous_effects(&mut world, OWNER, servitor, &buff, None);

    world.tick += 20 * 10; // past its 10 s
    crate::game_loop::servitor::sync_summon_row(&mut world, OWNER);

    let saved = world
        .objects
        .get_component::<model::components::summons::PlayerSummons>(&OWNER)
        .unwrap()
        .0[0]
        .clone();
    assert!(
        saved.buffs.is_empty(),
        "an expired buff is not carried across a relog"
    );
}

/// Servitor Empowerment (1299) keeps the servitor in place while it lasts.
#[test]
fn servitor_empowerment_roots_the_servitor_until_it_expires() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let servitor = summon_servitor(&mut world, OWNER, PANTHER, 283, 1200, 0, 0).unwrap();

    let immobile = |world: &World| {
        abnormal::flags_of(world, servitor) & model::skill::effect_flag::IMMOBILIZED != 0
    };
    assert!(!immobile(&world), "free to move before the buff");

    let empower = Skill {
        id: 9422,
        level: 1,
        target_type: TargetType::Summon,
        abnormal_time: 1200,
        abnormal_type: "EMPOWER".into(),
        effects: vec![SkillEffect::ImmobilePetBuff],
        ..Default::default()
    };
    world.data.skill_data.insert_for_test(empower.clone());
    effects::apply_skill_effects(&mut world, OWNER, servitor, &empower);
    assert!(immobile(&world), "the buff roots it");

    effects::handle_buff_expire(&mut world, servitor, 9422);
    assert!(
        !immobile(&world),
        "and expiry frees it — otherwise the servitor is stuck for good"
    );
}

// ---------------------------------------------------------------------------
// Resurrecting a servitor
// ---------------------------------------------------------------------------
