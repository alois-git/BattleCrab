//! `custom/events/Race`: players sign up with a manager in Dion; after five
//! minutes they ride striders to a finish NPC at one of four places, and the
//! first to reach it wins a reward.

use crate::game_loop::admin::mounts::{STRIDER, dismount, mount_player};
use crate::game_loop::combat::death::teleport_player;
use crate::game_loop::helpers::{self, announce_to_all_online};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::Player;
use crate::network::server_packets::{creature_say, radar_control};
use crate::world::World;

pub(crate) const NAME: &str = "Race";
const START_NPC: i32 = 900103;
const STOP_NPC: i32 = 900104;
const STRIDER_NPC: i32 = 12526;

const REGISTER_MINUTES: u64 = 5;
const RACE_MINUTES: u64 = 10;
const START_PLACE: (i32, i32, i32, i32) = (18429, 145861, -3090, 35000);
const START_RANGE: f64 = 500.0;
const FINISH_NAMES: [&str; 4] = [
    "Heretic catacomb enterance",
    "Dion castle bridge",
    "Floran village enterance",
    "Floran fort gate",
];
const FINISH_PLACES: [(i32, i32, i32, i32); 4] = [
    (39177, 144345, -3650, 0),
    (22294, 155892, -2950, 0),
    (16537, 169937, -3500, 0),
    (7644, 150898, -2890, 0),
];
const REWARDS: [(i32, i64); 5] = [
    (6622, 2),  // Giant's Codex
    (1460, 40), // Crystal B-Grade
    (1461, 30), // Crystal A-Grade
    (1462, 20), // Crystal S-Grade
    (1538, 10), // Blessed Scroll of Escape
];

#[derive(Debug, Default)]
pub struct RaceState {
    pub(crate) is_active: bool,
    pub(crate) is_started: bool,
    manager: i32,
    npcs: Vec<i32>,
    pub(crate) players: Vec<i32>,
    /// Kept after the race, as in CT_0, for the admin menu's teleport.
    finish: Option<usize>,
}

fn script_ctx(world: &mut World) -> Option<QuestCtx<'_>> {
    QuestCtx::for_npc(world, 0, Race.name())
}

fn spawn(ctx: &mut QuestCtx, npc_id: i32, (x, y, z, heading): (i32, i32, i32, i32)) -> i32 {
    let npc = ctx
        .add_spawn(npc_id, x, y, z, heading, false, 0)
        .unwrap_or(0);
    if npc != 0 {
        ctx.world.race.npcs.push(npc);
    }
    npc
}

fn is_online(world: &World, player: i32) -> bool {
    helpers::client_for_player(world, player).is_some()
}

fn is_mounted(world: &World, player: i32) -> bool {
    let player = world.objects.get_component::<Player>(&player);
    player.is_some_and(Player::is_mounted)
}

fn whisper(world: &World, player: i32, text: &str) {
    let manager = world.race.manager;
    let name = crate::game_loop::npc::npc_name_or_empty(world, manager);
    let packet = creature_say(manager, crate::enums::ChatType::Whisper, &name, text);
    helpers::send_to_player(world, player, packet);
}

fn add_marker(world: &World, player: i32, (x, y, z, _): (i32, i32, i32, i32)) {
    helpers::send_to_player(world, player, radar_control(2, 2, x, y, z));
    helpers::send_to_player(world, player, radar_control(0, 1, x, y, z));
}

/// `teleToLocation(x, y, z, heading, randomOffset)`.
fn teleport_near(world: &mut World, player: i32, (x, y, z): (i32, i32, i32)) {
    let offset = world.cfg.character.max_offset_on_teleport.max(0);
    let (dx, dy) = if world.cfg.character.offset_on_teleport_enabled && offset > 0 {
        (
            world.roll(offset * 2 + 1) - offset,
            world.roll(offset * 2 + 1) - offset,
        )
    } else {
        (0, 0)
    };
    teleport_player(world, player, x + dx, y + dy, z);
}

/// `Event.eventStart`.
pub(crate) fn event_start(world: &mut World) -> bool {
    if world.race.is_active {
        return false;
    }
    if !world.cfg.general.custom_npc_data {
        tracing::info!("{NAME}: Event can't be started, because custom npc table is disabled!");
        return false;
    }
    world.race.is_active = true;
    let Some(mut ctx) = script_ctx(world) else {
        return false;
    };
    let manager = spawn(&mut ctx, START_NPC, START_PLACE);
    ctx.world.race.manager = manager;
    announce_to_all_online(ctx.world, "* Race Event started! *");
    announce_to_all_online(
        ctx.world,
        &format!(
            "Visit Event Manager in Dion village and signup, you have {REGISTER_MINUTES} min before Race Start..."
        ),
    );
    ctx.start_script_timer("START_RACE", REGISTER_MINUTES * 60_000, 0, 0, false);
    true
}

