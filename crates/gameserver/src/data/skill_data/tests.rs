use super::ParsedSkills;
use super::SkillData;
use super::parse_str;
use crate::data::dist;
use crate::model::skill;

use crate::model::stats::Stat;
use crate::model::stats::StatModifierType;
use std::collections::BTreeSet;
use std::collections::HashMap;

/// `Skill.getName()` — `<skill name="…">` is parsed and kept per id, for
/// the messages that quote a skill back to the player. The name lives on
/// the `<skill>` element, so it must answer for every level of the skill,
/// not just level 1.
#[test]
fn skill_names_load_from_the_dist() {
    let sd = dist::skills();
    assert_eq!(sd.name(1177), Some("Wind Strike"));
    assert_eq!(sd.name(1), Some("Triple Slash"));
    // A level above 1 resolves through the same per-id entry (Wind Strike
    // is `toLevel="5"`).
    assert!(sd.get(1177, 5).is_some(), "sanity: Wind Strike 5 parses");
    assert!(sd.get(1177, 6).is_none(), "sanity: and 6 does not");
    assert_eq!(sd.name(1177), Some("Wind Strike"));

    // **CT_0 ships 12 skills declaring `name=""`** (`stats/skills/*.xml`). They are stored as
    // "no name" rather than as an empty string, so a caller can choose its
    // own fallback instead of printing Java's literal "…casting ." Pinned
    // as a census: if this moves, the datapack changed, not the parser.
    let mut nameless: Vec<i32> = sd
        .skills
        .keys()
        .map(|(id, _)| *id)
        .filter(|id| sd.name(*id).is_none())
        .collect();
    nameless.sort_unstable();
    nameless.dedup();
    assert_eq!(
        nameless,
        vec![
            392, 393, 394, 397, 398, 399, 1377, 1378, 1379, 2062, 4217, 4235
        ],
        "the dist's blank-named skills"
    );
}

/// Skill-enchant sub-levels against the real dist. CT_0 Interlude numbers
/// the two enchant routes `101–130` and `141–170` (Classic used `1001+`,
/// `2001+`, …). Sonic Storm 7 at level 28 (`00000-00099.xml`): route 1
/// declares an enchanted `EnergyDamage` whose power climbs in bands
/// (`{457 + subIndex·4}` on 101–103, `{470 + subIndex·4}` on 104–112, …,
/// `581` at 130, `subIndex` counting from each band's own start — CT_0
/// `SkillData.parseValues`); route 2 only re-prices `mpConsume`.
#[test]
fn skill_enchant_sublevels_resolve() {
    let sd = dist::skills();

    assert_eq!(
        sd.enchant_routes(7, 28),
        &[(101, 130), (141, 170)],
        "Sonic Storm 28's two routes, not one merged 101–170 span"
    );
    assert!(
        sd.enchant_routes(7, 27).is_empty(),
        "the routes open at level 28"
    );
    assert!(
        sd.enchant_routes(1177, 1).is_empty(),
        "Wind Strike is not enchantable"
    );

    let energy_powers = |s: &skill::Skill| -> Vec<f64> {
        s.effects
            .iter()
            .filter_map(|e| match e {
                skill::effects::SkillEffect::EnergyAttack {
                    power,
                    critical_chance,
                    ..
                } => {
                    assert_eq!(*critical_chance, 20.0);
                    Some(*power)
                }
                _ => None,
            })
            .collect()
    };
    let base = sd.get(7, 28).expect("Sonic Storm 28");
    assert_eq!(base.sub_level, 0);
    assert_eq!(energy_powers(base), vec![457.0]);
    assert_eq!(base.magic_level, 74);

    // `EnergyDamage` is not one of the effects CT_0 lets an enchanted row
    // *replace* (`hasMatchingEnchantedEffectOverride`: Summon, SummonCubic,
    // StatModify only), so the generic row stays alongside the enchanted one
    // — Java builds both.
    for (sub, power, magic_level) in [
        (101, 461.0, 76),
        (103, 469.0, 76),
        (104, 474.0, 77),
        (130, 581.0, 85),
    ] {
        let e = sd.get_enchanted(7, 28, sub).expect("route 1");
        assert_eq!(e.sub_level, sub);
        assert_eq!(energy_powers(e), vec![457.0, power], "+{sub}");
        assert_eq!(e.magic_level, magic_level, "+{sub} magic level");
    }
    let r2 = sd.get_enchanted(7, 28, 141).expect("route 2");
    assert_eq!(
        energy_powers(r2),
        vec![457.0],
        "route 2 keeps the base power"
    );
    assert!(sd.get_enchanted(7, 28, 131).is_none(), "no +31");

    // A skill-FIELD route and the StatModify replacement: Ultimate Defense
    // 110 level 2 (`00100-00199.xml`). Route 1 extends `abnormalTime`
    // (30 → {29 + subIndex} … {48 + subIndex}: 30 at +1, 52 at +30) and
    // re-declares the pDef/mDef/cancelVuln `StatModify`s with their final
    // values — which **replace** the generic rows of the same stat instead
    // of stacking on them (CT_0 `SkillData.isMatchingEnchantedEffectReplacement`).
    assert_eq!(sd.enchant_routes(110, 2), &[(101, 130), (141, 170)]);
    let ud = sd.get(110, 2).expect("Ultimate Defense 2");
    assert_eq!(ud.abnormal_time, 30);
    let p_def = |s: &skill::Skill| -> Vec<f64> {
        s.stat_modifier_effects()
            .iter()
            .filter(|m| m.stat == Stat::PhysicalDefence)
            .map(|m| m.amount)
            .collect()
    };
    assert_eq!(p_def(ud), vec![3600.0]);
    for (sub, atime, def) in [
        (101, 30, 3636.0),
        (130, 52, 4680.0),
        (141, 30, 3636.0),
        (170, 30, 4680.0),
    ] {
        let e = sd
            .get_enchanted(110, 2, sub)
            .expect("Ultimate Defense enchant");
        assert_eq!(e.abnormal_time, atime, "+{sub} duration");
        assert_eq!(
            p_def(e),
            vec![def],
            "+{sub}: one pDef row, the enchanted one"
        );
        assert_eq!(
            e.stat_modifier_effects()
                .iter()
                .filter(|m| m.stat == Stat::ResistDispelBuff)
                .count(),
            1,
            "the generic cancelVuln is replaced, not doubled"
        );
    }
    // The skill-enchant cost table is CT_0's `EnchantSkillTreeData.xml` +
    // `EnchantSkillGroups.xml`, pinned by `enchant_skill_tree_data`'s test.
}

