//! `ai/areas/BeastFarm/FeedableBeasts`: a wild beast fed with spice may grow,
//! and at the end become a tame companion or turn on its feeder.

use crate::game_loop::helpers::player_name_or_empty;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::{self, ai};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::servitor::tamed_beast;
use crate::game_loop::space::position::maybe_position;
use crate::model::components::space::Position;
use crate::model::npc::Npc;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

const SKILL_GOLDEN_SPICE: i32 = 2188;
const SKILL_CRYSTAL_SPICE: i32 = 2189;
const GOLDEN_SPICE: i32 = 6643;
const CRYSTAL_SPICE: i32 = 6644;

const TAMED_BEASTS: [i32; 9] = [
    16013, 16014, 16015, 16016, 16017, 16018, // Buffalo, Cougar, Kookaburra
    16020, 16022, 16024, // Tiny Baby Buffalo, Cougar, Kookaburra
];

const FEEDABLE_BEASTS: [i32; 66] = [
    21451, 21452, 21453, 21454, 21455, 21456, 21457, 21458, 21459, 21460, 21461, 21462, 21463,
    21464, 21465, 21466, 21467, 21468, 21469, // Alpen Kookaburra
    21470, 21471, 21472, 21473, 21474, 21475, 21476, 21477, 21478, 21479, 21480, 21481, 21482,
    21483, 21484, 21485, 21486, 21487, 21488, // Alpen Buffalo
    21489, 21490, 21491, 21492, 21493, 21494, 21495, 21496, 21497, 21498, 21499, 21500, 21501,
    21502, 21503, 21504, 21505, 21506, 21507, // Alpen Cougar
    21824, 21825, 21826, 21827, 21828, 21829, // mad cows
    16019, 16021, 16023, // Tiny Baby Buffalo, Cougar, Kookaburra
];

const MAD_COW_TICKS: u64 = 10 * 10;

/// What a mad cow turns into.
fn calmed_cow(npc_id: i32) -> Option<i32> {
    Some(match npc_id {
        21824 => 21468,
        21825 => 21469,
        21826 => 21487,
        21827 => 21488,
        21828 => 21506,
        21829 => 21507,
        _ => return None,
    })
}

/// By growth level.
const EATING_LINES: [&[&str]; 3] = [
    &[
        "What did you just do to me?",
        "Are you trying to tame me? Don't do that!",
        "Don't give such a thing. You can endanger yourself!",
        "Yuck! What is this? It tastes terrible!",
        "I'm hungry. Give me a little more, please.",
        "What is this? Is this edible?",
        "Don't worry about me.",
        "Thank you. That was delicious!",
        "I think I am starting to like you!",
        "Eeeeek! Eeeeek!",
    ],
    &[
        "Don't keep trying to tame me. I don't want to be tamed.",
        "It is just food to me. Although it may also be your hand.",
        "If I keep eating like this, won't I become fat? *chomp chomp*",
        "Why do you keep feeding me?",
        "Don't trust me. I'm afraid I may betray you later.",
    ],
    &[
        "Grrrrr....",
        "You brought this upon yourself...!",
        "I feel strange...! I keep having these evil thoughts...!",
        "Alas... so this is how it all ends...",
        "I don't feel so good... Oh, my mind is very troubled...!",
    ],
];

const TAMED_LINES: [&str; 5] = [
    "$s1, so what do you think it is like to be tamed?",
    "$s1, whenever I see spice, I think I will miss your hand that used to feed it to me.",
    "$s1, don't go to the village. I don't have the strength to follow you.",
    "Thank you for trusting me, $s1. I hope I will be helpful to you.",
    "$s1, will I be able to help you?",
];

struct Growth {
    level: usize,
    chance: i32,
    golden: Option<NextBeasts>,
    crystal: Option<NextBeasts>,
}

struct NextBeasts {
    /// At level 2: the calm beast, then the mad cow.
    wild: &'static [i32],
    /// Only at level 2: a fighter's beast, then a mage's.
    tamed: &'static [i32],
}

