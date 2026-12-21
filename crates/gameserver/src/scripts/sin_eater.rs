//! `ai/others/Servitors/SinEater`: the Sin Eater comments on everything its
//! owner does.

use crate::game_loop::npc::npc_id_of;
use crate::game_loop::npc::say::npc_say_text;
use crate::game_loop::servitor;
use crate::scheduler::ScheduledTask;
use crate::world::World;

const SIN_EATER: i32 = 12564;
const CHATTER_TICKS: u64 = 60 * 10;

/// On the owner while the chatter timer runs.
#[derive(Debug, Clone, Copy, bevy_ecs::component::Component)]
pub(crate) struct SinEaterChatter {
    next_tick: u64,
}

pub(crate) fn is_sin_eater(world: &World, pet: i32) -> bool {
    npc_id_of(world, pet) == Some(SIN_EATER)
}

pub(crate) fn on_spawn(world: &mut World, pet: i32) {
    if !is_sin_eater(world, pet) {
        return;
    }
    let greeting = if world.roll(2) == 0 {
        "Hey, it seems like you need my help, doesn't it?"
    } else {
        "Almost got it... Ouch! Stop! Damn these bloody manacles!"
    };
    npc_say_text(world, pet, greeting);
    if let Some(owner) = servitor::owner_of(world, pet)
        && !world.objects.has_component::<SinEaterChatter>(&owner)
    {
        schedule_chatter(world, owner);
    }
}

fn schedule_chatter(world: &mut World, owner: i32) {
    let next_tick = world.tick + CHATTER_TICKS;
    world
        .objects
        .add_components(&owner, SinEaterChatter { next_tick });
    world
        .scheduler
        .schedule(next_tick, ScheduledTask::SinEaterTalk { owner });
}

/// The chatter goes on for as long as the owner has any summon. CT_0 does not
/// check which one, so a summon that replaces the Sin Eater takes over its lines.
pub(crate) fn handle_chatter(world: &mut World, owner: i32) {
    let is_current_timer = world
        .objects
        .get_component::<SinEaterChatter>(&owner)
        .is_some_and(|c| c.next_tick == world.tick);
    if !is_current_timer {
        return;
    }
    let summon = servitor::servitor_of(world, owner).or_else(|| servitor::pet_of(world, owner));
    let Some(summon) = summon else {
        world.objects.remove_component::<SinEaterChatter>(&owner);
        return;
    };
    if world.roll(100) < 30 {
        let line = match world.roll(100) {
            0..20 => "Yawwwwn! It's so boring here. We should go and find some action!",
            20..40 => "Hey, if you continue to waste time you will never finish your penance!",
            40..60 => "I know you don't like me. The feeling is mutual!",
            60..80 => "I need a drink.",
            _ => {
                "Oh, this is dragging on too long... At this rate I won't make it home before the seven seals are broken."
            }
        };
        npc_say_text(world, summon, line);
    }
    schedule_chatter(world, owner);
}

pub(crate) fn on_attacked(world: &mut World, pet: i32) {
    if !is_sin_eater(world, pet) || world.roll(100) >= 30 {
        return;
    }
    let line = match world.roll(100) {
        0..35 => "Oh, that smarts!",
        35..70 => "Hey, master! Pay attention! I'm dying over here!",
        _ => "What have I done to deserve this?",
    };
    npc_say_text(world, pet, line);
}

pub(crate) fn on_death(world: &mut World, pet: i32) {
    if !is_sin_eater(world, pet) {
        return;
    }
    let line = match world.roll(100) {
        0..30 => "Oh, this is just great! What are you going to do now?",
        30..70 => "You inconsiderate moron! Can't you even take care of little old me?!",
        _ => "Oh no! The man who eats one's sins has died! Penitence is further away~!",
    };
    npc_say_text(world, pet, line);
}

/// The owner talks to the Sin Eater.
pub(crate) fn on_summon_talk(world: &mut World, pet: i32) {
    if !is_sin_eater(world, pet) || world.roll(100) >= 10 {
        return;
    }
    let line = match world.roll(100) {
        0..25 => "Using a special skill here could trigger a bloodbath!",
        25..50 => "Hey, what do you expect of me?",
        50..75 => "Ugggggh! Push! It's not coming out!",
        _ => "Ah, I missed the mark!",
    };
    npc_say_text(world, pet, line);
}
