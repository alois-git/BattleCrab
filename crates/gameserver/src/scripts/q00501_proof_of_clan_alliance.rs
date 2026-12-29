//! Quest 501: Proof of Clan Alliance, as in aCis and C4.
//!
//! The leader of a level 3 clan earns the Proof of Alliance, which raises the clan to level
//! 4, with the help of the members. The leader's `state` variable goes from 1 to 6:
//!
//! - 2: members bring three Symbols of Loyalty from the Statue of Offering.
//! - 3: Kalis poisons the leader. Members hunt the three herbs and win the Blood of Eva in
//!   Athrea's chest game (4 and 5).
//! - 6: Kalis cures the leader for the herbs and the blood.
//!
//! Members trade the items to the leader. If the poison ends first, Kalis starts over at 1.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const SIR_KRISTOF_RODEMAI: i32 = 30756;
const STATUE_OF_OFFERING: i32 = 30757;
const ATHREA: i32 = 30758;
const KALIS: i32 = 30759;
// Monsters
const VANOR_SILENOS_SHAMAN: i32 = 20685;
const HARIT_LIZARDMAN_SHAMAN: i32 = 20644;
const OEL_MAHUM_WITCH_DOCTOR: i32 = 20576;
// Chests
const BOX_OF_ATHREA_1: i32 = 27173;
const BOX_OF_ATHREA_2: i32 = 27174;
const BOX_OF_ATHREA_3: i32 = 27175;
const BOX_OF_ATHREA_4: i32 = 27176;
const BOX_OF_ATHREA_5: i32 = 27177;
// Items
const ADENA: i32 = 57;
const POTION_OF_RECOVERY: i32 = 3889;
// Quest Items
const HERB_OF_HARIT: i32 = 3832;
const HERB_OF_VANOR: i32 = 3833;
const HERB_OF_OEL_MAHUM: i32 = 3834;
const BLOOD_OF_EVA: i32 = 3835;
const ATHREAS_COIN: i32 = 3836;
const SYMBOL_OF_LOYALTY: i32 = 3837;
const VOUCHER_OF_FAITH: i32 = 3873;
const ANTIDOTE_RECIPE_LIST: i32 = 3872;
// Reward
const PROOF_OF_ALLIANCE: i32 = 3874;
/// Each herb monster and its herb.
const HERB_OF_MONSTER: [(i32, i32); 3] = [
    (VANOR_SILENOS_SHAMAN, HERB_OF_VANOR),
    (HARIT_LIZARDMAN_SHAMAN, HERB_OF_HARIT),
    (OEL_MAHUM_WITCH_DOCTOR, HERB_OF_OEL_MAHUM),
];

// Chests spawns
const CHESTS_SPAWN: [(i32, i32, i32); 16] = [
    (102273, 103433, -3512),
    (102190, 103379, -3524),
    (102107, 103325, -3533),
    (102024, 103271, -3500),
    (102327, 103350, -3511),
    (102244, 103296, -3518),
    (102161, 103242, -3529),
    (102078, 103188, -3500),
    (102381, 103267, -3538),
    (102298, 103213, -3532),
    (102215, 103159, -3520),
    (102132, 103105, -3513),
    (102435, 103184, -3515),
    (102352, 103130, -3522),
    (102269, 103076, -3533),
    (102186, 103022, -3541),
];
const CHEST_IDS: [i32; 5] = [
    BOX_OF_ATHREA_1,
    BOX_OF_ATHREA_2,
    BOX_OF_ATHREA_3,
    BOX_OF_ATHREA_4,
    BOX_OF_ATHREA_5,
];

/// Poison of Death, Kalis's poison on the leader (`FATAL_POISON`).
const POISON_OF_DEATH: i32 = 4082;
/// "Die! You fool!", the statue's answer to an unlucky offering.
const DIE_YOU_FOOL: i32 = 4083;

const CHEST_LIFE_MS: u64 = 300_000;
/// Athrea sets up new chests once no more than this many are left.
const MAX_CHESTS_LEFT: usize = 2;
const BINGOS_NEEDED: i32 = 4;
const SYMBOLS_NEEDED: i64 = 3;
const MIN_OFFERING_LEVEL: i32 = 40;

