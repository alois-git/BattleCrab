//! The conditions of a skill, such as a bow in the hand or a party member as the target.
//! They are checked after the target is known.
//!
//! A refused cast sends the message of the condition, if it has one, and then the general
//! "cannot be used due to unsuitable terms".

use crate::data::zone_data::ZoneKind;
use crate::game_loop::abnormal::flags_of;
use crate::game_loop::helpers;
use crate::game_loop::space::position::maybe_position;
use crate::model::components;
use crate::model::skill;

use crate::model::Player;

use crate::model::inventory::{Inventory, PaperdollSlot};

use crate::network::server_packets::{self, sm_ids};
use crate::world::World;

/// The values of `Player.mount_type`.
const MOUNT_STRIDER: u8 = 1;
const MOUNT_WYVERN: u8 = 2;

/// Why a cast is refused: the message of the condition that failed. `None` means that the
/// player only gets the general message.
pub(crate) struct Refusal(pub Option<RefusalLine>);

/// A system message, or a plain text.
pub(crate) enum RefusalLine {
    Sm(i16),
    // No condition sends a plain text at the moment.
    #[allow(dead_code)]
    Text(&'static str),
}

/// Checks the conditions of the skill on the final target. The first one that fails decides
/// the refusal.
pub(crate) fn check_cast(
    world: &World,
    caster_oid: i32,
    skill: &skill::Skill,
    target_oid: i32,
) -> Result<(), Refusal> {
    // Game masters may cast without conditions, unless `GMSkillRestriction` is on or the GM
    // gave up the right with `//set_exception`.
    if world
        .objects
        .get_component::<Player>(&caster_oid)
        .is_some_and(|p| p.can_override_cond(crate::game_loop::admin::SKILL_CONDITIONS_ORDINAL))
        && !world.cfg.general.gm_skill_restriction
    {
        return Ok(());
    }
    // A mounted player cannot use harmful skills.
    if skill.is_bad()
        && world
            .objects
            .get_component::<Player>(&caster_oid)
            .is_some_and(Player::is_mounted)
    {
        return Err(Refusal(None));
    }
    if crate::game_loop::olympiad::in_match(world, caster_oid) && is_forbidden_in_match(skill) {
        return Err(Refusal(Some(RefusalLine::Sm(
            sm_ids::YOU_CANNOT_USE_THAT_SKILL_IN_A_GRAND_OLYMPIAD_GAMES_MATCH,
        ))));
    }
    // The official C4 server checks the siege rules on the cast's target. For
    // Mass Resurrection that is the caster.
    let resurrects = skill
        .effects
        .iter()
        .any(|e| matches!(e, skill::effects::SkillEffect::Resurrection { .. }));
    if resurrects
        && let Some(refusal) =
            crate::game_loop::death::siege_resurrection_refusal(world, target_oid, skill.id)
    {
        return Err(Refusal(Some(RefusalLine::Sm(refusal))));
    }
    for cond in skill
        .conditions
        .iter()
        .chain(skill.target_conditions.iter())
    {
        eval(world, caster_oid, skill, target_oid, cond)?;
    }
    Ok(())
}

/// Whether the bonuses of a passive skill count with the current equipment. Sword/Blunt
/// Weapon Mastery (205) for example needs a sword or a blunt weapon.
///
/// Only the equipment is checked. A condition of another kind never switches a passive off.
/// Inner Rhythm (428) has a condition on a party member, but it must always work.
pub(crate) fn passive_stat_gate(
    skill: &skill::Skill,
    inventory: &Inventory,
    items: &crate::data::item_data::ItemData,
) -> bool {
    skill.passive_conditions.iter().all(|c| match c {
        skill::condition::SkillCondition::EquipWeapon { mask } => {
            weapon_mask_of(inventory, items).is_some_and(|(equipped, _)| equipped & mask != 0)
        }
        skill::condition::SkillCondition::HandedWeapon { mask, two_handed } => {
            weapon_mask_of(inventory, items)
                .is_some_and(|(equipped, lr)| equipped & mask != 0 && lr == *two_handed)
        }
        skill::condition::SkillCondition::EquipShield => {
            inventory.paperdoll_item_id(PaperdollSlot::LHand) != 0
                && items.armor_type(inventory.paperdoll_item_id(PaperdollSlot::LHand))
                    == crate::data::item_data::kinds::ArmorType::Shield
        }
        _ => true,
    })
}

/// Tells the player why the cast was refused. When a harmful skill targets its own caster,
/// the general message is left out.
pub(crate) fn send_refusal(
    world: &World,
    client_id: u32,
    caster_oid: i32,
    skill: &skill::Skill,
    target_oid: i32,
    refusal: &Refusal,
) {
    match &refusal.0 {
        Some(RefusalLine::Sm(sm)) => helpers::send_sm_bare_to_client(world, client_id, *sm),
        Some(RefusalLine::Text(text)) => helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::S1_2,
            &[server_packets::SmParam::Text((*text).into())],
        ),
        None => {}
    }
    if !(caster_oid == target_oid && skill.is_bad()) {
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::S1_CANNOT_BE_USED_DUE_TO_UNSUITABLE_TERMS,
            &[server_packets::SmParam::SkillName {
                id: skill.id,
                level: skill.level,
            }],
        );
    }
    helpers::send_action_failed(world, client_id);
}

