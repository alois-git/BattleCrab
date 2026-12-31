//! Clan skills: granting and purging them, siege skills, reapplying on
//! login, the reputation a pledge skill costs, and what each does to the
//! member's max HP/MP/CP.

use super::*;

/// Each skill only works for members of a high enough social class. The skills end when the
/// clan is dissolved.
#[test]
fn give_clan_skills_grants_gates_and_persists() {
    use crate::data::pledge_skill_tree::PledgeSkillLearn;
    use crate::model::clan::Clan;
    use crate::model::components::skills::Buffs;

    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    // Two clan skills: 370 gated at HEIR (ordinal 3), 371 gated at COUNT (8).
    world
        .data
        .skill_data
        .insert_for_test(passive_clan_test_skill(370));
    world
        .data
        .skill_data
        .insert_for_test(passive_clan_test_skill(371));
    let learn = |id, social| PledgeSkillLearn {
        skill_id: id,
        skill_level: 1,
        get_level: 3,
        social_class: Some(social),
        level_up_sp: 0,
        required_items: Vec::new(),
    };
    world
        .data
        .pledge_skill_trees
        .insert_for_test(learn(370, 3), false);
    world
        .data
        .pledge_skill_trees
        .insert_for_test(learn(371, 8), false);

    // A level-8 clan: leader 3001 (pledge class 8 → social 9), member 3002
    // (pledge class 5 → social 6). Both online.
    let _a = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let _b = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    drain_db(&mut db_rx);
    let clan_id = 0x3000_0055;
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: "SkillClan".into(),
            leader_id: 3001,
            level: 8,
            reputation_score: 1,
            castle_id: 0,
            members: vec![clan_member_p(3001), clan_member_p(3002)],
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
        },
    );
    for oid in [3001, 3002] {
        world
            .objects
            .get_component_mut::<Player>(&oid)
            .unwrap()
            .clan_id = clan_id;
    }

    let has_passive_buff = |world: &World, oid: i32, id: i32| {
        world
            .objects
            .get_component::<Buffs>(&oid)
            .is_some_and(|b| b.0.iter().any(|x| x.skill_id == id && x.passive))
    };

    let count = clans::give_clan_skills(&mut world, clan_id, false);
    assert_eq!(
        count, 2,
        "clan learns both level-3 pledge skills at clan level 8"
    );

    // Stored on the clan and persisted.
    assert_eq!(world.clans[&clan_id].skills.get(&370), Some(&1));
    assert_eq!(world.clans[&clan_id].skills.get(&371), Some(&1));
    let cmds = drain_db(&mut db_rx);
    assert!(cmds.iter().any(|c| matches!(c, db::DbCommand::SaveClanSkill { clan_id: c, skill_id: 370, skill_level: 1, .. } if *c == clan_id)));
    assert!(
        cmds.iter()
            .any(|c| matches!(c, db::DbCommand::SaveClanSkill { skill_id: 371, .. }))
    );

    // Leader (social 9) gets both; member (social 6) gets only the HEIR skill.
    assert!(
        has_clan_skill(&world, 3001, 370) && has_clan_skill(&world, 3001, 371),
        "leader gets both"
    );
    assert!(
        has_clan_skill(&world, 3002, 370),
        "member qualifies for the HEIR skill"
    );
    assert!(
        !has_clan_skill(&world, 3002, 371),
        "member is gated out of the COUNT skill"
    );
    // Applied skills land as icon-less passive buffs (stat effect, no abnormal row).
    assert!(
        has_passive_buff(&world, 3001, 370),
        "clan skill applied as a passive buff"
    );
    assert!(
        !has_passive_buff(&world, 3002, 371),
        "gated-out skill not applied"
    );

    // The clan skill shows in the member's merged SkillList.
    let pkt = helpers::skill_list_packet(&world, 3001).expect("skill list");
    assert_eq!(pkt[0], server_packets::opcodes::SKILL_LIST);
    let count_in_list = i32::from_le_bytes(pkt[1..5].try_into().unwrap());
    assert!(
        count_in_list >= 2,
        "leader's skill list carries the 2 clan skills"
    );

    // Dispersing the clan strips the clan skills from the (still-online) members.
    clans::destroy_clan(&mut world, clan_id);
    assert!(
        !has_clan_skill(&world, 3001, 370) && !has_clan_skill(&world, 3001, 371),
        "leader clan skills cleared on disperse"
    );
    assert!(
        !has_passive_buff(&world, 3001, 370),
        "leader clan-skill buff reverted"
    );
    assert!(
        !has_clan_skill(&world, 3002, 370),
        "member clan skills cleared on disperse"
    );
}

