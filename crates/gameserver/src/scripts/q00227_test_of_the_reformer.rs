//! Test of the Reformer (227) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00227_TestOfTheReformer/Q00227_TestOfTheReformer.java`.
//!
//! The Java's static fields (`_timer`, the three Ol Mahum NPCs, the two
//! "already spawned" flags) are atomics on the script; NPC fields hold the
//! object id, 0 for `null`.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::model::stats::Stat;

// NPCs
const PUPINA: i32 = 30118;
const SLA: i32 = 30666;
const RAMUS: i32 = 30667;
const KATARI: i32 = 30668;
const KAKAN: i32 = 30669;
const NYAKURI: i32 = 30670;
const OL_MAHUM_PILGRIM: i32 = 30732;
// Monsters
const MISERY_SKELETON: i32 = 20022;
const SKELETON_ARCHER: i32 = 20100;
const SKELETON_MARKSMAN: i32 = 20102;
const SKELETON_LORD: i32 = 20104;
const SILENT_HORROR: i32 = 20404;
const NAMELESS_REVENANT: i32 = 27099;
const ARURAUNE: i32 = 27128;
const OL_MAHUM_INSPECTOR: i32 = 27129;
const OL_MAHUM_BETRAYER: i32 = 27130;
const CRIMSON_WEREWOLF: i32 = 27131;
const KRUDEL_LIZARDMAN: i32 = 27132;
// Items
const BOOK_OF_REFORM: i32 = 2822;
const LETTER_OF_INTRODUCTION: i32 = 2823;
const SLA_LETTER: i32 = 2824;
const GREETINGS: i32 = 2825;
const OL_MAHUM_MONEY: i32 = 2826;
const KATARI_LETTER: i32 = 2827;
const NYAKURI_LETTER: i32 = 2828;
const UNDEAD_LIST: i32 = 2829;
const RAMUS_LETTER: i32 = 2830;
const RIPPED_DIARY: i32 = 2831;
const HUGE_NAIL: i32 = 2832;
const LETTER_OF_BETRAYER: i32 = 2833;
const BONE_FRAGMENT_4: i32 = 2834;
const BONE_FRAGMENT_5: i32 = 2835;
const BONE_FRAGMENT_6: i32 = 2836;
const BONE_FRAGMENT_7: i32 = 2837;
const BONE_FRAGMENT_8: i32 = 2838;
const BONE_FRAGMENT_9: i32 = 2839;
const KAKAN_LETTER: i32 = 3037;
// Rewards
const MARK_OF_REFORMER: i32 = 2821;
/// Allowed skills when attacking Crimson Werewolf.
const ALLOWED_SKILLS: [i32; 10] = [
    1031, // Disrupt Undead
    1069, // Sleep
    1147, // Vampiric Touch
    1164, // Curse: Weakness
    1168, // Curse: Poison
    1177, // Wind Strike
    1184, // Ice Bolt
    1201, // Dryad Root
    1206, // Wind Shackle
    4192, // BOSS HP Drain
];
const DISRUPT_UNDEAD: i32 = 1031;
// PlayerClass ordinals
const CLERIC: i32 = 15;
const SHILLIEN_ORACLE: i32 = 42;

pub struct Q00227TestOfTheReformer {
    timer: AtomicI64,
    ol_mahum_inspector: AtomicI32,
    ol_mahum_pilgrim: AtomicI32,
    ol_mahum_betrayer: AtomicI32,
    crimson_werewolf: AtomicBool,
    krudel_lizardman: AtomicBool,
}

impl Q00227TestOfTheReformer {
    pub fn new() -> Self {
        Self {
            timer: AtomicI64::new(0),
            ol_mahum_inspector: AtomicI32::new(0),
            ol_mahum_pilgrim: AtomicI32::new(0),
            ol_mahum_betrayer: AtomicI32::new(0),
            crimson_werewolf: AtomicBool::new(false),
            krudel_lizardman: AtomicBool::new(false),
        }
    }
}

impl Default for Q00227TestOfTheReformer {
    fn default() -> Self {
        Self::new()
    }
}