/// Regression guard: the real dist XMLs are `<list>`-rooted, which the
/// original parser mis-indexed (it tracked the root on the tag stack and
/// loaded 0 skills). Every value below is read off CT_0's
/// `stats/skills/*.xml` and pins how the parser represents it.
#[test]
fn loads_real_dist_files() {
    use crate::model::skill::effect_flag;
    use skill::effects::SkillEffect as E;
    let sd = dist::skills();
    // CT_0 ships 2694 `<skill>` elements in `stats/skills/*.xml` whose
    // `toLevel`s sum to 15311, plus 6 single-level skills in
    // `stats/skills/custom/` (`CustomSkillsLoad = True`, CT_0 `SkillData.load`).
    assert_eq!(sd.skills.len(), 15_311 + 6, "every CT_0 skill level");

    // Wind Strike 1177 — the canonical probe. CT_0 writes `TARGET`.
    let ws = sd.get(1177, 1).expect("Wind Strike lvl 1");
    assert_eq!(ws.target_type, skill::target::TargetType::Target);
    assert_eq!(ws.cast_range, 600);
    assert!(matches!(ws.effects.as_slice(), [E::MagicalAttack { power }] if *power == 12.0));
    assert_eq!(
        ws.reuse_delay_group, -1,
        "no <reuseDelayGroup> must stay -1, never 0"
    );
    assert_eq!(ws.reuse_key(), 1177);

    // CT_0's `MagicalDamage` / `PhysicalDamage` read the skill-level
    // `<power>` (build/ct0.rs): Prominence 1230 lvl 28 is a plain 108-power
    // nuke; Power Strike 3 lvl 1 is 25 power with a critical chance of 15 %.
    assert!(matches!(
        sd.get(1230, 28).expect("Prominence lvl 28").effects.as_slice(),
        [E::MagicalAttack { power }] if *power == 108.0
    ));
    assert!(matches!(
        sd.get(3, 1).expect("Power Strike lvl 1").effects.as_slice(),
        [E::PhysicalAttack { power, p_atk_mod, p_def_mod, critical_chance, .. }]
            if *power == 25.0 && *p_atk_mod == 1.0 && *p_def_mod == 1.0 && *critical_chance == 15.0
    ));

    // Slow 1160: a single-target bad skill — a -30 % speed debuff on all
    // four move stats — and the landing-rate inputs (`activateRate` 80,
    // `lvlBonusRate` 2).
    let slow = sd.get(1160, 1).expect("Slow lvl 1");
    assert!(slow.affect_scope == skill::target::AffectScope::Single && slow.is_bad());
    assert_eq!((slow.activate_rate, slow.lvl_bonus_rate), (80, 2));
    assert_eq!(slow.stat_modifier_effects().len(), 4);
    assert!(
        slow.stat_modifier_effects()
            .iter()
            .all(|m| m.mode == StatModifierType::Per && m.amount == -30.0)
    );
    let sonic_storm = sd.get(7, 1).expect("Sonic Storm lvl 1");
    assert!(sonic_storm.affect_scope != skill::target::AffectScope::Single);

    // Tempest 1176 — the reference AoE nuke: RANGE scope, NOT_FRIEND, a
    // 200-unit sweep and a 5-12 target cap.
    let tempest = sd.get(1176, 1).expect("Tempest lvl 1");
    assert_eq!(tempest.affect_scope, skill::target::AffectScope::Range);
    assert_eq!(
        tempest.affect_object,
        skill::target::AffectObject::NotFriend
    );
    assert_eq!(tempest.affect_range, 200);
    assert_eq!(tempest.affect_limit, (5, 12));
    // `getAffectLimit()` is `min + Rnd.get(max)`, so "5-12" yields 5..=16.
    assert_eq!(tempest.affect_limit(|_| 0), 5);
    assert_eq!(tempest.affect_limit(|bound| bound - 1), 16);
    assert_eq!(sonic_storm.affect_range, 150);
    assert_eq!(sonic_storm.affect_limit, (5, 12));

    // Geometric scopes. Sonic Buster 9 is the reference FAN (radius 200,
    // 180°); Frintezza's Daemon Charge 5015 carries `0;0;400;380`. A skill
    // with no `<fanRange>` parses to all zeroes.
    let sonic_buster = sd.get(9, 1).expect("Sonic Buster lvl 1");
    assert_eq!(sonic_buster.affect_scope, skill::target::AffectScope::Fan);
    assert_eq!(sonic_buster.fan_range, [0, 0, 200, 180]);
    assert_eq!(
        sd.get(5015, 1).expect("Daemon Charge 1").fan_range,
        [0, 0, 400, 380]
    );
    assert_eq!(
        sd.get(5015, 3).expect("Daemon Charge 3").fan_range,
        [0, 0, 400, 380]
    );
    assert_eq!(tempest.fan_range, [0; 4]);

    // Over-hit: CT_0 `Skill` reads `<overHit>` as a **skill** field (64
    // skills); Classic put it on the damage effect.
    assert_eq!(
        sd.skills
            .values()
            .filter(|s| s.level == 1 && s.over_hit)
            .count(),
        64,
        "every CT_0 `<overHit>true` skill"
    );
    assert!(
        sd.get(1, 1).expect("Triple Slash").over_hit,
        "Triple Slash over-hits"
    );
    assert!(sd.get(48, 1).expect("Thunder Storm").over_hit);
    assert!(!sd.get(7, 1).expect("Sonic Storm").over_hit);
    assert!(!sd.get(1068, 1).expect("Might").over_hit, "a buff does not");

    // Polearm Mastery 216 raises ATTACK_COUNT_MAX to 5, gated on a polearm.
    let mastery = sd.get(216, 1).expect("Polearm Mastery lvl 1");
    assert!(
        mastery
            .stat_modifier_effects()
            .iter()
            .any(|m| m.stat == Stat::AttackCountMax && m.amount == 5.0),
        "got {:?}",
        mastery.effects
    );

    // Abnormal visuals: Shield Stun 92 STUN(7), Bleed 96 DOT_BLEEDING(1),
    // Horror 65 TURN_FLEE(32), Ultimate Defense 110 ULTIMATE_DEFENCE(28);
    // Might 1068 draws nothing.
    assert_eq!(
        sd.get(92, 1).expect("Shield Stun").abnormal_visuals,
        vec![7]
    );
    assert_eq!(sd.get(96, 1).expect("Bleed").abnormal_visuals, vec![1]);
    assert_eq!(sd.get(65, 1).expect("Horror").abnormal_visuals, vec![32]);
    assert_eq!(
        sd.get(110, 1).expect("Ultimate Defense").abnormal_visuals,
        vec![28]
    );
    assert!(sd.get(1068, 1).expect("Might").abnormal_visuals.is_empty());
    assert_eq!(
        crate::model::skill::abnormal::abnormal_visual_index("NOT_A_REAL_AVE"),
        None
    );
    assert_eq!(
        crate::model::skill::abnormal::abnormal_visual_index("STUN"),
        Some(7)
    );

    // The CC family: Seal of Silence 1246 silences (magic only); Shield
    // Slam 353 is the physical twin; Mystic Immunity 1411 blocks incoming
    // debuffs; Horror 65 makes the target flee; Trick 11 cancels the target.
    assert_eq!(
        sd.get(1246, 1).expect("Seal of Silence").effect_flags(),
        effect_flag::MUTED
    );
    assert_eq!(
        sd.get(353, 1).expect("Shield Slam").effect_flags() & effect_flag::PHYSICAL_MUTED,
        effect_flag::PHYSICAL_MUTED
    );
    assert_eq!(
        sd.get(1411, 1).expect("Mystic Immunity").effect_flags() & effect_flag::DEBUFF_BLOCK,
        effect_flag::DEBUFF_BLOCK
    );
    // CT_0 Horror is a `Fear` effect, whose `getEffectFlags` is `FEAR`.
    assert_eq!(
        sd.get(65, 1).expect("Horror").effect_flags(),
        effect_flag::FEAR
    );
    assert!(
        sd.get(11, 1)
            .expect("Trick")
            .effects
            .iter()
            .any(|e| matches!(e, E::TargetCancel { .. }))
    );
    assert_eq!(
        sd.get(1246, 1).unwrap().effect_flags() & effect_flag::PHYSICAL_MUTED,
        0
    );

    // Noblesse Blessing 1323 — its only effect is the flag the death path reads.
    let bless = sd.get(1323, 1).expect("Noblesse Blessing");
    assert!(matches!(bless.effects.as_slice(), [E::NoblesseBless]));
    assert_eq!(bless.effect_flags(), effect_flag::NOBLESS_BLESSING);
    assert!(
        !bless.stay_after_death,
        "the blessing itself is what death consumes"
    );
    // `<stayAfterDeath>true` — only the Grade (4267) and Weight (4270)
    // Penalty skills on CT_0. Might 1068 is untagged.
    assert!(sd.get(4267, 1).expect("Grade Penalty").stay_after_death);
    assert!(sd.get(4270, 1).expect("Weight Penalty").stay_after_death);
    assert!(!sd.get(1068, 1).expect("Might").stay_after_death);

    // `<abnormalInstant>` marks the six buff herbs.
    for herb in 2280..=2285 {
        assert!(sd.get(herb, 1).expect("herb").abnormal_instant, "{herb}");
    }
    assert!(!sd.get(1204, 2).expect("Wind Walk").abnormal_instant);

    // Toggles: Fist Fury 222 burns HP per tick as a `DamOverTime` (power 13,
    // 2 ticks) next to its +25 % atk. speed; Silent Move 221 slows all four
    // move stats by 40 %.
    let fist_fury = sd.get(222, 1).expect("Fist Fury lvl 1");
    assert_eq!(fist_fury.operate_type, skill::target::OperateType::Toggle);
    assert!(
        fist_fury.effects.iter().any(
            |e| matches!(e, E::DamOverTime { power, ticks, .. } if *power == 13.0 && *ticks == 2)
        ),
        "got {:?}",
        fist_fury.effects
    );
    let silent_move = sd.get(221, 1).expect("Silent Move lvl 1");
    assert_eq!(silent_move.operate_type, skill::target::OperateType::Toggle);
    assert!(matches!(silent_move.effects.first(), Some(E::SilentMove)));

    // Braveheart 440 grants a flat +1000 CP (CT_0 `CpHeal`).
    assert!(matches!(
        sd.get(440, 1).expect("Braveheart").effects.as_slice(),
        [E::Cp { amount, percent: false }] if *amount == 1000.0
    ));
    // Touch of Death 342 cuts max CP by 90 % and raises debuff chance by 30;
    // Touch of Life 341 is the mirror (-30 debuff chance, +30 % healing).
    let touch_of_death = sd.get(342, 1).expect("Touch of Death lvl 1");
    let tod = touch_of_death.stat_modifier_effects();
    assert!(
        tod.iter()
            .any(|m| m.stat == Stat::MaxCp && m.mode == StatModifierType::Per && m.amount == -90.0)
    );
    assert!(
        tod.iter()
            .any(|m| m.stat == Stat::ResistAbnormalDebuff && m.amount == 30.0)
    );
    let tol = sd
        .get(341, 1)
        .expect("Touch of Life")
        .stat_modifier_effects();
    assert!(
        tol.iter()
            .any(|m| m.stat == Stat::HealEffect && m.amount == 30.0)
    );
    let resist = tol
        .iter()
        .find(|m| m.stat == Stat::ResistAbnormalDebuff)
        .expect("debuffVuln");
    assert_eq!(
        (resist.mode, resist.amount),
        (StatModifierType::Diff, -30.0),
        "CT_0 `calcEffectSuccess` reads debuffVuln as a percent: `1 + vuln / 100`"
    );
    // Ultimate Defense 110 resists *dispel* (`cancelVuln` -60).
    assert!(
        sd.get(110, 1)
            .expect("Ultimate Defense")
            .stat_modifier_effects()
            .iter()
            .any(|m| m.stat == Stat::ResistDispelBuff && m.amount == -60.0)
    );

    // Prophecy of Water 1355: CT_0 keeps the Prophecies exclusive through a
    // shared `MULTI_BUFF` abnormal type, not a `BlockAbnormalSlot` list.
    let prophecy = sd.get(1355, 1).expect("Prophecy of Water lvl 1");
    assert_eq!(prophecy.abnormal_type, "MULTI_BUFF");
    assert!(prophecy.blocked_abnormals().is_empty());

    // Warrior Bane 1350 / Mass Warrior Bane 1344 — probabilistic dispel.
    match sd.get(1350, 1).expect("Warrior Bane").effects.as_slice() {
        [E::DispelBySlotProbability { dispel, rate }] => {
            assert_eq!(*rate, 80, "single-target Bane is 80%");
            assert!(dispel.contains(&"SPEED_UP".to_string()), "got {dispel:?}");
        }
        other => panic!("expected DispelBySlotProbability, got {other:?}"),
    }
    assert!(matches!(
        sd.get(1344, 1)
            .expect("Mass Warrior Bane")
            .effects
            .as_slice(),
        [E::DispelBySlotProbability { rate: 40, .. }]
    ));

    // Shield Stun 92 / Arrest 402 — the crowd-control pair.
    let shield_stun = sd.get(92, 1).expect("Shield Stun lvl 1");
    assert_eq!(shield_stun.effect_flags(), effect_flag::BLOCK_ACTIONS);
    assert_eq!(shield_stun.abnormal_type, "STUN");
    assert!(shield_stun.stat_modifier_effects().is_empty());
    let arrest = sd.get(402, 1).expect("Arrest lvl 1");
    assert_eq!(arrest.effect_flags(), effect_flag::ROOTED);
    assert_eq!(arrest.abnormal_type, "ROOT_PHYSICALLY");
    assert_eq!(arrest.effect_flags() & effect_flag::BLOCK_ACTIONS, 0);
    assert_eq!(sd.get(1068, 1).expect("Might").effect_flags(), 0);

    // Thunder Storm 48 casts from SELF with a POINT_BLANK sweep and stuns.
    let thunder_storm = sd.get(48, 1).expect("Thunder Storm lvl 1");
    assert_eq!(
        thunder_storm.affect_scope,
        skill::target::AffectScope::PointBlank
    );
    assert_eq!(thunder_storm.target_type, skill::target::TargetType::Self_);
    assert_eq!(
        thunder_storm.affect_object,
        skill::target::AffectObject::NotFriend
    );
    assert_eq!(thunder_storm.affect_range, 150);
    assert_eq!(thunder_storm.effect_flags(), effect_flag::BLOCK_ACTIONS);
    // No `<activateRate>` → -1 (always lands); no `<affectLimit>` → uncapped.
    let might = sd.get(1068, 1).expect("Might lvl 1");
    assert_eq!(might.activate_rate, -1);
    assert_eq!(might.affect_limit(|_| 0), 0);

    // Heal 1011 lvl 3: CT_0 writes the `power` param (67).
    assert!(matches!(
        sd.get(1011, 3).expect("Heal lvl 3").effects.as_slice(),
        [E::Heal { power }] if *power == 67.0
    ));

    // The `/unstuck` escape skills: 5-minute 2099 and 1-second 2100.
    let escape = sd.get(2099, 1).expect("Escape: 5 minutes");
    assert_eq!(escape.magic_type, 2, "static skill");
    assert_eq!(escape.hit_time, 300_000);
    assert_eq!(escape.target_type, skill::target::TargetType::Self_);
    assert!(matches!(
        escape.effects.as_slice(),
        [E::Escape {
            dest: skill::effects::EscapeDest::Town
        }]
    ));
    assert!(matches!(
        sd.get(2100, 1)
            .expect("Escape: 1 second")
            .effects
            .as_slice(),
        [E::Escape {
            dest: skill::effects::EscapeDest::Town
        }]
    ));

    // Item casts: Scroll of Escape 2013 casts 20 s and names its reagent;
    // Scroll of Might 2057 is the 4 s buff-scroll shape; a potion carries
    // no reagent.
    let soe = sd.get(2013, 1).expect("Scroll of Escape lvl 1");
    assert_eq!(soe.hit_time, 20_000);
    assert!(!soe.without_action, "no <withoutAction> -> cast branch");
    assert_eq!((soe.item_consume_id, soe.item_consume_count), (736, 1));
    let scroll_might = sd.get(2057, 1).expect("Scroll of Might lvl 1");
    assert_eq!(scroll_might.hit_time, 4000);
    assert_eq!(scroll_might.item_consume_id, 3933);
    assert_eq!(
        sd.get(2031, 1)
            .expect("Lesser Healing Potion")
            .item_consume_id,
        0
    );

    // Blessing of Protection 5182 (Newbie Helper): the PK_PROTECT marker.
    let blessing = sd.get(5182, 1).expect("Blessing of Protection lvl 1");
    assert!(matches!(
        blessing.effects.as_slice(),
        [E::ProtectionBlessing]
    ));
    assert_eq!(blessing.abnormal_time, 7200);

    // The Newbie Helper buffs: Wind Walk 4322 pumps all four move speeds;
    // Shield 4323 and Empower 4331 carry a stat.
    assert_eq!(
        sd.get(4322, 1)
            .expect("Wind Walk for Beginners")
            .stat_modifier_effects()
            .len(),
        4
    );
    assert!(
        !sd.get(4323, 1)
            .expect("Shield for Beginners")
            .stat_modifier_effects()
            .is_empty()
    );
    assert!(
        !sd.get(4331, 1)
            .expect("Empower for Beginners")
            .stat_modifier_effects()
            .is_empty()
    );

    // `Restoration`: Compressed Package of Soulshots: No Grade 2078 hands
    // out 300 No-Grade Soulshots (1835).
    assert!(matches!(
        sd.get(2078, 1).expect("2078").effects.as_slice(),
        [E::GiveItem {
            item_id: 1835,
            item_count: 300,
            item_enchant_level: 0
        }]
    ));

    // Quiver of Arrow: Grade A 323 — a `RestorationRandom` skill.
    match sd
        .get(323, 1)
        .expect("Quiver of Arrow lvl 1")
        .effects
        .as_slice()
    {
        [E::GiveItemRandom { groups }] => {
            assert_eq!(groups.len(), 3);
            assert_eq!(groups[0].chance, 30.0);
            assert_eq!(
                groups[0].items,
                vec![skill::effects::RestorationItem {
                    item_id: 1344,
                    count: 700,
                    min_enchant: 0,
                    max_enchant: 0
                }]
            );
            assert_eq!((groups[1].chance, groups[1].items[0].count), (50.0, 1400));
            assert_eq!((groups[2].chance, groups[2].items[0].count), (20.0, 2800));
        }
        other => panic!("expected one GiveItemRandom effect, got {other:?}"),
    }

    // Curse: Poison 1168 lvl 1: `DamOverTime` power 8, 5 ticks, for 30 s.
    let curse_poison = sd.get(1168, 1).expect("Curse: Poison lvl 1");
    assert!(matches!(
        curse_poison.effects.as_slice(),
        [E::DamOverTime { power, ticks, can_kill: false }] if *power == 8.0 && *ticks == 5
    ));
    assert_eq!(curse_poison.abnormal_time, 30);

    // Cure Poison 1012: per-level `(POISON, 3/7/9)`.
    for (lvl, want) in [(1, 3), (2, 7), (3, 9)] {
        let cure = sd
            .get(1012, lvl)
            .unwrap_or_else(|| panic!("Cure Poison lvl {lvl}"));
        assert!(
            matches!(cure.effects.as_slice(), [E::DispelBySlot { dispel }] if dispel.as_slice() == [("POISON".to_string(), want)]),
            "Cure Poison lvl {lvl}: {:?}",
            cure.effects,
        );
    }

    // Spoil 254: CT_0 targets `TARGET`, `magicLevel` 10.
    let spoil = sd.get(254, 1).expect("Spoil lvl 1");
    assert_eq!(spoil.target_type, skill::target::TargetType::Target);
    assert_eq!(spoil.magic_level, 10);
    assert!(spoil.is_bad(), "Spoil has negative effectPoint");
    assert!(matches!(spoil.effects.as_slice(), [E::Spoil]));

    // Sweeper 42: an `NPC_BODY` skill, `Sweeper` then `ConsumeBody`.
    let sweeper = sd.get(42, 1).expect("Sweeper lvl 1");
    assert_eq!(sweeper.target_type, skill::target::TargetType::NpcBody);
    assert!(matches!(
        sweeper.effects.as_slice(),
        [E::Sweeper, E::ConsumeBody]
    ));

    // Common Craft 1322 / Dwarven Craft 1321 open their recipe books.
    let common_craft = sd.get(1322, 1).expect("Common Craft lvl 1");
    assert_eq!(common_craft.target_type, skill::target::TargetType::Self_);
    assert!(matches!(
        common_craft.effects.as_slice(),
        [E::OpenRecipeBook { dwarven: false }]
    ));
    assert!(matches!(
        sd.get(1321, 1)
            .expect("Dwarven Craft lvl 1")
            .effects
            .as_slice(),
        [E::OpenRecipeBook { dwarven: true }]
    ));

    // Bless Shield 1243 (`rShld` PER +30) and Death Whisper 1242
    // (`critDmg` PER +30 → CRITICAL_DAMAGE, not the DIFF sibling).
    assert!(matches!(
        sd.get(1243, 1).expect("Bless Shield").effects.as_slice(),
        [E::StatModifier(m)] if m.stat == Stat::ShieldDefenceRate && m.mode == StatModifierType::Per && m.amount == 30.0
    ));
    assert!(matches!(
        sd.get(1242, 1).expect("Death Whisper").effects.as_slice(),
        [E::StatModifier(m)] if m.stat == Stat::CriticalDamage && m.mode == StatModifierType::Per && m.amount == 30.0
    ));

    // Mental Shield 1035 and Resist Shock 1259 carry a `DefenceTrait`;
    // Vampiric Rage 1268 is CT_0's `StatModify absorbDam` 6.
    let mental_shield = sd.get(1035, 1).expect("Mental Shield lvl 1");
    assert!(matches!(
        mental_shield.effects.as_slice(),
        [E::DefenceTrait { .. }]
    ));
    assert_eq!(mental_shield.abnormal_time, 1200);
    assert!(matches!(
        sd.get(1259, 1).expect("Resist Shock").effects.as_slice(),
        [E::DefenceTrait { .. }]
    ));
    assert!(matches!(
        sd.get(1268, 1).expect("Vampiric Rage").effects.as_slice(),
        [E::StatModifier(m)] if m.stat == Stat::AbsorbDamagePercent && m.amount == 6.0
    ));
}

