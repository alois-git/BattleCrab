//! The dispel family and cure poison.

use super::*;

/// Cure Poison (1012) cleanses a POISON debuff via `DispelBySlot`: it removes a
/// landed Poison (129) DoT whose `abnormalLevel` is at or below the cure's
/// dispel level, and leaves a higher-level poison alone. Before the fix
/// `DispelBySlot` fell through the effect registry and the cure was a silent
/// no-op (the poison kept ticking).
#[test]
fn cure_poison_dispels_matching_poison_debuff() {
    use model::components::skills::Buffs;
    use model::skill::Skill;
    use model::skill::effects::SkillEffect;
    use model::skill::target::{OperateType, TargetType};

    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 31;
    spawn_targeted_monster(&mut world, &mut a_rx, npc_oid, 50);

    // The test world builds skills by hand (no real XML) — mirror the dist
    // values: Poison 129 (abnormalType POISON, abnormalLevel 3 @ lvl 1 / 7 @
    // lvl 4, a DamOverTime debuff) and Cure Poison 1012 (DispelBySlot POISON,3).
    let poison = |level: i32, abnormal_level: i32| Skill {
        charge_consume: 0,
        damage_directly_to_hp: false,
        self_continuous: false,
        not_broadcastable: false,
        necessary_toggle: false,
        fly: None,
        basic_property: model::skill::BasicProperty::None,
        soulshot_power_boost: false,
        ignore_shield: false,
        conditions: Vec::new(),
        target_conditions: Vec::new(),
        passive_conditions: Vec::new(),
        without_action: false,
        is_suicide_attack: false,
        icon: String::from("icon.skill0000"),
        trait_type: model::skill::traits::TraitType::None,
        static_reuse: false,
        item_consume_id: 0,
        item_consume_count: 0,
        id: 129,
        level,
        name: "Poison".into(),
        operate_type: OperateType::Active,
        is_continuous: false,
        target_type: TargetType::EnemyOnly,
        magic_type: 1,
        magic_level: 20,
        effect_point: -204,
        cast_range: 600,
        effect_range: 1100,
        hit_time: 3000,
        next_action: Default::default(),
        abnormal_resists: Vec::new(),
        hit_cancel_time: 0.0,
        cool_time: 0,
        reuse_delay: 2000,
        reuse_delay_group: -1,
        mp_consume: 8,
        mp_initial_consume: 2,
        hp_consume: 0,
        abnormal_time: 30,
        abnormal_level,
        abnormal_instant: false,
        abnormal_type: "POISON".into(),
        activate_rate: -1,
        lvl_bonus_rate: 0,
        over_hit: false,
        abnormal_visuals: Vec::new(),
        toggle_group_id: 0,
        affect_scope: AffectScope::Single,
        affect_object: AffectObject::All,
        affect_range: 0,
        affect_limit: (0, 0),
        fan_range: [0; 4],
        attribute_type: None,
        sub_level: 0,
        attribute_value: 0,
        end_effects: Vec::new(),
        start_effects: Vec::new(),
        channeling_effects: Vec::new(),
        mp_per_channeling: 0,
        channeling_skill_id: 0,
        channeling_tick_ms: 0,
        channeling_start_ms: 0,
        can_be_dispelled: true,
        is_debuff: false,
        is_pvp_only: false,
        excluded_from_check: false,
        shared_with_summon: true,
        stay_after_death: false,
        removed_on_damage: false,
        self_effects: Vec::new(),
        pve_effects: Vec::new(),
        pvp_effects: Vec::new(),
        effects: vec![SkillEffect::DamOverTime {
            power: 24.0,
            ticks: 5,
            can_kill: false,
        }],
    };
    world.data.skill_data.insert_for_test(poison(1, 3));
    world.data.skill_data.insert_for_test(poison(4, 7));
    world.data.skill_data.insert_for_test(Skill {
        charge_consume: 0,
        damage_directly_to_hp: false,
        self_continuous: false,
        not_broadcastable: false,
        necessary_toggle: false,
        fly: None,
        basic_property: model::skill::BasicProperty::None,
        soulshot_power_boost: false,
        ignore_shield: false,
        conditions: Vec::new(),
        target_conditions: Vec::new(),
        passive_conditions: Vec::new(),
        without_action: false,
        is_suicide_attack: false,
        icon: String::from("icon.skill0000"),
        trait_type: model::skill::traits::TraitType::None,
        static_reuse: false,
        item_consume_id: 0,
        item_consume_count: 0,
        id: 1012,
        level: 1,
        name: "Cure Poison".into(),
        operate_type: OperateType::Active,
        is_continuous: false,
        target_type: TargetType::Target,
        magic_type: 1,
        magic_level: 7,
        effect_point: 121,
        cast_range: 600,
        effect_range: 1100,
        hit_time: 4000,
        next_action: Default::default(),
        abnormal_resists: Vec::new(),
        hit_cancel_time: 0.0,
        cool_time: 0,
        reuse_delay: 4000,
        reuse_delay_group: -1,
        mp_consume: 8,
        mp_initial_consume: 2,
        hp_consume: 0,
        abnormal_time: 0,
        abnormal_level: 0,
        abnormal_instant: false,
        abnormal_type: "NONE".into(),
        activate_rate: -1,
        lvl_bonus_rate: 0,
        over_hit: false,
        abnormal_visuals: Vec::new(),
        toggle_group_id: 0,
        affect_scope: AffectScope::Single,
        affect_object: AffectObject::All,
        affect_range: 0,
        affect_limit: (0, 0),
        fan_range: [0; 4],
        attribute_type: None,
        sub_level: 0,
        attribute_value: 0,
        end_effects: Vec::new(),
        start_effects: Vec::new(),
        channeling_effects: Vec::new(),
        mp_per_channeling: 0,
        channeling_skill_id: 0,
        channeling_tick_ms: 0,
        channeling_start_ms: 0,
        can_be_dispelled: true,
        is_debuff: false,
        is_pvp_only: false,
        excluded_from_check: false,
        shared_with_summon: true,
        stay_after_death: false,
        removed_on_damage: false,
        self_effects: Vec::new(),
        pve_effects: Vec::new(),
        pvp_effects: Vec::new(),
        effects: vec![SkillEffect::DispelBySlot {
            dispel: vec![("POISON".into(), 3)],
        }],
    });

    let poison1 = world.data.skill_data.get(129, 1).unwrap().clone();
    let poison4 = world.data.skill_data.get(129, 4).unwrap().clone();
    let cure = world.data.skill_data.get(1012, 1).unwrap().clone();

    // Land Poison lvl 1 (abnormalLevel 3) on the mob.
    effects::apply_skill_effects(&mut world, 3001, npc_oid, &poison1);
    assert_eq!(
        world
            .objects
            .get_component::<Buffs>(&npc_oid)
            .unwrap()
            .0
            .len(),
        1,
        "poison landed"
    );

    // Cure Poison lvl 1 dispels POISON up to level 3 → the debuff is removed.
    effects::apply_skill_effects(&mut world, 3001, npc_oid, &cure);
    assert!(
        world
            .objects
            .get_component::<Buffs>(&npc_oid)
            .unwrap()
            .0
            .is_empty(),
        "poison cured"
    );

    // A higher-level poison (lvl 4, abnormalLevel 7) is above Cure Poison lvl 1's
    // reach (POISON,3) and survives the cleanse.
    effects::apply_skill_effects(&mut world, 3001, npc_oid, &poison4);
    effects::apply_skill_effects(&mut world, 3001, npc_oid, &cure);
    assert_eq!(
        world
            .objects
            .get_component::<Buffs>(&npc_oid)
            .unwrap()
            .0
            .len(),
        1,
        "a poison above the cure's dispel level is not removed",
    );
}