/// `give_clan_skills` also gives the clan's own skills to the members who are online.
#[test]
fn give_clan_skills_gives_them_to_online_members() {
    use crate::data::pledge_skill_tree::PledgeSkillLearn;
    use crate::model::clan::Clan;
    use crate::model::components::skills::ClanSkills;

    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    // Clan skill 370 (HEIR, non-residence) + residence skill 590.
    world
        .data
        .skill_data
        .insert_for_test(passive_clan_test_skill(370));
    world
        .data
        .skill_data
        .insert_for_test(passive_clan_test_skill(590));
    world.data.pledge_skill_trees.insert_for_test(
        PledgeSkillLearn {
            skill_id: 370,
            skill_level: 1,
            get_level: 3,
            social_class: Some(3),
            level_up_sp: 0,
            required_items: Vec::new(),
        },
        false,
    );

    let _a = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain_db(&mut db_rx);
    let clan_id = 0x3000_0056;
    // The clan already has skill 370, but its online leader does not.
    let skills = std::collections::HashMap::from([(370, 1)]);
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: "ResClan".into(),
            leader_id: 3001,
            level: 8,
            reputation_score: 1,
            castle_id: 0,
            members: vec![clan_member_p(3001)],
            skills,
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
        },
    );
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .clan_id = clan_id;
    world.objects.add_components(&3001, ClanSkills::default());

    let count = clans::give_clan_skills(&mut world, clan_id, false);

    assert!(world.clans[&clan_id].skills.contains_key(&370));
    let leader_skills = world.objects.get_component::<ClanSkills>(&3001).unwrap();
    assert!(
        leader_skills.0.contains_key(&370),
        "the leader gets the skill without logging in again"
    );
    assert_eq!(count, 1, "reports the clan's applied skill count");
}

/// Buffs apply as `mul * (base * statBonus) + add`. The bonuses of worn items are added
/// afterwards and are not multiplied.
#[test]
fn max_vitals_finalizers_apply_buff_modifiers() {
    use crate::model::components::stats::StatModifiers;
    use crate::model::stats::Stat;

    let (world, _db_rx, _link_rx) = quest_test_world();
    let t = world.data.player_templates.get(0).cloned().unwrap();
    let mut mods = StatModifiers::default();
    mods.mul.insert(Stat::MaxHp, 1.5);
    mods.add.insert(Stat::MaxHp, 100.0);
    mods.mul.insert(Stat::MaxMp, 2.0);
    mods.mul.insert(Stat::MaxCp, 1.2);

    let hp_base = t.base_hp_max(80) * world.data.stat_bonus.con_bonus(t.base_con);
    let mp_base = t.base_mp_max(80) * world.data.stat_bonus.men_bonus(t.base_men);
    let cp_base = t.base_cp_max(80) * world.data.stat_bonus.con_bonus(t.base_con);

    let hp = model::max_vitals::calc_max_hp(
        &world.data,
        &t,
        &model::components::stats::BaseStats::of_class(&t),
        80,
        &mods,
    );
    let mp = model::max_vitals::calc_max_mp(
        &world.data,
        &t,
        &model::components::stats::BaseStats::of_class(&t),
        80,
        None,
        &mods,
    );
    let cp = model::max_vitals::calc_max_cp(
        &world.data,
        &t,
        &model::components::stats::BaseStats::of_class(&t),
        80,
        &mods,
    );
    assert!(
        (hp - (1.5 * hp_base + 100.0)).abs() < 1e-6,
        "MaxHp = mul*base + add"
    );
    // The test template has no level table, so max MP and CP are at their minimum of 1.
    assert!(
        (mp - (2.0 * mp_base).max(1.0)).abs() < 1e-6,
        "MaxMp = mul*base"
    );
    assert!(
        (cp - (1.2 * cp_base).max(1.0)).abs() < 1e-6,
        "MaxCp = mul*base"
    );
    // Empty mods leave the base untouched (mul=1, add=0).
    let none = StatModifiers::default();
    assert!(
        (model::max_vitals::calc_max_hp(
            &world.data,
            &t,
            &model::components::stats::BaseStats::of_class(&t),
            80,
            &none
        ) - hp_base.max(1.0))
        .abs()
            < 1e-6
    );
}