fn is_poisoned(ctx: &QuestCtx) -> bool {
    ctx.has_abnormal_type(ctx.player, "FATAL_POISON")
}

/// Runs `f` with the clan leader as the acting player. Returns `None` when the leader is
/// offline or does not have this quest.
fn with_leader<R>(ctx: &mut QuestCtx, f: impl FnOnce(&mut QuestCtx) -> R) -> Option<R> {
    let leader = ctx.online_clan_leader()?;
    let me = ctx.retarget(leader);
    let result = ctx.has_qs().then(|| f(ctx));
    ctx.retarget(me);
    result
}

fn leader_state(ctx: &mut QuestCtx) -> i32 {
    with_leader(ctx, |leader| leader.get_int("state")).unwrap_or(0)
}

/// The statue remembers who offered, until that player logs in again.
fn offering_key(ctx: &QuestCtx) -> String {
    format!("offering_of_{}", ctx.player)
}

fn has_offered(ctx: &QuestCtx) -> bool {
    ctx.npc_var_int(&offering_key(ctx)) == ctx.client_id as i32
}

fn give_symbol(ctx: &mut QuestCtx) {
    let session = ctx.client_id as i32;
    ctx.set_npc_var_int(&offering_key(ctx), session);
    ctx.give_items(SYMBOL_OF_LOYALTY, 1);
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
}

fn chests_left(ctx: &QuestCtx) -> usize {
    CHEST_IDS
        .iter()
        .map(|&chest| ctx.living_npc_count(chest))
        .sum()
}

/// Older saved data can hold a quest that an offering started for a member. That member
/// could never take it as a leader, so it is removed.
fn forget_start_by_offering(ctx: &mut QuestCtx) {
    if ctx.is_started() && ctx.get_int("state") == 0 {
        ctx.unset("symbol");
        ctx.set_state(state::CREATED);
    }
}

pub struct Q00501ProofOfClanAlliance;

impl QuestScript for Q00501ProofOfClanAlliance {
    fn id(&self) -> i32 {
        501
    }

