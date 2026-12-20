//! Daimon the White-Eyed - Part 2 (604) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00604_DaimonTheWhiteEyedPart2/Q00604_DaimonTheWhiteEyedPart2.java`.
//!
//! The summon crystal calls Daimon the White-Eyed at his altar; he leaves
//! after 20 minutes. Everyone nearby in the killer's party who was on the quest
//! gets his essence. A killed Daimon cannot be called again for 12 to 36 hours
//! (global variable `DAIMON_THE_WHITE_EYED_RESPAWN_TIME`).

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};

// NPCs
const DAIMONS_ALTAR: i32 = 31541;
const EYE_OF_ARGOS: i32 = 31683;
// Raid boss
const DAIMON_THE_WHITE_EYED: i32 = 25290;
// Items
const UNFINISHED_SUMMON_CRYSTAL: i32 = 7192;
const SUMMON_CRYSTAL: i32 = 7193;
const ESSENCE_OF_DAIMON: i32 = 7194;
/// Greater dyes: INT/MEN, INT/WIT, MEN/INT, MEN/WIT, WIT/INT, WIT/MEN, with
/// the roll (of 1000) each is below.
const DYES: [(i32, i32); 6] = [(4595, 167), (4596, 334), (4597, 501), (4598, 668), (4599, 835), (4600, 1000)];
const DAIMON_LOC: (i32, i32, i32) = (186320, -43904, -3175);
const DAIMON_RESPAWN_TIME: &str = "DAIMON_THE_WHITE_EYED_RESPAWN_TIME";
const DAIMON_STAY_MS: u64 = 1_200_000;
const MIN_LEVEL: i32 = 73;

fn daimon_present(ctx: &QuestCtx) -> bool {
    ctx.quest_raid_present(DAIMON_THE_WHITE_EYED, DAIMON_RESPAWN_TIME)
}

fn summon_daimon(ctx: &mut QuestCtx) {
    let (x, y, z) = DAIMON_LOC;
    ctx.add_spawn(DAIMON_THE_WHITE_EYED, x, y, z, 0, false, 0);
}

pub struct Q00604DaimonTheWhiteEyedPart2;

impl QuestScript for Q00604DaimonTheWhiteEyedPart2 {
    fn id(&self) -> i32 {
        604
    }

    fn name(&self) -> &'static str {
        "Q00604_DaimonTheWhiteEyedPart2"
    }

    fn description(&self) -> &'static str {
        "Daimon the White-Eyed - Part 2"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00604_DaimonTheWhiteEyedPart2"
    }

    fn start_npcs(&self) -> &[i32] {
        &[EYE_OF_ARGOS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[EYE_OF_ARGOS, DAIMONS_ALTAR]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[DAIMON_THE_WHITE_EYED]
    }

    fn quest_items(&self) -> &[i32] {
        &[SUMMON_CRYSTAL, ESSENCE_OF_DAIMON]
    }

    fn spawn_npcs(&self) -> &[i32] {
        &[DAIMON_THE_WHITE_EYED]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        match event {
            "31683-04.htm" => {
                if !ctx.is_created()
                    || ctx.player_level() < MIN_LEVEL
                    || !ctx.has_quest_items(&[UNFINISHED_SUMMON_CRYSTAL])
                {
                    return None;
                }
                ctx.take_items(UNFINISHED_SUMMON_CRYSTAL, 1);
                ctx.start_quest();
                ctx.set_memo_state(11);
                ctx.give_items(SUMMON_CRYSTAL, 1);
                Some(event.into())
            }
            "31683-07.html" => {
                if !ctx.has_quest_items(&[ESSENCE_OF_DAIMON]) {
                    return Some("31683-08.html".into());
                }
                let random = ctx.roll(1000);
                ctx.take_items(ESSENCE_OF_DAIMON, -1);
                let dye = DYES.iter().find(|d| random < d.1).map_or(DYES[5].0, |d| d.0);
                ctx.reward_items(dye, 5);
                ctx.exit_quest(true, true);
                Some(event.into())
            }
            "31541-02.html" => {
                if !ctx.has_quest_items(&[SUMMON_CRYSTAL]) {
                    return Some("31541-04.html".into());
                }
                if daimon_present(ctx) {
                    return Some("31541-03.html".into());
                }
                ctx.take_items(SUMMON_CRYSTAL, -1);
                summon_daimon(ctx);
                ctx.set_memo_state(21);
                ctx.set_cond(2, true);
                Some(event.into())
            }
            _ => None,
        }
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name == "DESPAWN" && daimon_present(ctx) {
            ctx.npc_say_text("Can light exist without darkness?");
            ctx.delete_npc();
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        if ctx.is_created() {
            htmltext = if ctx.player_level() < MIN_LEVEL {
                "31683-01.htm"
            } else if !ctx.has_quest_items(&[UNFINISHED_SUMMON_CRYSTAL]) {
                "31683-02.htm"
            } else {
                "31683-03.htm"
            }
            .into();
        } else if ctx.is_started() {
            let memo = ctx.memo_state();
            if ctx.npc_id == EYE_OF_ARGOS {
                htmltext = if memo == 11 {
                    "31683-05.html"
                } else if memo >= 22 && ctx.has_quest_items(&[ESSENCE_OF_DAIMON]) {
                    "31683-06.html"
                } else {
                    "31683-09.html"
                }
                .into();
            } else if memo == 11 {
                htmltext = if daimon_present(ctx) {
                    "31541-05.html"
                } else if ctx.has_quest_items(&[SUMMON_CRYSTAL]) {
                    "31541-01.html"
                } else {
                    "31541-04.html"
                }
                .into();
            } else if memo == 21 {
                if daimon_present(ctx) {
                    htmltext = "31541-03.html".into();
                } else if ctx.has_quest_items(&[SUMMON_CRYSTAL]) {
                    ctx.take_items(SUMMON_CRYSTAL, -1);
                    summon_daimon(ctx);
                    htmltext = "31541-02.html".into();
                } else {
                    htmltext = "31541-04.html".into();
                }
            } else if memo >= 22 {
                htmltext = "31541-05.html".into();
            }
        }
        Some(htmltext)
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        ctx.start_script_timer("DESPAWN", DAIMON_STAY_MS, npc, 0, false);
        ctx.npc_say_text("Who is calling me?");
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let killer = ctx.player;
        for player in ctx.for_each_player_targets(true, false) {
            ctx.retarget(player);
            let memo = ctx.memo_state();
            if ctx.has_qs() && (11..=21).contains(&memo) && ctx.in_party_range(player, false) {
                ctx.set_cond(3, true);
                ctx.set_memo_state(22);
                ctx.give_items(ESSENCE_OF_DAIMON, 1);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
        ctx.retarget(killer);
        ctx.set_quest_raid_respawn(DAIMON_RESPAWN_TIME, 43_200_000, 129_600_000);
    }
}
