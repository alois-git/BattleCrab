//! The Olympiad Buffer (36402). Two of them stand in each arena.
//!
//! Before the match a competitor may take five buffs from a list of nine. The NPC counts
//! them in its script value and disappears five seconds after the fifth.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::skills;

pub struct OlyBuffer;

/// `OlyBuffer.OLYMPIAD_BUFFER`.
const OLYMPIAD_BUFFER: i32 = 36402;
const NPCS: &[i32] = &[OLYMPIAD_BUFFER];

/// The buffs in the order of the `giveBuff;<n>` buttons. The levels are not the skills'
/// maximum.
const ALLOWED_BUFFS: &[(i32, i32)] = &[
    (1086, 1), // Haste — Atk. Spd. +15%
    (1085, 1), // Acumen — Casting Spd. +15%
    (1204, 1), // Wind Walk — Speed +20
    (1068, 1), // Might — P. Atk. +8%
    (1040, 1), // Shield — P. Def. +8%
    (1036, 1), // Magic Barrier — M. Def. +23%
    (1045, 1), // Blessed Body — Max HP +10%
    (1048, 1), // Blessed Soul — Max MP +10%
    (1062, 1), // Berserker Spirit
];

/// How many buffs a player gets from one buffer.
const MAX_BUFFS: i32 = 5;

const DELETE_DELAY_MS: u64 = 5000;

impl QuestScript for OlyBuffer {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "OlyBuffer"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/OlyBuffer"
    }
    fn start_npcs(&self) -> &[i32] {
        NPCS
    }
    fn talk_npcs(&self) -> &[i32] {
        NPCS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        NPCS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// Shows the menu while the buffer has buffs left. After the fifth it shows no window.
    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        (ctx.npc_script_value() < MAX_BUFFS).then(|| "OlyBuffer-index.html".to_string())
    }

    /// `giveBuff;<index>` casts that buff on the player. The fifth one also makes the
    /// buffer disappear.
    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let index = event.strip_prefix("giveBuff;")?;
        if ctx.npc_script_value() >= MAX_BUFFS {
            return None;
        }
        // A wrong index grants nothing.
        let &(skill_id, level) = index
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|i| ALLOWED_BUFFS.get(i))?;

        ctx.set_npc_script_value(ctx.npc_script_value() + 1);
        let (npc_oid, player_oid) = (ctx.npc, ctx.player);
        // The cast is only shown. The buff takes effect at once and cannot be interrupted.
        ctx.cast_visual_at(npc_oid, player_oid, skill_id, level, 0);
        if let Some(skill) = skills::skill_by_id(ctx.world, skill_id, level) {
            skills::effects::apply_skill_effects(ctx.world, npc_oid, player_oid, &skill);
        }

        let mut page = "OlyBuffer-afterBuff.html";
        if ctx.npc_script_value() >= MAX_BUFFS {
            page = "OlyBuffer-noMore.html";
            ctx.schedule_despawn(npc_oid, DELETE_DELAY_MS);
        }
        Some(page.to_string())
    }
}