/// A trimmed Wind Strike (1177): per-level `targetType` and
/// `MagicalAttack` power, scalar `isMagic`/`castRange`, per-level
/// `effectPoint` — the exact shapes in `01100-01199.xml`.
#[test]
fn parses_wind_strike_shaped_skill() {
    let xml = r#"
    <list>
        <skill id="1177" toLevel="2" name="Wind Strike">
            <castRange>600</castRange>
            <effectPoint>
                <value level="1">-92</value>
                <value level="2">-106</value>
            </effectPoint>
            <effectRange>1100</effectRange>
            <hitTime>4000</hitTime>
            <isMagic>1</isMagic>
            <mpConsume>
                <value level="1">7</value>
                <value level="2">7</value>
            </mpConsume>
            <mpInitialConsume>
                <value level="1">2</value>
                <value level="2">2</value>
            </mpInitialConsume>
            <operateType>A1</operateType>
            <reuseDelay>1200</reuseDelay>
            <targetType>
                <value level="1">ENEMY_ONLY</value>
                <value level="2">ENEMY</value>
            </targetType>
            <effects>
                <effect name="MagicalAttack">
                    <power>
                        <value level="1">12</value>
                        <value level="2">13</value>
                    </power>
                </effect>
            </effects>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);

    let l1 = out.skills.get(&(1177, 1)).expect("level 1 parsed");
    assert_eq!(l1.target_type, skill::target::TargetType::EnemyOnly);
    assert_eq!(l1.magic_type, 1);
    assert_eq!(l1.effect_point, -92);
    assert!(l1.is_bad());
    assert_eq!(l1.cast_range, 600);
    assert_eq!(l1.effect_range, 1100);
    assert_eq!(l1.hit_time, 4000);
    assert_eq!(l1.reuse_delay, 1200);
    assert_eq!(l1.mp_consume, 7);
    assert_eq!(l1.mp_initial_consume, 2);
    assert!(
        matches!(l1.effects.as_slice(), [skill::effects::SkillEffect::MagicalAttack { power }] if *power == 12.0)
    );

    let l2 = out.skills.get(&(1177, 2)).expect("level 2 parsed");
    assert_eq!(l2.target_type, skill::target::TargetType::Enemy);
    assert!(
        matches!(l2.effects.as_slice(), [skill::effects::SkillEffect::MagicalAttack { power }] if *power == 13.0)
    );
}

