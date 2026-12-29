//! Quest 226: Test of the Healer.
//!
//! The script stores the object id of Tatoma, 0 for none.

use std::sync::Mutex;
use std::sync::atomic::AtomicI32;

use crate::game_loop::npc::npc_id_of;
use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_39, killer_is_in_range};

// NPCs
const BANDELLOS: i32 = 30473;
const SORIUS: i32 = 30327;
const ALLANA: i32 = 30424;
const PERRIN: i32 = 30428;
const GUPU: i32 = 30658;
const ORPHAN_GIRL: i32 = 30659;
const WINDY_SHAORING: i32 = 30660;
const MYSTERIOUS_DARKELF: i32 = 30661;
const PIPER_LONGBOW: i32 = 30662;
const SLEIN_SHINING_BLADE: i32 = 30663;
const KAIN_FLYING_KNIFE: i32 = 30664;
const KRISTINA: i32 = 30665;
const DAURIN_HAMMERCRUSH: i32 = 30674;
// Monsters
const LETO_LIZARDMAN_AGENT: i32 = 27122;
const LETO_LIZARDMAN_LEADER: i32 = 27123;
const LETO_LIZARDMAN_ASSASSIN: i32 = 27124;
const LETO_LIZARDMAN_SNIPER: i32 = 27125;
const LETO_LIZARDMAN_WIZARD: i32 = 27126;
const LETO_LIZARDMAN_LORD: i32 = 27127;
const TATOMA: i32 = 27134;
// Items
const REPORT_OF_PERRIN: i32 = 2810;
const KRISTINA_LETTER: i32 = 2811;
const PICTURE_OF_WINDY: i32 = 2812;
const GOLDEN_STATUE: i32 = 2813;
const WINDY_PEBBLES: i32 = 2814;
const ORDER_OF_SORIUS: i32 = 2815;
const SECRET_LETTER_1: i32 = 2816;
const SECRET_LETTER_2: i32 = 2817;
const SECRET_LETTER_3: i32 = 2818;
const SECRET_LETTER_4: i32 = 2819;
const ADENA: i32 = 57;
// Rewards
const MARK_OF_HEALER: i32 = 2820;
// PlayerClass ordinals
const KNIGHT: i32 = 4;
const CLERIC: i32 = 15;
const ELVEN_KNIGHT: i32 = 19;
const ORACLE: i32 = 29;

/// How long Tatoma and the Leto lizardmen stay.
const DESPAWN_MS: u64 = 200_000;

pub struct Q00226TestOfTheHealer {
    tatoma: AtomicI32,
    /// The object ids of the lizardmen that attacked at Daurin's.
    daurin_ambush: Mutex<Vec<i32>>,
}

impl Q00226TestOfTheHealer {
    pub fn new() -> Self {
        Self {
            tatoma: AtomicI32::new(0),
            daurin_ambush: Mutex::new(Vec::new()),
        }
    }

    fn daurin_ambush(&self) -> std::sync::MutexGuard<'_, Vec<i32>> {
        self.daurin_ambush.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn call_daurin_ambush(&self, ctx: &mut QuestCtx, npc_ids: &[i32]) {
        let daurin = ctx.npc;
        for &npc_id in npc_ids {
            if let Some(lizardman) = ctx.add_spawn_at_object(npc_id, daurin, true, DESPAWN_MS) {
                self.daurin_ambush().push(lizardman);
            }
        }
    }

    /// The ambush is shared by all players. The leader must be there for each of
    /// them, because only his death counts.
    fn call_daurin_ambush_again(&self, ctx: &mut QuestCtx) {
        let mut ambush = self.daurin_ambush().clone();
        ambush.retain(|&lizardman| !ctx.is_oid_dead(lizardman));
        let is_leader_there = ambush
            .iter()
            .any(|&lizardman| npc_id_of(ctx.world, lizardman) == Some(LETO_LIZARDMAN_LEADER));
        let is_small = ambush.len() < 3;
        *self.daurin_ambush() = ambush;
        if is_small {
            self.call_daurin_ambush(ctx, &[LETO_LIZARDMAN_AGENT, LETO_LIZARDMAN_LEADER]);
        } else if !is_leader_there {
            self.call_daurin_ambush(ctx, &[LETO_LIZARDMAN_LEADER]);
        }
    }
}