/// `None` for a beast that is fully grown.
fn growth_of(npc_id: i32) -> Option<Growth> {
    let g = |level, chance, golden, crystal| {
        Some(Growth {
            level,
            chance,
            golden,
            crystal,
        })
    };
    let t = |wild: &'static [i32]| Some(NextBeasts { wild, tamed: &[] });
    let t2 = |wild: &'static [i32], tamed: &'static [i32]| Some(NextBeasts { wild, tamed });
    match npc_id {
        // --- Alpen Kookaburra ---
        21451 => g(
            0,
            100,
            t(&[21452, 21453, 21454, 21455]),
            t(&[21456, 21457, 21458, 21459]),
        ),
        21452 | 21454 => g(1, 40, t(&[21460, 21462]), None),
        21453 | 21455 => g(1, 40, t(&[21461, 21463]), None),
        21456 | 21458 => g(1, 40, None, t(&[21464, 21466])),
        21457 | 21459 => g(1, 40, None, t(&[21465, 21467])),
        21460 | 21462 => g(2, 25, t2(&[21468, 21824], &[16017, 16018]), None),
        21461 | 21463 => g(2, 25, t2(&[21469, 21825], &[16017, 16018]), None),
        21464 | 21466 => g(2, 25, None, t2(&[21468, 21824], &[16017, 16018])),
        21465 | 21467 => g(2, 25, None, t2(&[21469, 21825], &[16017, 16018])),
        // --- Alpen Buffalo ---
        21470 => g(
            0,
            100,
            t(&[21471, 21472, 21473, 21474]),
            t(&[21475, 21476, 21477, 21478]),
        ),
        21471 | 21473 => g(1, 40, t(&[21479, 21481]), None),
        21472 | 21474 => g(1, 40, t(&[21481, 21482]), None),
        21475 | 21477 => g(1, 40, None, t(&[21483, 21485])),
        21476 | 21478 => g(1, 40, None, t(&[21484, 21486])),
        21479 | 21481 => g(2, 25, t2(&[21487, 21826], &[16013, 16014]), None),
        21480 | 21482 => g(2, 25, t2(&[21488, 21827], &[16013, 16014]), None),
        21483 | 21485 => g(2, 25, None, t2(&[21487, 21826], &[16013, 16014])),
        21484 | 21486 => g(2, 25, None, t2(&[21488, 21827], &[16013, 16014])),
        // --- Alpen Cougar ---
        21489 => g(
            0,
            100,
            t(&[21490, 21491, 21492, 21493]),
            t(&[21494, 21495, 21496, 21497]),
        ),
        21490 | 21492 => g(1, 40, t(&[21498, 21500]), None),
        21491 | 21493 => g(1, 40, t(&[21499, 21501]), None),
        21494 | 21496 => g(1, 40, None, t(&[21502, 21504])),
        21495 | 21497 => g(1, 40, None, t(&[21503, 21505])),
        21498 | 21500 => g(2, 25, t2(&[21506, 21828], &[16015, 16016]), None),
        21499 | 21501 => g(2, 25, t2(&[21507, 21829], &[16015, 16016]), None),
        21502 | 21504 => g(2, 25, None, t2(&[21506, 21828], &[16015, 16016])),
        21503 | 21505 => g(2, 25, None, t2(&[21507, 21829], &[16015, 16016])),
        // --- Tiny babies ---
        16019 => g(2, 100, t2(&[16019, 16019], &[16020, 16020]), None),
        16021 => g(2, 100, t2(&[16021, 16021], &[16022, 16022]), None),
        16023 => g(2, 100, t2(&[16023, 16023], &[16024, 16024]), None),
        _ => None,
    }
}

pub struct FeedableBeasts;

impl QuestScript for FeedableBeasts {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "FeedableBeasts"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/BeastFarm"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn skill_see_npcs(&self) -> &[i32] {
        &FEEDABLE_BEASTS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        let is_spice = matches!(skill_id, SKILL_GOLDEN_SPICE | SKILL_CRYSTAL_SPICE);
        if !is_spice || !ctx.skill_see_targeted() {
            return;
        }
        let growth = growth_of(ctx.npc_id);
        // Two players must not raise the same young beast.
        let is_young = growth.as_ref().is_some_and(|g| g.level == 0);
        if is_young && ctx.npc_var_int("feeder") != 0 {
            return;
        }
        ctx.set_npc_var_int("feeder", ctx.player);
        let eats = server_packets::social_action(ctx.npc, 2);
        broadcast::broadcast_from(ctx.world, ctx.npc, &eats);