/// A Heal-shaped effect parses to `SkillEffect::Heal`; a stat-modifier
/// effect still lands in `StatModifier` with `<amount>`; an unregistered
/// effect name is dropped without dropping the skill.
#[test]
fn parses_heal_stat_and_unknown_effects() {
    let xml = r#"
    <list>
        <skill id="1015" toLevel="1" name="Battle Heal">
            <operateType>A1</operateType>
            <targetType>TARGET</targetType>
            <effects>
                <effect name="Heal">
                    <power>83</power>
                </effect>
                <effect name="PAtk">
                    <amount>10</amount>
                    <mode>PER</mode>
                </effect>
                <effect name="SomeUnportedEffect">
                    <power>5</power>
                </effect>
            </effects>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);

    let s = out.skills.get(&(1015, 1)).expect("skill parsed");
    assert_eq!(s.target_type, skill::target::TargetType::Target);
    assert_eq!(s.effects.len(), 2, "unknown effect dropped");
    assert!(matches!(s.effects[0], skill::effects::SkillEffect::Heal { power } if power == 83.0));
    assert!(matches!(
        s.effects[1],
        skill::effects::SkillEffect::StatModifier(skill::effects::StatModifierEffect { stat: Stat::PhysicalAttack, mode: StatModifierType::Per, amount, .. }) if amount == 10.0
    ));
}

