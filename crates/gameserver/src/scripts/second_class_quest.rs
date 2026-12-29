//! What the second class change quests (Q211 to Q233) share.

use crate::game_loop::quests::QuestCtx;

const DIMENSIONAL_DIAMOND: i32 = 7562;

/// (class id, diamonds). aCis `SecondClassQuest.DF_REWARD_35`.
const DIAMONDS_BY_CLASS_AT_35: [(i32, i64); 18] = [
    (1, 61),
    (4, 45),
    (7, 128),
    (11, 168),
    (15, 49),
    (19, 61),
    (22, 128),
    (26, 168),
    (29, 49),
    (32, 61),
    (35, 128),
    (39, 168),
    (42, 49),
    (45, 61),
    (47, 61),
    (50, 49),
    (54, 85),
    (56, 85),
];

/// (race id, diamonds). aCis `SecondClassQuest.DF_REWARD_37`.
const DIAMONDS_BY_RACE_AT_37: [(i32, i64); 5] = [(0, 96), (1, 102), (2, 98), (3, 109), (4, 50)];

/// (class id, diamonds). aCis `SecondClassQuest.DF_REWARD_39`.
const DIAMONDS_BY_CLASS_AT_39: [(i32, i64); 18] = [
    (1, 72),
    (4, 104),
    (7, 96),
    (11, 122),
    (15, 60),
    (19, 72),
    (22, 96),
    (26, 122),
    (29, 45),
    (32, 104),
    (35, 96),
    (39, 122),
    (42, 60),
    (45, 64),
    (47, 72),
    (50, 92),
    (54, 82),
    (56, 23),
];

/// Gives the diamonds that come with the first accepted quest of level 35.
/// Returns whether they were given now.
pub fn give_diamonds_of_level_35(ctx: &mut QuestCtx) -> bool {
    let class = ctx.player_class_id();
    give_diamonds_once(ctx, "secondClassChange35", &DIAMONDS_BY_CLASS_AT_35, class)
}

/// Gives the diamonds that come with the first accepted quest of level 37.
/// Returns whether they were given now.
pub fn give_diamonds_of_level_37(ctx: &mut QuestCtx) -> bool {
    let race = ctx.player_race();
    give_diamonds_once(ctx, "secondClassChange37", &DIAMONDS_BY_RACE_AT_37, race)
}

/// Gives the diamonds that come with the first accepted quest of level 39.
/// Returns whether they were given now.
pub fn give_diamonds_of_level_39(ctx: &mut QuestCtx) -> bool {
    let class = ctx.player_class_id();
    give_diamonds_once(ctx, "secondClassChange39", &DIAMONDS_BY_CLASS_AT_39, class)
}

/// `received_mark` is a variable of the character, not of the quest: it stays
/// when the player abandons the quest and takes it again.
fn give_diamonds_once(
    ctx: &mut QuestCtx,
    received_mark: &str,
    amounts: &[(i32, i64)],
    class_or_race: i32,
) -> bool {
    if ctx.player_var(received_mark).is_some() {
        return false;
    }
    let Some(&(_, amount)) = amounts.iter().find(|(id, _)| *id == class_or_race) else {
        return false;
    };
    ctx.set_player_var_int(received_mark, 1);
    ctx.give_items(DIMENSIONAL_DIAMOND, amount);
    true
}

/// Whether the player is close enough to the monster for its death to count.
/// It matters when a servitor or pet kills far away from its owner.
pub fn killer_is_in_range(ctx: &QuestCtx) -> bool {
    ctx.in_party_range(ctx.player, true)
}
