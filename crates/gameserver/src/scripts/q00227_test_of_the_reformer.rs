//! Quest 227: Test of the Reformer.
//!
//! The fields hold the object ids of the NPCs that the quest spawns once for all players, 0
//! for none.

use std::sync::atomic::{AtomicI32, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::model::stats::Stat;
use crate::scripts::second_class_quest::{give_diamonds_of_level_39, killer_is_in_range};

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

const OL_MAHUM_DESPAWN_MS: u64 = 300_000;
const BETRAYER_DESPAWN_MS: u64 = 60_000;
/// How much the Crimson Werewolf and the Krudel Lizardman hate their first
/// target, the Pilgrim, and then whoever hits them, for each hit.
const ATTACK_DESIRE: f64 = 2000.0;

pub struct Q00227TestOfTheReformer {
    ol_mahum_inspector: AtomicI32,
    ol_mahum_pilgrim_katari: AtomicI32,
    ol_mahum_pilgrim_kakan: AtomicI32,
    ol_mahum_pilgrim_nyakuri: AtomicI32,
    ol_mahum_betrayer: AtomicI32,
    crimson_werewolf: AtomicI32,
    krudel_lizardman: AtomicI32,
}

impl Q00227TestOfTheReformer {
    pub fn new() -> Self {
        Self {
            ol_mahum_inspector: AtomicI32::new(0),
            ol_mahum_pilgrim_katari: AtomicI32::new(0),
            ol_mahum_pilgrim_kakan: AtomicI32::new(0),
            ol_mahum_pilgrim_nyakuri: AtomicI32::new(0),
            ol_mahum_betrayer: AtomicI32::new(0),
            crimson_werewolf: AtomicI32::new(0),
            krudel_lizardman: AtomicI32::new(0),
        }
    }

    fn spawn_katari_pilgrim(&self, ctx: &mut QuestCtx) {
        ctx.spawn_unless_alive(
            &self.ol_mahum_pilgrim_katari,
            OL_MAHUM_PILGRIM,
            (-4015, 40141, -3664),
            OL_MAHUM_DESPAWN_MS,
        );
    }
}

impl Default for Q00227TestOfTheReformer {
    fn default() -> Self {
        Self::new()
    }
}

/// `monster` turns on the pilgrim, and leaves him for a player who hits it.
fn attack_pilgrim(ctx: &mut QuestCtx, monster: i32, pilgrim: &AtomicI32) {
    ctx.add_damage_hate(monster, pilgrim.load(Ordering::Relaxed), 0.0, ATTACK_DESIRE);
    ctx.npc_set_running(monster);
    ctx.set_npc_attack_intention(monster);
}

/// A bone fragment, only one of each. With the other four, the quest goes to condition 19.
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
        &[NAMELESS_REVENANT, CRIMSON_WEREWOLF, KRUDEL_LIZARDMAN]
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
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30118-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    if give_diamonds_of_level_39(ctx) {
                        htmltext = "30118-04b.htm".into();
                    }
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
                ctx.spawn_unless_alive(
                    &self.ol_mahum_pilgrim_kakan,
                    OL_MAHUM_PILGRIM,
                    (-9282, -89975, -2331),
                    OL_MAHUM_DESPAWN_MS,
                );
                // It may only be hunted with low level spells, so it never resists magic whatever magic success formula is configured.
                if let Some(werewolf) = ctx.spawn_unless_alive(
                    &self.crimson_werewolf,
                    CRIMSON_WEREWOLF,
                    (-9382, -89852, -2333),
                    299_000,
                ) {
                    ctx.set_fixed_stat(werewolf, Stat::MagicSuccessRes, 0.0);
                    attack_pilgrim(ctx, werewolf, &self.ol_mahum_pilgrim_kakan);
                }
            }
            "30670-03.htm" => {
                if ctx.is_cond(14) {
                    ctx.set_cond(15, true);
                }
                if ctx.is_cond(15) {
                    ctx.spawn_unless_alive(
                        &self.ol_mahum_pilgrim_nyakuri,
                        OL_MAHUM_PILGRIM,
                        (125947, -180049, -1778),
                        OL_MAHUM_DESPAWN_MS,
                    );
                    if let Some(krudel) = ctx.spawn_unless_alive(
                        &self.krudel_lizardman,
                        KRUDEL_LIZARDMAN,
                        (126019, -179983, -1781),
                        299_000,
                    ) {
                        attack_pilgrim(ctx, krudel, &self.ol_mahum_pilgrim_nyakuri);
                    }
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name == "werewolf_despawn" {
            let npc = ctx.npc;
            ctx.abort_attack_of(npc);
            ctx.npc_say_text("Cowardly guy!");
            ctx.delete_npc_oid(npc);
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
                    if ctx.player_level() < 39 {
                        "30118-01.htm"
                    } else {
                        "30118-03.htm"
                    }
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
                            self.spawn_katari_pilgrim(ctx);
                            let inspector = ctx.spawn_unless_alive(
                                &self.ol_mahum_inspector,
                                OL_MAHUM_INSPECTOR,
                                (-4034, 40201, -3665),
                                OL_MAHUM_DESPAWN_MS,
                            );
                            if let Some(inspector) = inspector {
                                ctx.npc_attack(
                                    inspector,
                                    self.ol_mahum_pilgrim_katari.load(Ordering::Relaxed),
                                );
                            }
                        } else if cond == 7 {
                            htmltext = "30668-01.htm".into();
                            self.spawn_katari_pilgrim(ctx);
                        } else if cond == 8 {
                            htmltext = "30668-02.htm".into();
                            if let Some(betrayer) = ctx.spawn_unless_alive(
                                &self.ol_mahum_betrayer,
                                OL_MAHUM_BETRAYER,
                                (-4106, 40174, -3660),
                                BETRAYER_DESPAWN_MS,
                            ) {
                                ctx.npc_set_running(betrayer);
                                ctx.npc_move_to(betrayer, -7732, 36787, -3709);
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
                            let pilgrim = ctx.npc;
                            ctx.schedule_despawn(pilgrim, 5000);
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
            let npc = ctx.npc;
            ctx.start_script_timer("werewolf_despawn", 1000, npc, 0, false);
            return;
        }
        if ctx.npc_id == CRIMSON_WEREWOLF || ctx.npc_id == KRUDEL_LIZARDMAN {
            let (npc, attacker) = (ctx.npc, ctx.killing_playable());
            ctx.add_damage_hate(npc, attacker, 0.0, ATTACK_DESIRE);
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
        if !ctx.has_qs() || !ctx.is_started() || !killer_is_in_range(ctx) {
            return;
        }
        let cond = ctx.cond();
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
                }
            }
            CRIMSON_WEREWOLF => {
                if cond == 12 {
                    ctx.set_cond(13, true);
                }
            }
            KRUDEL_LIZARDMAN => {
                if cond == 15 {
                    ctx.set_cond(16, true);
                }
            }
            SILENT_HORROR => bone(
                ctx,
                cond,
                BONE_FRAGMENT_4,
                [
                    BONE_FRAGMENT_5,
                    BONE_FRAGMENT_6,
                    BONE_FRAGMENT_7,
                    BONE_FRAGMENT_8,
                ],
            ),
            SKELETON_LORD => bone(
                ctx,
                cond,
                BONE_FRAGMENT_5,
                [
                    BONE_FRAGMENT_4,
                    BONE_FRAGMENT_6,
                    BONE_FRAGMENT_7,
                    BONE_FRAGMENT_8,
                ],
            ),
            SKELETON_MARKSMAN => bone(
                ctx,
                cond,
                BONE_FRAGMENT_6,
                [
                    BONE_FRAGMENT_4,
                    BONE_FRAGMENT_5,
                    BONE_FRAGMENT_7,
                    BONE_FRAGMENT_8,
                ],
            ),
            MISERY_SKELETON => bone(
                ctx,
                cond,
                BONE_FRAGMENT_7,
                [
                    BONE_FRAGMENT_4,
                    BONE_FRAGMENT_5,
                    BONE_FRAGMENT_6,
                    BONE_FRAGMENT_8,
                ],
            ),
            SKELETON_ARCHER => bone(
                ctx,
                cond,
                BONE_FRAGMENT_8,
                [
                    BONE_FRAGMENT_4,
                    BONE_FRAGMENT_5,
                    BONE_FRAGMENT_6,
                    BONE_FRAGMENT_7,
                ],
            ),
            _ => {}
        }
    }
}