fn start_race(ctx: &mut QuestCtx) {
    if ctx.world.race.players.is_empty() {
        announce_to_all_online(ctx.world, "Race aborted, nobody signup.");
        event_stop(ctx.world);
        return;
    }
    ctx.world.race.is_started = true;
    announce_to_all_online(ctx.world, "Race started!");
    let finish = ctx.roll_range(0, FINISH_PLACES.len() as i32 - 1) as usize;
    ctx.world.race.finish = Some(finish);
    let place = FINISH_PLACES[finish];
    spawn(ctx, STOP_NPC, place);
    let manager = ctx.world.race.manager;
    for player in ctx.world.race.players.clone() {
        if !is_online(ctx.world, player) {
            continue;
        }
        if crate::geo::distance::within_2d(ctx.world, player, manager, START_RANGE) {
            let text = format!(
                "Race started! Go find Finish NPC as fast as you can... He is located near {}",
                FINISH_NAMES[finish]
            );
            whisper(ctx.world, player, &text);
            if !is_mounted(ctx.world, player) {
                mount_player(ctx.world, player, STRIDER_NPC, STRIDER);
            }
            add_marker(ctx.world, player, place);
        } else {
            let text =
                "I told you stay near me right? Distance was too high, you are excluded from race";
            whisper(ctx.world, player, text);
            ctx.world.race.players.retain(|&p| p != player);
        }
    }
    ctx.start_script_timer("TIME_UP", RACE_MINUTES * 60_000, 0, 0, false);
}

/// `Event.eventStop`.
pub(crate) fn event_stop(world: &mut World) -> bool {
    if !world.race.is_active {
        return false;
    }
    world.race.is_active = false;
    world.race.is_started = false;
    let Some(mut ctx) = script_ctx(world) else {
        return false;
    };
    ctx.cancel_script_timers("START_RACE");
    ctx.cancel_script_timers("TIME_UP");
    let manager = ctx.world.race.manager;
    let start = ctx
        .object_pos(manager)
        .unwrap_or((START_PLACE.0, START_PLACE.1, START_PLACE.2));
    for player in std::mem::take(&mut ctx.world.race.players) {
        if is_online(ctx.world, player) {
            dismount(ctx.world, player);
            teleport_near(ctx.world, player, start);
        }
    }
    for npc in std::mem::take(&mut ctx.world.race.npcs) {
        ctx.delete_npc_oid(npc);
    }
    announce_to_all_online(ctx.world, "* Race Event finished *");
    true
}

/// `Event.eventBypass`, from `//event_bypass Race <bypass>`.
pub(crate) fn event_bypass(world: &mut World, client_id: u32, player: i32, bypass: &str) {
    if let Some(number) = bypass.strip_prefix("tele") {
        let Ok(number) = number.parse::<i32>() else {
            let usage = "Usage: //event_bypass <eventname> <bypass>";
            helpers::send_message(world, client_id, usage);
            return;
        };
        let (x, y, z) = match world.race.finish {
            Some(finish) if number > 0 => {
                let (x, y, z, _) = FINISH_PLACES[finish];
                (x, y, z)
            }
            _ => (START_PLACE.0, START_PLACE.1, START_PLACE.2),
        };
        teleport_player(world, player, x, y, z);
    }
    let Some(mut ctx) = QuestCtx::for_npc(world, 0, Race.name()) else {
        return;
    };
    ctx.retarget(player);
    ctx.show_result("admin_menu.htm");
}

fn win_race(ctx: &mut QuestCtx) {
    let (item_id, count) = REWARDS[ctx.roll(REWARDS.len() as i32 - 1) as usize];
    ctx.give_items(item_id, count);
    let name = ctx
        .world
        .objects
        .get_component::<Player>(&ctx.player)
        .map(|p| p.name.clone())
        .unwrap_or_default();
    announce_to_all_online(ctx.world, &format!("{name} is a winner!"));
    event_stop(ctx.world);
}

pub struct Race;

impl QuestScript for Race {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        NAME
    }
    fn html_dir(&self) -> &'static str {
        "custom/events/Race"
    }
    fn start_npcs(&self) -> &[i32] {
        &[START_NPC, STOP_NPC]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[START_NPC, STOP_NPC]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[START_NPC, STOP_NPC]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let state = &ctx.world.race;
        let is_racing = u8::from(state.players.contains(&ctx.player));
        let page = match ctx.npc_id {
            START_NPC if state.is_started => format!("{START_NPC}-started-{is_racing}.htm"),
            START_NPC => format!("{START_NPC}-{is_racing}.htm"),
            STOP_NPC if state.is_started => format!("{STOP_NPC}-{is_racing}.htm"),
            npc_id => format!("{npc_id}.htm"),
        };
        Some(page)
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let player = ctx.player;
        let page = match event.to_ascii_lowercase().as_str() {
            "showfinish" => {
                if let Some(finish) = ctx.world.race.finish {
                    add_marker(ctx.world, player, FINISH_PLACES[finish]);
                }
                return None;
            }
            "signup" if ctx.world.race.players.contains(&player) => "900103-onlist.htm",
            "signup" => {
                ctx.world.race.players.push(player);
                "900103-signup.htm"
            }
            "quit" => {
                dismount(ctx.world, player);
                ctx.world.race.players.retain(|&p| p != player);
                "900103-quit.htm"
            }
            "finish" if is_mounted(ctx.world, player) => {
                win_race(ctx);
                "900104-winner.htm"
            }
            "finish" => "900104-notrans.htm",
            _ => return None,
        };
        Some(page.to_string())
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        match name {
            "START_RACE" => start_race(ctx),
            "TIME_UP" => {
                announce_to_all_online(ctx.world, "Time up, nobody wins!");
                event_stop(ctx.world);
            }
            _ => {}
        }
    }
}