/// Checks conditions without a real skill.
#[cfg(test)]
pub(crate) fn check_for_test(
    world: &World,
    caster: i32,
    target: i32,
    conds: &[skill::condition::SkillCondition],
) -> bool {
    let skill = skill::Skill::default();
    conds
        .iter()
        .all(|c| eval(world, caster, &skill, target, c).is_ok())
}

fn eval(
    world: &World,
    caster: i32,
    skill: &skill::Skill,
    target: i32,
    cond: &skill::condition::SkillCondition,
) -> Result<(), Refusal> {
    let ok = |b: bool| if b { Ok(()) } else { Err(Refusal(None)) };
    match cond {
        skill::condition::SkillCondition::EquipWeapon { mask } => {
            ok(weapon_mask(world, caster).is_some_and(|(equipped, _)| equipped & mask != 0))
        }
        skill::condition::SkillCondition::EquipShield => ok(has_shield(world, caster)),
        skill::condition::SkillCondition::HandedWeapon { mask, two_handed } => {
            ok(weapon_mask(world, caster)
                .is_some_and(|(equipped, lr_hand)| equipped & mask != 0 && lr_hand == *two_handed))
        }
        skill::condition::SkillCondition::Encumbered {
            weight_percent,
            slots_percent,
        } => ok(free_percent(world, caster)
            .is_some_and(|(slots, weight)| slots >= *slots_percent && weight >= *weight_percent)),
        skill::condition::SkillCondition::RemainVital {
            vital,
            amount,
            percent,
            affect,
        } => {
            let subject = match affect {
                skill::AffectType::Caster => Some(caster),
                skill::AffectType::Target => Some(target).filter(|t| *t != 0),
                // `Both` is not supported here and always refuses the cast.
                skill::AffectType::Both => None,
            };
            ok(subject.is_some_and(|oid| {
                vital_percent(world, oid, *vital).is_some_and(|cur| percent.test(cur, *amount))
            }))
        }
        skill::condition::SkillCondition::EnergySaved { amount } => {
            ok(charges(world, caster) >= *amount)
        }
        // Refused when the player already has this many charges.
        skill::condition::SkillCondition::EnergyMax { amount } => {
            if charges(world, caster) >= *amount {
                Err(Refusal(Some(RefusalLine::Sm(
                    sm_ids::YOUR_FORCE_HAS_REACHED_MAXIMUM_CAPACITY,
                ))))
            } else {
                Ok(())
            }
        }
        skill::condition::SkillCondition::CanEscape => {
            ok(!super::abnormal::cannot_escape(world, caster))
        }
        skill::condition::SkillCondition::InsideSiegeZone => {
            ok(in_active_siege_zone(world, caster))
        }
        skill::condition::SkillCondition::Mounted { kind } => {
            let want = match kind {
                skill::MountKind::Strider => MOUNT_STRIDER,
                skill::MountKind::Wyvern => MOUNT_WYVERN,
            };
            ok(helpers::player(world, caster).is_some_and(|p| p.mount_type == want))
        }
        skill::condition::SkillCondition::CheckSex { is_female } => {
            ok(helpers::player(world, caster).is_some_and(|p| p.is_female == *is_female))
        }
        skill::condition::SkillCondition::CheckLevel { min, max, affect } => {
            let subject = match affect {
                skill::AffectType::Caster => Some(caster),
                // The target must be a player.
                skill::AffectType::Target => Some(target).filter(|t| is_player(world, *t)),
                skill::AffectType::Both => None,
            };
            ok(subject
                .and_then(|oid| helpers::level_of(world, oid))
                .is_some_and(|lvl| lvl >= *min && lvl <= *max))
        }
        skill::condition::SkillCondition::CanSummon => ok(can_summon(world, caster)),
        skill::condition::SkillCondition::CanSummonSiegeGolem => {
            can_summon_siege_golem(world, caster)
        }
        skill::condition::SkillCondition::BuildCamp => headquarters_may_be_built(world, caster),
        skill::condition::SkillCondition::CheckClassList {
            class_ids,
            affect,
            is_within,
        } => {
            let subject = match affect {
                skill::AffectType::Caster => Some(caster),
                skill::AffectType::Target => Some(target).filter(|t| *t != 0),
                skill::AffectType::Both => None,
            };
            ok(subject
                .and_then(|oid| helpers::player(world, oid))
                .is_some_and(|p| class_ids.contains(&p.class_id) == *is_within))
        }
        skill::condition::SkillCondition::AffectedBySkill {
            skill_id,
            skill_level,
        } => ok(world
            .objects
            .get_component::<components::skills::Buffs>(&caster)
            .is_some_and(|b| {
                b.0.iter().any(|e| {
                    e.skill_id == *skill_id && (*skill_level <= 0 || e.skill_level >= *skill_level)
                })
            })),
        // The target neither has the buff nor knows the skill. If a level is given, only
        // that level and higher ones count.
        skill::condition::SkillCondition::TargetNotAffectedBySkill {
            skill_id,
            skill_level,
        } => {
            let buff_level = world
                .objects
                .get_component::<components::skills::Buffs>(&target)
                .and_then(|b| b.0.iter().find(|e| e.skill_id == *skill_id))
                .map(|e| e.skill_level);
            let known_level = known_skill_level(world, target, *skill_id);
            ok(if *skill_level > 0 {
                buff_level.is_none_or(|l| l < *skill_level)
                    && known_level.is_none_or(|l| l < *skill_level)
            } else {
                buff_level.is_none() && known_level.is_none()
            })
        }
        // Only players can have seeds of the elements.
        skill::condition::SkillCondition::ElementSeed { element, amount } => {
            ok(is_player(world, caster)
                && crate::game_loop::skills::effects::ct0::element_seed_count(
                    world, caster, *element,
                ) >= *amount)
        }
        // The first listed zone that the caster is in decides. If the caster is in none of
        // them, the answer is the opposite of `is_within`.
        skill::condition::SkillCondition::InZoneList {
            zone_ids,
            is_within,
        } => {
            let inside = maybe_position(world, caster).is_some_and(|p| {
                zone_ids.iter().any(|&id| {
                    world
                        .data
                        .zone_data
                        .by_id(id)
                        .is_some_and(|z| z.contains(p.x, p.y, p.z))
                })
            });
            ok(inside == *is_within)
        }
        // Already checked while the target was chosen, see `cast::target`.
        skill::condition::SkillCondition::Sweeper => Ok(()),
        skill::condition::SkillCondition::PossessHolything => {
            possess_holything(world, caster, skill, target)
        }
        skill::condition::SkillCondition::CallPc => call_pc(world, caster),
        skill::condition::SkillCondition::TargetRace { race } => {
            ok(race_of(world, target) == Some(*race))
        }
        skill::condition::SkillCondition::TargetMyParty { include_me } => {
            ok(target_in_my_party(world, caster, target, *include_me))
        }
        skill::condition::SkillCondition::ConsumeBody => {
            if is_consumable_corpse(world, target) {
                Ok(())
            } else {
                Err(Refusal(Some(RefusalLine::Sm(sm_ids::INVALID_TARGET))))
            }
        }
        skill::condition::SkillCondition::Resurrection => resurrection(world, caster, target),
        // For a player this is about the selected target, not the target of the skill.
        // Nectar (2005) for example targets its own caster.
        skill::condition::SkillCondition::TargetNpc { npc_ids } => {
            let actual = if is_player(world, caster) {
                crate::game_loop::combat::target::current(world, caster)
            } else {
                Some(target)
            };
            ok(actual.is_some_and(|t| {
                (is_npc(world, t) || is_door(world, t))
                    && npc_ids.contains(&template_id_of(world, t))
            }))
        }
        // `chaotic` means that the player has karma. A monster never fits.
        skill::condition::SkillCondition::Alignment { affect, chaotic } => {
            let test = |oid: i32| {
                world
                    .objects
                    .get_component::<Player>(&oid)
                    .is_some_and(|p| (p.karma > 0) == *chaotic)
            };
            ok(match affect {
                skill::AffectType::Caster => test(caster),
                skill::AffectType::Target => is_player(world, target) && test(target),
                // No skill uses `Both`.
                skill::AffectType::Both => test(caster) && is_player(world, target) && test(target),
            })
        } // ---- the pre-G34 hold-out -------------------------------------------
    }
}