/// Concentration-shaped skill: a lone `ReduceCancel` effect must parse to a
/// `StatModifier(ATTACK_CANCEL)`. Before it was registered, the effect fell
/// through, the effect list was empty, and `apply_skill_effects` dropped the
/// whole buff — so Concentration never landed from the community board.
#[test]
fn reduce_cancel_parses_to_attack_cancel_stat() {
    let xml = r#"
    <list>
        <skill id="1078" toLevel="1" name="Concentration">
            <operateType>A2</operateType>
            <abnormalType>CANCEL_PROB_DOWN</abnormalType>
            <abnormalTime>1200</abnormalTime>
            <targetType>TARGET</targetType>
            <effects>
                <effect name="ReduceCancel">
                    <amount>-18</amount>
                </effect>
            </effects>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);

    let s = out.skills.get(&(1078, 1)).expect("skill parsed");
    assert_eq!(s.effects.len(), 1, "the ReduceCancel effect is not dropped");
    assert!(matches!(
        s.effects[0],
        skill::effects::SkillEffect::StatModifier(skill::effects::StatModifierEffect { stat: Stat::AttackCancel, mode: StatModifierType::Diff, amount, .. }) if amount == -18.0
    ));
}

/// Community-board dance/song buffs whose only effects are `AttackAttribute`
/// (Dance of Light), `MagicMpCost`/`Reuse` (Song of Champion/Renewal),
/// `Reuse` (Gift of Seraphim) or `DamageShield` (Song of Vengeance) must parse
/// to their icon-only marker rather than being dropped. Before these arms
/// existed, every effect fell through `EFFECT_REGISTRY`, the effect list was
/// empty, and `apply_skill_effects` dropped the whole buff — so none of these
/// landed from the community board.
#[test]
fn dance_song_buffs_parse_to_iconless_markers() {
    let xml = r#"
    <list>
        <skill id="277" toLevel="1" name="Dance of Light">
            <operateType>A2</operateType>
            <abnormalTime>120</abnormalTime>
            <targetType>SELF</targetType>
            <effects>
                <effect name="AttackAttribute">
                    <amount>20</amount>
                    <attribute>HOLY</attribute>
                </effect>
            </effects>
        </skill>
        <skill id="8547" toLevel="1" name="Song of Champion">
            <operateType>A2</operateType>
            <abnormalTime>120</abnormalTime>
            <targetType>SELF</targetType>
            <effects>
                <effect name="MagicMpCost">
                    <amount>-20</amount>
                    <mode>PER</mode>
                    <magicType>0</magicType>
                </effect>
                <effect name="Reuse">
                    <amount>-10</amount>
                    <mode>PER</mode>
                    <magicType>0</magicType>
                </effect>
            </effects>
        </skill>
        <skill id="305" toLevel="1" name="Song of Vengeance">
            <operateType>A2</operateType>
            <abnormalTime>120</abnormalTime>
            <targetType>SELF</targetType>
            <effects>
                <effect name="DamageShield">
                    <amount>20</amount>
                </effect>
            </effects>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);

    let dol = out.skills.get(&(277, 1)).expect("Dance of Light parsed");
    // `AttackAttribute` graduated from icon-only marker to a real element
    // POWER modifier in the G19 attributes slice.
    assert!(
        matches!(
            dol.effects.as_slice(),
            [skill::effects::SkillEffect::StatModifier(skill::effects::StatModifierEffect { stat: Stat::HolyPower, amount, .. })] if *amount == 20.0
        ),
        "Dance of Light grants HolyPower +20: {:?}",
        dol.effects
    );
    let soc = out.skills.get(&(8547, 1)).expect("Song of Champion parsed");
    // Both carry their bucket and percentage; `<mode>PER</mode>` is
    // decorative (Java's handlers read only `magicType` and `amount`).
    assert!(
        matches!(
            soc.effects.as_slice(),
            [
                skill::effects::SkillEffect::MagicMpCost {
                    magic_type: 0,
                    amount: a
                },
                skill::effects::SkillEffect::Reuse {
                    magic_type: 0,
                    amount: b
                }
            ] if *a == -20.0 && *b == -10.0
        ),
        "MagicMpCost/Reuse carry their magicType and amount: {:?}",
        soc.effects
    );
    let sov = out.skills.get(&(305, 1)).expect("Song of Vengeance parsed");
    assert!(
        matches!(sov.effects.as_slice(), [skill::effects::SkillEffect::DamageShield { amount }] if *amount == 20.0),
        "DamageShield carries its reflect percentage"
    );
}

/// G19 `EnlargeSlot`: the craftsman-guild storage passives (real dist
/// shapes — Expand Inventory has no `<type>`, defaulting to
/// `INVENTORY_NORMAL`; Expand Dwarven Craft picks `RECIPE_DWARVEN`; Expand
/// Trade carries two effect blocks, one `TRADE_BUY` one `TRADE_SELL`).
/// Before this arm the effect fell through to `EFFECT_REGISTRY` (a
/// 1-name-1-stat table that can't express the type-selected stat) and
/// these skills did nothing.
#[test]
fn enlarge_slot_picks_stat_by_type_param() {
    let xml = r#"
    <list>
        <skill id="1372" toLevel="1" name="Expand Inventory">
            <operateType>P</operateType>
            <targetType>SELF</targetType>
            <effects>
                <effect name="EnlargeSlot">
                    <amount>6</amount>
                    <mode>DIFF</mode>
                </effect>
            </effects>
        </skill>
        <skill id="1368" toLevel="1" name="Expand Dwarven Craft">
            <operateType>P</operateType>
            <targetType>SELF</targetType>
            <effects>
                <effect name="EnlargeSlot">
                    <amount>6</amount>
                    <mode>DIFF</mode>
                    <type>RECIPE_DWARVEN</type>
                </effect>
            </effects>
        </skill>
        <skill id="1370" toLevel="1" name="Expand Trade">
            <operateType>P</operateType>
            <targetType>SELF</targetType>
            <effects>
                <effect name="EnlargeSlot">
                    <amount>1</amount>
                    <mode>DIFF</mode>
                    <type>TRADE_BUY</type>
                </effect>
                <effect name="EnlargeSlot">
                    <amount>1</amount>
                    <mode>DIFF</mode>
                    <type>TRADE_SELL</type>
                </effect>
            </effects>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);

    let inv = out.skills.get(&(1372, 1)).expect("Expand Inventory parsed");
    assert!(
        matches!(inv.effects.as_slice(), [skill::effects::SkillEffect::StatModifier(skill::effects::StatModifierEffect { stat: Stat::InventoryNormal, amount, .. })] if *amount == 6.0),
        "no <type> defaults to INVENTORY_NORMAL: {:?}",
        inv.effects
    );
    let dwc = out
        .skills
        .get(&(1368, 1))
        .expect("Expand Dwarven Craft parsed");
    assert!(
        matches!(dwc.effects.as_slice(), [skill::effects::SkillEffect::StatModifier(skill::effects::StatModifierEffect { stat: Stat::RecipeDwarven, amount, .. })] if *amount == 6.0),
        "type=RECIPE_DWARVEN picked: {:?}",
        dwc.effects
    );
    let trade = out.skills.get(&(1370, 1)).expect("Expand Trade parsed");
    assert!(
        matches!(
            trade.effects.as_slice(),
            [
                skill::effects::SkillEffect::StatModifier(skill::effects::StatModifierEffect {
                    stat: Stat::TradeBuy,
                    ..
                }),
                skill::effects::SkillEffect::StatModifier(skill::effects::StatModifierEffect {
                    stat: Stat::TradeSell,
                    ..
                }),
            ]
        ),
        "both TRADE_BUY and TRADE_SELL land: {:?}",
        trade.effects
    );
}

