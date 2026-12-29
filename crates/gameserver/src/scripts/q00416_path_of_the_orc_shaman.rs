//! Path to an Orc Shaman (416) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00416_PathOfTheOrcShaman/Q00416_PathOfTheOrcShaman.java`.
//!
//! Two endings: Umos's (cond 5–11, through the Duda-Mara totem spirit) or
//! Moira's (cond 12–21, through the spirit of Gandi and the dead leopard),
//! chosen with Tataru's `30585-11b` / `30585-11c` at cond 4.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const TATARU_ZU_HESTUI: i32 = 30585;
const UMOS: i32 = 30502;
const HESTUI_TOTEM_SPIRIT: i32 = 30592;
const DUDA_MARA_TOTEM_SPIRIT: i32 = 30593;
const MOIRA: i32 = 31979;
const TOTEM_SPIRIT_OF_GANDI: i32 = 32057;
const DEAD_LEOPARD_CARCASS: i32 = 32090;
// Monsters
const VENOMOUS_SPIDER: i32 = 20038;
const ARACHNID_TRACKER: i32 = 20043;
const GRIZZLY_BEAR: i32 = 20335;
const SCARLET_SALAMANDER: i32 = 20415;
const KASHA_BLADE_SPIDER: i32 = 20478;
const KASHA_BEAR: i32 = 20479;
const DURKA_SPIRIT: i32 = 27056;
const BLACK_LEOPARD: i32 = 27319;
// Items
const FIRE_CHARM: i32 = 1616;
const KASHA_BEAR_PELT: i32 = 1617;
const KASHA_BLADE_SPIDER_HUSK: i32 = 1618;
const FIERY_EGG_1: i32 = 1619;
const HESTUI_MASK: i32 = 1620;
const FIERY_EGG_2: i32 = 1621;
const TOTEM_SPIRIT_CLAW: i32 = 1622;
const TATARU_LETTER: i32 = 1623;
const FLAME_CHARM: i32 = 1624;
const GRIZZLY_BLOOD: i32 = 1625;
const BLOOD_CAULDRON: i32 = 1626;
const SPIRIT_NET: i32 = 1627;
const BOUND_DURKA_SPIRIT: i32 = 1628;
const DURKA_PARASITE: i32 = 1629;
const TOTEM_SPIRIT_BLOOD: i32 = 1630;
const MASK_OF_MEDIUM: i32 = 1631;

/// `PlayerClass.ORC_MAGE` / `PlayerClass.ORC_SHAMAN`.
const ORC_MAGE: i32 = 49;
const ORC_SHAMAN: i32 = 50;

/// The Durka Spirit a parasite swarm summons stays 2 minutes.
const DURKA_SPIRIT_DESPAWN_MS: u64 = 120_000;

pub struct Q00416PathOfTheOrcShaman;