/// The door id of a door or the template id of an NPC. The conditions name these, not
/// object ids.
fn template_id_of(world: &World, object_id: i32) -> i32 {
    if let Some(d) = world
        .objects
        .get_component::<crate::model::door::Door>(&object_id)
    {
        return d.door_id;
    }
    world
        .objects
        .get_component::<crate::model::npc::Npc>(&object_id)
        .map_or(0, |n| n.npc_id)
}

fn is_npc(world: &World, object_id: i32) -> bool {
    world
        .objects
        .has_component::<crate::model::npc::Npc>(&object_id)
}

fn is_player(world: &World, object_id: i32) -> bool {
    object_id != 0 && world.objects.has_component::<Player>(&object_id)
}

fn charges(world: &World, object_id: i32) -> i32 {
    helpers::player(world, object_id).map_or(0, |p| p.charges)
}

/// The type mask of the equipped weapon, and whether it is two-handed.
fn weapon_mask(world: &World, object_id: i32) -> Option<(u32, bool)> {
    let inv = world.objects.get_component::<Inventory>(&object_id)?;
    weapon_mask_of(inv, &world.data.item_data)
}

/// The weapon check for callers that only have the inventory, such as
/// [`passive_stat_gate`].
fn weapon_mask_of(
    inv: &Inventory,
    items: &crate::data::item_data::ItemData,
) -> Option<(u32, bool)> {
    let rhand = inv.paperdoll_item_id(PaperdollSlot::RHand);
    if rhand == 0 {
        return None;
    }
    Some((
        items.weapon_type(rhand).mask_bit(),
        items
            .get(rhand)
            .is_some_and(|t| t.body_part & crate::data::item_data::SLOT_LR_HAND != 0),
    ))
}

