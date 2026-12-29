//! Quest 255: Tutorial.
//!
//! Character creation starts this script's state, and the server sends it events by name:
//! `UC` when the player enters the world, `TEn` for links in the tutorial window, `QMn` for
//! clicks on the question mark, and `CEn` for things that happen to the player (`CE40`
//! level-up, `CE30` death, `CE45` HP below 30 %, and picking up adena or a Blue Gemstone).
//!
//! It never shows in the quest list. The NPCs of the tutorial are in `Q00999_Tutorial`,
//! which reads and writes this state's `Ex` and `ucMemo`.

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub const QUEST_NAME: &str = "Q00255_Tutorial";

const TUTORIAL_SOUND: &str = "ItemSound.quest_tutorial";

/// Quest Timer (`Ex == -2`): `[classId, voice, html]`.
const QTEXMTWO: [(i32, &str, &str); 9] = [
    (0, "tutorial_voice_001a", "tutorial_human_fighter001.htm"),
    (10, "tutorial_voice_001b", "tutorial_human_mage001.htm"),
    (18, "tutorial_voice_001c", "tutorial_elven_fighter001.htm"),
    (25, "tutorial_voice_001d", "tutorial_elven_mage001.htm"),
    (31, "tutorial_voice_001e", "tutorial_delf_fighter001.htm"),
    (38, "tutorial_voice_001f", "tutorial_delf_mage001.htm"),
    (44, "tutorial_voice_001g", "tutorial_orc_fighter001.htm"),
    (49, "tutorial_voice_001h", "tutorial_orc_mage001.htm"),
    (53, "tutorial_voice_001i", "tutorial_dwarven_fighter001.htm"),
];

/// Client Event Enable (8): `[classId, html, x, y, z]`.
const CEEA: [(i32, &str, i32, i32, i32); 9] = [
    (0, "tutorial_human_fighter007.htm", -71424, 258336, -3109),
    (10, "tutorial_human_mage007.htm", -91036, 248044, -3568),
    (18, "tutorial_elf007.htm", 46112, 41200, -3504),
    (25, "tutorial_elf007.htm", 46112, 41200, -3504),
    (31, "tutorial_delf007.htm", 28384, 11056, -4233),
    (38, "tutorial_delf007.htm", 28384, 11056, -4233),
    (44, "tutorial_orc007.htm", -56736, -113680, -672),
    (49, "tutorial_orc007.htm", -56736, -113680, -672),
    (53, "tutorial_dwarven_fighter007.htm", 108567, -173994, -406),
];

/// Question Mark Clicked (9 & 11), learning skills: `[classId, html, x, y, z]`.
const QMCA: [(i32, &str, i32, i32, i32); 9] = [
    (0, "tutorial_fighter017.htm", -83165, 242711, -3720),
    (10, "tutorial_mage017.htm", -85247, 244718, -3720),
    (18, "tutorial_fighter017.htm", 45610, 52206, -2792),
    (25, "tutorial_mage017.htm", 45610, 52206, -2792),
    (31, "tutorial_fighter017.htm", 10344, 14445, -4242),
    (38, "tutorial_mage017.htm", 10344, 14445, -4242),
    (44, "tutorial_fighter017.htm", -46324, -114384, -200),
    (49, "tutorial_fighter017.htm", -46305, -112763, -200),
    (53, "tutorial_fighter017.htm", 115447, -182672, -1440),
];

/// Question Mark Clicked (24), newbie level.
fn qmcb(class_id: i32) -> Option<&'static str> {
    Some(match class_id {
        0 | 10 => "tutorial_human009.htm",
        18 | 25 => "tutorial_elf009.htm",
        31 | 38 => "tutorial_delf009.htm",
        44 | 49 => "tutorial_orc009.htm",
        53 => "tutorial_dwarven009.htm",
        _ => return None,
    })
}

