//! Path to a Human Knight (402) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00402_PathOfTheHumanKnight/Q00402_PathOfTheHumanKnight.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const SIR_KLAUS_VASPER: i32 = 30417;
const BATHIS: i32 = 30332;
const RAYMOND: i32 = 30289;
const BEZIQUE: i32 = 30379;
const LEVIAN: i32 = 30037;
const GILBERT: i32 = 30039;
const BIOTIN: i32 = 30031;
const SIR_AARON_TANFORD: i32 = 30653;
const SIR_COLLIN_WINDAWOOD: i32 = 30311;
// Items
const SWORD_OF_RITUAL: i32 = 1161;
const COIN_OF_LORDS_1: i32 = 1162;
const COIN_OF_LORDS_2: i32 = 1163;
const COIN_OF_LORDS_3: i32 = 1164;
const COIN_OF_LORDS_4: i32 = 1165;
const COIN_OF_LORDS_5: i32 = 1166;
const COIN_OF_LORDS_6: i32 = 1167;
const GLUDIO_GUARD_MARK_1: i32 = 1168;
const BUGBEAR_NECKLACE: i32 = 1169;
const EINHASAD_CHURCH_MARK_1: i32 = 1170;
const EINHASAD_CRUCIFIX: i32 = 1171;
const GLUDIO_GUARD_MARK_2: i32 = 1172;
const SPIDER_LEG: i32 = 1173;
const EINHASAD_CHURCH_MARK_2: i32 = 1174;
const LIZARDMAN_TOTEM: i32 = 1175;
const GLUDIO_GUARD_MARK_3: i32 = 1176;
const GIANT_SPIDER_HUSK: i32 = 1177;
const EINHASAD_CHURCH_MARK_3: i32 = 1178;
const HORRIBLE_SKULL: i32 = 1179;
const MARK_OF_ESQUIRE: i32 = 1271;

/// `PlayerClass.FIGHTER` / `PlayerClass.KNIGHT`.
const FIGHTER: i32 = 0;
const KNIGHT: i32 = 4;

const COINS_OF_LORDS: [i32; 6] = [
    COIN_OF_LORDS_1,
    COIN_OF_LORDS_2,
    COIN_OF_LORDS_3,
    COIN_OF_LORDS_4,
    COIN_OF_LORDS_5,
    COIN_OF_LORDS_6,
];

pub struct Q00402PathOfTheHumanKnight;

/// Takes every coin and the Mark of Esquire, and hands out the Sword of
/// Ritual: the end shared by Sir Klaus's talk (six coins) and his two
/// confirm buttons (three to five coins).
fn finish(ctx: &mut QuestCtx, sp: i64) {
    for coin in COINS_OF_LORDS {
        ctx.take_items(coin, -1);
    }
    ctx.take_items(MARK_OF_ESQUIRE, -1);
    ctx.give_items(SWORD_OF_RITUAL, 1);
    ctx.add_exp_and_sp(3200, sp);
    let player = ctx.player;
    ctx.broadcast_social_action(player, 3);
    ctx.exit_quest(true, true);
}

/// One of the six errands: the giver hands out `mark`, the player brings back
/// `needed` of `trophy`, and the giver swaps them for `coin`.
struct Errand {
    coin: i32,
    mark: i32,
    trophy: i32,
    needed: i64,
    has_coin_page: &'static str,
    collecting_page: &'static str,
    swap_page: &'static str,
    no_mark_page: &'static str,
}

const BATHIS_ERRAND: Errand = Errand {
    coin: COIN_OF_LORDS_1,
    mark: GLUDIO_GUARD_MARK_1,
    trophy: BUGBEAR_NECKLACE,
    needed: 10,
    has_coin_page: "30332-05.htm",
    collecting_page: "30332-03.htm",
    swap_page: "30332-04.htm",
    no_mark_page: "30332-01.htm",
};
const RAYMOND_ERRAND: Errand = Errand {
    coin: COIN_OF_LORDS_2,
    mark: EINHASAD_CHURCH_MARK_1,
    trophy: EINHASAD_CRUCIFIX,
    needed: 12,
    has_coin_page: "30289-06.htm",
    collecting_page: "30289-04.htm",
    swap_page: "30289-05.htm",
    no_mark_page: "30289-01.htm",
};
const BEZIQUE_ERRAND: Errand = Errand {
    coin: COIN_OF_LORDS_3,
    mark: GLUDIO_GUARD_MARK_2,
    trophy: SPIDER_LEG,
    needed: 20,
    has_coin_page: "30379-05.htm",
    collecting_page: "30379-03.htm",
    swap_page: "30379-04.htm",
    no_mark_page: "30379-01.htm",
};
const LEVIAN_ERRAND: Errand = Errand {
    coin: COIN_OF_LORDS_4,
    mark: EINHASAD_CHURCH_MARK_2,
    trophy: LIZARDMAN_TOTEM,
    needed: 20,
    has_coin_page: "30037-05.htm",
    collecting_page: "30037-03.htm",
    swap_page: "30037-04.htm",
    no_mark_page: "30037-01.htm",
};
const GILBERT_ERRAND: Errand = Errand {
    coin: COIN_OF_LORDS_5,
    mark: GLUDIO_GUARD_MARK_3,
    trophy: GIANT_SPIDER_HUSK,
    needed: 20,
    has_coin_page: "30039-05.htm",
    collecting_page: "30039-03.htm",
    swap_page: "30039-04.htm",
    no_mark_page: "30039-01.htm",
};
const BIOTIN_ERRAND: Errand = Errand {
    coin: COIN_OF_LORDS_6,
    mark: EINHASAD_CHURCH_MARK_3,
    trophy: HORRIBLE_SKULL,
    needed: 10,
    has_coin_page: "30031-05.htm",
    collecting_page: "30031-03.htm",
    swap_page: "30031-04.htm",
    no_mark_page: "30031-01.htm",
};