/// G19 `DispelByCategory` (the "Cancel" family: Cancellation, Cleanse,
/// Purification Field, Touch of Death) — unlike `DispelBySlot`/
/// `DispelBySlotProbability` (a fixed abnormal-type list) this steals
/// *whatever* is up. Before this slice the effect name fell through
/// unregistered and every skill in the family cast but stripped nothing.
mod dispel_by_category {
    use super::*;
    use model::components::skills::Buffs;
    use model::skill::Skill;
    use model::skill::effects::{DispelSlot, SkillEffect, StatModifierEffect};
    use model::skill::target::{AffectObject, AffectScope, OperateType, TargetType};
    use model::stats::{Stat, StatModifierType};

    /// A minimal continuous skill — override `id`/`magic_type`/`effect_point`/
    /// `can_be_dispelled`/`is_debuff`/`effects` per case.
    fn base_skill(id: i32, name: &str) -> Skill {
        Skill {
            charge_consume: 0,
            damage_directly_to_hp: false,
            self_continuous: false,
            not_broadcastable: false,
            necessary_toggle: false,
            fly: None,
            basic_property: model::skill::BasicProperty::None,
            soulshot_power_boost: false,
            ignore_shield: false,
            conditions: Vec::new(),
            target_conditions: Vec::new(),
            passive_conditions: Vec::new(),
            without_action: false,
            is_suicide_attack: false,
            icon: String::from("icon.skill0000"),
            trait_type: model::skill::traits::TraitType::None,
            static_reuse: false,
            item_consume_id: 0,
            item_consume_count: 0,
            id,
            level: 1,
            name: name.into(),
            operate_type: OperateType::Active,
            is_continuous: true,
            target_type: TargetType::Target,
            magic_type: 1,
            magic_level: 20,
            effect_point: 100,
            cast_range: 600,
            effect_range: 900,
            hit_time: 1000,
            next_action: Default::default(),
            abnormal_resists: Vec::new(),
            hit_cancel_time: 0.0,
            cool_time: 0,
            reuse_delay: 0,
            reuse_delay_group: -1,
            mp_consume: 0,
            mp_initial_consume: 0,
            hp_consume: 0,
            abnormal_time: 120,
            abnormal_level: 1,
            abnormal_instant: false,
            abnormal_type: "NONE".into(),
            activate_rate: -1,
            lvl_bonus_rate: 0,
            over_hit: false,
            abnormal_visuals: Vec::new(),
            toggle_group_id: 0,
            affect_scope: AffectScope::Single,
            affect_object: AffectObject::All,
            affect_range: 0,
            affect_limit: (0, 0),
            fan_range: [0; 4],
            attribute_type: None,
            sub_level: 0,
            attribute_value: 0,
            end_effects: Vec::new(),
            start_effects: Vec::new(),
            channeling_effects: Vec::new(),
            mp_per_channeling: 0,
            channeling_skill_id: 0,
            channeling_tick_ms: 0,
            channeling_start_ms: 0,
            can_be_dispelled: true,
            is_debuff: false,
            is_pvp_only: false,
            excluded_from_check: false,
            shared_with_summon: true,
            stay_after_death: false,
            removed_on_damage: false,
            self_effects: Vec::new(),
            pve_effects: Vec::new(),
            pvp_effects: Vec::new(),
            effects: Vec::new(),
        }
    }

