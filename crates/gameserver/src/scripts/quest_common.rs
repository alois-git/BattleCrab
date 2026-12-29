//! Mechanics shared by more than one quest script.

use crate::game_loop::quests::QuestCtx;

const LAST_ATTACKER: &str = "lastAttacker";

/// Script value meaning "still qualifies": right weapon, one attacker.
pub const TAG_QUALIFIED: i32 = 1;
/// The kill is disqualified and stays so.
pub const TAG_DISQUALIFIED: i32 = 2;

/// Marks a monster for the player who fights it alone with the right weapon. The class path
/// quests use it.
///
/// The first hit decides. If the attacker holds one of `weapons`, the monster is qualified.
/// It stops being qualified for good when the weapon is wrong later or another player joins
/// in. Only a qualified monster pays when it dies.
///
/// Returns true if this was the first hit and it qualified.
pub fn tag_attacker_with_weapon(ctx: &mut QuestCtx, weapons: &[i32]) -> bool {
    if !ctx.has_qs() || !ctx.is_started() {
        return false;
    }
    let holding = weapons.contains(&ctx.equipped_weapon_id());
    match ctx.npc_script_value() {
        0 => {
            let attacker = ctx.player;
            ctx.set_npc_var_int(LAST_ATTACKER, attacker);
            if holding {
                ctx.set_npc_script_value(TAG_QUALIFIED);
                return true;
            }
            ctx.set_npc_script_value(TAG_DISQUALIFIED);
        }
        // Wrong weapon now, or a second player joined in.
        TAG_QUALIFIED if !holding || ctx.npc_var_int(LAST_ATTACKER) != ctx.player => {
            ctx.set_npc_script_value(TAG_DISQUALIFIED);
        }
        _ => {}
    }
    false
}

/// Whether the killed monster was tagged, which the quests above need for a reward.
pub fn is_tag_qualified(ctx: &QuestCtx) -> bool {
    ctx.npc_script_value() == TAG_QUALIFIED
}

/// Rolls once out of 100 and returns the first entry whose threshold is above the roll. The
/// table drops nothing if the roll is above every threshold.
pub fn roll_drop_table<T: Copy>(ctx: &mut QuestCtx, table: &[(T, i32)]) -> Option<T> {
    let roll = ctx.roll(100);
    table
        .iter()
        .find(|&&(_, threshold)| roll < threshold)
        .map(|&(payload, _)| payload)
}