fn errand_talk(ctx: &mut QuestCtx, errand: &Errand) -> &'static str {
    if ctx.has_quest_items(&[errand.coin]) {
        errand.has_coin_page
    } else if ctx.has_quest_items(&[errand.mark]) {
        if ctx.quest_items_count(errand.trophy) < errand.needed {
            errand.collecting_page
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
            ctx.take_items(errand.trophy, -1);
            ctx.take_items(errand.mark, -1);
            ctx.give_items(errand.coin, 1);
            errand.swap_page
        }
    } else {
        errand.no_mark_page
    }
}

/// The kill drop shared by every trophy: Java's `ITEMGET` below the cap and
/// `MIDDLE` at it. The Undead Priest is the exception: Java compares the
/// crucifix count with 10, not its cap of 12, for the sound.
fn give_trophy(ctx: &mut QuestCtx, trophy: i32, sound_cap: i64) {
    ctx.give_items(trophy, 1);
    if ctx.quest_items_count(trophy) < sound_cap {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
    }
}

impl QuestScript for Q00402PathOfTheHumanKnight {
    fn id(&self) -> i32 {
        402
    }

    fn name(&self) -> &'static str {
        "Q00402_PathOfTheHumanKnight"
    }

    fn description(&self) -> &'static str {
        "Path to a Human Knight"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00402_PathOfTheHumanKnight"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SIR_KLAUS_VASPER]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            SIR_KLAUS_VASPER,
            BATHIS,
            RAYMOND,
            BEZIQUE,
            LEVIAN,
            GILBERT,
            BIOTIN,
            SIR_AARON_TANFORD,
            SIR_COLLIN_WINDAWOOD,
        ]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            20775, 27024, 20038, 20043, 20050, 20030, 20027, 20024, 20103, 20106, 20108, 20404,
        ]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            MARK_OF_ESQUIRE,
            COIN_OF_LORDS_1,
            COIN_OF_LORDS_2,
            COIN_OF_LORDS_3,
            COIN_OF_LORDS_4,
            COIN_OF_LORDS_5,
            COIN_OF_LORDS_6,
            GLUDIO_GUARD_MARK_1,
            BUGBEAR_NECKLACE,
            EINHASAD_CHURCH_MARK_1,
            EINHASAD_CRUCIFIX,
            GLUDIO_GUARD_MARK_2,
            SPIDER_LEG,
            EINHASAD_CHURCH_MARK_2,
            LIZARDMAN_TOTEM,
            GLUDIO_GUARD_MARK_3,
            GIANT_SPIDER_HUSK,
            EINHASAD_CHURCH_MARK_3,
            HORRIBLE_SKULL,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        // The six errand givers: the button hands out the giver's mark once.
        let errand_mark = match event {
            "30332-02.htm" => Some(GLUDIO_GUARD_MARK_1),
            "30289-03.htm" => Some(EINHASAD_CHURCH_MARK_1),
            "30379-02.htm" => Some(GLUDIO_GUARD_MARK_2),
            "30037-02.htm" => Some(EINHASAD_CHURCH_MARK_2),
            "30039-02.htm" => Some(GLUDIO_GUARD_MARK_3),
            "30031-02.htm" => Some(EINHASAD_CHURCH_MARK_3),
            _ => None,
        };
        if let Some(mark) = errand_mark {
            if ctx.is_started() && !ctx.has_quest_items(&[mark]) {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                ctx.give_items(mark, 1);
            }
            return Some(htmltext);
        }

        match event {
            "30417-05.htm" => {
                if ctx.player_class_id() != FIGHTER {
                    htmltext = if ctx.player_class_id() == KNIGHT {
                        "30417-02a.htm"
                    } else {
                        "30417-03.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30417-02.htm".into();
                } else if ctx.has_quest_items(&[SWORD_OF_RITUAL]) {
                    htmltext = "30417-04.htm".into();
                }
            }
            "30417-08.htm" => {
                if ctx.is_created()
                    && ctx.player_class_id() == FIGHTER
                    && ctx.player_level() >= 19
                {
                    ctx.start_quest();
                    ctx.give_items(MARK_OF_ESQUIRE, 1);
                }
            }
            "30417-13.htm" | "30417-14.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[MARK_OF_ESQUIRE]) {
                    let coin_count = ctx.quest_items_count_sum(&COINS_OF_LORDS);
                    finish(ctx, 1500 + 1920 * (coin_count - 3));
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
            state::CREATED => htmltext = "30417-01.htm".into(),
            state::STARTED => match ctx.npc_id {
                SIR_KLAUS_VASPER => {
                    let coins = ctx.quest_items_count_sum(&COINS_OF_LORDS);
                    if coins < 3 {
                        htmltext = "30417-09.htm".into();
                    } else if coins == 3 {
                        htmltext = "30417-10.htm".into();
                    } else if coins > 3 && coins < 6 {
                        htmltext = "30417-11.htm".into();
                    } else if coins == 6 {
                        htmltext = "30417-12.htm".into();
                        finish(ctx, 7260);
                    }
                }
                BATHIS => htmltext = errand_talk(ctx, &BATHIS_ERRAND).into(),
                RAYMOND => htmltext = errand_talk(ctx, &RAYMOND_ERRAND).into(),
                BEZIQUE => htmltext = errand_talk(ctx, &BEZIQUE_ERRAND).into(),
                LEVIAN => htmltext = errand_talk(ctx, &LEVIAN_ERRAND).into(),
                GILBERT => htmltext = errand_talk(ctx, &GILBERT_ERRAND).into(),
                BIOTIN => htmltext = errand_talk(ctx, &BIOTIN_ERRAND).into(),
                SIR_AARON_TANFORD => htmltext = "30653-01.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        ctx.mark_first_attacker();
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.retarget_to_first_attacker(FirstAttackerMark::Shared) {
            return;
        }

        match ctx.npc_id {
            // Bugbear Raider
            20775 => {
                if ctx.has_quest_items(&[GLUDIO_GUARD_MARK_1])
                    && ctx.quest_items_count(BUGBEAR_NECKLACE) < 10
                {
                    give_trophy(ctx, BUGBEAR_NECKLACE, 10);
                }
            }
            // Undead Priest
            27024 => {
                if ctx.has_quest_items(&[EINHASAD_CHURCH_MARK_1])
                    && ctx.quest_items_count(EINHASAD_CRUCIFIX) < 12
                    && ctx.roll(10) < 5
                {
                    give_trophy(ctx, EINHASAD_CRUCIFIX, 10);
                }
            }
            // Poison Spider, Arachnid Tracker, Arachnid Predator
            20038 | 20043 | 20050 => {
                if ctx.has_quest_items(&[GLUDIO_GUARD_MARK_2])
                    && ctx.quest_items_count(SPIDER_LEG) < 20
                {
                    give_trophy(ctx, SPIDER_LEG, 20);
                }
            }
            // Langk Lizardman, Langk Lizardman Scout, Langk Lizardman Warrior
            20030 | 20027 | 20024 => {
                if ctx.has_quest_items(&[EINHASAD_CHURCH_MARK_2])
                    && ctx.quest_items_count(LIZARDMAN_TOTEM) < 20
                    && ctx.roll(10) < 5
                {
                    give_trophy(ctx, LIZARDMAN_TOTEM, 20);
                }
            }
            // Giant Spider, Talon Spider, Blade Spider
            20103 | 20106 | 20108 => {
                if ctx.has_quest_items(&[GLUDIO_GUARD_MARK_3])
                    && ctx.quest_items_count(GIANT_SPIDER_HUSK) < 20
                    && ctx.roll(10) < 4
                {
                    give_trophy(ctx, GIANT_SPIDER_HUSK, 20);
                }
            }
            // Silent Horror
            20404 => {
                if ctx.has_quest_items(&[EINHASAD_CHURCH_MARK_3])
                    && ctx.quest_items_count(HORRIBLE_SKULL) < 10
                    && ctx.roll(10) < 4
                {
                    give_trophy(ctx, HORRIBLE_SKULL, 10);
                }
            }
            _ => {}
        }
    }
}