    fn stat_buff(stat: Stat, amount: f64) -> SkillEffect {
        SkillEffect::StatModifier(StatModifierEffect {
            stat,
            mode: StatModifierType::Diff,
            amount,
            armor_condition: 0,
            weapon_condition: 0,
            qualifier: None,
            two_handed: false,
            hp_percent: 0,
        })
    }

    /// `BUFF` slot: dances are tried before ordinary buffs (Java's
    /// `getDances()` walked before `getBuffs()`, both in reverse cast order),
    /// and `can_be_dispelled=false` is respected.
    #[test]
    fn buff_slot_prefers_dances_and_respects_cant_dispel() {
        let (mut world, _db_rx, _link_rx) = combat_test_world();
        let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
        let npc_oid = NPC_OID + 40;
        spawn_targeted_monster(&mut world, &mut a_rx, npc_oid, 50);

        let mut buff = base_skill(9001, "Regular Buff");
        buff.target_type = TargetType::Target;
        buff.effects = vec![stat_buff(Stat::MaxHp, 100.0)];

        let mut undispellable = base_skill(9002, "Undispellable Buff");
        undispellable.target_type = TargetType::Target;
        undispellable.can_be_dispelled = false;
        undispellable.effects = vec![stat_buff(Stat::MaxMp, 100.0)];

        let mut dance = base_skill(9003, "A Dance");
        dance.target_type = TargetType::Target;
        dance.magic_type = 3; // isMagic==3 -> Dance slot
        dance.effects = vec![stat_buff(Stat::MaxCp, 100.0)];

        let mut cancel = base_skill(1056, "Cancellation");
        cancel.target_type = TargetType::Target;
        cancel.magic_level = 40; // higher than the buffs' 20 so calcCancelSuccess isn't needed at rate=100
        cancel.effects = vec![SkillEffect::DispelByCategory {
            slot: DispelSlot::Buff,
            rate: 100,
            max: 1,
        }];

        for s in [&buff, &undispellable, &dance] {
            world.data.skill_data.insert_for_test(s.clone());
            effects::apply_continuous_effects(&mut world, 3001, npc_oid, s, None);
        }
        assert_eq!(
            world
                .objects
                .get_component::<Buffs>(&npc_oid)
                .unwrap()
                .0
                .len(),
            3,
            "all three landed"
        );

        // CT_0 `calcCancelSuccess` clamps even a rate-100 cancel to the
        // skill's maxChance (the config's 25), so force the rolls: the
        // cast's magic-crit throwaway, then the first candidate's roll.
        world.force_rolls([999, 0]);
        effects::apply_skill_effects(&mut world, 3001, npc_oid, &cancel);

        let remaining = all_buff_ids(&world, npc_oid);
        assert_eq!(
            remaining,
            vec![9001, 9002],
            "the dance (9003) is stolen first, max=1 stops there"
        );
    }