/// Question Mark Clicked (35), 1st class transfer.
fn qmcc(class_id: i32) -> Option<&'static str> {
    Some(match class_id {
        0 => "tutorial_21.htm",
        10 => "tutorial_21a.htm",
        18 => "tutorial_21b.htm",
        25 => "tutorial_21c.htm",
        31 => "tutorial_21g.htm",
        38 => "tutorial_21h.htm",
        44 => "tutorial_21d.htm",
        49 => "tutorial_21e.htm",
        53 => "tutorial_21f.htm",
        _ => return None,
    })
}

/// Tutorial Close Link (26), 2nd class transfer.
fn tcla(class_id: i32) -> Option<&'static str> {
    Some(match class_id {
        1 => "tutorial_22w.htm",
        4 => "tutorial_22.htm",
        7 => "tutorial_22b.htm",
        11 => "tutorial_22c.htm",
        15 => "tutorial_22d.htm",
        19 => "tutorial_22e.htm",
        22 => "tutorial_22f.htm",
        26 => "tutorial_22g.htm",
        29 => "tutorial_22h.htm",
        32 => "tutorial_22n.htm",
        35 => "tutorial_22o.htm",
        39 => "tutorial_22p.htm",
        42 => "tutorial_22q.htm",
        45 => "tutorial_22i.htm",
        47 => "tutorial_22j.htm",
        50 => "tutorial_22k.htm",
        54 => "tutorial_22l.htm",
        56 => "tutorial_22m.htm",
        _ => return None,
    })
}

/// Tutorial Close Link (23), 2nd class transfer.
fn tclb(class_id: i32) -> Option<&'static str> {
    Some(match class_id {
        4 => "tutorial_22aa.htm",
        7 => "tutorial_22ba.htm",
        11 => "tutorial_22ca.htm",
        15 => "tutorial_22da.htm",
        19 => "tutorial_22ea.htm",
        22 => "tutorial_22fa.htm",
        26 => "tutorial_22ga.htm",
        32 => "tutorial_22na.htm",
        35 => "tutorial_22oa.htm",
        39 => "tutorial_22pa.htm",
        50 => "tutorial_22ka.htm",
        _ => return None,
    })
}

/// Tutorial Close Link (24), 2nd class transfer.
fn tclc(class_id: i32) -> Option<&'static str> {
    Some(match class_id {
        4 => "tutorial_22ab.htm",
        7 => "tutorial_22bb.htm",
        11 => "tutorial_22cb.htm",
        15 => "tutorial_22db.htm",
        19 => "tutorial_22eb.htm",
        22 => "tutorial_22fb.htm",
        26 => "tutorial_22gb.htm",
        32 => "tutorial_22nb.htm",
        35 => "tutorial_22ob.htm",
        39 => "tutorial_22pb.htm",
        50 => "tutorial_22kb.htm",
        _ => return None,
    })
}

