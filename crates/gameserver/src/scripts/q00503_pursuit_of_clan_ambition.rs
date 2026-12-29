//! Pursuit of Clan Ambition! (503) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00503_PursuitOfClanAmbition/Q00503_PursuitOfClanAmbition.java`.
//!
//! The leader of a level-4 clan earns the Seal of Aspiration (for clan
//! level 5) from Sir Gustav Athebaldt in three parts: the wyrm and drake
//! eggs for Martien (cond 1–3), Balthazar's Titan's powerstones (4–6), and
//! the Imperial Tomb's Scepter of Judgment through Sir Eric Rodemai and Cleo
//! (7–12). Members' kills count for the leader when the leader is near; the
//! items always go to the leader.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const MARTIEN: i32 = 30645;
const ATHREA: i32 = 30758;
const KALIS: i32 = 30759;
const SIR_GUSTAV_ATHEBALDT: i32 = 30760;
const CORPSE_OF_FRITZ: i32 = 30761;
const CORPSE_OF_LUTZ: i32 = 30762;
const CORPSE_OF_KURTZ: i32 = 30763;
const KUSTO: i32 = 30512;
const BALTHAZAR: i32 = 30764;
const SIR_ERIC_RODEMAI: i32 = 30868;
const IMPERIAL_COFFER: i32 = 30765;
const CLEO: i32 = 30766;
// Monsters
const THUNDER_WYRM: i32 = 20243;
const THUNDER_WYRM_HOLD: i32 = 20282;
const DRAKE: i32 = 20137;
const DRAKE_HOLD: i32 = 20285;
const BLITZ_WYRM: i32 = 27178;
const LESSER_GIANT_SOLDIER: i32 = 20654;
const LESSER_GIANT_SCOUT: i32 = 20656;
const GRAVE_GUARD: i32 = 20668;
const GRAVE_KEYMASTER: i32 = 27179;
const IMPERIAL_SLAVE: i32 = 27180;
const IMPERIAL_GRAVEKEEPER: i32 = 27181;
// Imperial Gravekeeper teleports
const TELEPORT_1: (i32, i32, i32) = (179520, 6464, -2706);
const TELEPORT_2: (i32, i32, i32) = (171104, 6496, -2706);
// Skill
const DARK_HEAL_SKILL: i32 = 4080;
/// The Gravekeeper's Dark Heal reuse (Java's 60000 ms), in 100 ms ticks.
const DARK_HEAL_REUSE_TICKS: u64 = 600;
// First part items
const GUSTAVS_1ST_LETTER: i32 = 3866;
const MIST_DRAKE_EGG: i32 = 3839;
const BLITZ_WYRM_EGG: i32 = 3840;
const DRAKE_EGG: i32 = 3841;
const THUNDER_WYRM_EGG: i32 = 3842;
const BROOCH_OF_THE_MAGPIE: i32 = 3843;
const BLACK_ANVIL_COIN: i32 = 3871;
// Second part items
const GUSTAVS_2ND_LETTER: i32 = 3867;
const RECIPE_TITANS_POWERSTONE: i32 = 3838;
const NEBULITE_CRYSTALS: i32 = 3844;
const BROKEN_TITANS_POWERSTONE: i32 = 3845;
const TITANS_POWERSTONE: i32 = 3846;
// Third part items
const GUSTAVS_3RD_LETTER: i32 = 3868;
const SCEPTER_OF_JUDGMENT: i32 = 3869;
const IMPERIAL_KEY: i32 = 3847;
// Final item
const SEAL_OF_ASPIRATION: i32 = 3870;

/// Java's `DROPLIST`: npcId, cond, max count, chance (of 1,000,000), item.
const DROPLIST: [(i32, i32, i64, f64, i32); 5] = [
    (THUNDER_WYRM, 2, 10, 500_000.0, THUNDER_WYRM_EGG),
    (THUNDER_WYRM_HOLD, 2, 10, 500_000.0, THUNDER_WYRM_EGG),
    (DRAKE, 2, 10, 500_000.0, DRAKE_EGG),
    (DRAKE_HOLD, 2, 10, 500_000.0, DRAKE_EGG),
    (BLITZ_WYRM, 2, 10, 1_000_000.0, BLITZ_WYRM_EGG),
];

const BLITZ_WYRM_LIFE_MS: u64 = 180_000;
const CORPSE_LEAVES: &str = "corpse_leaves";