fn has_shield(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Inventory>(&object_id)
        .map(|inv| inv.paperdoll_item_id(PaperdollSlot::LHand))
        .filter(|&id| id != 0)
        .is_some_and(|id| {
            world.data.item_data.armor_type(id) == crate::data::item_data::kinds::ArmorType::Shield
        })
}

/// How much of the inventory slots and of the weight limit is still free, both in percent.
/// Quest items do not take slots.
fn free_percent(world: &World, object_id: i32) -> Option<(i32, i32)> {
    let inv = world.objects.get_component::<Inventory>(&object_id)?;
    let slot_limit = super::super::stats::weight::inventory_limit(world, object_id).max(1);
    let load_limit = super::super::stats::weight::max_load(world, object_id).max(1);
    let used_slots = inv.non_quest_size(&world.data.item_data);
    let load = super::super::stats::weight::total_load(inv, &world.data);
    Some((
        100 - (used_slots as i32 * 100 / slot_limit),
        100 - ((load * 100 / load_limit as i64) as i32),
    ))
}

fn vital_percent(world: &World, object_id: i32, vital: skill::Vital) -> Option<i32> {
    let v = world
        .objects
        .get_component::<components::stats::Vitals>(&object_id)?;
    let (cur, max) = match vital {
        skill::Vital::Hp => (v.cur_hp, v.max_hp as f64),
        skill::Vital::Mp => (v.cur_mp, v.max_mp as f64),
        // Only players have CP.
        skill::Vital::Cp => {
            let cp = world
                .objects
                .get_component::<components::stats::PlayerVitals>(&object_id)?;
            (cp.cur_cp, cp.max_cp as f64)
        }
    };
    if max <= 0.0 {
        return None;
    }
    Some((cur * 100.0 / max) as i32)
}

