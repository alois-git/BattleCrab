use super::attribute_mod;
use super::broadcast_change_wait_type;
use super::calc_general_trait_bonus;
use super::expire_buffs_where;
use super::player_or_npc_level;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::ai::force_attack_target;
use crate::game_loop::space::position;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::game_loop::{helpers, npc};
use crate::model::components::skills::Buffs;
use crate::model::formulas;
use crate::model::skill::Skill;
use crate::model::skill::active_buff::ActiveBuff;
use crate::network::server_packets;
use crate::world::World;

/// The chance of effects such as `Confuse`, which depends on the target's level and INT.
pub(crate) fn confuse_chance_passes(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    chance: i32,
) -> bool {
    let level = player_or_npc_level(world, target_oid);
    let attribute = attribute_mod(world, caster_oid, target_oid, skill);
    let trait_mod =
        calc_general_trait_bonus(world, caster_oid, target_oid, skill.trait_type, false);
    let target_int = super::base_stat(world, target_oid, crate::model::stats::BaseStat::Int);
    let roll = world.roll(100);
    formulas::magic::calc_probability(
        skill.magic_level,
        chance,
        level,
        target_int,
        attribute,
        trait_mod,
        roll,
    )
}

/// Whom a confused creature attacks: anybody within 500 units, as on C4.
pub(crate) fn confusion_victim(world: &mut World, confused_oid: i32) -> Option<i32> {
    const CONFUSION_RANGE: f64 = 500.0;
    let mut candidates =
        crate::game_loop::space::visibility::visible_creatures(world, confused_oid);
    candidates
        .retain(|&oid| crate::geo::distance::within_3d(world, confused_oid, oid, CONFUSION_RANGE));
    pick_one(world, &candidates)
}

/// Whom `RandomizeHate` turns its victim on: anybody it sees except the caster and monsters
/// of its own faction.
pub(crate) fn random_bystander(world: &mut World, victim_oid: i32, caster_oid: i32) -> Option<i32> {
    let mut candidates = crate::game_loop::space::visibility::visible_creatures(world, victim_oid);
    candidates.retain(|&oid| oid != caster_oid && !same_npc_faction(world, victim_oid, oid));
    pick_one(world, &candidates)
}

fn pick_one(world: &World, candidates: &[i32]) -> Option<i32> {
    if candidates.is_empty() {
        return None;
    }
    candidates
        .get(world.roll(candidates.len() as i32) as usize)
        .copied()
}

/// Whether two NPCs belong to the same faction. Players are in none.
fn same_npc_faction(world: &World, a_oid: i32, b_oid: i32) -> bool {
    let clan_of = |oid: i32| npc::npc_template(world, oid).map(|t| t.clans.clone());
    match (clan_of(a_oid), clan_of(b_oid)) {
        (Some(a), Some(b)) => a.iter().any(|c| b.contains(c)),
        _ => false,
    }
}

/// Makes a monster attack the new target. For a player only the selected target changes.
pub(crate) fn retarget_onto(world: &mut World, victim_oid: i32, new_target_oid: i32) {
    if crate::game_loop::combat::is_npc_oid(victim_oid) {
        force_attack_target(world, victim_oid, new_target_oid);
    } else if let Some(client_id) = helpers::client_for_player(world, victim_oid) {
        crate::game_loop::combat::target::set_target(
            world,
            client_id,
            victim_oid,
            Some(new_target_oid),
        );
    }
}

/// How long a fake death withstands hits.
const FAKE_DEATH_SAFE_TICKS: u64 = 3 * TICKS_PER_SECOND;

/// A damaging hit makes a player who fakes death stand up, except during the
/// first three seconds (official C4 `GotDamageBy`, 0x513970).
pub(crate) fn break_fake_death_on_hit(world: &mut World, object_id: i32) {
    use crate::model::skill::effect_flag;
    expire_buffs_where(world, object_id, |world, buff| {
        buff.effect_flags & effect_flag::FAKE_DEATH != 0
            && buff.is_older_than(FAKE_DEATH_SAFE_TICKS, world.tick)
    });
}

/// Removes the buffs that end when their bearer is hit. This is what wakes a sleeping
/// character.
pub(crate) fn stop_effects_on_damage(world: &mut World, object_id: i32) {
    expire_buffs_where(world, object_id, |world, buff| {
        world
            .data
            .skill_data
            .get(buff.skill_id, buff.skill_level)
            .is_some_and(|s| s.removed_on_damage)
    });
}

/// How far a feared creature runs at a time, as on the official C4 server.
pub(crate) const FEAR_DISTANCE: f64 = 400.0;

/// Whether the creature can be feared. Players and summons always can. Raid bosses cannot,
/// and neither can siege guards and siege golems, which would leave their posts.
pub(crate) fn fear_can_start(world: &World, target_oid: i32) -> bool {
    let Some(npc) = world
        .objects
        .get_component::<crate::model::npc::Npc>(&target_oid)
    else {
        return true;
    };
    let Some(t) = npc.template(world) else {
        return false;
    };
    if t.is_raid() {
        return false;
    }
    // A summon can be feared like a player, although its NPC type is not in the list below.
    if world
        .objects
        .has_component::<crate::model::components::summons::ServitorOf>(&target_oid)
        || world
            .objects
            .has_component::<crate::model::components::summons::PetOf>(&target_oid)
    {
        return true;
    }
    t.is_attackable_class()
        && !matches!(
            t.type_name.as_str(),
            "Defender" | "FortCommander" | "SiegeFlag"
        )
        && t.race != Some(crate::enums::Race::SiegeWeapon as i32)
}

