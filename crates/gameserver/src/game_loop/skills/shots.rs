//! The shots a skill uses: read for every target of a cast, spent once after
//! the whole cast, then charged again for the next one.

use crate::game_loop::combat::is_npc_oid;
use crate::game_loop::{items, servitor};
use crate::model::components::combat::ChargedShots;
use crate::model::skill::Skill;
use crate::model::{Player, ShotType};
use crate::world::World;

/// Whether the player, pet or servitor has this shot charged.
pub(crate) fn is_shot_charged(world: &World, caster_oid: i32, shot: ShotType) -> bool {
    if let Some(player) = world.objects.get_component::<Player>(&caster_oid) {
        return player.is_charged_shot(shot);
    }
    world
        .objects
        .get_component::<ChargedShots>(&caster_oid)
        .is_some_and(|charged| match shot {
            ShotType::Soulshots => charged.soulshot,
            ShotType::Spiritshots => charged.spiritshot,
            ShotType::BlessedSpiritshots => charged.blessed_spiritshot,
            // Summons have no fishing shots.
            _ => false,
        })
}

/// The end of CT_0 `Skill.activateSkill`: a magic skill spends the blessed
/// spiritshot if there is one, otherwise the spiritshot. A skill with a
/// physical damage effect spends the soulshot. Any other skill spends nothing.
///
/// Call it once per cast, after the last effect, so that every target of an
/// area skill gets the bonus.
pub(crate) fn spend_skill_shot(world: &mut World, caster_oid: i32, skill: &Skill) {
    let shot = if skill.uses_spiritshot() {
        if is_shot_charged(world, caster_oid, ShotType::BlessedSpiritshots) {
            ShotType::BlessedSpiritshots
        } else {
            ShotType::Spiritshots
        }
    } else if skill.uses_soulshot() {
        ShotType::Soulshots
    } else {
        return;
    };
    if let Some(player) = world.objects.get_component_mut::<Player>(&caster_oid) {
        player.uncharge_shot(shot);
        return;
    }
    match shot {
        ShotType::Soulshots => servitor::uncharge_soulshot(world, caster_oid),
        ShotType::BlessedSpiritshots => servitor::uncharge_blessed_spiritshot(world, caster_oid),
        _ => servitor::uncharge_spiritshot(world, caster_oid),
    };
}

/// CT_0 `rechargeShots(skill.useSoulShot(), skill.useSpiritShot())`: charge
/// the kind of shot this skill uses, if automatic use is on. A shot that is
/// already charged costs nothing.
pub(crate) fn recharge_skill_shots(world: &mut World, caster_oid: i32, skill: &Skill) {
    let (soulshot, spiritshot) = (skill.uses_soulshot(), skill.uses_spiritshot());
    if !is_npc_oid(caster_oid) {
        items::recharge_shots(world, caster_oid, soulshot, spiritshot, false);
        return;
    }
    if soulshot {
        servitor::recharge_shots(world, caster_oid, true);
    }
    if spiritshot {
        servitor::recharge_spiritshots(world, caster_oid);
    }
}