/// The race of an NPC or a player.
fn race_of(world: &World, object_id: i32) -> Option<crate::enums::Race> {
    if object_id == 0 {
        return None;
    }
    if let Some(npc) = world
        .objects
        .get_component::<crate::model::npc::Npc>(&object_id)
    {
        return world
            .data
            .npc_data
            .get(npc.npc_id)
            .and_then(|t| t.race)
            .and_then(crate::enums::Race::from_ordinal);
    }
    helpers::player_race(world, object_id)
}

fn target_in_my_party(world: &World, caster: i32, target: i32, include_me: bool) -> bool {
    if !is_player(world, target) {
        return false;
    }
    let party_of = |oid: i32| {
        world
            .objects
            .get_component::<components::social::PartyRef>(&oid)
            .map(|p| p.0)
    };
    match party_of(caster) {
        // Without a party only the caster can be the target.
        None => include_me && caster == target,
        Some(mine) => {
            let same = party_of(target) == Some(mine);
            if include_me {
                same
            } else {
                same && caster != target
            }
        }
    }
}

/// Whether the target is the corpse of a monster or summon that has not disappeared yet.
fn is_consumable_corpse(world: &World, target: i32) -> bool {
    if target == 0 {
        return false;
    }
    world
        .objects
        .get_component::<crate::model::npc::Npc>(&target)
        .and_then(|npc| world.data.npc_data.get(npc.npc_id))
        .is_some_and(|t| t.is_monster())
        && helpers::is_dead(world, target)
}

fn is_door(world: &World, target: i32) -> bool {
    target != 0
        && world
            .objects
            .has_component::<crate::model::door::Door>(&target)
}

fn known_skill_level(world: &World, target: i32, skill_id: i32) -> Option<i32> {
    if let Some(t) = crate::game_loop::npc::npc_template(world, target) {
        return t
            .skill_list
            .iter()
            .find(|&&(id, _)| id == skill_id)
            .map(|&(_, level)| level);
    }
    crate::game_loop::skills::cast::known_skill_level(world, target, skill_id)
}

/// A player cannot summon while mounted, watching the Olympiad or teleporting, nor under
/// the protection after logging in. The first deliberate action ends that protection.
fn can_summon(world: &World, caster: i32) -> bool {
    if crate::game_loop::combat::spawn_protection::is_protected(world, caster) {
        return false;
    }
    helpers::player(world, caster).is_some_and(|p| {
        !p.is_mounted()
            && !p.teleporting
            && !world
                .objects
                .has_component::<components::player::OlympiadObserver>(&caster)
    })
}