/// Makes `effected` run `distance` units straight away from `source`, as far as
/// the ground allows. Without a source it runs the way it is facing.
pub(crate) fn run_from(
    world: &mut World,
    source: Option<(i32, i32)>,
    effected: i32,
    distance: f64,
) {
    // A rooted or stunned victim does not run, but the fear goes on.
    if crate::game_loop::abnormal::is_movement_disabled(world, effected)
        || crate::game_loop::abnormal::is_blocked_from_actions(world, effected)
    {
        return;
    }
    let Some(pos) = maybe_position(world, effected) else {
        return;
    };
    let is_casting = world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&effected);
    let is_player = world
        .objects
        .has_component::<crate::model::Player>(&effected);
    if is_casting && !is_player
        || crate::game_loop::character::sit_stand::is_resting(world, effected)
    {
        return;
    }
    let radians = match source {
        Some((x, y)) => ((pos.y - y) as f64).atan2((pos.x - x) as f64),
        // The client's heading has 182.044 units per degree.
        None => (pos.heading as f64 / 182.044_444_444).to_radians(),
    };
    let dest_x = (pos.x as f64 + distance * radians.cos()) as i32;
    let dest_y = (pos.y as f64 + distance * radians.sin()) as i32;
    let (vx, vy, vz) = world
        .geo
        .get_valid_location(pos.x, pos.y, pos.z, dest_x, dest_y, pos.z);

    // The run also replaces what the creature was doing, such as an attack.
    if is_player {
        world
            .objects
            .remove_component::<crate::model::components::combat::Intent>(&effected);
        crate::game_loop::combat::stop_follow(world, effected);
        let is_swinging = world
            .objects
            .get_component::<crate::model::components::combat::AttackState>(&effected)
            .is_some_and(|state| state.attack_end_tick > world.tick);
        if is_casting || is_swinging {
            // The walk is saved and starts when the current action ends.
            world.objects.add_components(
                &effected,
                crate::model::components::combat::QueuedAction::Move {
                    x: vx,
                    y: vy,
                    z: vz,
                },
            );
            return;
        }
    } else {
        crate::game_loop::combat::abort_attack(world, effected);
    }
    if let Some(client_id) = helpers::client_for_player(world, effected) {
        crate::game_loop::space::position::intention_move_to(
            world,
            client_id,
            effected,
            pos,
            (vx, vy, vz),
            false,
        );
    } else {
        crate::game_loop::npc::ai::set_move_to_intention(world, effected, vx, vy, vz);
    }
}

/// Silence also stops the spell that the target is casting, and a physical mute stops its
/// physical skill, as on C4. Raid bosses are immune. The target can still move.
pub(crate) fn apply_mute_interrupt(world: &mut World, target_oid: i32, skill: &Skill) {
    let mutes = skill.effect_flags()
        & (crate::model::skill::effect_flag::MUTED
            | crate::model::skill::effect_flag::PHYSICAL_MUTED)
        != 0;
    if !mutes {
        return;
    }
    let is_raid = npc::is_raid_npc(world, target_oid);
    if is_raid {
        return;
    }
    if runs_a_silenced_skill(world, target_oid, skill.effect_flags()) {
        crate::game_loop::skills::cast::abort_all_skill_casters(world, target_oid);
    }
    // Only a physical mute also stops a swing that has started.
    if skill.effect_flags() & crate::model::skill::effect_flag::PHYSICAL_MUTED != 0 {
        crate::game_loop::combat::abort_attack(world, target_oid);
    }
}

/// Whether the skill being cast is of a kind that these effect flags forbid. A
/// static skill, such as a scroll, is never forbidden.
fn runs_a_silenced_skill(world: &World, caster_oid: i32, flags: u32) -> bool {
    use crate::model::skill::effect_flag;
    let magic_type = world
        .objects
        .get_component::<crate::model::components::combat::Casting>(&caster_oid)
        .and_then(|c| world.data.skill_data.get(c.0.skill_id, c.0.skill_level))
        .map(|running| running.magic_type);
    match magic_type {
        None | Some(2) => false,
        Some(1) => flags & effect_flag::MUTED != 0,
        Some(_) => flags & effect_flag::PHYSICAL_MUTED != 0,
    }
}

/// A creature that is rooted while walking stops where it is.
pub(crate) fn apply_root_interrupt(world: &mut World, target_oid: i32, skill: &Skill) {
    use crate::model::skill::effect_flag;
    if skill.effect_flags() & (effect_flag::ROOTED | effect_flag::IMMOBILIZED) != 0 {
        end_walk(world, target_oid);
    }
}