/// `if (_x != null) { _x.deleteMe(); _x = null; }`
fn delete_slot(ctx: &mut QuestCtx, slot: &AtomicI32) {
    let oid = slot.swap(0, Ordering::Relaxed);
    if oid != 0 {
        ctx.delete_npc_oid(oid);
    }
}

/// A cond-18 bone fragment: once; with the four others → cond 19.
fn bone(ctx: &mut QuestCtx, cond: i32, item: i32, others: [i32; 4]) {
    if cond == 18 && !ctx.has_quest_items(&[item]) {
        ctx.give_items(item, 1);
        if ctx.has_quest_items(&others) {
            ctx.set_cond(19, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

impl QuestScript for Q00227TestOfTheReformer {
    fn id(&self) -> i32 {
        227
    }
    fn name(&self) -> &'static str {
        "Q00227_TestOfTheReformer"
    }
    fn description(&self) -> &'static str {
        "Test of the Reformer"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00227_TestOfTheReformer"
    }
    fn start_npcs(&self) -> &[i32] {
        &[PUPINA]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[PUPINA, SLA, RAMUS, KATARI, KAKAN, NYAKURI, OL_MAHUM_PILGRIM]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[NAMELESS_REVENANT, CRIMSON_WEREWOLF]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            MISERY_SKELETON,
            SKELETON_ARCHER,
            SKELETON_MARKSMAN,
            SKELETON_LORD,
            SILENT_HORROR,
            NAMELESS_REVENANT,
            ARURAUNE,
            OL_MAHUM_INSPECTOR,
            OL_MAHUM_BETRAYER,
            CRIMSON_WEREWOLF,
            KRUDEL_LIZARDMAN,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            BOOK_OF_REFORM,
            LETTER_OF_INTRODUCTION,
            SLA_LETTER,
            GREETINGS,
            OL_MAHUM_MONEY,
            KATARI_LETTER,
            NYAKURI_LETTER,
            UNDEAD_LIST,
            RAMUS_LETTER,
            RIPPED_DIARY,
            HUGE_NAIL,
            LETTER_OF_BETRAYER,
            BONE_FRAGMENT_4,
            BONE_FRAGMENT_5,
            BONE_FRAGMENT_6,
            BONE_FRAGMENT_7,
            BONE_FRAGMENT_8,
            BONE_FRAGMENT_9,
            KAKAN_LETTER,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let player = ctx.player;
        match event {
            "30118-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    ctx.give_items(BOOK_OF_REFORM, 1);
                }
            }
            "30118-06.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[BOOK_OF_REFORM, HUGE_NAIL]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(BOOK_OF_REFORM, -1);
                    ctx.take_items(HUGE_NAIL, -1);
                    ctx.give_items(LETTER_OF_INTRODUCTION, 1);
                }
            }
            "30666-04.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[LETTER_OF_INTRODUCTION]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(LETTER_OF_INTRODUCTION, -1);
                    ctx.give_items(SLA_LETTER, 1);
                }
            }
            "30669-03.htm" => {
                if !ctx.is_cond(12) {
                    ctx.set_cond(12, true);
                }
                if !self.crimson_werewolf.load(Ordering::Relaxed) {
                    // It may only be hunted with low level spells, so it never resists magic whatever magic success formula is configured.
                    if let Some(werewolf) = ctx.add_spawn(CRIMSON_WEREWOLF, -9382, -89852, -2333, 0, false, 299_000) {
                        ctx.set_fixed_stat(werewolf, Stat::MagicSuccessRes, 0.0);
                    }
                    self.crimson_werewolf.store(true, Ordering::Relaxed);
                    // Resets Crimson Werewolf
                    ctx.start_script_timer("werewolf_cleanup", 300_000, 0, player, false);
                }
            }
            "30670-03.htm" => {
                if ctx.is_cond(14) {
                    ctx.set_cond(15, true);
                    if !self.krudel_lizardman.load(Ordering::Relaxed) {
                        ctx.add_spawn(KRUDEL_LIZARDMAN, 126019, -179983, -1781, 0, false, 299_000);
                        self.krudel_lizardman.store(true, Ordering::Relaxed);
                        // Resets Krudel Lizardman
                        ctx.start_script_timer("lizardman_cleanup", 300_000, 0, player, false);
                    }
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
        let player = ctx.player;
        match name {
            "werewolf_despawn" => {
                let npc = ctx.npc;
                ctx.abort_attack_of(npc);
                ctx.npc_say_text("Cowardly guy!");
                ctx.delete_npc_oid(npc);
                self.crimson_werewolf.store(false, Ordering::Relaxed);
                ctx.cancel_script_timer("werewolf_cleanup", 0, player);
            }
            "ol_mahums_despawn" => {
                let timer = self.timer.fetch_add(1, Ordering::Relaxed) + 1;
                if ctx.is_cond(8) || timer >= 60 {
                    delete_slot(ctx, &self.ol_mahum_pilgrim);
                    delete_slot(ctx, &self.ol_mahum_inspector);
                    ctx.cancel_script_timer("ol_mahums_despawn", 0, player);
                    self.timer.store(0, Ordering::Relaxed);
                }
            }
            "betrayer_despawn" => delete_slot(ctx, &self.ol_mahum_betrayer),
            "werewolf_cleanup" => self.crimson_werewolf.store(false, Ordering::Relaxed),
            "lizardman_cleanup" => self.krudel_lizardman.store(false, Ordering::Relaxed),
            _ => {}
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let player = ctx.player;
        match ctx.state() {
            state::CREATED => {
                let class_id = ctx.player_class_id();
                htmltext = if class_id == CLERIC || class_id == SHILLIEN_ORACLE {
                    if ctx.player_level() < 39 { "30118-01.htm" } else { "30118-03.htm" }
                } else {
                    "30118-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    PUPINA => {
                        if cond < 3 {
                            htmltext = "30118-04a.htm".into();
                        } else if cond == 3 {
                            htmltext = "30118-05.htm".into();
                        } else if cond > 3 {
                            htmltext = "30118-07.htm".into();
                        }
                    }
                    SLA => {
                        if cond == 4 {
                            htmltext = "30666-01.htm".into();
                        } else if cond > 4 && cond < 10 {
                            htmltext = "30666-05.htm".into();
                        } else if cond == 10 {
                            htmltext = "30666-06.htm".into();
                            ctx.set_cond(11, true);
                            ctx.take_items(OL_MAHUM_MONEY, -1);
                            ctx.give_items(GREETINGS, 3);
                        } else if cond > 10 && cond < 20 {
                            htmltext = "30666-06.htm".into();
                        } else if cond == 20 {
                            htmltext = "30666-07.htm".into();
                            ctx.take_items(KATARI_LETTER, -1);
                            ctx.take_items(KAKAN_LETTER, -1);
                            ctx.take_items(NYAKURI_LETTER, -1);
                            ctx.take_items(RAMUS_LETTER, -1);
                            ctx.give_items(MARK_OF_REFORMER, 1);
                            ctx.add_exp_and_sp(164032, 17500);
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    KATARI => {
                        if cond == 5 || cond == 6 {
                            htmltext = "30668-01.htm".into();
                            if cond == 5 {
                                ctx.set_cond(6, true);
                                ctx.take_items(SLA_LETTER, -1);
                            }
                            if self.ol_mahum_pilgrim.load(Ordering::Relaxed) == 0
                                && self.ol_mahum_inspector.load(Ordering::Relaxed) == 0
                            {
                                let pilgrim = ctx.add_spawn(OL_MAHUM_PILGRIM, -4015, 40141, -3664, 0, false, 0).unwrap_or(0);
                                let inspector = ctx.add_spawn(OL_MAHUM_INSPECTOR, -4034, 40201, -3665, 0, false, 0).unwrap_or(0);
                                self.ol_mahum_pilgrim.store(pilgrim, Ordering::Relaxed);
                                self.ol_mahum_inspector.store(inspector, Ordering::Relaxed);
                                // Resets Ol Mahums' instances
                                ctx.start_script_timer("ol_mahums_despawn", 5000, 0, player, true);
                                ctx.npc_attack(inspector, pilgrim);
                                // TODO : make Npc be able to attack Attackable. (CT_0 comment)
                            }
                        } else if cond == 7 {
                            htmltext = "30668-01.htm".into();
                            if self.ol_mahum_pilgrim.load(Ordering::Relaxed) == 0 {
                                let pilgrim = ctx.add_spawn(OL_MAHUM_PILGRIM, -4015, 40141, -3664, 0, false, 0).unwrap_or(0);
                                self.ol_mahum_pilgrim.store(pilgrim, Ordering::Relaxed);
                                // Resets Ol Mahums' instances
                                ctx.start_script_timer("ol_mahums_despawn", 5000, 0, player, true);
                            }
                        } else if cond == 8 {
                            htmltext = "30668-02.htm".into();
                            if self.ol_mahum_betrayer.load(Ordering::Relaxed) == 0 {
                                let betrayer = ctx.add_spawn(OL_MAHUM_BETRAYER, -4106, 40174, -3660, 0, false, 0).unwrap_or(0);
                                self.ol_mahum_betrayer.store(betrayer, Ordering::Relaxed);
                                ctx.npc_set_running(betrayer);
                                ctx.npc_move_to(betrayer, -7732, 36787, -3709);
                                // Resets Ol Mahum Betrayer's instance
                                ctx.start_script_timer("betrayer_despawn", 40_000, 0, player, false);
                            }
                        } else if cond == 9 {
                            htmltext = "30668-03.htm".into();
                            ctx.set_cond(10, true);
                            ctx.take_items(LETTER_OF_BETRAYER, -1);
                            ctx.give_items(KATARI_LETTER, 1);
                        } else if cond > 9 {
                            htmltext = "30668-04.htm".into();
                        }
                    }
                    OL_MAHUM_PILGRIM => {
                        if cond == 7 {
                            htmltext = "30732-01.htm".into();
                            ctx.set_cond(8, true);
                            ctx.give_items(OL_MAHUM_MONEY, 1);
                        }
                    }
                    KAKAN => {
                        if cond == 11 || cond == 12 {
                            htmltext = "30669-01.htm".into();
                        } else if cond == 13 {
                            htmltext = "30669-04.htm".into();
                            ctx.set_cond(14, true);
                            ctx.take_items(GREETINGS, 1);
                            ctx.give_items(KAKAN_LETTER, 1);
                        } else if cond > 13 {
                            htmltext = "30669-04.htm".into();
                        }
                    }
                    NYAKURI => {
                        if cond == 14 || cond == 15 {
                            htmltext = "30670-01.htm".into();
                        } else if cond == 16 {
                            htmltext = "30670-04.htm".into();
                            ctx.set_cond(17, true);
                            ctx.take_items(GREETINGS, 1);
                            ctx.give_items(NYAKURI_LETTER, 1);
                        } else if cond > 16 {
                            htmltext = "30670-04.htm".into();
                        }
                    }
                    RAMUS => {
                        if cond == 17 {
                            htmltext = "30667-01.htm".into();
                            ctx.set_cond(18, true);
                            ctx.take_items(GREETINGS, 1);
                            ctx.give_items(UNDEAD_LIST, 1);
                        } else if cond == 18 {
                            htmltext = "30667-02.htm".into();
                        } else if cond == 19 {
                            htmltext = "30667-03.htm".into();
                            ctx.set_cond(20, true);
                            ctx.take_items(BONE_FRAGMENT_4, -1);
                            ctx.take_items(BONE_FRAGMENT_5, -1);
                            ctx.take_items(BONE_FRAGMENT_6, -1);
                            ctx.take_items(BONE_FRAGMENT_7, -1);
                            ctx.take_items(BONE_FRAGMENT_8, -1);
                            ctx.take_items(UNDEAD_LIST, -1);
                            ctx.give_items(RAMUS_LETTER, 1);
                        } else if cond > 19 {
                            htmltext = "30667-03.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let skill = ctx.attack_skill_id();
        // Crimson Werewolf leaves as soon as a player hits it with anything but the allowed skills.
        if ctx.npc_id == CRIMSON_WEREWOLF
            && !ctx.attack_is_summon()
            && ctx.npc_script_value() != 1
            && skill.is_none_or(|id| !ALLOWED_SKILLS.contains(&id))
        {
            ctx.set_npc_script_value(1);
            let (npc, player) = (ctx.npc, ctx.player);
            ctx.start_script_timer("werewolf_despawn", 1000, npc, player, false);
            return;
        }
        if !ctx.has_qs() {
            return;
        }
        let cond = ctx.cond();
        if ctx.npc_id == NAMELESS_REVENANT {
            // Only a kill right after Disrupt Undead counts, any other hit clears it.
            if cond == 1 || cond == 2 {
                ctx.set_npc_script_value(if skill == Some(DISRUPT_UNDEAD) { 1 } else { 2 });
            }
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let cond = ctx.cond();
        let player = ctx.player;
        match ctx.npc_id {
            NAMELESS_REVENANT => {
                if (cond == 1 || cond == 2)
                    && ctx.npc_script_value() == 1
                    && ctx.quest_items_count(RIPPED_DIARY) < 7
                {
                    ctx.give_items(RIPPED_DIARY, 1);
                    if ctx.quest_items_count(RIPPED_DIARY) >= 7 {
                        ctx.set_cond(2, true);
                        ctx.take_items(RIPPED_DIARY, -1);
                        let npc = ctx.npc;
                        ctx.add_spawn_at_object(ARURAUNE, npc, false, 300_000);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            ARURAUNE => {
                if cond == 2 {
                    ctx.set_cond(3, true);
                    ctx.give_items(HUGE_NAIL, 1);
                    ctx.npc_say_text("The concealed truth will always be revealed...!");
                }
            }
            OL_MAHUM_INSPECTOR => {
                if cond == 6 {
                    ctx.set_cond(7, true);
                }
            }
            OL_MAHUM_BETRAYER => {
                if cond == 8 {
                    ctx.set_cond(9, true);
                    ctx.give_items(LETTER_OF_BETRAYER, 1);
                    ctx.cancel_script_timer("betrayer_despawn", 0, player);
                    self.ol_mahum_betrayer.store(0, Ordering::Relaxed);
                }
            }
            CRIMSON_WEREWOLF => {
                if cond == 12 {
                    ctx.set_cond(13, true);
                    ctx.cancel_script_timer("werewolf_cleanup", 0, player);
                    self.crimson_werewolf.store(false, Ordering::Relaxed);
                }
            }
            KRUDEL_LIZARDMAN => {
                if cond == 15 {
                    ctx.set_cond(16, true);
                    ctx.cancel_script_timer("lizardman_cleanup", 0, player);
                    self.krudel_lizardman.store(false, Ordering::Relaxed);
                }
            }
            SILENT_HORROR => bone(
                ctx,
                cond,
                BONE_FRAGMENT_4,
                [BONE_FRAGMENT_5, BONE_FRAGMENT_6, BONE_FRAGMENT_7, BONE_FRAGMENT_8],
            ),
            SKELETON_LORD => bone(
                ctx,
                cond,
                BONE_FRAGMENT_5,
                [BONE_FRAGMENT_4, BONE_FRAGMENT_6, BONE_FRAGMENT_7, BONE_FRAGMENT_8],
            ),
            SKELETON_MARKSMAN => bone(
                ctx,
                cond,
                BONE_FRAGMENT_6,
                [BONE_FRAGMENT_4, BONE_FRAGMENT_5, BONE_FRAGMENT_7, BONE_FRAGMENT_8],
            ),
            MISERY_SKELETON => bone(
                ctx,
                cond,
                BONE_FRAGMENT_7,
                [BONE_FRAGMENT_4, BONE_FRAGMENT_5, BONE_FRAGMENT_6, BONE_FRAGMENT_8],
            ),
            SKELETON_ARCHER => bone(
                ctx,
                cond,
                BONE_FRAGMENT_8,
                [BONE_FRAGMENT_4, BONE_FRAGMENT_5, BONE_FRAGMENT_6, BONE_FRAGMENT_7],
            ),
            _ => {}
        }
    }
}