pub struct Q00503PursuitOfClanAmbition;

/// The clan leader's (state, cond) through `getClanLeaderQuestState`;
/// `None` when that is null.
fn leader_state(ctx: &mut QuestCtx) -> Option<(u8, i32)> {
    let leader = ctx.clan_leader_quest_holder()?;
    let me = ctx.retarget(leader);
    let result = ctx.has_qs().then(|| (ctx.state(), ctx.cond()));
    ctx.retarget(me);
    result
}

/// The corpse calls two Blitz Wyrms at every visit, so that a lost wyrm can be
/// replaced, and is gone for a while after 10 seconds.
fn call_blitz_wyrms(ctx: &mut QuestCtx) {
    let corpse = ctx.npc;
    for _ in 0..2 {
        spawn_at(ctx, BLITZ_WYRM, corpse, true, BLITZ_WYRM_LIFE_MS);
    }
    ctx.start_script_timer(CORPSE_LEAVES, 10_000, corpse, 0, false);
}

/// Both of Gustav's endings: the scepter for the Seal of Aspiration.
fn give_seal(ctx: &mut QuestCtx) {
    ctx.take_items(SCEPTER_OF_JUDGMENT, -1);
    ctx.give_items(SEAL_OF_ASPIRATION, 1);
    ctx.add_exp_and_sp(0, 250_000);
    ctx.exit_quest(true, true);
    ctx.finish_quest_to_clan();
}

/// `addSpawn(id, npc.getX(), npc.getY(), npc.getZ(), npc.getHeading(),
/// randomOffset, despawn)` at `at_oid`.
fn spawn_at(ctx: &mut QuestCtx, npc_id: i32, at_oid: i32, random_offset: bool, despawn_ms: u64) -> Option<i32> {
    let (x, y, z) = ctx.npc_xyz(at_oid)?;
    let heading = ctx.npc_heading(at_oid);
    ctx.add_spawn(npc_id, x, y, z, heading, random_offset, despawn_ms)
}

impl QuestScript for Q00503PursuitOfClanAmbition {
    fn id(&self) -> i32 {
        503
    }