fn headquarters_may_be_built(world: &World, caster: i32) -> Result<(), Refusal> {
    let is_able = helpers::player(world, caster).is_some_and(|p| p.cursed_weapon_equipped_id == 0)
        && !helpers::is_dead(world, caster);
    if !is_able {
        return Err(Refusal(None));
    }
    crate::game_loop::siege::headquarters_field(world, caster)
        .map(|_| ())
        .map_err(|message_id| Refusal(message_id.map(RefusalLine::Sm)))
}

/// A Siege Golem can only be summoned by an attacker of the castle, on its siege field but
/// outside the walls. While Dawn holds the Seal of Strife, members of Dusk cannot summon
/// it.
fn can_summon_siege_golem(world: &World, caster: i32) -> Result<(), Refusal> {
    let refuse = |message: Option<i16>| Err(Refusal(message.map(RefusalLine::Sm)));
    let Some(p) = helpers::player(world, caster) else {
        return refuse(None);
    };
    let fit =
        !helpers::is_dead(world, caster) && p.cursed_weapon_equipped_id == 0 && p.clan_id != 0;
    let Some(pos) = maybe_position(world, caster) else {
        return refuse(None);
    };
    let Some(castle_id) = world.data.zone_data.siege_castle_at(pos.x, pos.y, pos.z) else {
        return refuse(None);
    };
    let siege = world.sieges.get(&castle_id);
    if !siege.is_some_and(|s| s.in_progress) {
        return refuse(Some(sm_ids::INVALID_TARGET));
    }
    let is_attacker = siege.is_some_and(|s| {
        s.clans.iter().any(|c| {
            c.clan_id == p.clan_id && c.kind == crate::model::siege::SiegeClanType::Attacker
        })
    });
    if p.clan_id != 0 && !is_attacker {
        return refuse(Some(sm_ids::INVALID_TARGET));
    }
    if !fit {
        return refuse(None);
    }
    if crate::game_loop::seven_signs::castles::strife_forbids_siege_golem(world, caster) {
        return refuse(Some(
            sm_ids::DUE_TO_THE_AFFECTS_OF_THE_SEAL_OF_STRIFE_IT_IS_NOT_POSSIBLE_TO_SUMMON_AT_THIS_TIME,
        ));
    }
    if world.data.zone_data.in_castle_zone(pos.x, pos.y, pos.z) {
        return refuse(Some(sm_ids::YOU_MAY_NOT_SUMMON_FROM_YOUR_CURRENT_LOCATION));
    }
    Ok(())
}

/// Players remember the zones they are in. For summons the position is looked up.
fn in_active_siege_zone(world: &World, caster: i32) -> bool {
    if is_player(world, caster) {
        return crate::game_loop::space::zones::has_zone_flag(world, caster, ZoneKind::Siege);
    }
    crate::game_loop::combat::pvp::active_siege_field(world, caster).is_some()
}

/// How much higher or lower than the artifact the caster may stand.
const HOLYTHING_MAX_Z_GAP: i32 = 45;

