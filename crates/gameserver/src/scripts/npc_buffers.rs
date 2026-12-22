//! CT_0 `ai/others/NpcBuffers` (`NpcBuffers`, `NpcBufferAI`,
//! `NpcBuffersData`, `NpcBufferData`, `NpcBufferSkillData`): NPCs summoned by
//! a player that keep putting a skill on the creatures around them. On this
//! dist they are the Special Christmas Tree (13007) and the nine
//! `EffectPoint` totems 13018-13026.
//!
//! Each NPC's skills come from `NpcBuffersData.xml`, compiled in here as
//! [`NPC_BUFFERS`] (a test checks it against the dist file). On spawn every
//! skill gets a `BUFF_<skill id>` timer; each run applies the skill with no
//! cast and re-arms the timer `delay` seconds later.

use crate::data::zone_data::ZoneKind;
use crate::game_loop::helpers;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::space::zones::in_zone;
use crate::model::Player;
use crate::model::components::space::Position;
use crate::model::components::summons::{SummonerRef, TamedBeastOf};
use crate::world::World;

/// `NpcBufferAI.SPECIAL_CHRISTMAS_TREE`: has no effect in peace zones.
const SPECIAL_CHRISTMAS_TREE: i32 = 13007;
const TIMER_PREFIX: &str = "BUFF_";

/// `AffectScope`, narrowed to the two values `NpcBufferAI.run` handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BufferScope {
    /// No buffer of this dist uses it.
    #[allow(dead_code)]
    Party,
    Range,
}

/// `AffectObject`, narrowed to the two values `NpcBufferAI.run` handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BufferObject {
    Friend,
    NotFriend,
}

/// One `<skill>` of `NpcBuffersData.xml` (`NpcBufferSkillData`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct NpcBufferSkill {
    pub skill_id: i32,
    pub level: i32,
    /// `set.getInt("skillInitDelay", 0)`. The xml writes `initialDelay`,
    /// which Java never reads, so every buffer starts at once.
    pub initial_delay_secs: u64,
    pub delay_secs: u64,
    pub scope: BufferScope,
    pub object: BufferObject,
}

/// `NpcBuffersData.xml`: npc id → its skills.
pub(crate) const NPC_BUFFERS: &[(i32, &[NpcBufferSkill])] = &[
    (13007, &[friend_aura(2139, 10)]), // Special Christmas Tree: Special Tree Recovery Bonus
    (13018, &[friend_aura(5123, 5)]),  // Maximum Defense
    (13019, &[enemy_aura(5124, 2)]),   // Anti-Music
    (13020, &[friend_aura(5125, 5)]),  // Maximum Resist Status
    (13021, &[friend_aura(5126, 5)]),  // Maximum Recovery
    (13022, &[friend_aura(5127, 5)]),  // Recover Force
    (13023, &[friend_aura(5128, 5)]),  // Maximize long-range weapon use
    (13024, &[friend_aura(5129, 5)]),  // Smokescreen
    (13025, &[enemy_aura(5145, 2)]),   // Day of Doom
    (13026, &[enemy_aura(5134, 2)]),   // Anti-Summoning Field
];

const NPC_IDS: [i32; 10] = [
    13007, 13018, 13019, 13020, 13021, 13022, 13023, 13024, 13025, 13026,
];

const fn friend_aura(skill_id: i32, delay_secs: u64) -> NpcBufferSkill {
    NpcBufferSkill {
        skill_id,
        level: 1,
        initial_delay_secs: 0,
        delay_secs,
        scope: BufferScope::Range,
        object: BufferObject::Friend,
    }
}

const fn enemy_aura(skill_id: i32, delay_secs: u64) -> NpcBufferSkill {
    NpcBufferSkill {
        object: BufferObject::NotFriend,
        ..friend_aura(skill_id, delay_secs)
    }
}

fn buffer_skills(npc_id: i32) -> &'static [NpcBufferSkill] {
    NPC_BUFFERS
        .iter()
        .find(|(id, _)| *id == npc_id)
        .map_or(&[], |(_, skills)| skills)
}

pub struct NpcBuffers;

impl QuestScript for NpcBuffers {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "NpcBuffers"
    }

    fn html_dir(&self) -> &'static str {
        ""
    }

    fn start_npcs(&self) -> &[i32] {
        &[]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[]
    }

    fn first_talk_npcs(&self) -> &[i32] {
        &NPC_IDS
    }

    fn spawn_npcs(&self) -> &[i32] {
        &NPC_IDS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// CT_0 returns null: clicking the NPC shows nothing.
    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        for skill in buffer_skills(ctx.npc_id) {
            let name = format!("{TIMER_PREFIX}{}", skill.skill_id);
            ctx.start_script_timer(&name, skill.initial_delay_secs * 1000, npc, 0, false);
        }
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let Some(skill_id) = name
            .strip_prefix(TIMER_PREFIX)
            .and_then(|id| id.parse::<i32>().ok())
        else {
            return;
        };
        if let Some(skill) = buffer_skills(ctx.npc_id)
            .iter()
            .find(|s| s.skill_id == skill_id)
        {
            run_buffer(ctx, skill);
        }
    }
}