    fn name(&self) -> &'static str {
        "Q00501_ProofOfClanAlliance"
    }

    fn description(&self) -> &'static str {
        "Proof of Clan Alliance"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00501_ProofOfClanAlliance"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SIR_KRISTOF_RODEMAI, KALIS, STATUE_OF_OFFERING, ATHREA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SIR_KRISTOF_RODEMAI, KALIS, STATUE_OF_OFFERING, ATHREA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            VANOR_SILENOS_SHAMAN,
            HARIT_LIZARDMAN_SHAMAN,
            OEL_MAHUM_WITCH_DOCTOR,
            BOX_OF_ATHREA_1,
            BOX_OF_ATHREA_2,
            BOX_OF_ATHREA_3,
            BOX_OF_ATHREA_4,
            BOX_OF_ATHREA_5,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            HERB_OF_HARIT,
            HERB_OF_VANOR,
            HERB_OF_OEL_MAHUM,
            BLOOD_OF_EVA,
            ATHREAS_COIN,
            SYMBOL_OF_LOYALTY,
            VOUCHER_OF_FAITH,
            ANTIDOTE_RECIPE_LIST,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30756-07.htm" => {
                if ctx.is_created() && ctx.is_clan_leader() && ctx.clan_level() == 3 {
                    ctx.start_quest();
                    ctx.set_var("state", "1");
                }
            }
            "30759-03.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.set_var("state", "2");
                }
            }
            "30759-07.htm" => {
                let before_the_poison = matches!(ctx.get_int("state"), 1 | 2);
                if !before_the_poison
                    || ctx.quest_items_count(SYMBOL_OF_LOYALTY) < SYMBOLS_NEEDED
                    || is_poisoned(ctx)
                {
                    return None;
                }
                ctx.set_cond(3, true);
                ctx.set_var("state", "3");
                ctx.take_items(SYMBOL_OF_LOYALTY, -1);
                ctx.give_items(ANTIDOTE_RECIPE_LIST, 1);
                let (npc, player) = (ctx.npc, ctx.player);
                ctx.apply_skill_effects(npc, player, POISON_OF_DEATH, 1);
            }
            "30757-03.htm" => {
                if leader_state(ctx) != 2
                    || ctx.is_clan_leader()
                    || ctx.player_level() < MIN_OFFERING_LEVEL
                    || has_offered(ctx)
                {
                    return None;
                }
                if ctx.roll(10) > 5 {
                    give_symbol(ctx);
                    htmltext = "30757-04.htm".into();
                } else {
                    let (npc, player) = (ctx.npc, ctx.player);
                    ctx.npc_cast(npc, player, DIE_YOU_FOOL, 1);
                    ctx.start_script_timer("die", 4000, npc, player, false);
                }
            }
            "30758-03.htm" => {
                if !matches!(leader_state(ctx), 3 | 4) {
                    return None;
                }
                if chests_left(ctx) > MAX_CHESTS_LEFT {
                    return Some("30758-03a.htm".into());
                }
                let clan_id = ctx.player_clan_id()?;
                with_leader(ctx, |leader| {
                    leader.set_var("state", "4");
                    leader.set_var("bingo", "0");
                    leader.set_var("chests", "0");
                });
                for (x, y, z) in CHESTS_SPAWN {
                    let chest_id = CHEST_IDS[ctx.roll(CHEST_IDS.len() as i32) as usize];
                    if let Some(chest) = ctx.add_spawn(chest_id, x, y, z, 0, false, CHEST_LIFE_MS) {
                        ctx.set_script_value_of(chest, clan_id);
                    }
                }
            }
            "30758-07.htm" => {
                if leader_state(ctx) != 4 {
                    return None;
                }
                if ctx.quest_items_count(ADENA) < 10_000 {
                    htmltext = "30758-06.htm".into();
                } else if chests_left(ctx) <= MAX_CHESTS_LEFT {
                    ctx.take_items(ADENA, 10_000);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    /// A failed offering gives the symbol only for the member's death.
    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name == "die" && ctx.is_oid_dead(ctx.player) && !has_offered(ctx) {
            give_symbol(ctx);
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        forget_start_by_offering(ctx);
        let page = match ctx.npc_id {
            SIR_KRISTOF_RODEMAI => rodemai_talk(ctx),
            KALIS => kalis_talk(ctx),
            STATUE_OF_OFFERING => statue_talk(ctx),
            ATHREA => athrea_talk(ctx),
            _ => None,
        };
        Some(page.map_or_else(|| ctx.no_quest_html(), str::to_string))
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let leader_state = leader_state(ctx);
        let npc_id = ctx.npc_id;
        if let Some(&(_, herb)) = HERB_OF_MONSTER
            .iter()
            .find(|(monster, _)| *monster == npc_id)
        {
            if (3..6).contains(&leader_state) && ctx.roll(10) == 1 {
                ctx.give_items(herb, 1);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        } else if leader_state == 4 && ctx.player_clan_id() == Some(ctx.npc_script_value()) {
            open_chest(ctx);
        }
    }
}

/// One chest in four is a bingo, and the last ones are when they are needed to
/// reach four.
fn open_chest(ctx: &mut QuestCtx) {
    let Some((chests, bingo)) = with_leader(ctx, |leader| {
        (leader.get_int("chests"), leader.get_int("bingo"))
    }) else {
        return;
    };
    if bingo < BINGOS_NEEDED && (chests == 12 + bingo || ctx.roll(4) == 0) {
        ctx.npc_say_text("##########Bingo!##########");
        with_leader(ctx, |leader| {
            leader.set_var("bingo", (bingo + 1).to_string())
        });
    }
    with_leader(ctx, |leader| {
        leader.set_var("chests", (chests + 1).to_string())
    });
}

fn rodemai_talk(ctx: &mut QuestCtx) -> Option<&'static str> {
    if ctx.is_started() {
        if ctx.get_int("state") != 6 || !ctx.has_quest_items(&[VOUCHER_OF_FAITH]) {
            return Some("30756-10.htm");
        }
        ctx.add_exp_and_sp(0, 120_000);
        ctx.take_items(VOUCHER_OF_FAITH, -1);
        ctx.give_items(PROOF_OF_ALLIANCE, 1);
        ctx.exit_quest(true, true);
        return Some("30756-09.htm");
    }
    if !ctx.is_clan_leader() {
        return Some("30756-05.htm");
    }
    Some(match ctx.clan_level() {
        ..3 => "30756-01.htm",
        3 if ctx.has_quest_items(&[PROOF_OF_ALLIANCE]) => "30756-03.htm",
        3 => "30756-04.htm",
        _ => "30756-02.htm",
    })
}

fn statue_talk(ctx: &mut QuestCtx) -> Option<&'static str> {
    match leader_state(ctx) {
        0 => Some("30757-06.htm"),
        2 if ctx.is_clan_leader() => Some("30757-01a.htm"),
        2 if ctx.player_level() < MIN_OFFERING_LEVEL => Some("30757-02.htm"),
        2 if has_offered(ctx) => Some("30757-01b.htm"),
        2 => Some("30757-01.htm"),
        _ => None,
    }
}

