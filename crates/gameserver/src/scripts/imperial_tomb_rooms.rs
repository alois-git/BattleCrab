//! CT_0 `ai/areas/ImperialTomb/ImperialTombRooms`: the rooms of the Imperial
//! Tomb refill the way the retail makers did. Groups are named after them,
//! `godard14_<room>_<maker>`.
//!
//! - Rooms 05-08: killing the unique Soldier Scarab fills the room's second
//!   maker.
//! - Rooms 09-11: each death fills one of the three makers at random, after
//!   the delay of the dead one's maker.
//! - Rooms 12-14: the first maker refills seven times, then the elite second
//!   maker comes; its deaths start the seven again.
//! - Rooms 18-20: the first maker stands only while the Seer of Blood is
//!   dead.

use crate::game_loop::npc::spawn_scripts;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use std::collections::HashMap;
use std::sync::Mutex;

const SOLDIER_SCARAB: i32 = 21399;
const SEER_OF_BLOOD: i32 = 21434;
const RANDOM_ROOM_NPCS: [i32; 5] = [
    21400, // Hexa Beetle
    21408, // Royal Guard of Empire
    21409, // Royal Guard of Empire
    21410, // Guardian Scarab
    21411, // Guardian Scarab
];
const SERIAL_ROOM_NPCS: [i32; 7] = [
    21401, // Hexa Beetle
    21406, // Knight of Empire
    21407, // Knight of Empire
    21416, // Imperial Commander
    21417, // Imperial Commander
    21424, // Ashkenas
    21432, // Chakram Beetle
];
const KILL_NPCS: [i32; 14] = {
    let mut ids = [SOLDIER_SCARAB; 14];
    ids[1] = SEER_OF_BLOOD;
    let mut i = 0;
    while i < RANDOM_ROOM_NPCS.len() {
        ids[2 + i] = RANDOM_ROOM_NPCS[i];
        i += 1;
    }
    let mut j = 0;
    while j < SERIAL_ROOM_NPCS.len() {
        ids[2 + i + j] = SERIAL_ROOM_NPCS[j];
        j += 1;
    }
    ids
};

const MAKER_PREFIX: &str = "godard14_";
const FIRST_MAKER: &str = "_01";
const SECOND_MAKER: &str = "_02";
const THIRD_MAKER: &str = "_03";
const FILL_EVENT: &str = "FILL_";
const SIBLING_MAKERS: i32 = 3;
const SERIAL_LOOPS: u32 = 7;
const SERIAL_DELAY_MS: u64 = 40_000;
const FIRST_MAKER_DELAY_MS: u64 = 60_000;
const SECOND_MAKER_DELAY_MS: u64 = 45_000;
const THIRD_MAKER_DELAY_MS: u64 = 35_000;

const UNIQUE_ROOMS: [&str; 4] = ["05", "06", "07", "08"];
const RANDOM_ROOMS: [&str; 3] = ["09", "10", "11"];
const SERIAL_ROOMS: [&str; 3] = ["12", "13", "14"];
const SEER_ROOMS: [&str; 3] = ["18", "19", "20"];

#[derive(Default)]
pub struct ImperialTombRooms {
    /// Serial room → refills of its first maker left before the elites.
    serial_loops: Mutex<HashMap<String, u32>>,
}

impl QuestScript for ImperialTombRooms {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "ImperialTombRooms"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/ImperialTomb"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }
    fn spawn_npcs(&self) -> &[i32] {
        &[SEER_OF_BLOOD]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if let Some(group) = name.strip_prefix(FILL_EVENT) {
            spawn_scripts::fill_group_named(ctx.world, group);
        }
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        if let Some(room) = room_of(ctx, ctx.npc, &SEER_ROOMS) {
            spawn_scripts::despawn_group_named(
                ctx.world,
                &format!("{MAKER_PREFIX}{room}{FIRST_MAKER}"),
            );
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(group) = spawn_scripts::group_name_of(ctx.world, ctx.npc).map(str::to_owned)
        else {
            // The uniques stand at the first level of their room, outside any
            // group.
            let filled_maker = match ctx.npc_id {
                SOLDIER_SCARAB => {
                    room_of(ctx, ctx.npc, &UNIQUE_ROOMS).map(|room| (room, SECOND_MAKER))
                }
                SEER_OF_BLOOD => room_of(ctx, ctx.npc, &SEER_ROOMS).map(|room| (room, FIRST_MAKER)),
                _ => None,
            };
            if let Some((room, maker)) = filled_maker {
                spawn_scripts::fill_group_named(ctx.world, &format!("{MAKER_PREFIX}{room}{maker}"));
            }
            return;
        };
        let Some(room_and_maker) = group.strip_prefix(MAKER_PREFIX) else {
            return;
        };
        let Some(maker_start) = room_and_maker.len().checked_sub(FIRST_MAKER.len()) else {
            return;
        };
        let (room, maker) = room_and_maker.split_at(maker_start);
        if RANDOM_ROOMS.contains(&room) {
            // The dead asks one of the three siblings to fill up, after the
            // delay of its own maker.
            let sibling = ctx.roll(SIBLING_MAKERS) + 1;
            let timer = format!("{FILL_EVENT}{MAKER_PREFIX}{room}_0{sibling}");
            ctx.start_script_timer(&timer, maker_delay_ms(maker), 0, 0, false);
        } else if SERIAL_ROOMS.contains(&room) {
            let next_maker = if maker == FIRST_MAKER {
                let mut serial_loops = self
                    .serial_loops
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                let loops = serial_loops.entry(room.to_owned()).or_insert(SERIAL_LOOPS);
                if *loops > 0 {
                    *loops -= 1;
                    FIRST_MAKER
                } else {
                    SECOND_MAKER
                }
            } else {
                // An elite death rearms the seven and fills the first maker
                // again.
                self.serial_loops
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .insert(room.to_owned(), SERIAL_LOOPS);
                FIRST_MAKER
            };
            let timer = format!("{FILL_EVENT}{MAKER_PREFIX}{room}{next_maker}");
            ctx.start_script_timer(&timer, SERIAL_DELAY_MS, 0, 0, false);
        }
    }
}

/// The room of an NPC's spawn, the last two characters of its name, when it
/// is one of `rooms`.
fn room_of(ctx: &QuestCtx, npc: i32, rooms: &[&str]) -> Option<String> {
    let spawn_name = spawn_scripts::spawn_name_of(ctx.world, npc)?;
    let room = spawn_name.get(spawn_name.len().checked_sub(2)?..)?;
    rooms.contains(&room).then(|| room.to_owned())
}

fn maker_delay_ms(maker: &str) -> u64 {
    match maker {
        SECOND_MAKER => SECOND_MAKER_DELAY_MS,
        THIRD_MAKER => THIRD_MAKER_DELAY_MS,
        _ => FIRST_MAKER_DELAY_MS,
    }
}
