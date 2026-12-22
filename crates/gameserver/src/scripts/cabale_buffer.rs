//! CT_0 `ai/others/NpcBuffers/impl/CabaleBuffer`: the Orator of Revelations
//! blesses the members of the winning side who come near, and the Preacher of
//! Doom curses those of the losing side. Both shout a prophecy every minute.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::Player;
use crate::model::components::player::AdminFlags;
use crate::model::components::skills::Buffs;
use crate::model::components::space::Position;
use crate::model::seven_signs::Cabal;
use crate::world::World;

const ORATOR: i32 = 31094;
const PREACHER: i32 = 31093;
const BUFFERS: [i32; 2] = [ORATOR, PREACHER];
const WATCH_DISTANCE: f64 = 900.0;
const CAST_INTERVAL_MS: u64 = 3_000;
const TALK_INTERVAL_MS: u64 = 60_000;

const ORATOR_MESSAGES: [&str; 4] = [
    "The day of judgment is near!",
    "The prophecy of darkness has been fulfilled!",
    "As foretold in the prophecy of darkness, the era of chaos has begun!",
    "The prophecy of darkness has come to pass!",
];
const PREACHER_MESSAGES: [&str; 4] = [
    "This world will soon be annihilated!",
    "All is lost! Prepare to meet the goddess of death!",
    "All is lost! The prophecy of destruction has been fulfilled!",
    "The end of time has come! The prophecy of destruction has been fulfilled!",
];

const ORATOR_FIGHTER: i32 = 4364;
const ORATOR_MAGE: i32 = 4365;
const PREACHER_FIGHTER: i32 = 4361;
const PREACHER_MAGE: i32 = 4362;

/// What the NPC says after casting: on a level 2 cast (a chance in 10000 of
/// `strong_chance`), else on a level 1 cast (`weak_chance`). `{name}` is the
/// player's name.
struct CastLines {
    skill_id: i32,
    strong: &'static str,
    strong_chance: i32,
    weak: &'static str,
    weak_chance: i32,
}

const ORATOR_FIGHTER_LINES: CastLines = CastLines {
    skill_id: ORATOR_FIGHTER,
    strong: "{name}! I give you the blessing of prophecy!",
    strong_chance: 500,
    weak: "I bestow upon you a blessing!",
    weak_chance: 1,
};
const ORATOR_MAGE_LINES: CastLines = CastLines {
    skill_id: ORATOR_MAGE,
    strong: "{name}! I bestow upon you the authority of the abyss!",
    strong_chance: 500,
    weak: "Herald of the new era, open your eyes!",
    weak_chance: 1,
};
const PREACHER_FIGHTER_LINES: CastLines = CastLines {
    skill_id: PREACHER_FIGHTER,
    strong: "A curse upon you!",
    strong_chance: 500,
    weak: "You don't have any hope! Your end has come!",
    weak_chance: 1,
};
const PREACHER_MAGE_LINES: CastLines = CastLines {
    skill_id: PREACHER_MAGE,
    strong: "{name}! You might as well give up!",
    strong_chance: 500,
    weak: "{name}! You bring an ill wind!",
    weak_chance: 1,
};

pub struct CabaleBuffer;

impl QuestScript for CabaleBuffer {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "CabaleBuffer"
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
        &BUFFERS
    }

    fn spawn_npcs(&self) -> &[i32] {
        &BUFFERS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        ctx.start_script_timer("CABAL_AI", CAST_INTERVAL_MS, npc, 0, true);
        ctx.start_script_timer("TALK", TALK_INTERVAL_MS, npc, 0, true);
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        match name {
            "CABAL_AI" => bless_and_curse(ctx),
            "TALK" => {
                let messages = if ctx.npc_id == PREACHER {
                    &PREACHER_MESSAGES
                } else {
                    &ORATOR_MESSAGES
                };
                let message = messages[ctx.world.roll(messages.len() as i32) as usize];
                ctx.npc_say_text(message);
            }
            _ => {}
        }
    }
}