fn athrea_talk(ctx: &mut QuestCtx) -> Option<&'static str> {
    match leader_state(ctx) {
        3 => {
            let may_play = with_leader(ctx, |leader| {
                leader.has_quest_items(&[ANTIDOTE_RECIPE_LIST])
                    && !leader.has_quest_items(&[BLOOD_OF_EVA])
            });
            (may_play == Some(true)).then_some("30758-01.htm")
        }
        4 => {
            if with_leader(ctx, |leader| leader.get_int("bingo")).unwrap_or(0) < BINGOS_NEEDED {
                return Some("30758-05.htm");
            }
            with_leader(ctx, |leader| {
                leader.set_var("state", "5");
                leader.unset("chests");
                leader.unset("bingo");
            });
            ctx.give_items(BLOOD_OF_EVA, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            Some("30758-08.htm")
        }
        5 => Some("30758-09.htm"),
        _ => None,
    }
}

fn kalis_talk(ctx: &mut QuestCtx) -> Option<&'static str> {
    if !ctx.is_started() {
        let helps_the_leader = !ctx.is_clan_leader() && leader_state(ctx) > 0;
        return helps_the_leader.then_some("30759-12.htm");
    }
    let has_symbols = ctx.quest_items_count(SYMBOL_OF_LOYALTY) >= SYMBOLS_NEEDED;
    match ctx.get_int("state") {
        1 | 2 if has_symbols && !is_poisoned(ctx) => Some("30759-06.htm"),
        1 => Some("30759-01.htm"),
        2 => Some("30759-05.htm"),
        3..=5 if !is_poisoned(ctx) => {
            ctx.set_cond(1, false);
            ctx.set_var("state", "1");
            ctx.take_items(ANTIDOTE_RECIPE_LIST, -1);
            Some("30759-09.htm")
        }
        // Blood of Eva kept from an earlier try counts, so any of the three steps will do.
        3..=5
            if ctx.has_quest_items(&[
                HERB_OF_HARIT,
                HERB_OF_VANOR,
                HERB_OF_OEL_MAHUM,
                BLOOD_OF_EVA,
            ]) =>
        {
            ctx.set_cond(4, true);
            ctx.set_var("state", "6");
            for item in [
                ANTIDOTE_RECIPE_LIST,
                HERB_OF_HARIT,
                HERB_OF_VANOR,
                HERB_OF_OEL_MAHUM,
                BLOOD_OF_EVA,
            ] {
                ctx.take_items(item, -1);
            }
            ctx.give_items(VOUCHER_OF_FAITH, 1);
            ctx.give_items(POTION_OF_RECOVERY, 1);
            Some("30759-08.htm")
        }
        3..=5 => Some("30759-10.htm"),
        6 => Some("30759-11.htm"),
        _ => None,
    }
}