/// G19 hate-manipulation effects — real dist shapes: `GetAgro` is a
/// self-closing no-param tag (Aggression 28, paired with `TargetMe`,
/// which stays unported — no locked-target UI concept on this port);
/// `AddHate` reads `power`; `DeleteHate`/`DeleteHateOfMe` read `chance`.
/// Before this arm all four fell through to `EFFECT_REGISTRY`, weren't
/// found, and were silently dropped.
#[test]
fn hate_effects_parse_getagro_addhate_deletehate() {
    let xml = r#"
    <list>
        <skill id="28" toLevel="1" name="Aggression">
            <operateType>A1</operateType>
            <targetType>ENEMY_ONLY</targetType>
            <effects>
                <effect name="TargetMe" />
                <effect name="GetAgro" />
            </effects>
        </skill>
        <skill id="15" toLevel="1" name="Charm">
            <operateType>A1</operateType>
            <targetType>ENEMY_ONLY</targetType>
            <effects>
                <effect name="AddHate">
                    <power>500</power>
                </effect>
            </effects>
        </skill>
        <skill id="1273" toLevel="1" name="Eva's Serenade">
            <operateType>A2</operateType>
            <targetType>SELF</targetType>
            <effects>
                <effect name="DeleteHate">
                    <chance>80</chance>
                </effect>
            </effects>
        </skill>
        <skill id="1156" toLevel="1" name="Forget">
            <operateType>A2</operateType>
            <targetType>ENEMY_ONLY</targetType>
            <effects>
                <effect name="DeleteHateOfMe">
                    <chance>80</chance>
                </effect>
            </effects>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);

    let aggression = out.skills.get(&(28, 1)).expect("Aggression parsed");
    // G34 S4: `TargetMe` is ported now, so Aggression keeps **both** its
    // effects — the playable-side target lock and the monster-side hate
    // grab. They are not alternatives: Java runs `TargetMe` only for
    // playables and `GetAgro` only for attackables, so one skill needs the
    // pair to taunt both kinds of target.
    assert!(
        matches!(
            aggression.effects.as_slice(),
            [
                skill::effects::SkillEffect::TargetMe,
                skill::effects::SkillEffect::GetAgro
            ]
        ),
        "TargetMe + GetAgro, in datapack order: {:?}",
        aggression.effects
    );
    let charm = out.skills.get(&(15, 1)).expect("Charm parsed");
    assert!(
        matches!(charm.effects.as_slice(), [skill::effects::SkillEffect::AddHate { power }] if *power == 500.0),
        "AddHate power=500: {:?}",
        charm.effects
    );
    let eva = out.skills.get(&(1273, 1)).expect("Eva's Serenade parsed");
    assert!(
        matches!(
            eva.effects.as_slice(),
            [skill::effects::SkillEffect::DeleteHate { chance: 80 }]
        ),
        "DeleteHate chance=80: {:?}",
        eva.effects
    );
    let forget = out.skills.get(&(1156, 1)).expect("Forget parsed");
    assert!(
        matches!(
            forget.effects.as_slice(),
            [skill::effects::SkillEffect::DeleteHateOfMe { chance: 80 }]
        ),
        "DeleteHateOfMe chance=80: {:?}",
        forget.effects
    );
}

/// G19 `DispelByCategory` — the "Cancel" family, real dist shapes:
/// Cancellation (`BUFF`/25/5) and Cleanse (`DEBUFF`/100/10, no `<slot>`
/// exercised here since Cancellation already covers the explicit-BUFF
/// path — Cleanse's own tag is DEBUFF). Before this arm the effect fell
/// through to `EFFECT_REGISTRY`, wasn't found, and these skills stripped
/// nothing.
#[test]
fn dispel_by_category_parses_slot_rate_max() {
    let xml = r#"
    <list>
        <skill id="1056" toLevel="1" name="Cancellation">
            <operateType>A1</operateType>
            <targetType>TARGET</targetType>
            <effects>
                <effect name="DispelByCategory">
                    <slot>BUFF</slot>
                    <rate>25</rate>
                    <max>5</max>
                </effect>
            </effects>
        </skill>
        <skill id="1409" toLevel="1" name="Cleanse">
            <operateType>A1</operateType>
            <targetType>SELF</targetType>
            <effects>
                <effect name="DispelByCategory">
                    <slot>DEBUFF</slot>
                    <rate>100</rate>
                    <max>10</max>
                </effect>
            </effects>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);

    let cancellation = out.skills.get(&(1056, 1)).expect("Cancellation parsed");
    assert!(
        matches!(
            cancellation.effects.as_slice(),
            [skill::effects::SkillEffect::DispelByCategory {
                slot: skill::effects::DispelSlot::Buff,
                rate: 25,
                max: 5
            }]
        ),
        "BUFF/25/5: {:?}",
        cancellation.effects
    );
    let cleanse = out.skills.get(&(1409, 1)).expect("Cleanse parsed");
    assert!(
        matches!(
            cleanse.effects.as_slice(),
            [skill::effects::SkillEffect::DispelByCategory {
                slot: skill::effects::DispelSlot::Debuff,
                rate: 100,
                max: 10
            }]
        ),
        "DEBUFF/100/10: {:?}",
        cleanse.effects
    );
}

/// G19 `PhysicalAttackRange`: real dist shapes — Archery (431, `DIFF
/// +50`) and Rapid Fire (413, `PER -50`, a stance trading range for
/// reload speed), both `<weaponType>BOW</weaponType>`-conditioned. Before
/// this it was unregistered in `EFFECT_REGISTRY` and fell through.
#[test]
fn physical_attack_range_parses_diff_and_per_bow_conditioned() {
    let xml = r#"
    <list>
        <skill id="431" toLevel="1" name="Archery">
            <operateType>P</operateType>
            <targetType>SELF</targetType>
            <effects>
                <effect name="PhysicalAttackRange">
                    <amount>50</amount>
                    <mode>DIFF</mode>
                    <weaponType><item>BOW</item></weaponType>
                </effect>
            </effects>
        </skill>
        <skill id="413" toLevel="1" name="Rapid Fire">
            <operateType>T</operateType>
            <targetType>SELF</targetType>
            <effects>
                <effect name="PhysicalAttackRange">
                    <amount>-50</amount>
                    <mode>PER</mode>
                    <weaponType><item>BOW</item></weaponType>
                </effect>
            </effects>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);

    let archery = out.skills.get(&(431, 1)).expect("Archery parsed");
    assert!(
        matches!(
            archery.effects.as_slice(),
            [skill::effects::SkillEffect::StatModifier(skill::effects::StatModifierEffect { stat: Stat::PhysicalAttackRange, mode: StatModifierType::Diff, amount, weapon_condition, .. })]
                if *amount == 50.0 && *weapon_condition != 0
        ),
        "DIFF +50, bow-conditioned: {:?}",
        archery.effects
    );
    let rapid_fire = out.skills.get(&(413, 1)).expect("Rapid Fire parsed");
    assert!(
        matches!(
            rapid_fire.effects.as_slice(),
            [skill::effects::SkillEffect::StatModifier(skill::effects::StatModifierEffect { stat: Stat::PhysicalAttackRange, mode: StatModifierType::Per, amount, weapon_condition, .. })]
                if *amount == -50.0 && *weapon_condition != 0
        ),
        "PER -50, bow-conditioned: {:?}",
        rapid_fire.effects
    );
}