    fn name(&self) -> &'static str {
        "Q00503_PursuitOfClanAmbition"
    }

    fn description(&self) -> &'static str {
        "Pursuit of Clan Ambition!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00503_PursuitOfClanAmbition"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SIR_GUSTAV_ATHEBALDT]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            MARTIEN,
            ATHREA,
            KALIS,
            SIR_GUSTAV_ATHEBALDT,
            CORPSE_OF_FRITZ,
            CORPSE_OF_LUTZ,
            CORPSE_OF_KURTZ,
            KUSTO,
            BALTHAZAR,
            SIR_ERIC_RODEMAI,
            IMPERIAL_COFFER,
            CLEO,
        ]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            THUNDER_WYRM_HOLD,
            THUNDER_WYRM,
            DRAKE,
            DRAKE_HOLD,
            BLITZ_WYRM,
            LESSER_GIANT_SOLDIER,
            LESSER_GIANT_SCOUT,
            GRAVE_GUARD,
            GRAVE_KEYMASTER,
            IMPERIAL_GRAVEKEEPER,
        ]
    }

    fn attack_npcs(&self) -> &[i32] {
        &[IMPERIAL_GRAVEKEEPER]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            MIST_DRAKE_EGG,
            BLITZ_WYRM_EGG,
            DRAKE_EGG,
            THUNDER_WYRM_EGG,
            BROOCH_OF_THE_MAGPIE,
            NEBULITE_CRYSTALS,
            BROKEN_TITANS_POWERSTONE,
            TITANS_POWERSTONE,
            IMPERIAL_KEY,
            GUSTAVS_1ST_LETTER,
            GUSTAVS_2ND_LETTER,
            GUSTAVS_3RD_LETTER,
            SCEPTER_OF_JUDGMENT,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let leader = ctx.is_clan_leader();

        match event {
            "30760-08.htm" => {
                if leader && ctx.is_created() && ctx.clan_level() == 4 {
                    ctx.start_quest();
                    ctx.give_items(GUSTAVS_1ST_LETTER, 1);
                }
            }
            "30760-12.htm" => {
                if leader && ctx.is_cond(3) {
                    ctx.give_items(GUSTAVS_2ND_LETTER, 1);
                    ctx.set_cond(4, false);
                }
            }
            "30760-16.htm" => {
                if leader && ctx.is_cond(6) {
                    ctx.give_items(GUSTAVS_3RD_LETTER, 1);
                    ctx.set_cond(7, false);
                }
            }
            "30760-20.htm" | "30760-23.htm" => {
                if leader && ctx.is_started() && ctx.has_quest_items(&[SCEPTER_OF_JUDGMENT]) {
                    give_seal(ctx);
                }
            }
            "30760-22.htm" => {
                if ctx.cond() == 11 || ctx.has_quest_items(&[SCEPTER_OF_JUDGMENT]) {
                    ctx.set_cond(12, false);
                }
            }
            "30645-03.htm" => {
                if leader && ctx.is_cond(1) && ctx.has_quest_items(&[GUSTAVS_1ST_LETTER]) {
                    ctx.take_items(GUSTAVS_1ST_LETTER, -1);
                    ctx.set_cond(2, false);
                    ctx.set_var("kurt", "0");
                    // Java hands the members this very state object first, so
                    // they see the cond and var above; here they get a copy,
                    // taken once those are set. The members' own cond is
                    // never read: their pages go by the leader's.
                    ctx.set_quest_to_clan_members();
                }
            }
            "30763-02.htm" => {
                if ctx.get_int("kurt") != 0 {
                    htmltext = "30763-03.htm".into();
                } else if leader && ctx.is_cond(2) {
                    ctx.give_items(MIST_DRAKE_EGG, 6);
                    ctx.give_items(BROOCH_OF_THE_MAGPIE, 1);
                    ctx.set_var("kurt", "1");
                }
            }
            "30762-02.htm" => {
                if leader && ctx.is_cond(2) {
                    if ctx.get_int("lutz") == 0 {
                        ctx.give_items(MIST_DRAKE_EGG, 4);
                        ctx.give_items(BLITZ_WYRM_EGG, 3);
                        ctx.set_var("lutz", "1");
                    } else {
                        htmltext = "30762-03.htm".into();
                    }
                    call_blitz_wyrms(ctx);
                }
            }
            "30761-02.htm" => {
                if leader && ctx.is_cond(2) {
                    if ctx.get_int("fritz") == 0 {
                        ctx.give_items(BLITZ_WYRM_EGG, 3);
                        ctx.set_var("fritz", "1");
                    } else {
                        htmltext = "30761-03.htm".into();
                    }
                    call_blitz_wyrms(ctx);
                }
            }
            "30512-03.htm" => {
                if leader && ctx.is_started() && ctx.has_quest_items(&[BROOCH_OF_THE_MAGPIE]) {
                    ctx.take_items(BROOCH_OF_THE_MAGPIE, 1);
                    ctx.give_items(BLACK_ANVIL_COIN, 1);
                    ctx.set_var("kurt", "2");
                }
            }
            "30764-03.htm" | "30764-05.htm" => {
                if leader && ctx.is_cond(4) && ctx.has_quest_items(&[GUSTAVS_2ND_LETTER]) {
                    ctx.take_items(GUSTAVS_2ND_LETTER, -1);
                    ctx.set_cond(5, false);
                }
            }
            "30764-06.htm" => {
                if leader && ctx.is_started() && ctx.has_quest_items(&[BLACK_ANVIL_COIN]) {
                    ctx.take_items(BLACK_ANVIL_COIN, -1);
                    ctx.give_items(RECIPE_TITANS_POWERSTONE, 1);
                }
            }
            "30868-04.htm" => {
                if leader && ctx.is_cond(7) && ctx.has_quest_items(&[GUSTAVS_3RD_LETTER]) {
                    ctx.take_items(GUSTAVS_3RD_LETTER, -1);
                    ctx.set_cond(8, false);
                }
            }
            "30868-06a.htm" => {
                if leader && ctx.is_cond(9) {
                    ctx.set_cond(10, false);
                }
            }
            "30868-10.htm" => {
                if leader && ctx.is_cond(10) {
                    ctx.set_cond(11, false);
                }
            }
            "30766-04.htm" => {
                if leader && ctx.is_cond(8) {
                    ctx.set_cond(9, false);
                    ctx.npc_say_text("Blood and honor!");
                    let heading = ctx.npc_heading(ctx.npc);
                    if let Some(sister1) = ctx.add_spawn(KALIS, 160665, 21209, -3710, heading, false, 180_000) {
                        ctx.broadcast_npc_text(sister1, "Ambition and power!");
                    }
                    if let Some(sister2) = ctx.add_spawn(ATHREA, 160665, 21291, -3710, heading, false, 180_000) {
                        ctx.broadcast_npc_text(sister2, "War and death!");
                    }
                }
            }
            "OPEN" => {
                if !leader || !ctx.is_started() || ctx.cond() != 10 || ctx.has_quest_items(&[SCEPTER_OF_JUDGMENT]) {
                    htmltext = "30765-02.htm".into();
                } else if ctx.quest_items_count(IMPERIAL_KEY) < 6 {
                    htmltext = "30765-03a.htm".into();
                } else {
                    htmltext = "30765-03.htm".into();
                    ctx.set_cond(11, false);
                    ctx.take_items(IMPERIAL_KEY, 6);
                    ctx.give_items(SCEPTER_OF_JUDGMENT, 1);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name == CORPSE_LEAVES {
            ctx.remove_npc_until_respawn();
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let leader_st = leader_state(ctx);
        let leader = ctx.is_clan_leader();
        let leader_started = leader_st.is_some_and(|(s, _)| s == state::STARTED);
        if ctx.npc_id == IMPERIAL_COFFER && !leader && leader_started && leader_st.is_some_and(|(_, c)| c == 10) {
            return Some("30765-02.htm".into());
        }
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        // The quest used to close for good, but the next clan needs a seal too.
        if ctx.is_completed() {
            ctx.set_state(state::CREATED);
        }
        let mut quest_state = ctx.state();
        if !leader && quest_state == state::CREATED && leader_started {
            quest_state = state::STARTED;
        }

        match quest_state {
            state::CREATED => {
                if ctx.npc_id != SIR_GUSTAV_ATHEBALDT {
                    return Some(htmltext);
                }
                if !ctx.has_clan() {
                    htmltext = "30760-01.htm".into();
                    ctx.exit_quest(true, false);
                } else if leader {
                    if ctx.has_quest_items(&[SEAL_OF_ASPIRATION]) {
                        htmltext = "30760-03.htm".into();
                        ctx.exit_quest(true, false);
                    } else if ctx.clan_level() != 4 {
                        htmltext = "30760-02.htm".into();
                        ctx.exit_quest(true, false);
                    } else {
                        htmltext = "30760-04.htm".into();
                    }
                } else {
                    htmltext = "30760-04t.htm".into();
                    ctx.exit_quest(true, false);
                }
            }
            state::STARTED => {
                let cond = ctx.cond();
                let member_cond = leader_st.map_or(0, |(_, c)| c);
                if let Some(page) = started_talk(ctx, leader, cond, member_cond) {
                    htmltext = page;
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if ctx.npc_is_dead() || ctx.npc_id != IMPERIAL_GRAVEKEEPER {
            return;
        }
        if leader_state(ctx) != Some((state::STARTED, 10)) {
            return;
        }
        let hp_percent = ctx.npc_hp_ratio() * 100.0;
        // `getInt(key, 100)`: the vars set here are never 0, so 0 is unset.
        let or_100 = |v: i32| if v == 0 { 100 } else { v };
        let last_spawn_trigger = or_100(ctx.npc_var_int("lastSpawnTrigger"));
        for threshold in [80, 40, 20] {
            if last_spawn_trigger > threshold && hp_percent <= f64::from(threshold) {
                let npc = ctx.npc;
                for _ in 0..4 {
                    spawn_at(ctx, IMPERIAL_SLAVE, npc, true, 0);
                }
                ctx.set_npc_var_int("lastSpawnTrigger", threshold);
                break;
            }
        }
        let last_teleport = or_100(ctx.npc_var_int("lastTeleport"));
        for (threshold, (x, y, z)) in [(50, TELEPORT_1), (30, TELEPORT_2)] {
            if last_teleport > threshold && hp_percent <= f64::from(threshold) {
                let npc = ctx.npc;
                ctx.set_npc_can_return_to_spawn_point(npc, false);
                ctx.npc_teleport(npc, x, y, z);
                ctx.set_npc_var_int("lastTeleport", threshold);
                break;
            }
        }
        // Dark Heal on itself, at most once a minute. The cast refuses an
        // unknown skill, a busy caster, a disabled skill and a missing MP/HP
        // cost, which are Java's other conditions.
        let now = ctx.world_tick();
        let last_cast = u64::try_from(ctx.npc_var_int("lastDarkHealCast")).unwrap_or(0);
        if now.saturating_sub(last_cast) >= DARK_HEAL_REUSE_TICKS || last_cast == 0 {
            let npc = ctx.npc;
            if ctx.npc_cast(npc, npc, DARK_HEAL_SKILL, 1) {
                ctx.set_npc_var_int("lastDarkHealCast", i32::try_from(now).unwrap_or(i32::MAX));
            }
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // `getClanLeaderQuestState` already requires the leader within
        // `AltPartyRange` (1500) of the monster, which is Java's distance
        // check below too.
        let Some(leader) = ctx.clan_leader_quest_holder() else {
            return;
        };
        let killer = ctx.retarget(leader);
        if ctx.has_qs() && ctx.is_started() {
            leader_kill(ctx);
        }
        ctx.retarget(killer);
    }
}

/// `onKill` with the ctx pointed at the clan leader.
fn leader_kill(ctx: &mut QuestCtx) {
    let npc_id = ctx.npc_id;
    let npc = ctx.npc;
    let cond = ctx.cond();
    let tomb_open = cond == 10 && !ctx.has_quest_items(&[SCEPTER_OF_JUDGMENT]);
    match npc_id {
        IMPERIAL_GRAVEKEEPER => {
            if tomb_open
                && let Some(coffer) = spawn_at(ctx, IMPERIAL_COFFER, npc, true, 180_000)
            {
                ctx.broadcast_npc_text(coffer, "Curse of the gods on the one that defiles the property of the empire!");
            }
        }
        GRAVE_GUARD => {
            if tomb_open {
                let kills = ctx.get_int("grave_guard_kills") + 1;
                ctx.set_var("grave_guard_kills", kills.to_string());
                if (kills >= 5 && ctx.roll(100) < 50) || kills >= 10 {
                    ctx.set_var("grave_guard_kills", "0");
                    spawn_at(ctx, GRAVE_KEYMASTER, npc, true, 0);
                }
            }
        }
        GRAVE_KEYMASTER => {
            if tomb_open && ctx.quest_items_count(IMPERIAL_KEY) < 6 {
                ctx.give_items(IMPERIAL_KEY, 1);
                if ctx.quest_items_count(IMPERIAL_KEY) >= 6 {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                } else {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
        }
        DRAKE | DRAKE_HOLD if cond == 2 => {
            ctx.give_item_randomly(MIST_DRAKE_EGG, 1, 10, 0.10, true);
            ctx.give_item_randomly(DRAKE_EGG, 1, 10, 0.50, true);
        }
        // The lesser giants' retail chances.
        LESSER_GIANT_SOLDIER | LESSER_GIANT_SCOUT if cond == 5 => {
            let roll = ctx.roll(100);
            if roll < 10 && ctx.quest_items_count(TITANS_POWERSTONE) < 10 {
                ctx.give_items(TITANS_POWERSTONE, 1);
            } else if roll < 30 && ctx.quest_items_count(NEBULITE_CRYSTALS) < 10 {
                ctx.give_items(NEBULITE_CRYSTALS, 1);
            } else if roll < 80 {
                ctx.give_items(BROKEN_TITANS_POWERSTONE, 1);
            }
        }
        _ => {
            for (mob, drop_cond, max_count, chance, item) in DROPLIST {
                if mob == npc_id && cond == drop_cond {
                    ctx.give_item_randomly(item, 1, max_count, chance / 1_000_000.0, true);
                }
            }
        }
    }
}

/// `onTalk` for a started quest (or a member whose leader's quest is).
fn started_talk(ctx: &mut QuestCtx, leader: bool, cond: i32, member_cond: i32) -> Option<String> {
    let page = match ctx.npc_id {
        SIR_GUSTAV_ATHEBALDT => {
            if leader {
                match cond {
                    1 => "30760-09.htm",
                    2 => "30760-10.htm",
                    3 => "30760-11.htm",
                    4 => "30760-13.htm",
                    5 => "30760-14.htm",
                    6 => "30760-15.htm",
                    7 => "30760-17.htm",
                    11 => "30760-19.htm",
                    12 => "30760-24.htm",
                    _ if ctx.has_quest_items(&[SCEPTER_OF_JUDGMENT]) => "30760-19.htm",
                    _ => "30760-18.htm",
                }
            } else {
                match member_cond {
                    3 => "30760-11t.htm",
                    4 => "30760-15t.htm",
                    11 => "30760-19t.htm",
                    12 => "30760-24t.htm",
                    _ => return None,
                }
            }
        }
        MARTIEN => {
            if leader {
                match cond {
                    1 => "30645-02.htm",
                    2 => {
                        let enough = [MIST_DRAKE_EGG, BLITZ_WYRM_EGG, DRAKE_EGG, THUNDER_WYRM_EGG]
                            .iter()
                            .all(|&egg| ctx.quest_items_count(egg) > 9);
                        if enough {
                            ctx.set_cond(3, false);
                            ctx.take_items(MIST_DRAKE_EGG, -1);
                            ctx.take_items(BLITZ_WYRM_EGG, -1);
                            ctx.take_items(DRAKE_EGG, -1);
                            ctx.take_items(THUNDER_WYRM_EGG, -1);
                            "30645-05.htm"
                        } else {
                            "30645-04.htm"
                        }
                    }
                    3 => "30645-07.htm",
                    _ => "30645-08.htm",
                }
            } else if (1..=3).contains(&member_cond) {
                "30645-01.htm"
            } else {
                return None;
            }
        }
        CORPSE_OF_LUTZ | CORPSE_OF_KURTZ | CORPSE_OF_FRITZ => {
            if !leader || cond != 2 {
                return None;
            }
            match ctx.npc_id {
                CORPSE_OF_LUTZ => "30762-01.htm",
                CORPSE_OF_FRITZ => "30761-01.htm",
                _ if ctx.get_int("kurt") == 0 => "30763-01.htm",
                _ => "30763-03.htm",
            }
        }
        KUSTO => {
            if leader {
                if !ctx.has_quest_items(&[BROOCH_OF_THE_MAGPIE]) {
                    return None;
                }
                match ctx.get_int("kurt") {
                    0 => "30512-01.htm",
                    1 => "30512-02.htm",
                    _ => "30512-04.htm",
                }
            } else if member_cond > 2 && member_cond < 6 {
                "30512-01a.htm"
            } else {
                return None;
            }
        }
        BALTHAZAR => {
            if leader {
                match cond {
                    4 => {
                        if ctx.get_int("kurt") == 2 {
                            "30764-04.htm"
                        } else {
                            "30764-02.htm"
                        }
                    }
                    5 => {
                        if ctx.quest_items_count(TITANS_POWERSTONE) > 9 && ctx.quest_items_count(NEBULITE_CRYSTALS) > 9 {
                            ctx.take_items(TITANS_POWERSTONE, -1);
                            ctx.take_items(NEBULITE_CRYSTALS, -1);
                            ctx.take_items(BROOCH_OF_THE_MAGPIE, -1);
                            ctx.set_cond(6, false);
                            "30764-08.htm"
                        } else {
                            "30764-07.htm"
                        }
                    }
                    6 => "30764-09.htm",
                    _ => return None,
                }
            } else if member_cond == 4 {
                "30764-01.htm"
            } else {
                return None;
            }
        }
        SIR_ERIC_RODEMAI => {
            if leader {
                match cond {
                    7 => "30868-02.htm",
                    8 => "30868-05.htm",
                    9 => "30868-06.htm",
                    10 => "30868-08.htm",
                    11 => "30868-09.htm",
                    12 => "30868-11.htm",
                    _ => return None,
                }
            } else {
                match member_cond {
                    7 => "30868-01.htm",
                    9 | 10 => "30868-07.htm",
                    _ => return None,
                }
            }
        }
        CLEO => {
            if leader {
                match cond {
                    8 => "30766-02.htm",
                    9 => "30766-05.htm",
                    10 => "30766-06.htm",
                    11 | 12 => "30766-07.htm",
                    _ => return None,
                }
            } else if member_cond == 8 {
                "30766-01.htm"
            } else {
                return None;
            }
        }
        IMPERIAL_COFFER => {
            if leader {
                if cond == 10 && !ctx.has_quest_items(&[SCEPTER_OF_JUDGMENT]) {
                    if ctx.quest_items_count(IMPERIAL_KEY) >= 6 {
                        "30765-01.htm"
                    } else {
                        "30765-03a.htm"
                    }
                } else {
                    return None;
                }
            } else if member_cond == 10 {
                "30765-02.htm"
            } else {
                return None;
            }
        }
        KALIS if leader => "30759-01.htm",
        ATHREA if leader => "30758-01.htm",
        _ => return None,
    };
    Some(page.into())
}