/// Magnus' Chant (1413) level 1 raises max MP by 15 %.
#[test]
fn magnus_chant_maxmp_raises_mp() {
    use crate::model::components::stats::Vitals;

    let (mut world, _db_rx, _link_rx) = quest_test_world();
    let chant = dist::skills()
        .get(1413, 1)
        .expect("Magnus' Chant 1413 L1")
        .clone();
    world.data.skill_data.insert_for_test(chant.clone());

    let _a = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let base_mp = world.objects.get_component::<Vitals>(&3001).unwrap().max_mp;
    assert!(base_mp > 0, "the test class has an MP bar to grow");

    effects::apply_skill_effects(&mut world, 3001, 3001, &chant);

    let after = world.objects.get_component::<Vitals>(&3001).unwrap().max_mp;
    let expected = (f64::from(base_mp) * 1.15) as i32;
    assert!(
        (after - expected).abs() <= 1,
        "Magnus' Chant +15% MaxMp: {base_mp} -> {after}, expected {expected}"
    );
}

/// The passive skills must be applied before the first `UserInfo` is sent.
#[test]
fn passive_max_mp_skill_boosts_mp_at_login() {
    use crate::model::components::stats::StatModifiers;
    use crate::model::skill::effects::{SkillEffect, StatModifierEffect};
    use crate::model::skill::target::OperateType;
    use crate::model::stats::{Stat, StatModifierType};

    let (mut world, _db_rx, _link_rx) = quest_test_world();
    // A passive skill that doubles MaxMp (+100%), like a stacked mage MP passive.
    let mut s = passive_clan_test_skill(9001);
    s.operate_type = OperateType::Passive;
    s.effects = vec![SkillEffect::StatModifier(StatModifierEffect {
        stat: Stat::MaxMp,
        mode: StatModifierType::Per,
        amount: 100.0,
        armor_condition: 0,
        weapon_condition: 0,
        qualifier: None,
        two_handed: false,
        hp_percent: 0,
    })];
    world.data.skill_data.insert_for_test(s);

    let t = world.data.player_templates.get(0).cloned().unwrap();
    let base_mp = model::max_vitals::calc_max_mp(
        &world.data,
        &t,
        &model::components::stats::BaseStats::of_class(&t),
        1,
        None,
        &StatModifiers::default(),
    );

    let mut chr = dummy_char(7001, "Mage");
    chr.skills = vec![(9001, 1, 0)];
    let bundle = Player::from_char(&world.data, &chr);
    assert_eq!(
        bundle.vitals.max_mp,
        (base_mp * 2.0) as i32,
        "passive MaxMp folded into max_mp at login"
    );
}