        let Some(growth) = growth else {
            return;
        };
        let next = match skill_id {
            SKILL_GOLDEN_SPICE => growth.golden,
            _ => growth.crystal,
        };
        // The wrong spice is eaten for nothing.
        let Some(next) = next else {
            return;
        };
        if ctx.roll(20) == 0 {
            let lines = EATING_LINES[growth.level];
            let line = lines[ctx.roll(lines.len() as i32) as usize];
            ctx.npc_say_text(line);
        }
        if ctx.roll(100) < growth.chance {
            grow(ctx, &next, skill_id);
        }
    }
}

fn grow(ctx: &mut QuestCtx, next: &NextBeasts, spice_skill: i32) {
    let Some(place) = maybe_position(ctx.world, ctx.npc) else {
        return;
    };
    let next_id = if next.tamed.is_empty() {
        next.wild[ctx.roll(next.wild.len() as i32) as usize]
    } else if ctx.roll(2) == 0 {
        next.tamed[usize::from(ctx.is_mage_class())]
    } else {
        next.wild[usize::from(ctx.roll(5) == 0)]
    };

    npc::remove_and_respawn(ctx.world, ctx.npc);
    if TAMED_BEASTS.contains(&next_id) {
        tame(ctx, next_id, place, spice_item(spice_skill));
    } else {
        spawn_attacking_feeder(ctx.world, next_id, place, ctx.player);
    }
}

fn spice_item(spice_skill: i32) -> i32 {
    match spice_skill {
        SKILL_GOLDEN_SPICE => GOLDEN_SPICE,
        _ => CRYSTAL_SPICE,
    }
}

fn tame(ctx: &mut QuestCtx, tamed_id: i32, place: Position, spice: i32) {
    let player = ctx.player;
    tamed_beast::spawn(ctx.world, tamed_id, player, place, spice);
    super::q00020_bring_up_with_love::on_beast_tamed(ctx.world, player);
    super::q00655_a_grand_plan_for_taming_wild_beasts::on_beast_tamed(ctx.world, player);

    // The line comes from the wild beast, although it is already gone.
    if let Some(line) = TAMED_LINES.get(ctx.roll(20) as usize) {
        let line = line.replace("$s1", &player_name_or_empty(ctx.world, player));
        let says =
            server_packets::npc_say(ctx.npc, server_packets::CHAT_NPC_GENERAL, ctx.npc_id, &line);
        let region = crate::world::region_of(place.x, place.y);
        broadcast::broadcast_near_region(ctx.world, region, &says);
    }
}

fn spawn_attacking_feeder(world: &mut World, npc_id: i32, place: Position, feeder: i32) {
    let Some(beast) = npc::spawn_npc_at(world, npc_id, place.x, place.y, place.z, place.heading)
    else {
        return;
    };
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&beast) {
        npc.vars.insert("feeder".into(), feeder);
    }
    npc::introduce_npc(world, beast);
    ai::set_running(world, beast);
    ai::seed_attack(world, beast, feeder);
    if calmed_cow(npc_id).is_some() {
        world.scheduler.schedule(
            world.tick + MAD_COW_TICKS,
            ScheduledTask::MadCowPolymorph {
                cow_oid: beast,
                feeder_oid: feeder,
            },
        );
    }
}

pub(crate) fn handle_mad_cow_polymorph(world: &mut World, cow: i32, feeder: i32) {
    let next_id = npc::npc_id_of(world, cow).and_then(calmed_cow);
    let (Some(next_id), Some(place)) = (next_id, maybe_position(world, cow)) else {
        return;
    };
    npc::despawn_npc_by_oid(world, cow);
    spawn_attacking_feeder(world, next_id, place, feeder);
}
