//! What an abnormal does to HP, MP and CP: the regeneration and restore
//! ceilings, LimitHp, the heal pools, death link, balance life, elixirs and
//! MP vampiric.

use super::*;

/// A CP restore stops at full CP, and an HP block refuses it.
#[test]
fn a_cp_restore_stops_at_full_cp_and_at_an_hp_block() {
    use crate::model::components::stats::PlayerVitals;

    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);

    let set_pools = |world: &mut World| {
        if let Some(pv) = world.objects.get_component_mut::<PlayerVitals>(&CASTER) {
            pv.max_cp = 1000;
            pv.cur_cp = 100.0;
        }
    };
    let cur_cp = |world: &World| {
        world
            .objects
            .get_component::<PlayerVitals>(&CASTER)
            .map(|pv| pv.cur_cp)
            .unwrap_or(0.0)
    };

    set_pools(&mut world);
    effects::cp(&mut world, CASTER, 100_000.0, false);
    assert_eq!(cur_cp(&world), 1000.0, "restored to full");

    set_pools(&mut world);
    let mut blocker = cc_skill(
        9396,
        SkillEffect::DamageBlock {
            block_hp: true,
            block_mp: false,
        },
        "DAMAGE_BLOCK",
    );
    blocker.effect_point = 100;
    blocker.is_debuff = false;
    blocker.abnormal_time = 600;
    world.data.skill_data.insert_for_test(blocker.clone());
    effects::apply_continuous_effects(&mut world, CASTER, CASTER, &blocker, None);
    set_pools(&mut world);
    effects::cp(&mut world, CASTER, 100_000.0, false);
    assert_eq!(cur_cp(&world), 100.0, "HP-blocked, so no CP is restored");
}

/// `HpByLevel` (Life Scavenge 46, Corpse Life Drain 1151) heals the caster, not the target.
///
/// The `HpByLevel` direction is the trap: every other heal in the family reads
/// `effected`, and pointing this one at the target would heal the corpse you
/// are draining.
#[test]
fn hp_by_level_heals_the_caster() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let victim = 5971;
    let _v = ingame_player_access(&mut world, 2, victim, 0);

    let mut drain = cc_skill(9393, SkillEffect::HpByLevel { power: 260.0 }, "NONE");
    drain.effect_point = 100;
    drain.is_debuff = false;
    world.data.skill_data.insert_for_test(drain);

    // `HpByLevel` lands on the *caster*, whatever the target is.
    for oid in [CASTER, victim] {
        if let Some(v) = world.objects.get_component_mut::<Vitals>(&oid) {
            v.max_hp = 10_000;
            v.cur_hp = 1_000.0;
        }
    }
    land(&mut world, 9393, victim);
    assert_eq!(
        world
            .objects
            .get_component::<Vitals>(&CASTER)
            .map(|v| v.cur_hp),
        Some(1_260.0),
        "the caster is healed"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Vitals>(&victim)
            .map(|v| v.cur_hp),
        Some(1_000.0),
        "…and the target — the corpse being drained — is not"
    );
}