    /// `DEBUFF` slot (Cleanse/Purification Field, rate 100): strips debuffs
    /// only, leaving positive buffs on the same target untouched.
    #[test]
    fn debuff_slot_strips_only_debuffs() {
        let (mut world, _db_rx, _link_rx) = combat_test_world();
        let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
        let npc_oid = NPC_OID + 41;
        spawn_targeted_monster(&mut world, &mut a_rx, npc_oid, 50);

        let mut buff = base_skill(9001, "Regular Buff");
        buff.target_type = TargetType::Target;
        buff.effects = vec![stat_buff(Stat::MaxHp, 100.0)];

        let mut debuff = base_skill(9010, "A Debuff");
        debuff.target_type = TargetType::Target;
        debuff.effect_point = -50;
        debuff.is_debuff = true;
        debuff.effects = vec![stat_buff(Stat::PhysicalDefence, -20.0)];

        let mut cleanse = base_skill(1409, "Cleanse");
        cleanse.target_type = TargetType::Target;
        cleanse.effects = vec![SkillEffect::DispelByCategory {
            slot: DispelSlot::Debuff,
            rate: 100,
            max: 10,
        }];

        world.data.skill_data.insert_for_test(buff.clone());
        world.data.skill_data.insert_for_test(debuff.clone());
        effects::apply_continuous_effects(&mut world, 3001, npc_oid, &buff, None);
        effects::apply_continuous_effects(&mut world, 3001, npc_oid, &debuff, None);
        assert_eq!(
            world
                .objects
                .get_component::<Buffs>(&npc_oid)
                .unwrap()
                .0
                .len(),
            2,
            "both landed"
        );

        effects::apply_skill_effects(&mut world, 3001, npc_oid, &cleanse);

        let remaining = all_buff_ids(&world, npc_oid);
        assert_eq!(
            remaining,
            vec![9001],
            "the debuff is stripped, the buff stays"
        );
    }
}