/// Percentages multiply each other, and flat bonuses are added.
#[test]
fn clan_skills_move_max_hp_mp_cp() {
    use crate::data::pledge_skill_tree::PledgeSkillLearn;
    use crate::model::clan::Clan;
    use crate::model::components::stats::{PlayerVitals, StatModifiers, Vitals};
    use crate::model::skill::effects::{SkillEffect, StatModifierEffect};
    use crate::model::stats::{Stat, StatModifierType};

    let (mut world, mut db_rx, _link_rx) = quest_test_world();

    // Skill 370: +100% MaxMp and +300 flat MaxHp. Skill 371: +50% MaxMp, +20% MaxCp.
    for (id, effs) in [
        (
            370,
            vec![
                (Stat::MaxMp, StatModifierType::Per, 100.0),
                (Stat::MaxHp, StatModifierType::Diff, 300.0),
            ],
        ),
        (
            371,
            vec![
                (Stat::MaxMp, StatModifierType::Per, 50.0),
                (Stat::MaxCp, StatModifierType::Per, 20.0),
            ],
        ),
    ] {
        let mut s = passive_clan_test_skill(id);
        s.effects = effs
            .into_iter()
            .map(|(stat, mode, amount)| {
                SkillEffect::StatModifier(StatModifierEffect {
                    stat,
                    mode,
                    amount,
                    armor_condition: 0,
                    weapon_condition: 0,
                    qualifier: None,
                    two_handed: false,
                    hp_percent: 0,
                })
            })
            .collect();
        world.data.skill_data.insert_for_test(s);
        world.data.pledge_skill_trees.insert_for_test(
            PledgeSkillLearn {
                skill_id: id,
                skill_level: 1,
                get_level: 1,
                social_class: None,
                level_up_sp: 0,
                required_items: Vec::new(),
            },
            false,
        );
    }

    let _a = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain_db(&mut db_rx);

    // Exact pre-buff maxima (empty modifier maps).
    let (base_hp, base_mp, base_cp) = {
        let p = world.objects.get_component::<Player>(&3001).unwrap();
        let t = world
            .data
            .player_templates
            .get(p.class_id)
            .cloned()
            .unwrap();
        let inv = world.objects.get_component::<Inventory>(&3001).unwrap();
        let none = StatModifiers::default();
        (
            model::max_vitals::calc_max_hp(
                &world.data,
                &t,
                &model::components::stats::BaseStats::of_class(&t),
                p.level,
                &none,
            ),
            model::max_vitals::calc_max_mp(
                &world.data,
                &t,
                &model::components::stats::BaseStats::of_class(&t),
                p.level,
                Some(inv),
                &none,
            ),
            model::max_vitals::calc_max_cp(
                &world.data,
                &t,
                &model::components::stats::BaseStats::of_class(&t),
                p.level,
                &none,
            ),
        )
    };

    let clan_id = 0x3000_00AA;
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: "VitalClan".into(),
            leader_id: 3001,
            level: 8,
            reputation_score: 1,
            castle_id: 0,
            members: vec![clan_member_p(3001)],
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
        },
    );
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .clan_id = clan_id;

    clans::give_clan_skills(&mut world, clan_id, false);

    let v = *world.objects.get_component::<Vitals>(&3001).unwrap();
    let pv = *world.objects.get_component::<PlayerVitals>(&3001).unwrap();
    // MaxMp: two % buffs stack multiplicatively (2.0 * 1.5 = 3.0).
    assert_eq!(
        v.max_mp,
        (base_mp * 3.0) as i32,
        "MaxMp % buffs stacked onto the bar"
    );
    // MaxHp: flat +300.
    assert_eq!(
        v.max_hp,
        (base_hp + 300.0) as i32,
        "flat MaxHp buff applied"
    );
    // MaxCp: +20%.
    assert_eq!(pv.max_cp, (base_cp * 1.2) as i32, "MaxCp % buff applied");
}