/// One pass over the players the NPC sees. CT_0 means to stop after one
/// blessing and one curse, but its `continue` skips that check, so every
/// player in reach is served.
fn bless_and_curse(ctx: &mut QuestCtx) {
    let npc = ctx.npc;
    if !ctx.world.objects.contains_id(&npc) {
        return;
    }
    let state = &ctx.world.seven_signs;
    let winner = state.leading_cabal();
    let loser = match winner {
        Cabal::Dawn => Cabal::Dusk,
        Cabal::Dusk => Cabal::Dawn,
        Cabal::None => Cabal::None,
    };
    let players: Vec<i32> = crate::game_loop::space::visible_creatures(ctx.world, npc)
        .into_iter()
        .filter(|oid| ctx.world.objects.has_component::<Player>(oid))
        .collect();
    for player in players {
        if is_invul(ctx.world, player) {
            continue;
        }
        let cabal = ctx.world.seven_signs.player_cabal(player);
        if cabal == Cabal::None {
            continue;
        }
        let mage = is_mage(ctx.world, player);
        let lines = match ctx.npc_id {
            ORATOR if cabal == winner && mage => &ORATOR_MAGE_LINES,
            ORATOR if cabal == winner => &ORATOR_FIGHTER_LINES,
            PREACHER if cabal == loser && mage => &PREACHER_MAGE_LINES,
            PREACHER if cabal == loser => &PREACHER_FIGHTER_LINES,
            _ => continue,
        };
        if cast_on(ctx, player, lines.skill_id) {
            let (line, chance) = if abnormal_level(ctx.world, player, lines.skill_id) == 2 {
                (lines.strong, lines.strong_chance)
            } else {
                (lines.weak, lines.weak_chance)
            };
            if ctx.world.roll(10_000) < chance {
                let name = player_name(ctx.world, player);
                ctx.npc_say_text(&line.replace("{name}", &name));
            }
        }
    }
}

/// CT_0 `handleCast`: a first cast at level 1, then a 5% chance each pass of
/// the level 2 one.
fn cast_on(ctx: &mut QuestCtx, player: i32, skill_id: i32) -> bool {
    if crate::game_loop::helpers::is_dead(ctx.world, player)
        || !within_watch_distance(ctx.world, ctx.npc, player)
    {
        return false;
    }
    let skill_level = match abnormal_level(ctx.world, player, skill_id) {
        0 => 1,
        1 if ctx.world.roll(100) < 5 => 2,
        _ => return false,
    };
    let npc = ctx.npc;
    ctx.npc_cast(npc, player, skill_id, skill_level);
    true
}

/// CT_0 `getAbnormalLevel`: the level of the player's effect from `skill_id`,
/// 0 without one.
fn abnormal_level(world: &World, player: i32, skill_id: i32) -> i32 {
    world
        .objects
        .get_component::<Buffs>(&player)
        .and_then(|buffs| buffs.0.iter().find(|b| b.skill_id == skill_id))
        .map_or(0, |b| b.abnormal_level)
}

fn within_watch_distance(world: &World, npc: i32, player: i32) -> bool {
    let (Some(a), Some(b)) = (
        world.objects.get_component::<Position>(&npc),
        world.objects.get_component::<Position>(&player),
    ) else {
        return false;
    };
    crate::geo::distance::dist3d_xyz(a.x, a.y, a.z, b.x, b.y, b.z) <= WATCH_DISTANCE
}

fn is_invul(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<AdminFlags>(&player)
        .is_some_and(|flags| flags.invul)
}

fn is_mage(world: &World, player: i32) -> bool {
    let class_id = world
        .objects
        .get_component::<Player>(&player)
        .map_or(-1, |p| p.class_id);
    world.data.categories.contains("MAGE_GROUP", class_id)
}

fn player_name(world: &World, player: i32) -> String {
    world
        .objects
        .get_component::<Player>(&player)
        .map(|p| p.name.clone())
        .unwrap_or_default()
}