/// The last row for this class: page and position. The page is empty if there is none.
fn location_row(
    table: &[(i32, &'static str, i32, i32, i32)],
    class_id: i32,
) -> (&'static str, i32, i32, i32) {
    table
        .iter()
        .rev()
        .find(|row| row.0 == class_id)
        .map_or(("", 0, 0, 0), |row| (row.1, row.2, row.3, row.4))
}

/// The number after the two letters of an event.
fn event_number(event: &str) -> Option<i32> {
    event.get(2..)?.parse().ok()
}

pub struct Tutorial;

impl QuestScript for Tutorial {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        QUEST_NAME
    }
    fn description(&self) -> &'static str {
        "Tutorial"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00255_Tutorial"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.world.cfg.character.disable_tutorial {
            return Some(String::new());
        }
        // Tutorial bypasses come from the client, so malformed values are
        // ignored instead of throwing.
        if ((event.starts_with("TE") && !event.eq_ignore_ascii_case("TE"))
            || event.starts_with("CE")
            || event.starts_with("QM"))
            && event_number(event).is_none()
        {
            return None;
        }
        if !ctx.has_qs() {
            return None;
        }
        let mut html = "";
        let class_id = ctx.player_class_id();
        let ex = ctx.get_int("Ex");
        let player = ctx.player;
        if event.starts_with("UC") {
            if ctx.player_level() < 6 && ctx.get_int("onlyone") == 0 {
                match ctx.get_int("ucMemo") {
                    0 => {
                        ctx.set_var("ucMemo", "0");
                        ctx.start_script_timer("QT", 10_000, 0, player, false);
                        ctx.set_var("Ex", "-2");
                    }
                    1 => {
                        ctx.tutorial_show_question_mark(1);
                        ctx.play_tutorial_voice("tutorial_voice_006");
                        ctx.play_sound(TUTORIAL_SOUND);
                    }
                    2 => {
                        if ex == 2 {
                            ctx.tutorial_show_question_mark(3);
                        } else if ctx.quest_items_count(6353) > 0 {
                            ctx.tutorial_show_question_mark(5);
                        }
                        ctx.play_sound(TUTORIAL_SOUND);
                    }
                    3 => {
                        ctx.tutorial_show_question_mark(12);
                        ctx.play_sound(TUTORIAL_SOUND);
                        ctx.tutorial_enable_client_event(0);
                    }
                    _ => {}
                }
            }
        }
        // Tutorial close
        else if event.starts_with("TE") {
            ctx.cancel_script_timers("TE");
            if !event.eq_ignore_ascii_case("TE") {
                match event_number(event).unwrap_or(-1) {
                    0 => ctx.tutorial_close_html(),
                    1 => {
                        ctx.tutorial_close_html();
                        ctx.play_tutorial_voice("tutorial_voice_006");
                        ctx.tutorial_show_question_mark(1);
                        ctx.play_sound(TUTORIAL_SOUND);
                        ctx.start_script_timer("QT", 30_000, 0, player, false);
                        ctx.set_var("Ex", "-4");
                    }
                    2 => {
                        ctx.play_tutorial_voice("tutorial_voice_003");
                        html = "tutorial_02.htm";
                        ctx.tutorial_enable_client_event(1);
                        ctx.set_var("Ex", "-5");
                    }
                    3 => {
                        html = "tutorial_03.htm";
                        ctx.tutorial_enable_client_event(2);
                    }
                    5 => {
                        html = "tutorial_05.htm";
                        ctx.tutorial_enable_client_event(8);
                    }
                    7 => {
                        html = "tutorial_100.htm";
                        ctx.tutorial_enable_client_event(0);
                    }
                    8 => {
                        html = "tutorial_101.htm";
                        ctx.tutorial_enable_client_event(0);
                    }
                    10 => {
                        html = "tutorial_103.htm";
                        ctx.tutorial_enable_client_event(0);
                    }
                    12 => ctx.tutorial_close_html(),
                    23 => html = tclb(class_id).unwrap_or(html),
                    24 => html = tclc(class_id).unwrap_or(html),
                    25 => html = "tutorial_22cc.htm",
                    26 => html = tcla(class_id).unwrap_or(html),
                    27 => html = "tutorial_29.htm",
                    28 => html = "tutorial_28.htm",
                    _ => {}
                }
            }
        }
        // Client Event
        else if event.starts_with("CE") {
            let event_id = event_number(event).unwrap_or(-1);
            let level = ctx.player_level();
            if event_id == 1 && level < 6 {
                ctx.play_tutorial_voice("tutorial_voice_004");
                html = "tutorial_03.htm";
                ctx.play_sound(TUTORIAL_SOUND);
                ctx.tutorial_enable_client_event(2);
            } else if event_id == 2 && level < 6 {
                ctx.play_tutorial_voice("tutorial_voice_005");
                html = "tutorial_05.htm";
                ctx.play_sound(TUTORIAL_SOUND);
                ctx.tutorial_enable_client_event(8);
            } else if event_id == 8 && level < 6 {
                let (page, x, y, z) = location_row(&CEEA, class_id);
                html = page;
                if x != 0 {
                    ctx.play_sound(TUTORIAL_SOUND);
                    ctx.add_radar(x, y, z);
                    ctx.play_tutorial_voice("tutorial_voice_007");
                    ctx.set_var("ucMemo", "1");
                    ctx.set_var("Ex", "-5");
                }
            } else if event_id == 30 && level < 10 && ctx.get_int("Die") == 0 {
                ctx.play_tutorial_voice("tutorial_voice_016");
                ctx.play_sound(TUTORIAL_SOUND);
                ctx.set_var("Die", "1");
                ctx.tutorial_show_question_mark(8);
                ctx.tutorial_enable_client_event(0);
            } else if event_id == 800000 && level < 6 && ctx.get_int("sit") == 0 {
                ctx.play_tutorial_voice("tutorial_voice_018");
                ctx.play_sound(TUTORIAL_SOUND);
                ctx.set_var("sit", "1");
                ctx.tutorial_enable_client_event(0);
                html = "tutorial_21z.htm";
            } else if event_id == 40 {
                self.level_up(ctx, level, class_id);
            } else if event_id == 45 && level < 10 && ctx.get_int("HP") == 0 {
                ctx.play_tutorial_voice("tutorial_voice_017");
                ctx.play_sound(TUTORIAL_SOUND);
                ctx.set_var("HP", "1");
                ctx.tutorial_show_question_mark(10);
                ctx.tutorial_enable_client_event(800000);
            } else if event_id == 57 && level < 6 && ctx.get_int("Adena") == 0 {
                ctx.play_tutorial_voice("tutorial_voice_012");
                ctx.play_sound(TUTORIAL_SOUND);
                ctx.set_var("Adena", "1");
                ctx.tutorial_show_question_mark(23);
            } else if event_id == 6353 && level < 6 && ctx.get_int("Gemstone") == 0 {
                ctx.play_tutorial_voice("tutorial_voice_013");
                ctx.play_sound(TUTORIAL_SOUND);
                ctx.set_var("Gemstone", "1");
                ctx.tutorial_show_question_mark(5);
            } else if event_id == 1048576 && level < 6 {
                ctx.tutorial_show_question_mark(5);
                ctx.play_tutorial_voice("tutorial_voice_013");
                ctx.play_sound(TUTORIAL_SOUND);
            }
        }
        // Question mark clicked
        else if event.starts_with("QM") {
            match event_number(event).unwrap_or(-1) {
                1 => {
                    ctx.play_tutorial_voice("tutorial_voice_007");
                    ctx.set_var("Ex", "-5");
                    let (page, x, y, z) = location_row(&CEEA, class_id);
                    html = page;
                    ctx.add_radar(x, y, z);
                }
                3 => {
                    html = "tutorial_09.htm";
                    ctx.tutorial_enable_client_event(1048576);
                }
                5 => {
                    let (_, x, y, z) = location_row(&CEEA, class_id);
                    ctx.add_radar(x, y, z);
                    html = "tutorial_11.htm";
                }
                7 => {
                    html = "tutorial_15.htm";
                    ctx.set_var("ucMemo", "3");
                }
                8 => html = "tutorial_18.htm",
                9 | 11 => {
                    let (page, x, y, z) = location_row(&QMCA, class_id);
                    html = page;
                    if x != 0 {
                        ctx.add_radar(x, y, z);
                    }
                }
                10 => html = "tutorial_19.htm",
                12 => {
                    html = "tutorial_15.htm";
                    ctx.set_var("ucMemo", "4");
                }
                17 => html = "tutorial_30.htm",
                23 => html = "tutorial_24.htm",
                24 => html = qmcb(class_id).unwrap_or(html),
                26 => {
                    html = if ctx.is_mage_class() && class_id != 49 {
                        "tutorial_newbie004b.htm"
                    } else {
                        "tutorial_newbie004a.htm"
                    };
                }
                33 => html = "tutorial_27.htm",
                34 => html = "tutorial_28.htm",
                35 => html = qmcc(class_id).unwrap_or(html),
                _ => {}
            }
        }
        if !html.is_empty() {
            ctx.tutorial_show_html_file(html);
        }
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if ctx.world.cfg.character.disable_tutorial || !ctx.has_qs() {
            return;
        }
        let mut html = "";
        let class_id = ctx.player_class_id();
        let ex = ctx.get_int("Ex");
        if name.starts_with("QT") {
            if ex == -2 {
                let mut voice = "";
                // The last matching row counts.
                if let Some(row) = QTEXMTWO.iter().rev().find(|row| row.0 == class_id) {
                    voice = row.1;
                    html = row.2;
                }
                ctx.play_tutorial_voice(voice);
                ctx.set_var("Ex", "-3");
                ctx.cancel_script_timers("QT");
                let player = ctx.player;
                ctx.start_script_timer("QT", 30_000, 0, player, false);
            } else if ex == -3 {
                ctx.play_tutorial_voice("tutorial_voice_002");
                ctx.set_var("Ex", "0");
            } else if ex == -4 {
                ctx.play_tutorial_voice("tutorial_voice_008");
                ctx.set_var("Ex", "-5");
            }
        }
        if !html.is_empty() {
            ctx.tutorial_show_html_file(html);
        }
    }

    fn handles_global_events(&self) -> bool {
        true
    }

    fn on_login(&self, ctx: &mut QuestCtx) {
        if ctx.has_qs() {
            self.on_event(ctx, "UC");
        }
    }

    fn on_tutorial_mark(&self, ctx: &mut QuestCtx, mark_id: i32) {
        if ctx.has_qs() {
            self.on_event(ctx, &format!("QM{mark_id}"));
        }
    }

    /// Picking up adena or a Blue Gemstone sends `CE<item id>`.
    fn on_item_pickup(&self, ctx: &mut QuestCtx, item_id: i32) {
        if (item_id == 57 || item_id == 6353) && ctx.has_qs() {
            self.on_event(ctx, &format!("CE{item_id}"));
        }
    }
}