/// The leader of a clan of level 4 gets Seal of Ruler (246) and Build Headquarters (247).
/// The two Outpost skills (844, 845) also need a castle. None of them is saved.
#[test]
fn siege_skills_granted_to_level4_clan_leader_only() {
    use crate::model::clan::Clan;

    let (mut world, _db_rx, _link_rx) = quest_test_world();
    let _a = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let _b = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    let clan_id = 0x3000_0077;
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: "SiegeClan".into(),
            leader_id: 3001,
            level: 3,
            reputation_score: 0,
            castle_id: 0,
            members: vec![clan_member_p(3001), clan_member_p(3002)],
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
        },
    );
    for oid in [3001, 3002] {
        world
            .objects
            .get_component_mut::<Player>(&oid)
            .unwrap()
            .clan_id = clan_id;
    }

    // Level 3: below the siege min level — the leader gets no siege skills.
    clans::on_enter_world(&mut world, 1, 3001);
    assert!(
        !has_clan_skill(&world, 3001, 247),
        "no siege skills below clan level 4"
    );

    // Reaching level 4 grants the two core siege skills to the online leader.
    clans::set_clan_level(&mut world, clan_id, 4);
    for id in [246, 247] {
        assert!(
            has_clan_skill(&world, 3001, id),
            "leader gains siege skill {id} at clan level 4"
        );
    }
    // No castle yet → no Outpost skills.
    assert!(
        !has_clan_skill(&world, 3001, 844) && !has_clan_skill(&world, 3001, 845),
        "Outpost skills need a castle"
    );
    // A regular member never gets siege skills.
    clans::on_enter_world(&mut world, 2, 3002);
    assert!(
        !has_clan_skill(&world, 3002, 247),
        "non-leader member gets no siege skills"
    );

    // Owning a castle adds the two Outpost skills on the leader's next login.
    world.clans.get_mut(&clan_id).unwrap().castle_id = 3;
    clans::on_enter_world(&mut world, 1, 3001);
    assert!(
        has_clan_skill(&world, 3001, 844) && has_clan_skill(&world, 3001, 845),
        "castle owner gets Outpost skills"
    );

    // A new leader takes them over; falling below level 4 removes them.
    assert!(clans::force_new_leader(&mut world, clan_id, 3002));
    assert!(!has_clan_skill(&world, 3001, 246) && !has_clan_skill(&world, 3001, 844));
    assert!(has_clan_skill(&world, 3002, 246) && has_clan_skill(&world, 3002, 844));
    clans::set_clan_level(&mut world, clan_id, 3);
    assert!(
        !has_clan_skill(&world, 3002, 246),
        "level 3 has no siege skills"
    );
}

/// The clan's skills are not saved with the player, so the login adds them again.
#[test]
fn clan_skills_reapply_on_member_login() {
    use crate::data::pledge_skill_tree::PledgeSkillLearn;
    use crate::model::clan::Clan;

    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    world
        .data
        .skill_data
        .insert_for_test(passive_clan_test_skill(370));
    world.data.pledge_skill_trees.insert_for_test(
        PledgeSkillLearn {
            skill_id: 370,
            skill_level: 1,
            get_level: 3,
            social_class: Some(3),
            level_up_sp: 0,
            required_items: Vec::new(),
        },
        false,
    );
    let _a = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain_db(&mut db_rx);
    let clan_id = 0x3000_0066;
    // The clan already knows skill 370 (as if loaded from clan_skills).
    let mut skills = std::collections::HashMap::new();
    skills.insert(370, 1);
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: "SkillClan".into(),
            leader_id: 3001,
            level: 8,
            reputation_score: 1,
            castle_id: 0,
            members: vec![clan_member_p(3001)],
            skills,
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
        },
    );
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .clan_id = clan_id;

    // Simulate the leader's login → clan skills re-applied from the clan.
    clans::on_enter_world(&mut world, 1, 3001);
    assert!(
        has_clan_skill(&world, 3001, 370),
        "clan skills re-derived on login"
    );
    // Nothing was written to the player's own persisted skill book.
    assert!(
        world
            .objects
            .get_component::<SkillBook>(&3001)
            .is_some_and(|b| !b.0.contains_key(&370)),
        "clan skill is transient — never in the persisted SkillBook"
    );
}

/// Clan Fortitude (386) protects against stuns for as long as the member has it.
#[test]
fn a_clan_skill_gives_its_resistance() {
    use crate::model::components::stats::DefenceTraits;
    use crate::model::skill::traits::TraitType;
    const CLAN_FORTITUDE: i32 = 386;

    let (mut world, _db_rx, _link_rx) = quest_test_world();
    let fortitude = dist::skills().get(CLAN_FORTITUDE, 1).cloned().unwrap();
    world.data.skill_data.insert_for_test(fortitude);
    let _rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    install_clan(&mut world, 5000, &[3001]);
    let clan = world.clans.get_mut(&5000).unwrap();
    clan.reputation_score = 1;
    clan.skills.insert(CLAN_FORTITUDE, 1);
    let stun_resistance = |world: &World| {
        world
            .objects
            .get_component::<DefenceTraits>(&3001)
            .and_then(|traits| traits.resist.get(&TraitType::Shock).copied())
    };

    clans::clan_skills::apply_clan_skills_to_member(&mut world, 5000, 3001);
    assert!(stun_resistance(&world).is_some_and(|resistance| resistance > 0.0));

    clans::remove_clan_skills_from_member(&mut world, 3001);
    assert_eq!(stun_resistance(&world), None);
}