/// G34 S4 sub-slice 9 — `DeathLink` (Curse Death Link 1159). The power scales
/// with how close the **caster** is to death: `power × (2 − 2·curHp/maxHp)`,
/// so it is ×2 at 0 HP and **×0 at full**. Casting it healthy does literally
/// nothing, which is the opposite of how every other nuke behaves and the
/// reason to assert the full-HP case explicitly.
#[test]
fn death_link_scales_with_the_casters_missing_hp() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 20, 100, 0, 0);
    let mut link = cc_skill(9401, SkillEffect::DeathLink { power: 100.0 }, "NONE");
    link.magic_type = 1;
    // The magic-failure roll floors a failed cast at 1 damage regardless of
    // power, which would swamp the multiplier we are measuring here.
    world.cfg.character.magic_failures = false;
    world.data.skill_data.insert_for_test(link);

    let damage_at = |world: &mut World, hp_fraction: f64| -> f64 {
        if let Some(v) = world.objects.get_component_mut::<Vitals>(&CASTER) {
            v.max_hp = 1000;
            v.cur_hp = 1000.0 * hp_fraction;
        }
        if let Some(v) = world.objects.get_component_mut::<Vitals>(&NPC_OID) {
            v.max_hp = 1_000_000;
            v.cur_hp = 1_000_000.0;
        }
        world.clear_forced_rolls();
        world.force_rolls([50; 12]);
        land(world, 9401, NPC_OID);
        1_000_000.0 - hp_of(world, NPC_OID)
    };

    let at_full = damage_at(&mut world, 1.0);
    let at_half = damage_at(&mut world, 0.5);
    let at_death = damage_at(&mut world, 0.01);

    // At full HP the multiplier is 0, so the nuke does nothing at all.
    assert_eq!(at_full, 0.0, "at full HP the multiplier is 0 — no damage");
    assert!(at_half > 0.0, "half HP: {at_half}");
    assert!(
        at_death > at_half * 1.5,
        "the closer to death the harder it hits ({at_half} → {at_death})"
    );
}

/// **`RebalanceHP`** (Balance Life 1043) — pool the party's HP and set everyone
/// to the party average *percentage*. It is a redistribution, not a heal: the
/// total is unchanged, so the healthy pay for the dying. That is the half a
/// "heal the party" implementation would get wrong in the most visible way —
/// the caster at full HP is supposed to come out of it *worse*.
#[test]
fn balance_life_averages_the_party_and_costs_the_healthy() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let ally = CASTER + 1;
    let _ally_out = ingame_player(&mut world, CID + 1, ally, 50, 0, 0);
    let mut skill = cc_skill(9406, SkillEffect::RebalanceHp, "NONE");
    skill.affect_range = 900;
    world.data.skill_data.insert_for_test(skill);
    make_party(&mut world, &[CASTER, ally], LootRule::Random);

    // Same pool, wildly different fills: 100 % and 20 % → a 60 % average.
    for (oid, cur) in [(CASTER, 1000.0), (ally, 200.0)] {
        if let Some(v) = world.objects.get_component_mut::<Vitals>(&oid) {
            v.max_hp = 1000;
            v.cur_hp = cur;
        }
    }
    let total_before = 1000.0 + 200.0;

    land(&mut world, 9406, CASTER);

    assert_eq!(hp_of(&world, ally), 600.0, "the dying ally is pulled up");
    assert_eq!(
        hp_of(&world, CASTER),
        600.0,
        "and the healthy caster is pulled *down* — this is not a heal"
    );
    assert_eq!(
        hp_of(&world, CASTER) + hp_of(&world, ally),
        total_before,
        "the party's total HP is conserved"
    );
}

/// Java guards the whole effect with `if (party != null)`, so an unpartied
/// Balance Life is simply wasted — it does **not** fall back to the "party of
/// one" reading every other party-scoped effect uses.
///
/// The caster alone cannot show this: with one member the average *is* their
/// own percentage, so the maths is a no-op either way and the guard is
/// invisible. A **pet** is what makes the difference observable — under the
/// fallback the pair would rebalance against each other, under Java's guard
/// neither of them moves.
#[test]
fn balance_life_without_a_party_does_nothing() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let mut skill = cc_skill(9407, SkillEffect::RebalanceHp, "NONE");
    skill.affect_range = 900;
    world.data.skill_data.insert_for_test(skill);

    // A pet at a very different fill from its (unpartied) owner.
    let pet = NPC_OID;
    add_test_npc(&mut world, pet, 20001, "Monster", 20, 60, 0, 0);
    world.objects.add_components(
        &CASTER,
        model::components::summons::SummonRef {
            servitor: None,
            pet: Some(pet),
        },
    );
    for (oid, max, cur) in [(CASTER, 1000, 250.0), (pet, 1000, 1000.0)] {
        if let Some(v) = world.objects.get_component_mut::<Vitals>(&oid) {
            v.max_hp = max;
            v.cur_hp = cur;
        }
    }

    land(&mut world, 9407, CASTER);

    assert_eq!(
        hp_of(&world, CASTER),
        250.0,
        "solo, the caster is untouched"
    );
    assert_eq!(
        hp_of(&world, pet),
        1000.0,
        "and so is their pet — no party, no rebalance"
    );
}