/// Stops the walk, and takes an NPC off its destination. An NPC that is walking
/// to a destination does not think until it arrives, so it would otherwise stay
/// idle for ever.
pub(crate) fn end_walk(world: &mut World, target_oid: i32) {
    position::stop_movement(world, target_oid);
    if let Some(ai) = world
        .objects
        .get_component_mut::<crate::model::npc::NpcAi>(&target_oid)
        && ai.intention == crate::model::npc::NpcIntention::MoveTo
    {
        ai.intention = crate::model::npc::NpcIntention::Active;
    }
}

/// A stun, sleep or paralysis stops the cast, the walk and the swing of its victim.
///
/// The cast must be stopped with `MagicSkillCanceled`. Otherwise the clients play its
/// animation to the end. A root only stops the walk, see [`apply_root_interrupt`].
pub(crate) fn apply_block_actions_interrupt(world: &mut World, target_oid: i32) {
    // A stun that succeeds works fully on a raid boss too, as on C4. The boss resists most
    // of them.
    crate::game_loop::skills::cast::abort_all_skill_casters(world, target_oid);
    // A swing that has already started is lost too.
    crate::game_loop::combat::abort_attack(world, target_oid);
    end_walk(world, target_oid);
    // A monster also stops its chase. It goes on by itself after the effect.
}

/// Turns the target so that it shows the caster its back, which makes a Backstab possible.
/// Raid bosses and their minions are immune.
pub(crate) fn bluff(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    chance: i32,
) {
    let is_raid = npc::is_raid_npc(world, target_oid)
        || crate::game_loop::npc::minions::is_raid_minion(world, target_oid);
    if is_raid || !confuse_chance_passes(world, caster_oid, target_oid, skill, chance) {
        return;
    }
    let Some(caster_heading) = world
        .objects
        .get_component::<crate::model::components::space::Position>(&caster_oid)
        .map(|p| p.heading)
    else {
        return;
    };
    let target_heading = world
        .objects
        .get_component::<crate::model::components::space::Position>(&target_oid)
        .map(|p| p.heading)
        .unwrap_or(0);
    if let Some(region) = position::region_cell_of(world, target_oid) {
        for pkt in [
            server_packets::start_rotation(target_oid, target_heading, 1, 65535),
            server_packets::stop_rotation(target_oid, caster_heading, 65535),
        ] {
            broadcast::broadcast_near_region(world, region, &pkt);
        }
    }
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::components::space::Position>(&target_oid)
    {
        p.heading = caster_heading;
    }
}

/// The player drops to the ground and plays dead. Monsters then ignore the player.
pub(crate) fn fake_death(world: &mut World, target_oid: i32) {
    if helpers::client_for_player(world, target_oid).is_none() {
        return;
    }
    world
        .objects
        .remove_component::<crate::model::components::combat::Intent>(&target_oid);
    if world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&target_oid)
    {
        crate::game_loop::skills::cast::stop_casting(world, target_oid);
    }
    // A swing that has already started is lost.
    crate::game_loop::combat::abort_attack(world, target_oid);
    world
        .objects
        .remove_component::<crate::model::components::space::Movement>(&target_oid);
    broadcast_change_wait_type(
        world,
        target_oid,
        server_packets::wait_type::START_FAKEDEATH,
    );
}

/// Spell Turning (1412) may break the target's cast. Raid bosses are immune.
pub(crate) fn skill_turning(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    chance: i32,
    static_chance: bool,
) {
    let is_raid = npc::is_raid_npc(world, target_oid);
    if caster_oid == target_oid || is_raid {
        return;
    }
    let passes = if static_chance {
        confuse_chance_passes(world, caster_oid, target_oid, skill, chance)
    } else {
        world.roll(100) < chance
    };
    if passes {
        crate::game_loop::skills::cast::break_cast(world, target_oid);
    }
}

const STUN_BREAK_PERCENT: i32 = 14;
const STUN_BREAK_PERCENT_BETWEEN_PLAYERS: i32 = 35;

/// A hit can free its victim from a stun, except during the first second. The chances are
/// those of the official C4 server. Sleep and paralysis are not affected.
pub(crate) fn try_break_stun(world: &mut World, attacker: i32, target: i32) {
    if !world.cfg.character.alt_game_stun_break {
        return;
    }
    let is_stun = |buff: &ActiveBuff| buff.abnormal_type.eq_ignore_ascii_case("STUN");
    let has_breakable_stun = world
        .objects
        .get_component::<Buffs>(&target)
        .is_some_and(|buffs| {
            buffs
                .0
                .iter()
                .any(|buff| is_stun(buff) && buff.is_older_than(TICKS_PER_SECOND, world.tick))
        });
    if !has_breakable_stun {
        return;
    }
    let is_player = |oid: i32| world.objects.has_component::<crate::model::Player>(&oid);
    let chance_percent = if is_player(attacker) && is_player(target) {
        STUN_BREAK_PERCENT_BETWEEN_PLAYERS
    } else {
        STUN_BREAK_PERCENT
    };
    if world.roll(100) < chance_percent {
        expire_buffs_where(world, target, |_, buff| is_stun(buff));
    }
}
