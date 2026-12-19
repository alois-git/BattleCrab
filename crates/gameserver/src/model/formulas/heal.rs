//! `calcHeal` — the healed amount, and the caster kinds that scale it.

/// Which of `Heal.instant`'s three caster tests the effector answers to. Java
/// asks `isPlayer() && isMageClass()`, `isSummon()` and `isNpc()` in that order
/// and the arms differ in *both* their `mAtkMul` and their static bonus, so a
/// single "is it a player" flag cannot stand in for the choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealCaster {
    /// `isPlayer() && getClassId().isMage()`.
    PlayerMage,
    /// A player whose class is not a mage class.
    PlayerFighter,
    /// `isSummon()` — and note this one takes the shot branch **with no shot
    /// charged**, which is the only arm that does.
    Summon,
    /// A plain NPC: `isNpc()` and not a summon.
    Npc,
}

/// CT_0 `handlers/skill/effects/Heal.java` `instant()`, the amount half.
/// `HEAL_EFFECT` and the overheal clamp are the caller's.
///
/// ```java
/// double staticShotBonus = 0;
/// int mAtkMul = 1;
/// if (((sps || bss) && (effector.isPlayer() && effector.asPlayer().isMageClass())) || effector.isSummon()) {
///     staticShotBonus = skill.getMpConsume();
///     mAtkMul = bss ? 4 : 2;
///     staticShotBonus *= bss ? 2.4 : 1.0;
/// } else if ((sps || bss) && effector.isNpc()) {
///     staticShotBonus = 2.4 * skill.getMpConsume();
///     mAtkMul = 4;
/// } else {
///     mAtkMul = bss ? mAtkMul * 4 : mAtkMul + 1;
/// }
/// if (!skill.isStatic()) amount += staticShotBonus + Math.sqrt(mAtkMul * effector.getMAtk());
/// ```
///
/// No magic crit (Classic tripled a critical heal) and no `SHOTS_BONUS`;
/// a static skill heals its bare power. The summon arm fires with **no
/// shot charged**, and the NPC arm reaches ×4 on a plain spiritshot.
pub fn calc_heal(
    power: f64,
    m_atk: f64,
    sps: bool,
    bss: bool,
    mp_consume: i32,
    caster: HealCaster,
    is_static: bool,
) -> f64 {
    if is_static {
        return power;
    }
    let shot = sps || bss;
    let (static_bonus, m_atk_mul) =
        if (shot && caster == HealCaster::PlayerMage) || caster == HealCaster::Summon {
            (
                mp_consume as f64 * if bss { 2.4 } else { 1.0 },
                if bss { 4.0 } else { 2.0 },
            )
        } else if shot && caster == HealCaster::Npc {
            (2.4 * mp_consume as f64, 4.0)
        } else {
            (0.0, if bss { 4.0 } else { 2.0 })
        };
    power + static_bonus + (m_atk_mul * m_atk).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Heal: power 83, mAtk 50 → 83 + √100 = 93.
    #[test]
    fn heal_matches_java_formula() {
        use HealCaster::{Npc, PlayerFighter, PlayerMage, Summon};
        assert!((calc_heal(83.0, 50.0, false, false, 0, PlayerMage, false) - 93.0).abs() < 1e-9);
        // Spiritshot on a mage caster adds the MP-consume static bonus.
        assert!((calc_heal(83.0, 50.0, true, false, 40, PlayerMage, false) - 133.0).abs() < 1e-9);
        // Blessed spiritshot: sqrt term ×4 (√200) and static ×2.4.
        assert!(
            (calc_heal(83.0, 50.0, false, true, 40, PlayerMage, false)
                - (83.0 + 96.0 + 200.0_f64.sqrt()))
            .abs()
                < 1e-9
        );
        // A fighter falls through to the grade arm: no static bonus, ×2.
        assert!(
            (calc_heal(83.0, 50.0, true, false, 40, PlayerFighter, false)
                - (83.0 + 100.0f64.sqrt()))
            .abs()
                < 1e-9
        );
        // An NPC gets `2.4 × mpConsume` and ×4 even on a plain shot.
        assert!(
            (calc_heal(83.0, 50.0, true, false, 40, Npc, false) - (83.0 + 96.0 + 200.0f64.sqrt()))
                .abs()
                < 1e-9
        );
        // A summon takes the mage arm with no shot charged.
        assert!(
            (calc_heal(83.0, 50.0, false, false, 40, Summon, false) - (83.0 + 40.0 + 10.0)).abs()
                < 1e-9
        );
        // A static skill heals its bare power.
        assert_eq!(
            calc_heal(83.0, 50.0, true, true, 40, PlayerMage, true),
            83.0
        );
    }
}