/// `EnableModifySkillDuration`/`SkillDurationList`: an ordinary-level buff in
/// the list has its `abnormalTime` replaced, a toggle in the list is exempt,
/// and a skill absent from the list is untouched (Java `Skill` constructor).
#[test]
fn skill_duration_list_overrides_abnormal_time() {
    let xml = r#"
    <list>
        <skill id="1078" toLevel="1" name="Concentration">
            <operateType>A2</operateType>
            <abnormalTime>1200</abnormalTime>
            <targetType>TARGET</targetType>
        </skill>
        <skill id="9999" toLevel="1" name="A Toggle">
            <operateType>T</operateType>
            <abnormalTime>1200</abnormalTime>
            <targetType>SELF</targetType>
        </skill>
        <skill id="5555" toLevel="1" name="Not Listed">
            <operateType>A2</operateType>
            <abnormalTime>1200</abnormalTime>
            <targetType>TARGET</targetType>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);
    let mut sd = SkillData {
        skills: out.skills,
        enchanted: out.enchanted,
        routes: out.routes,
        names: out.names,
        gaps: out.gaps.into_inner(),
    };

    let list = HashMap::from([(1078, 7200), (9999, 7200)]);
    sd.apply_skill_duration_list(&list);

    assert_eq!(
        sd.get(1078, 1).unwrap().abnormal_time,
        7200,
        "active buff time replaced"
    );
    assert_eq!(
        sd.get(9999, 1).unwrap().abnormal_time,
        1200,
        "toggle is exempt"
    );
    assert_eq!(
        sd.get(5555, 1).unwrap().abnormal_time,
        1200,
        "skill not in list is untouched"
    );

    // Enchanted levels (100..=140) add rather than replace.
    let enchanted = skill::Skill {
        self_continuous: false,
        level: 101,
        ..sd.get(1078, 1).unwrap().clone()
    };
    sd.insert_for_test(enchanted);
    sd.apply_skill_duration_list(&HashMap::from([(1078, 100)]));
    assert_eq!(
        sd.get(1078, 101).unwrap().abnormal_time,
        7300,
        "enchanted level adds to base"
    );
}

/// **Every `abnormalVisualEffect` name the dist's own skills use resolves.**
/// The table is generated from CT_0's `AbnormalVisualEffect` enum in full, so
/// a name the datapack uses never parses into nothing. `NONE` sets no bit
/// and is skipped (CT_0's skills spell it out explicitly).
#[test]
fn every_datapack_abnormal_visual_name_resolves() {
    use crate::model::skill::abnormal::abnormal_visual_index;
    const ROOT: &str = crate::data::DIST_GAME;
    let dir = format!("{ROOT}data/stats/skills");
    let mut names = BTreeSet::new();
    for entry in std::fs::read_dir(&dir).expect("skills dir").flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("xml") {
            continue;
        }
        let xml = std::fs::read_to_string(&path).unwrap_or_default();
        for chunk in xml.split("abnormalVisualEffect>").skip(1) {
            let Some(value) = chunk.split('<').next() else {
                continue;
            };
            for n in value
                .split(';')
                .map(str::trim)
                .filter(|n| !n.is_empty() && *n != "NONE")
            {
                names.insert(n.to_string());
            }
        }
    }
    // CT_0 `stats/skills` names 18 distinct visuals besides NONE (filtered
    // above): BIG_BODY … ULTIMATE_DEFENCE.
    assert_eq!(names.len(), 18, "CT_0's abnormal visuals: {names:?}");
    assert!(names.contains("ULTIMATE_DEFENCE") && names.contains("FLOATING_ROOT"));
    // `NONE` (Holy Blade 196, …) is CT_0 `AbnormalVisualEffect.NONE`, mask
    // `0x0`: it draws nothing, so it must *not* resolve to a visual index.
    assert_eq!(abnormal_visual_index("NONE"), None);
    assert!(
        dist::skills()
            .get(196, 1)
            .expect("Holy Blade")
            .abnormal_visuals
            .is_empty()
    );
    let unresolved: Vec<&String> = names
        .iter()
        .filter(|n| abnormal_visual_index(n).is_none())
        .collect();
    assert!(
        unresolved.is_empty(),
        "every name the dist skills use must resolve, missing: {unresolved:?}"
    );
    // Spot-check indices into CT_0's enum order, across the normal and
    // special masks.
    assert_eq!(abnormal_visual_index("STUN"), Some(7));
    assert_eq!(abnormal_visual_index("BIG_BODY"), Some(17));
    assert_eq!(abnormal_visual_index("INVINCIBILITY"), Some(34));
}

/// **A recorded decision is not an alarm.** A gap on a recorded skill is
/// reported as a decision rather than re-raised as parity debt on every
/// datapack load — which is what happened to `OpSweeper` until this split
/// existed. The list is empty since the CT_0 fishing skills (1312–1315) were
/// ported, so every reachable gap is a warning again.
#[test]
fn the_recorded_out_of_scope_list_demotes_a_recorded_gap() {
    use super::is_recorded_decision;

    let learnable = BTreeSet::from([1312, 1313, 4242]);

    // Nothing is recorded: a reachable carrier stays a warning.
    assert!(!is_recorded_decision(&BTreeSet::from([1312]), &learnable));
    assert!(!is_recorded_decision(&BTreeSet::from([4242]), &learnable));
    assert!(!is_recorded_decision(
        &BTreeSet::from([1312, 4242]),
        &learnable
    ));
    // Carriers no tree can reach are not this report's business either way —
    // the off-chronicle `info` line already covers them.
    assert!(is_recorded_decision(&BTreeSet::from([999_999]), &learnable));
}

/// The list is only worth sharing with the census if it stays a `(id, reason)`
/// record: an entry with no reason is the count the census was built to reject.
#[test]
fn every_recorded_decision_carries_a_reason() {
    for (id, reason) in super::RECORDED_OUT_OF_SCOPE {
        assert!(
            !reason.trim().is_empty(),
            "skill {id} is excused with no reason"
        );
    }
}