/// `NpcBufferAI.run`: one application of the skill, then the next run
/// `delay` later. A dead NPC, or one without a player summoner, stops.
fn run_buffer(ctx: &mut QuestCtx, data: &NpcBufferSkill) {
    let npc = ctx.npc;
    if helpers::is_dead(ctx.world, npc) {
        return;
    }
    let Some(skill) = crate::game_loop::skills::skill_by_id(ctx.world, data.skill_id, data.level)
    else {
        return;
    };
    let Some(player) = ctx
        .world
        .objects
        .get_component::<SummonerRef>(&npc)
        .map(|s| s.0)
        .filter(|oid| ctx.world.objects.has_component::<Player>(oid))
    else {
        return;
    };
    let timer = format!("{TIMER_PREFIX}{}", data.skill_id);
    let delay_ms = data.delay_secs * 1000;
    if ctx.npc_id == SPECIAL_CHRISTMAS_TREE && in_zone(ctx.world, npc, ZoneKind::Peace) {
        ctx.start_script_timer(&timer, delay_ms, npc, 0, false);
        return;
    }
    let range = skill.affect_range;
    match data.scope {
        BufferScope::Party => {
            let members = ctx.party_members_of(player).unwrap_or_else(|| vec![player]);
            for member in members {
                if in_range_with_radii(ctx.world, range, npc, member)
                    && !helpers::is_dead(ctx.world, member)
                {
                    ctx.apply_skill_effects(player, member, data.skill_id, data.level);
                }
            }
        }
        BufferScope::Range => {
            for target in creatures_in_range(ctx.world, npc, range) {
                match data.object {
                    BufferObject::Friend => {
                        if is_friendly(ctx, player, target) && !helpers::is_dead(ctx.world, target)
                        {
                            ctx.apply_skill_effects(target, target, data.skill_id, data.level);
                        }
                    }
                    BufferObject::NotFriend => {
                        if is_enemy(ctx, player, target) && !helpers::is_dead(ctx.world, target) {
                            if acting_playable(ctx.world, target).is_some() {
                                ctx.update_pvp_status_against(player, target);
                            }
                            ctx.apply_skill_effects(target, target, data.skill_id, data.level);
                        }
                    }
                }
            }
        }
    }
    ctx.start_script_timer(&timer, delay_ms, npc, 0, false);
}

/// `World.forEachVisibleObjectInRange(npc, Creature.class, range)`: the
/// creatures in the surrounding regions, in the NPC's instance, within
/// `range` in 3D, the NPC itself left out.
fn creatures_in_range(world: &mut World, npc: i32, range: i32) -> Vec<i32> {
    let instance = helpers::instance_of(world, npc);
    let Some(origin) = world.objects.get_component::<Position>(&npc).copied() else {
        return Vec::new();
    };
    crate::game_loop::space::visible_creatures(world, npc)
        .into_iter()
        .filter(|&oid| {
            helpers::instance_of(world, oid) == instance
                && world
                    .objects
                    .get_component::<Position>(&oid)
                    .is_some_and(|p| {
                        crate::geo::distance::dist3d_xyz(
                            origin.x, origin.y, origin.z, p.x, p.y, p.z,
                        ) <= f64::from(range)
                    })
        })
        .collect()
}

/// `LocationUtil.checkIfInRange(range, a, b, true)`: 3D centre distance
/// against the range plus both collision radii.
fn in_range_with_radii(world: &World, range: i32, a: i32, b: i32) -> bool {
    if helpers::instance_of(world, a) != helpers::instance_of(world, b) {
        return false;
    }
    let (Some(pa), Some(pb)) = (
        world.objects.get_component::<Position>(&a),
        world.objects.get_component::<Position>(&b),
    ) else {
        return false;
    };
    let radius = |oid: i32| {
        crate::game_loop::combat::combatant(world, oid).map_or(0.0, |c| c.collision_radius)
    };
    crate::geo::distance::dist3d_xyz(pa.x, pa.y, pa.z, pb.x, pb.y, pb.z)
        <= f64::from(range) + radius(a) + radius(b)
}

/// `target.isPlayable() ? target.asPlayer()`: a player is itself, a summon
/// stands for its owner.
fn acting_playable(world: &World, target: i32) -> Option<i32> {
    if world.objects.has_component::<Player>(&target) {
        return Some(target);
    }
    crate::game_loop::servitor::owner_of(world, target)
}

/// `NpcBufferAI.isFriendly`: the summoner, or someone sharing their party,
/// command channel, clan, alliance or siege side.
fn is_friendly(ctx: &QuestCtx, player: i32, target: i32) -> bool {
    let Some(other) = acting_playable(ctx.world, target) else {
        return false;
    };
    player == other
        || ctx.in_party_with(player, other)
        || ctx.in_command_channel_with(player, other)
        || ctx.in_clan_with(player, other)
        || ctx.in_ally_with(player, other)
        || ctx.on_same_siege_side_with(player, other)
}

/// `NpcBufferAI.isEnemy`.
fn is_enemy(ctx: &QuestCtx, player: i32, target: i32) -> bool {
    if is_friendly(ctx, player, target) {
        return false;
    }
    if ctx.world.objects.has_component::<TamedBeastOf>(&target) {
        // Java recurses on `getOwner()`; an ownerless beast would throw a
        // NullPointerException there, so it counts as no enemy.
        return crate::game_loop::servitor::tamed_beast::owner_of(ctx.world, target)
            .is_some_and(|owner| is_enemy(ctx, player, owner));
    }
    if crate::game_loop::npc::npc_template(ctx.world, target).is_some_and(|t| t.is_monster()) {
        return true;
    }
    let Some(other) = acting_playable(ctx.world, target) else {
        return false;
    };
    if is_friendly(ctx, player, other) {
        return false;
    }
    let karma = ctx
        .world
        .objects
        .get_component::<Player>(&other)
        .is_some_and(|p| p.karma != 0);
    ctx.is_pvp_flagged(other) || karma || ctx.at_war_with(player, other) || ctx.in_pvp_zone(other)
}
