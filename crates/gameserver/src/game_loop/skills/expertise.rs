//! The penalty for equipment above the character's grade (gated on
//! `Config.ExpertisePenalty`), with the rules of the official C4 server:
//!
//! - a weapon above the grade costs 20 accuracy;
//! - each piece of armour, shield or jewel above the grade divides movement,
//!   attack and casting speed by 1.2 (at most by 2 in all) and costs 2 evasion
//!   (at most 10).
//!
//! CT_0 gives the skill Grade Penalty (4267) instead, with -78 % attack speed
//! for a single item. `EtcStatusUpdate` tells the client whether any
//! penalty applies. An augmented item above the character's grade loses its
//! augment bonuses while worn ("Augmentation bonuses work only within the
//! expertise of the character").

use crate::data::item_data::kinds::ItemKind;
use crate::model::components::skills::SkillBook;
use crate::model::components::stats::ExpertisePenalty;
use crate::model::inventory::Inventory;
use crate::model::skill::active_buff::ActiveBuff;
use crate::model::skill::effects::StatModifierEffect;
use crate::model::stats::{Stat, StatModifierType};
use crate::world::World;

/// The skill Grade Penalty names the passive that holds the penalty. Its own
/// effects are not used.
const GRADE_PENALTY: i32 = 4267;

const WEAPON_ACCURACY_PENALTY: f64 = 20.0;
const SPEED_DIVISOR_PER_PIECE: f64 = 1.2;
const MAX_SPEED_DIVISOR: f64 = 2.0;
const EVASION_PENALTY_PER_PIECE: f64 = 2.0;
const MAX_EVASION_PENALTY: f64 = 10.0;
/// Java `CommonSkill.EXPERTISE` — the skill whose level *is* the highest grade
/// the character may wear without penalty (`Player.getExpertiseLevel`).
const EXPERTISE_SKILL: i32 = 239;

/// The highest grade the character may wear without a penalty, as in
/// `CrystalType::level` (0 = no grade, 5 = S).
pub(crate) fn expertise_level(book: &SkillBook) -> i32 {
    book.0.get(&EXPERTISE_SKILL).copied().unwrap_or(0).max(0)
}

/// Port of `Player.refreshExpertisePenalty`. Recomputes the weapon/armor grade
/// penalties from currently-equipped gear versus the character's expertise
/// level, (re)applies the penalty debuff skills, and resends `EtcStatusUpdate`
/// and `UserInfo` when the penalty changed. No-op when `Config.ExpertisePenalty`
/// is off (Java returns early) or when nothing changed. Call after any
/// equip/unequip and at enter-world.
pub(crate) fn refresh_expertise_penalty(world: &mut World, object_id: i32) {
    if !world.cfg.character.expertise_penalty {
        return;
    }

    // --- read phase: expertise level, equipped grades, augmented items. ---
    let expertise = world
        .objects
        .get_component::<SkillBook>(&object_id)
        .map_or(0, expertise_level);
    let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
        return;
    };
    // Java: weapons feed the weapon penalty, everything else the armor
    // penalty (arrows/bolts are `EtcItem`s and never equip into the paperdoll
    // here, so no explicit skip is needed).
    let equipped: Vec<(i32, bool, bool, i32)> = inventory
        .equipped_items()
        .into_iter()
        .filter_map(|item| {
            let t = world.data.item_data.get(item.item_id)?;
            Some((
                item.object_id,
                item.is_augmented(),
                t.kind == ItemKind::Weapon,
                t.crystal_type.level(),
            ))
        })
        .collect();
    // "Augmentation bonuses work only within the expertise of the character"
    // — re-run on every refresh, as Java does (`applyBonus` is idempotent).
    for &(item_oid, augmented, _, grade) in &equipped {
        if !augmented {
            continue;
        }
        if grade > expertise {
            crate::game_loop::stats::options::remove_item_options(world, object_id, item_oid);
        } else {
            crate::game_loop::stats::options::apply_item_options(world, object_id, item_oid);
        }
    }
    let penalty = compute_penalties(
        expertise,
        equipped.iter().map(|&(_, _, weapon, grade)| (weapon, grade)),
    );

    let current = world
        .objects
        .get_component::<ExpertisePenalty>(&object_id)
        .copied()
        .unwrap_or_default();
    if current == penalty {
        return;
    }

    let penalty_effects = penalty_effects(penalty);

    // --- apply phase: swap the penalty buff, recompute stats. Scoped so the
    // entity-store borrow ends before the component/packet work below. ---
    {
        let applied = crate::game_loop::stats::context::with_stat_ctx(world, object_id, |ctx| {
            // `remove` rebuilds the modifier maps from the *remaining* buffs
            // (a no-op when the penalty wasn't present).
            ctx.remove(GRADE_PENALTY);
            if !penalty_effects.is_empty() {
                ctx.apply(ActiveBuff::passive_pump(GRADE_PENALTY, 1, penalty_effects));
            }
        });
        if applied.is_none() {
            return;
        }
    }

    if let Some(ep) = world
        .objects
        .get_component_mut::<ExpertisePenalty>(&object_id)
    {
        *ep = penalty;
    }

    // Java sends `EtcStatusUpdate` on change; the stat change (Java's
    // addSkill/removeSkill → broadcastUserInfo) also needs a fresh `UserInfo`.
    if let Some(client_id) = crate::game_loop::helpers::client_for_player(world, object_id)
        && let Some(view) = crate::model::PlayerView::of_world(world, object_id)
    {
        let silence = world
            .objects
            .get_component::<crate::model::components::player::AdminFlags>(&object_id)
            .is_some_and(|f| f.silence);
        // The packet carries all three penalties at once, so the sibling's
        // current value has to ride along or it would be cleared on the client.
        let weight_penalty = world
            .objects
            .get_component::<crate::model::components::stats::WeightPenalty>(&object_id)
            .map_or(0, |w| w.level);
        let charges = view.p.charges;
        crate::game_loop::helpers::send_to_client(
            world,
            client_id,
            crate::network::enter_world::etc_status_update(
                charges,
                weight_penalty,
                penalty.weapon,
                penalty.armor,
                silence,
                crate::game_loop::combat::death::death_penalty::level(world, object_id),
            ),
        );
        crate::game_loop::character::player_info::send_user_info(world, object_id);
    }
}

