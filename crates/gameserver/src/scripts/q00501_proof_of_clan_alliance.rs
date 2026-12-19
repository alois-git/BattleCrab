//! Proof of Clan Alliance (501) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00501_ProofOfClanAlliance/Q00501_ProofOfClanAlliance.java`.
//!
//! The leader of a level-3 clan earns the Proof of Alliance (needed to found
//! an alliance) with the members' help. The leader's quest `state` var walks
//! 1 to 6: members bring three Symbols of Loyalty from the Statue of
//! Offering (2), Kalis poisons the leader (3) while members hunt the three
//! herbs and win the Blood of Eva in Athrea's chest game (4–5), and Kalis
//! cures the leader for the herbs and the blood (6). Members trade the
//! items to the leader.

use std::sync::atomic::{AtomicBool, Ordering};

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
// Quest variables
const NEED_HARIT: &str = "need_harit";
const NEED_VANOR: &str = "need_vanor";
const NEED_OEL: &str = "need_oel";

/// Each herb monster, its herb, and the leader's var that says the herb is
/// still needed.
const DROP: [(i32, i32, &str); 3] = [
    (VANOR_SILENOS_SHAMAN, HERB_OF_VANOR, NEED_VANOR),
    (HARIT_LIZARDMAN_SHAMAN, HERB_OF_HARIT, NEED_HARIT),
    (OEL_MAHUM_WITCH_DOCTOR, HERB_OF_OEL_MAHUM, NEED_OEL),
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
const CHEST_IDS: [i32; 5] = [BOX_OF_ATHREA_1, BOX_OF_ATHREA_2, BOX_OF_ATHREA_3, BOX_OF_ATHREA_4, BOX_OF_ATHREA_5];

/// Poison of Death, Kalis's poison on the leader (`FATAL_POISON`).
const POISON_OF_DEATH: i32 = 4082;
/// "Die! You fool!", the statue's answer to an unlucky offering.
const DIE_YOU_FOOL: i32 = 4083;

/// Java's static `_isSpawned`: Athrea's chests are out (for every clan).
static IS_SPAWNED: AtomicBool = AtomicBool::new(false);

/// Q501's `hasAbnormal`: the player carries the Poison of Death.
fn has_abnormal(ctx: &QuestCtx, oid: i32) -> bool {
    ctx.has_abnormal_type(oid, "FATAL_POISON")
}

/// Run `f` with the ctx pointed at the clan leader's quest state (Q501's own
/// `getClanLeaderQuestState`); `None` when the leader is offline or has no
/// state for this quest (Java's null).
fn with_leader<R>(ctx: &mut QuestCtx, f: impl FnOnce(&mut QuestCtx) -> R) -> Option<R> {
    let leader = ctx.online_clan_leader()?;
    let me = ctx.retarget(leader);
    let result = ctx.has_qs().then(|| f(ctx));
    ctx.retarget(me);
    result
}

/// The leader's `symbols` var + 1, and the member's Symbol of Loyalty.
fn give_symbol(ctx: &mut QuestCtx) {
    let Some(()) = with_leader(ctx, |_| ()) else {
        return;
    };
    ctx.set_state(state::STARTED);
    ctx.set_var("symbol", "1");
    with_leader(ctx, |cl| {
        let symbols = cl.get_int("symbols");
        cl.set_var("symbols", (symbols + 1).to_string());
    });
    ctx.give_items(SYMBOL_OF_LOYALTY, 1);
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ACCEPT);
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
        &[SIR_KRISTOF_RODEMAI, STATUE_OF_OFFERING]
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
                if ctx.is_cond(2) && ctx.quest_items_count(SYMBOL_OF_LOYALTY) >= 3 {
                    ctx.set_cond(3, true);
                    ctx.set_var("state", "3");
                    ctx.set_var(NEED_HARIT, "1");
                    ctx.set_var(NEED_VANOR, "1");
                    ctx.set_var(NEED_OEL, "1");
                    ctx.take_items(SYMBOL_OF_LOYALTY, 3);
                    ctx.give_items(ANTIDOTE_RECIPE_LIST, 1);
                    let (npc, player) = (ctx.npc, ctx.player);
                    ctx.apply_skill_effects(npc, player, POISON_OF_DEATH, 1);
                    ctx.start_script_timer("poison", 60_000, npc, player, true);
                }
            }
            "30757-03.htm" => {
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
                if IS_SPAWNED.load(Ordering::Relaxed) {
                    htmltext = "30758-03a.htm".into();
                } else {
                    let Some(clan_id) = ctx.online_clan_leader().and_then(|_| ctx.player_clan_id()) else {
                        return Some(htmltext);
                    };
                    let Some(()) = with_leader(ctx, |cl| {
                        cl.set_var("state", "4");
                        cl.set_var("bingo", "0");
                        cl.set_var("chests", "0");
                    }) else {
                        return Some(htmltext);
                    };
                    for (x, y, z) in CHESTS_SPAWN {
                        let chest_id = CHEST_IDS[ctx.roll(CHEST_IDS.len() as i32) as usize];
                        if let Some(chest) = ctx.add_spawn(chest_id, x, y, z, 0, false, 0) {
                            ctx.set_script_value_of(chest, clan_id);
                        }
                    }
                    IS_SPAWNED.store(true, Ordering::Relaxed);
                    let player = ctx.player;
                    ctx.start_script_timer("despawn", 300_000, 0, player, false);
                }
            }
            "30758-07.htm" => {
                if ctx.quest_items_count(ADENA) >= 10_000 {
                    if !IS_SPAWNED.load(Ordering::Relaxed) && with_leader(ctx, |_| ()).is_some() {
                        ctx.take_items(ADENA, 10_000);
                    }
                } else {
                    htmltext = "30758-06.htm".into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if !ctx.has_qs() {
            return;
        }
        match name {
            "die" => give_symbol(ctx),
            "poison" => {
                let (npc, player) = (ctx.npc, ctx.player);
                if !has_abnormal(ctx, player) {
                    ctx.cancel_script_timer("poison", npc, player);
                }
            }
            "despawn" => IS_SPAWNED.store(false, Ordering::Relaxed),
            _ => {}
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        if ctx.npc_id == ATHREA {
            if ctx.is_clan_leader() {
                return Some(htmltext);
            }
            let Some(cl_state) = with_leader(ctx, |cl| {
                let ready_for_chests = cl.get_int("state") == 3
                    && cl.has_quest_items(&[ANTIDOTE_RECIPE_LIST])
                    && !cl.has_quest_items(&[BLOOD_OF_EVA])
                    && cl.get_int(NEED_HARIT) == 0
                    && cl.get_int(NEED_VANOR) == 0
                    && cl.get_int(NEED_OEL) == 0;
                (cl.get_int("state"), ready_for_chests, cl.get_int("bingo"))
            }) else {
                return Some(htmltext);
            };
            let (leader_state, ready_for_chests, bingo) = cl_state;
            if ready_for_chests {
                return Some("30758-01.htm".into());
            }
            if leader_state == 4 {
                if bingo == 4 {
                    with_leader(ctx, |cl| {
                        cl.set_var("state", "5");
                        cl.unset("chests");
                        cl.unset("bingo");
                    });
                    ctx.give_items(BLOOD_OF_EVA, 1);
                    IS_SPAWNED.store(false, Ordering::Relaxed);
                    return Some("30758-08.htm".into());
                }
                return Some("30758-05.htm".into());
            }
            if leader_state == 5 {
                return Some("30758-09.htm".into());
            }
            return Some(htmltext);
        }

        match ctx.state() {
            state::CREATED => match ctx.npc_id {
                SIR_KRISTOF_RODEMAI => {
                    htmltext = if !ctx.is_clan_leader() {
                        "30756-05.htm"
                    } else if ctx.clan_level() == 3 {
                        if ctx.has_quest_items(&[PROOF_OF_ALLIANCE]) {
                            "30756-03.htm"
                        } else {
                            "30756-04.htm"
                        }
                    } else if ctx.clan_level() < 3 {
                        "30756-01.htm"
                    } else {
                        "30756-02.htm"
                    }
                    .into();
                }
                STATUE_OF_OFFERING => {
                    let offering_open =
                        with_leader(ctx, |cl| cl.get_int("state") == 2 && cl.get_int("symbols") < 3).unwrap_or(false);
                    if offering_open {
                        htmltext = if ctx.is_clan_leader() {
                            "30757-01a.htm"
                        } else if ctx.player_level() > 39 {
                            "30757-01.htm"
                        } else {
                            "30757-02.htm"
                        }
                        .into();
                    } else if ctx.has_clan() {
                        htmltext = "30757-06.htm".into();
                    }
                }
                _ => {}
            },
            state::STARTED => {
                let quest_state = ctx.get_int("state");
                match ctx.npc_id {
                    SIR_KRISTOF_RODEMAI => {
                        if quest_state == 6 && ctx.has_quest_items(&[VOUCHER_OF_FAITH]) {
                            htmltext = "30756-09.htm".into();
                            ctx.add_exp_and_sp(0, 120_000);
                            ctx.take_items(VOUCHER_OF_FAITH, -1);
                            ctx.give_items(PROOF_OF_ALLIANCE, 1);
                            ctx.exit_quest(true, true);
                        } else if quest_state > 0 {
                            htmltext = "30756-10.htm".into();
                        }
                    }
                    STATUE_OF_OFFERING => {
                        let leader_at_offering = with_leader(ctx, |cl| cl.get_int("state") == 2).unwrap_or(false);
                        if leader_at_offering && ctx.get_int("symbol") == 1 {
                            htmltext = "30757-01b.htm".into();
                        }
                    }
                    KALIS => htmltext = kalis_talk(ctx, quest_state),
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // Clan quest items only drop for the character's own killing blow,
        // not a pet's or servitor's.
        if ctx.attack_is_summon() || !ctx.has_qs() {
            return;
        }
        let Some(leader_state) = with_leader(ctx, |cl| cl.get_int("state")) else {
            return;
        };
        let npc_id = ctx.npc_id;
        if let Some(&(_, herb, herb_flag)) = DROP.iter().find(|(mob, _, _)| *mob == npc_id)
            && (3..6).contains(&leader_state)
        {
            let needed = with_leader(ctx, |cl| cl.get_int(herb_flag) == 1).unwrap_or(false);
            if needed && ctx.roll(10) == 1 {
                ctx.give_items(herb, 1);
                with_leader(ctx, |cl| cl.unset(herb_flag));
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        } else if CHEST_IDS.contains(&npc_id) && leader_state == 4 {
            if ctx.player_clan_id() != Some(ctx.npc_script_value()) {
                return;
            }
            let Some((chests, bingo)) = with_leader(ctx, |cl| (cl.get_int("chests"), cl.get_int("bingo"))) else {
                return;
            };
            // The last chests are always a bingo when the earlier ones were
            // not; otherwise one chest in four is.
            let forced = (chests == 15 && bingo == 3)
                || (chests == 14 && bingo == 2)
                || (chests == 13 && bingo == 1)
                || (chests == 12 && bingo == 0);
            if forced || (bingo < 4 && ctx.roll(4) == 0) {
                ctx.npc_say_text("##########Bingo!##########");
                with_leader(ctx, |cl| cl.set_var("bingo", (bingo + 1).to_string()));
            }
            with_leader(ctx, |cl| cl.set_var("chests", (chests + 1).to_string()));
            if chests >= 15 {
                IS_SPAWNED.store(false, Ordering::Relaxed);
            }
        }
    }
}

/// Kalis, for a started quest at leader `quest_state`.
fn kalis_talk(ctx: &mut QuestCtx, quest_state: i32) -> String {
    if !ctx.is_clan_leader() {
        return "30759-12.htm".into();
    }
    let player = ctx.player;
    let poisoned = has_abnormal(ctx, player);
    let has_all = ctx.has_quest_items(&[HERB_OF_HARIT, HERB_OF_VANOR, HERB_OF_OEL_MAHUM, BLOOD_OF_EVA]);
    if quest_state == 1 && !ctx.has_quest_items(&[SYMBOL_OF_LOYALTY]) {
        "30759-01.htm".into()
    } else if quest_state == 2 {
        if ctx.quest_items_count(SYMBOL_OF_LOYALTY) < 3 {
            "30759-05.htm".into()
        } else {
            "30759-06.htm".into()
        }
    } else if quest_state > 2 && quest_state < 6 && !poisoned {
        ctx.set_cond(1, false);
        ctx.set_var("state", "1");
        ctx.unset(NEED_HARIT);
        ctx.unset(NEED_VANOR);
        ctx.unset(NEED_OEL);
        ctx.take_items(ANTIDOTE_RECIPE_LIST, -1);
        "30759-09.htm".into()
    } else if quest_state == 5 && poisoned && has_all {
        ctx.set_cond(4, true);
        ctx.set_var("state", "6");
        ctx.unset(NEED_HARIT);
        ctx.unset(NEED_VANOR);
        ctx.unset(NEED_OEL);
        ctx.take_items(ANTIDOTE_RECIPE_LIST, -1);
        ctx.take_items(HERB_OF_HARIT, -1);
        ctx.take_items(HERB_OF_VANOR, -1);
        ctx.take_items(HERB_OF_OEL_MAHUM, -1);
        ctx.take_items(BLOOD_OF_EVA, -1);
        ctx.give_items(VOUCHER_OF_FAITH, 1);
        ctx.give_items(POTION_OF_RECOVERY, 1);
        let npc = ctx.npc;
        ctx.cancel_script_timer("poison", npc, player);
        "30759-08.htm".into()
    } else if quest_state > 2 && quest_state < 6 && poisoned && !has_all {
        "30759-10.htm".into()
    } else if quest_state == 6 {
        "30759-11.htm".into()
    } else {
        ctx.no_quest_html()
    }
}