impl Tutorial {
    /// Sent on every level-up.
    fn level_up(&self, ctx: &mut QuestCtx, level: i32, class_id: i32) {
        let lvl = ctx.get_int("lvl");
        let class_level = ctx.player_class_level();
        match level {
            5 => {
                if (lvl < 5 && !ctx.is_mage_class()) || class_id == 49 {
                    ctx.play_tutorial_voice("tutorial_voice_014");
                    ctx.tutorial_show_question_mark(9);
                    ctx.play_sound(TUTORIAL_SOUND);
                    ctx.set_var("lvl", "5");
                }
            }
            6 => {
                if lvl < 6 && class_level == 0 {
                    ctx.play_tutorial_voice("tutorial_voice_020");
                    ctx.play_sound(TUTORIAL_SOUND);
                    ctx.tutorial_show_question_mark(24);
                    ctx.set_var("lvl", "6");
                }
            }
            7 => {
                if lvl < 7 && ctx.is_mage_class() && class_id != 49 && class_level == 0 {
                    ctx.play_tutorial_voice("tutorial_voice_019");
                    ctx.play_sound(TUTORIAL_SOUND);
                    ctx.set_var("lvl", "7");
                    ctx.tutorial_show_question_mark(11);
                }
            }
            15 => {
                if lvl < 15 {
                    ctx.play_sound(TUTORIAL_SOUND);
                    ctx.set_var("lvl", "15");
                    ctx.tutorial_show_question_mark(33);
                }
            }
            19 => {
                if lvl < 19
                    && class_level == 0
                    && matches!(class_id, 0 | 10 | 18 | 25 | 31 | 38 | 44 | 49 | 53)
                {
                    ctx.play_sound(TUTORIAL_SOUND);
                    ctx.set_var("lvl", "19");
                    ctx.tutorial_show_question_mark(35);
                }
            }
            35 => {
                if lvl < 35
                    && class_level == 1
                    && matches!(
                        class_id,
                        1 | 4
                            | 7
                            | 11
                            | 15
                            | 19
                            | 22
                            | 26
                            | 29
                            | 32
                            | 35
                            | 39
                            | 42
                            | 45
                            | 47
                            | 50
                            | 54
                            | 56
                    )
                {
                    ctx.play_sound(TUTORIAL_SOUND);
                    ctx.set_var("lvl", "35");
                    ctx.tutorial_show_question_mark(34);
                }
            }
            _ => {}
        }
    }
}