/// Pure port of the penalty arithmetic in `refreshExpertisePenalty`: given the
/// character's expertise level and each equipped item's `(is_weapon, grade)`,
/// return the penalty. Only over-grade items count; the level shown to the
/// client is "how many grades over" the highest such item is, clamped to 0-4.
fn compute_penalties(
    expertise: i32,
    equipped: impl IntoIterator<Item = (bool, i32)>,
) -> ExpertisePenalty {
    let mut weapon_grade = 0;
    let mut armor_grade = 0;
    let mut armor_pieces = 0;
    for (is_weapon, grade) in equipped {
        if grade > expertise {
            if is_weapon {
                weapon_grade = weapon_grade.max(grade);
            } else {
                armor_grade = armor_grade.max(grade);
                armor_pieces += 1;
            }
        }
    }
    ExpertisePenalty {
        weapon: (weapon_grade - expertise).clamp(0, 4),
        armor: (armor_grade - expertise).clamp(0, 4),
        armor_pieces,
    }
}

fn penalty_effects(penalty: ExpertisePenalty) -> Vec<StatModifierEffect> {
    let mut effects = Vec::new();
    if penalty.weapon > 0 {
        effects.push(StatModifierEffect {
            stat: Stat::AccuracyCombat,
            mode: StatModifierType::Diff,
            amount: -WEAPON_ACCURACY_PENALTY,
            ..Default::default()
        });
    }
    if penalty.armor_pieces > 0 {
        let divisor = SPEED_DIVISOR_PER_PIECE
            .powi(penalty.armor_pieces)
            .min(MAX_SPEED_DIVISOR);
        for stat in [
            Stat::RunSpeed,
            Stat::WalkSpeed,
            Stat::SwimRunSpeed,
            Stat::SwimWalkSpeed,
            Stat::PhysicalAttackSpeed,
            Stat::MagicAttackSpeed,
        ] {
            effects.push(StatModifierEffect {
                stat,
                mode: StatModifierType::Per,
                amount: (1.0 / divisor - 1.0) * 100.0,
                ..Default::default()
            });
        }
        let lost_evasion =
            (EVASION_PENALTY_PER_PIECE * f64::from(penalty.armor_pieces)).min(MAX_EVASION_PENALTY);
        effects.push(StatModifierEffect {
            stat: Stat::EvasionRate,
            mode: StatModifierType::Diff,
            amount: -lost_evasion,
            ..Default::default()
        });
    }
    effects
}

#[cfg(test)]
mod tests {
    use super::compute_penalties;

    // Grades: D=1, C=2, B=3, A=4, S=5 (CrystalType::level).
    const D: i32 = 1;
    const C: i32 = 2;
    const B: i32 = 3;

    fn penalty(expertise: i32, equipped: &[(bool, i32)]) -> (i32, i32, i32) {
        let p = compute_penalties(expertise, equipped.iter().copied());
        (p.weapon, p.armor, p.armor_pieces)
    }

    #[test]
    fn no_penalty_when_gear_is_at_or_below_expertise() {
        // Expertise C (2); wearing a C weapon + D armor — nothing over-grade.
        assert_eq!(penalty(C, &[(true, C), (false, D)]), (0, 0, 0));
    }

    #[test]
    fn penalty_is_grades_over_expertise_per_slot_kind() {
        // Expertise D (1); a B weapon (3) is 2 grades over → 2, a C armor (2)
        // is 1 grade over → 1.
        assert_eq!(penalty(D, &[(true, B), (false, C)]), (2, 1, 1));
    }

    #[test]
    fn the_highest_grade_is_shown_and_every_piece_is_counted() {
        assert_eq!(penalty(D, &[(false, C), (false, B), (false, D)]), (0, 2, 2));
    }

    #[test]
    fn penalty_clamps_to_four() {
        // No expertise (0) wearing an S-grade weapon (5) → clamps at 4.
        assert_eq!(penalty(0, &[(true, 5)]), (4, 0, 0));
    }
}