/// Only the leader sees the list. Learning a skill costs reputation, and the list then
/// offers its next level.
#[test]
fn pledge_skill_learning_spends_reputation() {
    use crate::data::pledge_skill_tree::PledgeSkillLearn;

    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    add_test_npc(&mut world, NPC_OID, 30026, "VillageMaster", 5, 100, 0, 0);
    world
        .data
        .skill_data
        .insert_for_test(passive_clan_test_skill(370));
    let learn = |lvl: i32, sp: i64| PledgeSkillLearn {
        skill_id: 370,
        skill_level: lvl,
        get_level: 3,
        social_class: None,
        level_up_sp: sp,
        required_items: Vec::new(),
    };
    world
        .data
        .pledge_skill_trees
        .insert_for_test(learn(1, 1_500), false);
    world
        .data
        .pledge_skill_trees
        .insert_for_test(learn(2, 3_000), false);
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    install_clan(&mut world, 5000, &[3001, 3002]);
    world.clans.get_mut(&5000).unwrap().level = 3;
    drain_db(&mut db_rx);

    // Non-leader asking for the list → NotClanLeader.htm (an NpcHtmlMessage).
    bypass_from_open_page(
        &mut world,
        2,
        &format!("npc_{NPC_OID}_Script ClanMaster learn_clan_skills"),
    );
    assert!(
        drain(&mut b_rx)
            .iter()
            .any(|p| decode_npc_html(p).is_some()),
        "NotClanLeader html shown"
    );

    // Leader: the PLEDGE learnable list with the level-1 entry.
    bypass_from_open_page(
        &mut world,
        1,
        &format!("npc_{NPC_OID}_Script ClanMaster learn_clan_skills"),
    );
    let pkts = drain(&mut a_rx);
    let list = pkts
        .iter()
        .find(|p| p[0] == server_packets::opcodes::ACQUIRE_SKILL_LIST)
        .expect("AcquireSkillList sent");
    assert_eq!(
        i32::from_le_bytes([list[1], list[2], list[3], list[4]]),
        2,
        "PLEDGE type"
    );

    // The info request answers with the reputation cost.
    clans::handle_request_pledge_skill_info(&world, 1, 370, 1);
    let info = drain(&mut a_rx);
    assert!(
        info.iter()
            .any(|p| p[0] == server_packets::opcodes::ACQUIRE_SKILL_INFO)
    );

    // Learning without reputation fails.
    clans::handle_learn_pledge_skill(&mut world, 1, 370, 1);
    assert!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::THE_ATTEMPT_TO_ACQUIRE_THE_SKILL_HAS_FAILED_BECAUSE_OF_AN_INSUFFICIENT_CLAN_REPUTATION_SCORE)
    );
    assert!(world.clans[&5000].skills.is_empty());

    // A skipped level is refused without a message.
    world.clans.get_mut(&5000).unwrap().reputation_score = 10_000;
    clans::handle_learn_pledge_skill(&mut world, 1, 370, 2);
    assert!(world.clans[&5000].skills.is_empty());

    // A successful learn: rep −1500 (persisted), skill stored + pushed.
    drain_db(&mut db_rx);
    clans::handle_learn_pledge_skill(&mut world, 1, 370, 1);
    assert_eq!(world.clans[&5000].skills.get(&370), Some(&1));
    assert_eq!(world.clans[&5000].reputation_score, 8_500);
    let a_pkts = drain(&mut a_rx);
    let a_sms = ids_after_opcode(&a_pkts, server_packets::opcodes::SYSTEM_MESSAGE);
    assert!(a_sms.contains(
        &server_packets::sm_ids::S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_THE_CLAN_S_REPUTATION_SCORE
    ));
    assert!(a_sms.contains(&server_packets::sm_ids::THE_CLAN_SKILL_S1_HAS_BEEN_ADDED));
    assert!(
        a_pkts
            .iter()
            .any(|p| p[0] == server_packets::opcodes::ACQUIRE_SKILL_DONE)
    );
    let cmds = drain_db(&mut db_rx);
    assert!(cmds.iter().any(|c| matches!(
        c,
        db::DbCommand::UpdateClanReputation {
            clan_id: 5000,
            reputation: 8_500
        }
    )));
    assert!(cmds.iter().any(|c| matches!(
        c,
        db::DbCommand::SaveClanSkill {
            clan_id: 5000,
            skill_id: 370,
            skill_level: 1,
            ..
        }
    )));
    // The member got the passive too (no social gate on the fixture).
    assert!(
        world
            .objects
            .get_component::<model::components::skills::ClanSkills>(&3002)
            .is_some_and(|c| c.0.get(&370) == Some(&1))
    );

    // The re-shown list now offers level 2.
    clans::handle_learn_pledge_skill(&mut world, 1, 370, 2);
    assert_eq!(world.clans[&5000].skills.get(&370), Some(&2));
    assert_eq!(world.clans[&5000].reputation_score, 5_500);
}