/// The three cond-1 trophies, one each; the last one moves to cond 2.
fn first_trophy(ctx: &mut QuestCtx, trophy: i32, others: [i32; 2]) {
    if ctx.is_cond(1) && !ctx.has_quest_items(&[trophy]) {
        ctx.give_items(trophy, 1);
        if ctx.has_quest_items(&others) {
            ctx.set_cond(2, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

fn award_mask_of_medium(ctx: &mut QuestCtx, sp: i64) {
    ctx.give_items(MASK_OF_MEDIUM, 1);
    ctx.add_exp_and_sp(3200, sp);
    let player = ctx.player;
    ctx.broadcast_social_action(player, 3);
    ctx.exit_quest(true, true);
}

impl QuestScript for Q00416PathOfTheOrcShaman {
    fn id(&self) -> i32 {
        416
    }

    fn name(&self) -> &'static str {
        "Q00416_PathOfTheOrcShaman"
    }

    fn description(&self) -> &'static str {
        "Path to an Orc Shaman"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00416_PathOfTheOrcShaman"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TATARU_ZU_HESTUI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            TATARU_ZU_HESTUI,
            UMOS,
            HESTUI_TOTEM_SPIRIT,
            DUDA_MARA_TOTEM_SPIRIT,
            MOIRA,
            TOTEM_SPIRIT_OF_GANDI,
            DEAD_LEOPARD_CARCASS,
        ]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            VENOMOUS_SPIDER,
            ARACHNID_TRACKER,
            GRIZZLY_BEAR,
            SCARLET_SALAMANDER,
            KASHA_BLADE_SPIDER,
            KASHA_BEAR,
            DURKA_SPIRIT,
            BLACK_LEOPARD,
        ]
    }

    fn attack_npcs(&self) -> &[i32] {
        &[
            VENOMOUS_SPIDER,
            ARACHNID_TRACKER,
            GRIZZLY_BEAR,
            SCARLET_SALAMANDER,
            KASHA_BLADE_SPIDER,
            KASHA_BEAR,
            DURKA_SPIRIT,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            FIRE_CHARM,
            KASHA_BEAR_PELT,
            KASHA_BLADE_SPIDER_HUSK,
            FIERY_EGG_1,
            HESTUI_MASK,
            FIERY_EGG_2,
            TOTEM_SPIRIT_CLAW,
            TATARU_LETTER,
            FLAME_CHARM,
            GRIZZLY_BLOOD,
            BLOOD_CAULDRON,
            SPIRIT_NET,
            BOUND_DURKA_SPIRIT,
            DURKA_PARASITE,
            TOTEM_SPIRIT_BLOOD,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30585-05.htm" => {
                if ctx.player_class_id() != ORC_MAGE {
                    htmltext = if ctx.player_class_id() == ORC_SHAMAN {
                        "30585-02a.htm"
                    } else {
                        "30585-02.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30585-03.htm".into();
                } else if ctx.has_quest_items(&[MASK_OF_MEDIUM]) {
                    htmltext = "30585-04.htm".into();
                }
            }
            "30585-06.htm" => {
                if ctx.is_created() && ctx.player_class_id() == ORC_MAGE && ctx.player_level() >= 19
                {
                    ctx.start_quest();
                    ctx.give_items(FIRE_CHARM, 1);
                }
            }
            "30585-11b.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[TOTEM_SPIRIT_CLAW]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(TOTEM_SPIRIT_CLAW, -1);
                    ctx.give_items(TATARU_LETTER, 1);
                }
            }
            "30585-11c.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[TOTEM_SPIRIT_CLAW]) {
                    ctx.set_cond(12, true);
                    ctx.take_items(TOTEM_SPIRIT_CLAW, -1);
                }
            }
            "30592-03.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[HESTUI_MASK, FIERY_EGG_2]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(HESTUI_MASK, -1);
                    ctx.take_items(FIERY_EGG_2, -1);
                    ctx.give_items(TOTEM_SPIRIT_CLAW, 1);
                }
            }
            "30593-03.htm" => {
                if ctx.is_cond(8) && ctx.has_quest_items(&[BLOOD_CAULDRON]) {
                    ctx.set_cond(9, true);
                    ctx.take_items(BLOOD_CAULDRON, -1);
                    ctx.give_items(SPIRIT_NET, 1);
                }
            }
            "32057-02.htm" => {
                if ctx.is_cond(13) {
                    ctx.set_cond(14, true);
                }
            }
            "32057-05.htm" => {
                if ctx.is_cond(20) {
                    ctx.set_cond(21, true);
                }
            }
            "32090-04.htm" => {
                if ctx.is_cond(17) {
                    ctx.set_cond(18, true);
                }
            }
            "30502-07.htm" => {
                if ctx.is_cond(11) && ctx.has_quest_items(&[TOTEM_SPIRIT_BLOOD]) {
                    ctx.take_items(TOTEM_SPIRIT_BLOOD, -1);
                    award_mask_of_medium(ctx, 2600);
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
            state::CREATED => htmltext = "30585-01.htm".into(),
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    TATARU_ZU_HESTUI => {
                        if cond == 1 {
                            htmltext = "30585-07.htm".into();
                        } else if cond == 2 {
                            htmltext = "30585-08.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(FIERY_EGG_1, -1);
                            ctx.take_items(FIRE_CHARM, -1);
                            ctx.take_items(KASHA_BEAR_PELT, -1);
                            ctx.take_items(KASHA_BLADE_SPIDER_HUSK, -1);
                            ctx.give_items(FIERY_EGG_2, 1);
                            ctx.give_items(HESTUI_MASK, 1);
                        } else if cond == 3 {
                            htmltext = "30585-09.htm".into();
                        } else if cond == 4 {
                            htmltext = "30585-10.htm".into();
                        } else if cond == 5 {
                            htmltext = "30585-12.htm".into();
                        } else if cond > 5 && cond < 12 {
                            htmltext = "30585-13.htm".into();
                        } else if cond == 12 {
                            htmltext = "30585-11c.htm".into();
                        }
                    }
                    HESTUI_TOTEM_SPIRIT => {
                        if cond == 3 {
                            htmltext = "30592-01.htm".into();
                        } else if cond == 4 {
                            htmltext = "30592-04.htm".into();
                        } else if cond > 4 && cond < 12 {
                            htmltext = "30592-05.htm".into();
                        }
                    }
                    UMOS => {
                        if cond == 5 {
                            htmltext = "30502-01.htm".into();
                            ctx.set_cond(6, true);
                            ctx.take_items(TATARU_LETTER, -1);
                            ctx.give_items(FLAME_CHARM, 1);
                        } else if cond == 6 {
                            htmltext = "30502-02.htm".into();
                        } else if cond == 7 {
                            htmltext = "30502-03.htm".into();
                            ctx.set_cond(8, true);
                            ctx.take_items(FLAME_CHARM, -1);
                            ctx.take_items(GRIZZLY_BLOOD, 3);
                            ctx.give_items(BLOOD_CAULDRON, 1);
                        } else if cond == 8 {
                            htmltext = "30502-04.htm".into();
                        } else if cond == 9 || cond == 10 {
                            htmltext = "30502-05.htm".into();
                        } else if cond == 11 {
                            htmltext = "30502-06.htm".into();
                        }
                    }
                    MOIRA => {
                        if cond == 12 {
                            htmltext = "31979-01.htm".into();
                            ctx.set_cond(13, true);
                        } else if cond > 12 && cond < 21 {
                            htmltext = "31979-02.htm".into();
                        } else if cond == 21 {
                            htmltext = "31979-03.htm".into();
                            award_mask_of_medium(ctx, 3250);
                        }
                    }
                    TOTEM_SPIRIT_OF_GANDI => {
                        if cond == 13 {
                            htmltext = "32057-01.htm".into();
                        } else if cond > 13 && cond < 20 {
                            htmltext = "32057-03.htm".into();
                        } else if cond == 20 {
                            htmltext = "32057-04.htm".into();
                        }
                    }
                    DUDA_MARA_TOTEM_SPIRIT => {
                        if cond == 8 {
                            htmltext = "30593-01.htm".into();
                        } else if cond == 9 {
                            htmltext = "30593-04.htm".into();
                        } else if cond == 10 {
                            htmltext = "30593-05.htm".into();
                            ctx.set_cond(11, true);
                            ctx.take_items(BOUND_DURKA_SPIRIT, -1);
                            ctx.give_items(TOTEM_SPIRIT_BLOOD, 1);
                        } else if cond == 11 {
                            htmltext = "30593-06.htm".into();
                        }
                    }
                    DEAD_LEOPARD_CARCASS => {
                        if cond == 14 {
                            htmltext = "32090-01a.htm".into();
                        } else if cond == 15 {
                            htmltext = "32090-01.htm".into();
                            ctx.set_cond(16, true);
                        } else if cond == 16 {
                            htmltext = "32090-01b.htm".into();
                        } else if cond == 17 {
                            htmltext = "32090-02.htm".into();
                        } else if cond == 18 {
                            htmltext = "32090-05.htm".into();
                        } else if cond == 19 {
                            htmltext = "32090-06.htm".into();
                            ctx.set_cond(20, true);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        ctx.mark_first_attacker();
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // The Black Leopard pays its killer.
        if ctx.npc_id != BLACK_LEOPARD && !ctx.retarget_to_first_attacker(FirstAttackerMark::Shared) {
            return;
        }
        if !ctx.is_started() {
            return;
        }

        match ctx.npc_id {
            KASHA_BEAR => {
                first_trophy(ctx, KASHA_BEAR_PELT, [FIERY_EGG_1, KASHA_BLADE_SPIDER_HUSK])
            }
            KASHA_BLADE_SPIDER => {
                first_trophy(ctx, KASHA_BLADE_SPIDER_HUSK, [KASHA_BEAR_PELT, FIERY_EGG_1]);
            }
            SCARLET_SALAMANDER => {
                first_trophy(ctx, FIERY_EGG_1, [KASHA_BEAR_PELT, KASHA_BLADE_SPIDER_HUSK]);
            }
            GRIZZLY_BEAR => {
                if ctx.is_cond(6) && ctx.quest_items_count(GRIZZLY_BLOOD) < 3 {
                    ctx.give_items(GRIZZLY_BLOOD, 1);
                    if ctx.quest_items_count(GRIZZLY_BLOOD) >= 3 {
                        ctx.set_cond(7, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            VENOMOUS_SPIDER | ARACHNID_TRACKER => {
                if ctx.is_cond(9) {
                    let count = ctx.quest_items_count(DURKA_PARASITE);
                    let rnd = ctx.roll(10);
                    if (count == 5 && rnd < 1)
                        || ((count == 6 || count == 7) && rnd < 2)
                        || count >= 8
                    {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_BEFORE_BATTLE);
                        ctx.take_items(DURKA_PARASITE, -1);
                        let npc = ctx.npc;
                        ctx.add_spawn_at_object(DURKA_SPIRIT, npc, false, DURKA_SPIRIT_DESPAWN_MS);
                    } else {
                        ctx.give_items(DURKA_PARASITE, 1);
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            DURKA_SPIRIT => {
                if ctx.is_cond(9) {
                    ctx.set_cond(10, true);
                    ctx.take_items(DURKA_PARASITE, -1);
                    ctx.take_items(SPIRIT_NET, -1);
                    ctx.give_items(BOUND_DURKA_SPIRIT, 1);
                }
            }
            BLACK_LEOPARD => {
                if ctx.is_cond(14) {
                    if ctx.get_int("leopard") > 0 {
                        ctx.set_cond(15, true);
                        if ctx.roll(3) < 2 {
                            let text = format!(
                                "My dear friend of {}, who has gone on ahead of me!",
                                ctx.player_name()
                            );
                            ctx.npc_say_text(&text);
                        }
                    } else {
                        ctx.set_var("leopard", "1");
                    }
                } else if ctx.is_cond(16) {
                    ctx.set_cond(17, true);
                    if ctx.roll(3) < 2 {
                        let text = format!(
                            "Listen to Tejakar Gandi, young Oroka! The spirit of the slain leopard is calling you, {}!",
                            ctx.player_name()
                        );
                        ctx.npc_say_text(&text);
                    }
                } else if ctx.is_cond(18) {
                    ctx.set_cond(19, true);
                }
            }
            _ => {}
        }
    }
}