impl Default for Q00226TestOfTheHealer {
    fn default() -> Self {
        Self::new()
    }
}

/// Spawns the NPC at the player until `count` of them are visible there. Stops when a spawn
/// fails.
fn check_spawn(ctx: &mut QuestCtx, npc_id: i32, count: usize) {
    let mut found = 0;
    while found < count {
        found = ctx.visible_npc_count(npc_id);
        if found < count {
            let player = ctx.player;
            if ctx
                .add_spawn_at_object(npc_id, player, true, DESPAWN_MS)
                .is_none()
            {
                return;
            }
        }
    }
}

fn spawn_on_player(ctx: &mut QuestCtx, ids: [i32; 3]) {
    let player = ctx.player;
    for id in ids {
        ctx.add_spawn_at_object(id, player, true, DESPAWN_MS);
    }
}

impl QuestScript for Q00226TestOfTheHealer {
    fn id(&self) -> i32 {
        226
    }
    fn name(&self) -> &'static str {
        "Q00226_TestOfTheHealer"
    }
    fn description(&self) -> &'static str {
        "Test of the Healer"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00226_TestOfTheHealer"
    }
    fn start_npcs(&self) -> &[i32] {
        &[BANDELLOS]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            BANDELLOS,
            SORIUS,
            ALLANA,
            PERRIN,
            GUPU,
            ORPHAN_GIRL,
            WINDY_SHAORING,
            MYSTERIOUS_DARKELF,
            PIPER_LONGBOW,
            SLEIN_SHINING_BLADE,
            KAIN_FLYING_KNIFE,
            KRISTINA,
            DAURIN_HAMMERCRUSH,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            LETO_LIZARDMAN_LEADER,
            LETO_LIZARDMAN_ASSASSIN,
            LETO_LIZARDMAN_SNIPER,
            LETO_LIZARDMAN_WIZARD,
            LETO_LIZARDMAN_LORD,
            TATOMA,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            REPORT_OF_PERRIN,
            KRISTINA_LETTER,
            PICTURE_OF_WINDY,
            GOLDEN_STATUE,
            WINDY_PEBBLES,
            ORDER_OF_SORIUS,
            SECRET_LETTER_1,
            SECRET_LETTER_2,
            SECRET_LETTER_3,
            SECRET_LETTER_4,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30473-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    if give_diamonds_of_level_39(ctx) {
                        htmltext = "30473-04a.htm".into();
                    }
                    ctx.give_items(REPORT_OF_PERRIN, 1);
                }
            }
            "30473-09.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[GOLDEN_STATUE]) {
                    ctx.take_items(GOLDEN_STATUE, -1);
                    ctx.give_items(MARK_OF_HEALER, 1);
                    ctx.add_exp_and_sp(134839, 50000);
                    let player = ctx.player;
                    ctx.broadcast_social_action(player, 3);
                    ctx.exit_quest(false, true);
                }
            }
            "30428-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
                if ctx.is_cond(2) {
                    ctx.spawn_unless_alive(
                        &self.tatoma,
                        TATOMA,
                        (-93254, 147559, -2679),
                        DESPAWN_MS,
                    );
                }
            }
            "30658-02.htm" => {
                if ctx.quest_items_count(ADENA) >= 100_000 {
                    ctx.set_cond(7, true);
                    ctx.take_items(ADENA, 100_000);
                    ctx.give_items(PICTURE_OF_WINDY, 1);
                } else {
                    htmltext = "30658-05.htm".into();
                }
            }
            "30658-03.htm" => ctx.set_var("gupu", "1"),
            "30658-07.htm" => {
                if ctx.is_cond(8) {
                    ctx.set_cond(9, true);
                }
            }
            "30660-03.htm" => {
                if ctx.is_cond(7) && ctx.has_quest_items(&[PICTURE_OF_WINDY]) {
                    ctx.set_cond(8, true);
                    ctx.take_items(PICTURE_OF_WINDY, -1);
                    ctx.give_items(WINDY_PEBBLES, 1);
                }
            }
            "30674-02.htm" => {
                if ctx.is_cond(10) && ctx.has_quest_items(&[ORDER_OF_SORIUS]) {
                    ctx.set_cond(11, true);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_BEFORE_BATTLE);
                    ctx.take_items(ORDER_OF_SORIUS, -1);
                    self.call_daurin_ambush(
                        ctx,
                        &[
                            LETO_LIZARDMAN_AGENT,
                            LETO_LIZARDMAN_AGENT,
                            LETO_LIZARDMAN_LEADER,
                        ],
                    );
                }
            }
            "30665-02.htm" => {
                if ctx.is_started()
                    && ctx.has_quest_items(&[
                        SECRET_LETTER_1,
                        SECRET_LETTER_2,
                        SECRET_LETTER_3,
                        SECRET_LETTER_4,
                    ])
                {
                    ctx.set_cond(22, true);
                    ctx.take_items(SECRET_LETTER_1, -1);
                    ctx.take_items(SECRET_LETTER_2, -1);
                    ctx.take_items(SECRET_LETTER_3, -1);
                    ctx.take_items(SECRET_LETTER_4, -1);
                    ctx.give_items(KRISTINA_LETTER, 1);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                let class_id = ctx.player_class_id();
                htmltext = if class_id != KNIGHT
                    && class_id != ELVEN_KNIGHT
                    && class_id != CLERIC
                    && class_id != ORACLE
                {
                    "30473-01.htm"
                } else if ctx.player_level() < 39 {
                    "30473-02.htm"
                } else {
                    "30473-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    BANDELLOS => {
                        if cond < 23 {
                            htmltext = "30473-05.htm".into();
                        } else if !ctx.has_quest_items(&[GOLDEN_STATUE]) {
                            htmltext = "30473-06.htm".into();
                            ctx.give_items(MARK_OF_HEALER, 1);
                            ctx.add_exp_and_sp(118304, 26250);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        } else {
                            htmltext = "30473-07.htm".into();
                        }
                    }
                    PERRIN => {
                        if cond < 3 {
                            htmltext = "30428-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "30428-03.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(REPORT_OF_PERRIN, -1);
                        } else {
                            htmltext = "30428-04.htm".into();
                        }
                    }
                    ORPHAN_GIRL => htmltext = format!("30659-0{}.htm", ctx.roll_range(1, 5)),
                    ALLANA => {
                        if cond == 4 {
                            htmltext = "30424-01.htm".into();
                            ctx.set_cond(5, true);
                        } else if cond > 4 {
                            htmltext = "30424-02.htm".into();
                        }
                    }
                    GUPU => {
                        if ctx.get_int("gupu") == 1 && (5..=8).contains(&cond) {
                            htmltext = "30658-07.htm".into();
                            ctx.set_cond(9, true);
                        } else if cond == 5 {
                            htmltext = "30658-01.htm".into();
                            ctx.set_cond(6, true);
                        } else if cond == 6 {
                            htmltext = "30658-01.htm".into();
                        } else if cond == 7 {
                            htmltext = "30658-04.htm".into();
                        } else if cond == 8 {
                            htmltext = "30658-06.htm".into();
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.take_items(WINDY_PEBBLES, -1);
                            ctx.give_items(GOLDEN_STATUE, 1);
                        } else if cond > 8 {
                            htmltext = "30658-07.htm".into();
                        }
                    }
                    WINDY_SHAORING => {
                        if cond == 7 {
                            htmltext = "30660-01.htm".into();
                        } else if ctx.has_quest_items(&[WINDY_PEBBLES]) {
                            htmltext = "30660-04.htm".into();
                        }
                    }
                    SORIUS => {
                        if cond == 9 {
                            htmltext = "30327-01.htm".into();
                            ctx.set_cond(10, true);
                            ctx.give_items(ORDER_OF_SORIUS, 1);
                        } else if cond > 9 && cond < 22 {
                            htmltext = "30327-02.htm".into();
                        } else if cond == 22 {
                            htmltext = "30327-03.htm".into();
                            ctx.set_cond(23, true);
                            ctx.take_items(KRISTINA_LETTER, -1);
                        } else if cond == 23 {
                            htmltext = "30327-04.htm".into();
                        }
                    }
                    DAURIN_HAMMERCRUSH => {
                        if cond == 10 {
                            htmltext = "30674-01.htm".into();
                        } else if cond == 11 {
                            htmltext = "30674-02a.htm".into();
                            self.call_daurin_ambush_again(ctx);
                        } else if cond == 12 {
                            htmltext = "30674-03.htm".into();
                            ctx.set_cond(13, true);
                        } else if cond > 12 {
                            htmltext = "30674-04.htm".into();
                        }
                    }
                    PIPER_LONGBOW | SLEIN_SHINING_BLADE | KAIN_FLYING_KNIFE => {
                        let npc_id = ctx.npc_id;
                        if cond == 13 || cond == 14 {
                            htmltext = format!("{npc_id}-01.htm");
                        } else if cond > 14 && cond < 19 {
                            htmltext = format!("{npc_id}-02.htm");
                        } else if cond > 18 && cond < 22 {
                            htmltext = format!("{npc_id}-03.htm");
                            ctx.set_cond(21, true);
                        }
                    }
                    MYSTERIOUS_DARKELF => {
                        if cond == 13 {
                            htmltext = "30661-01.htm".into();
                            ctx.set_cond(14, false);
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_BEFORE_BATTLE);
                            spawn_on_player(ctx, [LETO_LIZARDMAN_ASSASSIN; 3]);
                        } else if cond == 14 {
                            htmltext = "30661-01.htm".into();
                            check_spawn(ctx, LETO_LIZARDMAN_ASSASSIN, 3);
                        } else if cond == 15 {
                            htmltext = "30661-02.htm".into();
                            ctx.set_cond(16, false);
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_BEFORE_BATTLE);
                            spawn_on_player(ctx, [LETO_LIZARDMAN_SNIPER; 3]);
                        } else if cond == 16 {
                            htmltext = "30661-02.htm".into();
                            check_spawn(ctx, LETO_LIZARDMAN_SNIPER, 3);
                        } else if cond == 17 {
                            htmltext = "30661-03.htm".into();
                            ctx.set_cond(18, false);
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_BEFORE_BATTLE);
                            spawn_on_player(
                                ctx,
                                [
                                    LETO_LIZARDMAN_WIZARD,
                                    LETO_LIZARDMAN_WIZARD,
                                    LETO_LIZARDMAN_LORD,
                                ],
                            );
                        } else if cond == 18 {
                            htmltext = "30661-03.htm".into();
                            check_spawn(ctx, LETO_LIZARDMAN_WIZARD, 2);
                            check_spawn(ctx, LETO_LIZARDMAN_LORD, 1);
                        } else if cond == 19 {
                            htmltext = "30661-04.htm".into();
                            ctx.set_cond(20, true);
                        } else if cond == 20 || cond == 21 {
                            htmltext = "30661-04.htm".into();
                        }
                    }
                    KRISTINA => {
                        htmltext = if cond > 18 && cond < 22 {
                            "30665-01.htm"
                        } else if cond > 21 {
                            "30665-04.htm"
                        } else {
                            "30665-03.htm"
                        }
                        .into();
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() || !killer_is_in_range(ctx) {
            return;
        }
        let cond = ctx.cond();
        match ctx.npc_id {
            TATOMA => {
                if cond == 1 || cond == 2 {
                    ctx.set_cond(3, true);
                }
            }
            LETO_LIZARDMAN_LEADER => {
                if cond == 10 || cond == 11 {
                    ctx.set_cond(12, true);
                    ctx.give_items(SECRET_LETTER_1, 1);
                }
            }
            LETO_LIZARDMAN_ASSASSIN => {
                if cond == 13 || cond == 14 {
                    ctx.set_cond(15, true);
                    ctx.give_items(SECRET_LETTER_2, 1);
                }
            }
            LETO_LIZARDMAN_SNIPER => {
                if cond == 15 || cond == 16 {
                    ctx.set_cond(17, true);
                    ctx.give_items(SECRET_LETTER_3, 1);
                }
            }
            LETO_LIZARDMAN_LORD => {
                if cond == 17 || cond == 18 {
                    ctx.set_cond(19, true);
                    ctx.give_items(SECRET_LETTER_4, 1);
                }
            }
            _ => {}
        }
    }
}