/// Whether the caster may engrave the Holy Artifact of a castle. The order of the checks
/// decides which message the player sees.
fn possess_holything(
    world: &World,
    caster: i32,
    skill: &skill::Skill,
    target: i32,
) -> Result<(), Refusal> {
    let Some(p) = helpers::player(world, caster) else {
        return Err(Refusal(None));
    };
    let Some(pos) = maybe_position(world, caster) else {
        return Err(Refusal(None));
    };
    // The caster stands at a castle whose siege is running, and attacks it.
    let castle_id = world.data.zone_data.siege_castle_at(pos.x, pos.y, pos.z);
    let attacking = castle_id.is_some_and(|id| {
        world.sieges.get(&id).is_some_and(|s| {
            s.in_progress
                && s.clans.iter().any(|c| {
                    c.clan_id == p.clan_id && c.kind == crate::model::siege::SiegeClanType::Attacker
                })
        })
    });
    if p.clan_id == 0 || !attacking {
        return Err(Refusal(None));
    }
    let on_this_castle = crate::game_loop::skills::cast::is_artefact(world, target)
        && maybe_position(world, target)
            .and_then(|t| world.data.zone_data.siege_castle_at(t.x, t.y, t.z))
            == castle_id;
    if !on_this_castle {
        return Err(Refusal(Some(RefusalLine::Sm(sm_ids::INVALID_TARGET))));
    }
    let near = crate::game_loop::skills::cast::in_cast_range(
        world,
        caster,
        &pos,
        target,
        skill.cast_range,
        true,
    ) && maybe_position(world, target)
        .is_some_and(|t| (pos.z - t.z).abs() <= HOLYTHING_MAX_Z_GAP);
    if !near {
        return Err(Refusal(Some(RefusalLine::Sm(
            sm_ids::THE_DISTANCE_IS_TOO_FAR_AND_SO_THE_CASTING_HAS_BEEN_STOPPED,
        ))));
    }
    let is_leader = world
        .clans
        .get(&p.clan_id)
        .is_some_and(|c| c.leader_id == caster);
    if helpers::is_dead(world, caster)
        || flags_of(world, caster) & skill::effect_flag::FAKE_DEATH != 0
        || p.cursed_weapon_equipped_id != 0
        || !is_leader
    {
        return Err(Refusal(None));
    }
    Ok(())
}

/// The skills that would lead out of an Olympiad match, or raise a fighter.
fn is_forbidden_in_match(skill: &skill::Skill) -> bool {
    use skill::effects::SkillEffect;
    skill.effects.iter().any(|effect| {
        matches!(
            effect,
            SkillEffect::Escape { .. }
                | SkillEffect::Teleport { .. }
                | SkillEffect::Resurrection { .. }
        )
    })
}

/// Whether the caster may use Summon Friend here.
fn call_pc(world: &World, caster: i32) -> Result<(), Refusal> {
    let Some(p) = helpers::player(world, caster) else {
        return Err(Refusal(None));
    };
    if world
        .olympiad
        .matches
        .iter()
        .any(|m| m.player_a == caster || m.player_b == caster)
    {
        return Err(Refusal(Some(RefusalLine::Sm(
            sm_ids::YOU_CANNOT_SUMMON_PLAYERS_WHO_ARE_CURRENTLY_PARTICIPATING_IN_THE_GRAND_OLYMPIAD,
        ))));
    }
    if world
        .objects
        .has_component::<components::player::OlympiadObserver>(&caster)
    {
        return Err(Refusal(None));
    }
    // A player who is in jail as a punishment counts too, wherever they are.
    let in_blocked_zone = maybe_position(world, caster).is_some_and(|pos| {
        world
            .data
            .zone_data
            .in_no_summon_friend_zone(pos.x, pos.y, pos.z)
            || world.data.zone_data.in_jail_zone(pos.x, pos.y, pos.z)
    });
    if p.jailed || in_blocked_zone {
        return Err(Refusal(Some(RefusalLine::Sm(
            sm_ids::YOUR_TARGET_IS_IN_AN_AREA_WHICH_BLOCKS_SUMMONING,
        ))));
    }
    Ok(())
}

/// A resurrection needs a dead player who may be resurrected and has no open resurrection
/// question. A skill that targets its own caster always passes.
fn resurrection(world: &World, caster: i32, target: i32) -> Result<(), Refusal> {
    if target == caster {
        return Ok(());
    }
    if target == 0 {
        return Err(Refusal(None));
    }
    // The question about a dead pet or servitor is asked to its owner.
    let request_holder = if helpers::player(world, target).is_some() {
        target
    } else {
        crate::game_loop::servitor::owner_of(world, target).ok_or(Refusal(None))?
    };

    if !helpers::is_dead(world, target) {
        // Refused without a message of its own.
        return Err(Refusal(None));
    }
    if helpers::player(world, request_holder).is_some_and(|p| p.revive_request.is_some()) {
        return Err(Refusal(Some(RefusalLine::Sm(
            sm_ids::RESURRECTION_HAS_ALREADY_BEEN_PROPOSED,
        ))));
    }
    Ok(())
}
