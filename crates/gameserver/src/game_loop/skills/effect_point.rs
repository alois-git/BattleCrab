//! Totems that a skill places on the ground, such as Day of Doom or Symbol of Noise. A
//! totem casts its skill again and again on the creatures around it until it disappears.

use crate::game_loop::skills::skill_by_id;
use crate::model::components::stats::Vitals;
use crate::model::components::summons::SummonerRef;
use crate::scheduler::ScheduledTask;
use crate::world::World;

use crate::game_loop::npc::{cast, npc_template, set_npc_title};
use crate::scheduler::ms_to_ticks;

/// Places a totem at the point. It carries the owner's name as its title and cannot be
/// attacked.
pub(crate) fn spawn_effect_point(
    world: &mut World,
    owner_oid: i32,
    npc_id: i32,
    x: i32,
    y: i32,
    z: i32,
    effect_despawn_ms: i32,
) {
    let Some(npc_oid) = crate::game_loop::npc::spawn_unseen_npc_at(world, npc_id, x, y, z, 0)
    else {
        return;
    };
    world
        .objects
        .add_components(&npc_oid, SummonerRef(owner_oid));
    // The title shows whose totem it is.
    let owner_name = world
        .objects
        .get_component::<crate::model::Player>(&owner_oid)
        .map(|p| p.name.clone());
    if let Some(name) = owner_name {
        set_npc_title(world, npc_oid, name);
    }
    crate::game_loop::npc::introduce_npc(world, npc_oid);

    let Some(template) = world.data.npc_data.get(npc_id) else {
        return;
    };
    // The first cast comes after `cast_time` (0.1 seconds by default), and then one every
    // `skill_delay` (2 seconds by default).
    if template.ai_skill_params.contains_key("union_skill") {
        let cast_time_ms = (template.ai_param_f64("cast_time", 0.1) * 1000.0) as i32;
        world.scheduler.schedule(
            world.tick + ms_to_ticks(cast_time_ms),
            ScheduledTask::EffectPointCast { npc_oid },
        );
    }
    // The lifetime of the template comes before that of the skill. A totem without either
    // stays.
    let template_ms = (template.ai_param_f64("despawn_time", 0.0) * 1000.0) as i32;
    let despawn_ms = if template_ms > 0 {
        template_ms
    } else {
        effect_despawn_ms
    };
    if despawn_ms > 0 {
        world.scheduler.schedule(
            world.tick + ms_to_ticks(despawn_ms),
            ScheduledTask::EffectPointDespawn { npc_oid },
        );
    }
}

/// Places an ordinary NPC at the point, such as a Holiday Tree or the squash that grows
/// from a seed.
pub(crate) fn spawn_plain_summon(
    world: &mut World,
    owner_oid: i32,
    npc_id: i32,
    x: i32,
    y: i32,
    z: i32,
    despawn_ms: i32,
) {
    let heading = world
        .objects
        .get_component::<crate::model::components::space::Position>(&owner_oid)
        .map_or(0, |p| p.heading);
    let Some(npc_oid) = crate::game_loop::npc::spawn_unseen_npc_at(world, npc_id, x, y, z, heading)
    else {
        return;
    };
    world
        .objects
        .add_components(&npc_oid, SummonerRef(owner_oid));
    // A dead summoned NPC still counts until its corpse disappears.
    {
        use crate::model::components::summons::SummonedNpcs;
        match world.objects.get_component_mut::<SummonedNpcs>(&owner_oid) {
            Some(list) => list.0.push(npc_oid),
            None => world
                .objects
                .add_components(&owner_oid, SummonedNpcs(vec![npc_oid])),
        }
    }
    // The NPC shows its own name as its title.
    let template_name = world.data.npc_data.get(npc_id).map(|t| t.name.clone());
    if let Some(name) = template_name {
        set_npc_title(world, npc_oid, name);
    }
    crate::game_loop::npc::introduce_npc(world, npc_oid);
    if despawn_ms > 0 {
        world.scheduler.schedule(
            world.tick + ms_to_ticks(despawn_ms),
            ScheduledTask::EffectPointDespawn { npc_oid },
        );
    }
}

/// The totem casts its skill on the creatures around it and schedules the next cast. This
/// stops when the totem is dead or gone.
pub(crate) fn handle_effect_point_cast(world: &mut World, npc_oid: i32) {
    let alive = world
        .objects
        .get_component::<Vitals>(&npc_oid)
        .is_some_and(|v| !v.dead);
    if !alive {
        return;
    }
    let Some((skill_id, skill_level, delay_ms)) = npc_template(world, npc_oid).and_then(|t| {
        t.ai_skill_params.get("union_skill").map(|&(id, lvl)| {
            (
                id,
                lvl,
                (t.ai_param_f64("skill_delay", 2.0) * 1000.0) as i32,
            )
        })
    }) else {
        return;
    };
    if let Some(skill) = skill_by_id(world, skill_id, skill_level) {
        cast::start_cast(world, npc_oid, npc_oid, &skill);
    }
    world.scheduler.schedule(
        world.tick + ms_to_ticks(delay_ms.max(100)),
        ScheduledTask::EffectPointCast { npc_oid },
    );
}

/// Removes the totem when its time is over. Its skill stops with it.
pub(crate) fn handle_effect_point_despawn(world: &mut World, npc_oid: i32) {
    crate::game_loop::npc::despawn_npc_by_oid(world, npc_oid);
}