/// **`Hp`** — the raw instant HP change behind Elixir of Life (2287) and the
/// food items, which parsed to *nothing* before. It is not a `Heal`: no
/// `calcHeal`, no healing-stat scaling. Java's guard list is dead / door /
/// HP-blocked / **raid**, that last one being the clause the `Heal` family
/// does not have.
#[test]
fn an_elixir_restores_hp_but_never_a_raid_bosss() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    world.data.skill_data.insert_for_test(cc_skill(
        9441,
        SkillEffect::Hp {
            amount: 250.0,
            percent: false,
        },
        "NONE",
    ));
    let boss = NPC_OID;
    add_test_npc(&mut world, boss, 90301, "RaidBoss", 40, 100, 0, 0);

    for (oid, cur, max) in [(CASTER, 100.0, 1000), (boss, 100.0, 1000)] {
        if let Some(v) = world.objects.get_component_mut::<Vitals>(&oid) {
            v.max_hp = max;
            v.cur_hp = cur;
        }
    }

    land(&mut world, 9441, CASTER);
    land(&mut world, 9441, boss);

    assert_eq!(hp_of(&world, CASTER), 350.0, "a flat 250 restored");
    assert_eq!(
        hp_of(&world, boss),
        100.0,
        "a raid boss is exempt — the clause `Heal` does not have"
    );
}

/// CT_0 `EffectList.updateEffectIcons`: a healing potion (`HP_RECOVER`) shows
/// as `ShortBuffStatusUpdate`, not in `AbnormalStatusUpdate`, and its expiry
/// sends the all-zero reset.
#[test]
fn a_healing_potion_shows_as_the_short_buff() {
    use crate::network::server_packets::opcodes as sop;
    const POTION: i32 = 9395;
    let (mut world, _db, _l) = cc2_world();
    let mut out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let mut potion = cc_skill(
        POTION,
        SkillEffect::HealOverTime {
            power: 10.0,
            ticks: 1,
        },
        "HP_RECOVER",
    );
    potion.is_debuff = false;
    potion.abnormal_time = 15;
    world.data.skill_data.insert_for_test(potion.clone());
    while out.try_recv().is_ok() {}

    assert!(effects::apply_continuous_effects(
        &mut world, CASTER, CASTER, &potion, None
    ));
    let pkts: Vec<Vec<u8>> =
        std::iter::from_fn(|| out.try_recv().ok().map(|b| b.to_vec())).collect();
    let short = pkts
        .iter()
        .find(|p| p[0] == sop::SHORT_BUFF_STATUS_UPDATE)
        .expect("short buff sent");
    assert_eq!(i32::from_le_bytes(short[1..5].try_into().unwrap()), POTION);
    assert_eq!(
        i32::from_le_bytes(short[9..13].try_into().unwrap()),
        15,
        "seconds left"
    );
    let asu = pkts
        .iter()
        .find(|p| p[0] == sop::ABNORMAL_STATUS_UPDATE)
        .expect("abnormal list sent");
    assert_eq!(
        i16::from_le_bytes([asu[1], asu[2]]),
        0,
        "the potion is not in the list"
    );

    advance_ticks(&mut world, 200);
    let pkts: Vec<Vec<u8>> =
        std::iter::from_fn(|| out.try_recv().ok().map(|b| b.to_vec())).collect();
    assert!(
        pkts.iter()
            .any(|p| p[0] == sop::SHORT_BUFF_STATUS_UPDATE && p[1..13].iter().all(|&b| b == 0)),
        "the reset follows the expiry"
    );
}