/// A clan skill can only be learned while standing near the trainer.
#[test]
fn a_pledge_skill_is_learned_only_near_the_trainer() {
    use crate::data::pledge_skill_tree::PledgeSkillLearn;
    use crate::model::components::player::LastFolkNpc;
    const FAR_NPC: i32 = NPC_OID + 1;

    let (mut world, _db_rx, _link_rx) = quest_test_world();
    add_test_npc(&mut world, NPC_OID, 30026, "VillageMaster", 5, 100, 0, 0);
    add_test_npc(&mut world, FAR_NPC, 30026, "VillageMaster", 5, 5_000, 0, 0);
    world
        .data
        .skill_data
        .insert_for_test(passive_clan_test_skill(370));
    world.data.pledge_skill_trees.insert_for_test(
        PledgeSkillLearn {
            skill_id: 370,
            skill_level: 1,
            get_level: 3,
            social_class: None,
            level_up_sp: 1_500,
            required_items: Vec::new(),
        },
        false,
    );
    let _rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    install_clan(&mut world, 5000, &[3001]);
    {
        let clan = world.clans.get_mut(&5000).unwrap();
        clan.level = 3;
        clan.reputation_score = 10_000;
    }
    let learn = {
        let mut w = PacketWriter::new();
        w.write_u8(cop::REQUEST_ACQUIRE_SKILL);
        w.write_i32(370);
        w.write_i32(1);
        w.write_i32(2); // PLEDGE
        w.into_bytes()
    };

    world.objects.add_components(&3001, LastFolkNpc(FAR_NPC));
    on_packet(&mut world, 1, learn.clone());
    assert!(world.clans[&5000].skills.is_empty(), "refused from afar");

    world.objects.add_components(&3001, LastFolkNpc(NPC_OID));
    on_packet(&mut world, 1, learn);
    assert_eq!(
        world.clans[&5000].skills.get(&370),
        Some(&1),
        "learned in reach"
    );
}

/// The clan skills stop working when the reputation falls to 0 and come back with it.
#[test]
fn clan_skills_need_reputation() {
    let (mut world, ..) = test_world();
    world
        .data
        .skill_data
        .insert_for_test(passive_clan_test_skill(370));
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    install_clan(&mut world, 5000, &[3001]);
    let clan = world.clans.get_mut(&5000).unwrap();
    clan.level = 5;
    clan.skills.insert(370, 1);

    clans::on_enter_world(&mut world, 1, 3001);
    assert!(!has_clan_skill(&world, 3001, 370), "no reputation yet");

    clans::add_clan_reputation(&mut world, 5000, 10);
    assert!(has_clan_skill(&world, 3001, 370));
    assert_eq!(clans::clan_extras(&world, 5000).rank, 1);

    drain(&mut rx);
    clans::add_clan_reputation(&mut world, 5000, -10);
    assert!(!has_clan_skill(&world, 3001, 370));
    assert_eq!(clans::clan_extras(&world, 5000).rank, 0);
    assert!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE).contains(
            &server_packets::sm_ids::SINCE_THE_CLAN_REPUTATION_SCORE_HAS_DROPPED_TO_0_OR_LOWER_YOUR_CLAN_SKILL_S_WILL_BE_DE_ACTIVATED
        )
    );
}