/// `SkillOperateType.isFlyType()`: the DA family are active casts that carry
/// a rush, DA2/DA4/DA5 are additionally continuous, and an ordinary active
/// carries none.
#[test]
fn rush_operate_types_are_castable_and_carry_a_fly() {
    let xml = r#"
    <list>
        <skill id="994" toLevel="1" name="Rush">
            <operateType>DA1</operateType>
            <targetType>ENEMY</targetType>
        </skill>
        <skill id="793" toLevel="1" name="Rush Impact">
            <operateType>DA2</operateType>
            <targetType>ENEMY</targetType>
        </skill>
        <skill id="10774" toLevel="1" name="Quick Evasion">
            <operateType>DA3</operateType>
            <targetType>SELF</targetType>
        </skill>
        <skill id="30507" toLevel="1" name="Left Sidestep">
            <operateType>DA4</operateType>
            <targetType>ENEMY</targetType>
        </skill>
        <skill id="30508" toLevel="1" name="Right Sidestep">
            <operateType>DA5</operateType>
            <targetType>ENEMY</targetType>
        </skill>
        <skill id="1177" toLevel="1" name="Wind Strike">
            <operateType>A1</operateType>
            <targetType>ENEMY_ONLY</targetType>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);
    let fly = Some(skill::target::SkillFly::ToTarget);

    use skill::target::SkillFly;
    for (id, kind, continuous) in [
        (10774, SkillFly::Back, false),
        (30507, SkillFly::TargetLeft, true),
        (30508, SkillFly::TargetRight, true),
    ] {
        let s = &out.skills[&(id, 1)];
        assert_eq!(s.operate_type, skill::target::OperateType::Active, "{id}");
        assert_eq!(s.fly, Some(kind), "{id}");
        assert_eq!(s.is_continuous, continuous, "{id}");
    }

    let rush = &out.skills[&(994, 1)];
    assert_eq!(rush.operate_type, skill::target::OperateType::Active);
    assert_eq!(rush.fly, fly);
    assert!(!rush.is_continuous);

    let impact = &out.skills[&(793, 1)];
    assert_eq!(impact.operate_type, skill::target::OperateType::Active);
    assert_eq!(impact.fly, fly);
    assert!(impact.is_continuous);

    assert_eq!(out.skills[&(1177, 1)].fly, None);
    assert!(
        out.gaps.into_inner().operate_types.is_empty(),
        "neither name is recorded as unhandled any more"
    );
}

/// `SkillOperateType.isToggle()` is `T || TG || AU`; the two variants are the
/// not-broadcastable ones, and `isNecessaryToggle` is read off its own tag.
#[test]
fn toggle_variants_parse_as_toggles() {
    let xml = r#"
    <list>
        <skill id="11007" toLevel="1" name="Fire Stance">
            <toggleGroupId>1</toggleGroupId>
            <isNecessaryToggle>true</isNecessaryToggle>
            <operateType>TG</operateType>
        </skill>
        <skill id="10028" toLevel="1" name="Rage Aura">
            <operateType>AU</operateType>
            <toggleGroupId>4</toggleGroupId>
        </skill>
        <skill id="9999" toLevel="1" name="A Toggle">
            <operateType>T</operateType>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);
    let toggle = skill::target::OperateType::Toggle;

    let stance = &out.skills[&(11007, 1)];
    assert_eq!(stance.operate_type, toggle);
    assert!(stance.not_broadcastable && stance.necessary_toggle);
    assert!(
        stance.stay_after_death,
        "`isStayAfterDeath()` ORs the tag in"
    );

    let aura = &out.skills[&(10028, 1)];
    assert_eq!(aura.operate_type, toggle);
    assert!(aura.not_broadcastable && !aura.necessary_toggle);

    let plain = &out.skills[&(9999, 1)];
    assert_eq!(plain.operate_type, toggle);
    assert!(!plain.not_broadcastable && !plain.necessary_toggle);

    assert!(out.gaps.into_inner().operate_types.is_empty());
}

/// `CallSkillOnActionTime` is read off an aura (`skillLevel` defaulting to 1),
/// and `MY_PARTY` is a resolved target type rather than a gap.
#[test]
fn aura_pulse_effect_and_my_party_target_parse() {
    let xml = r#"
    <list>
        <skill id="10030" toLevel="1" name="Challenge Aura">
            <operateType>AU</operateType>
            <effects>
                <effect name="CallSkillOnActionTime">
                    <skillId>10031</skillId>
                    <ticks>7</ticks>
                </effect>
            </effects>
        </skill>
        <skill id="10031" toLevel="1" name="Challenge Aura">
            <operateType>A5</operateType>
            <targetType>MY_PARTY</targetType>
            <affectScope>PARTY</affectScope>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);

    assert!(matches!(
        out.skills[&(10030, 1)].effects[..],
        [skill::effects::SkillEffect::CallSkillOnActionTime {
            skill_id: 10031,
            skill_level: 1,
            ticks: 7,
        }]
    ));
    assert_eq!(
        out.skills[&(10031, 1)].target_type,
        skill::target::TargetType::MyParty
    );
    let gaps = out.gaps.into_inner();
    assert!(gaps.effects.is_empty() && gaps.target_types.is_empty());
}

/// `KnockBack` picks its fly type from `knockDown` unless `type` names one,
/// and `Blink` reads `angle`/`range` with a `DUMMY` fly type.
#[test]
fn knock_back_and_blink_effects_parse() {
    use crate::enums::FlyType;
    use skill::effects::SkillEffect;
    let xml = r#"
    <list>
        <skill id="14273" toLevel="1" name="Indiscriminate Rush">
            <operateType>DA2</operateType>
            <targetType>ENEMY</targetType>
            <effects>
                <effect name="KnockBack">
                    <speed>400</speed>
                    <distance>100</distance>
                    <knockDown>true</knockDown>
                </effect>
            </effects>
        </skill>
        <skill id="23639" toLevel="1" name="Rush Assault">
            <operateType>A1</operateType>
            <targetType>ENEMY</targetType>
            <effects>
                <effect name="KnockBack" />
                <effect name="KnockBack">
                    <distance>60</distance>
                    <type>THROW_UP</type>
                </effect>
            </effects>
        </skill>
        <skill id="10517" toLevel="1" name="Shadow Hide">
            <operateType>A1</operateType>
            <targetType>SELF</targetType>
            <effects>
                <effect name="Blink">
                    <angle>180</angle>
                    <range>600</range>
                </effect>
            </effects>
        </skill>
    </list>"#;
    let mut out = ParsedSkills::default();
    parse_str(xml, &mut out);

    let down = &out.skills[&(14273, 1)];
    assert!(matches!(
        down.effects[..],
        [SkillEffect::KnockBack {
            distance: 100,
            knock_down: true,
            fly_type: FlyType::PushDownHorizontal,
        }]
    ));
    assert_ne!(
        down.effect_flags() & skill::effect_flag::BLOCK_ACTIONS,
        0,
        "a knock-down holds its victim"
    );

    let push = &out.skills[&(23639, 1)];
    assert!(matches!(
        push.effects[..],
        [
            SkillEffect::KnockBack {
                distance: 50,
                knock_down: false,
                fly_type: FlyType::PushHorizontal,
            },
            SkillEffect::KnockBack {
                distance: 60,
                knock_down: false,
                fly_type: FlyType::ThrowUp,
            },
        ]
    ));
    assert_eq!(push.effect_flags(), 0);

    assert!(matches!(
        out.skills[&(10517, 1)].effects[..],
        [SkillEffect::Blink {
            angle: 180,
            range: 600,
            fly_type: FlyType::Dummy,
        }]
    ));
    assert!(out.gaps.into_inner().effects.is_empty());
}

/// The areas, ranges and debuff numbers that follow aCis.
#[test]
fn the_skill_data_follows_acis() {
    use crate::model::skill::target::{AffectObject, AffectScope, TargetType};
    let skills = dist::skills();
    for skill_id in [97, 107] {
        let aura = skills.get(skill_id, 1).unwrap();
        assert_eq!(aura.target_type, TargetType::Self_);
        assert_eq!(aura.affect_scope, AffectScope::PointBlank);
        assert_eq!(aura.affect_object, AffectObject::UndeadRealEnemy);
    }
    assert_eq!(skills.get(405, 1).unwrap().effect_range, 300);
    assert_eq!(skills.get(412, 1).unwrap().affect_scope, AffectScope::Range);
    assert_eq!(skills.get(4690, 1).unwrap().affect_scope, AffectScope::Balakas);
    let shackle = skills.get(403, 1).unwrap();
    assert_eq!((shackle.activate_rate, shackle.abnormal_time), (90, 10));
    assert_eq!(skills.get(1366, 1).unwrap().abnormal_time, 30, "Seal of Despair");
    assert_eq!(skills.get(402, 1).unwrap().abnormal_time, 10, "Arrest");
}
