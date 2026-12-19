//! Mass of Darkness (166) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00166_MassOfDarkness/Q00166_MassOfDarkness.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const UNDRIAS: i32 = 30130;
const IRIA: i32 = 30135;
const DORANKUS: i32 = 30139;
const TRUDY: i32 = 30143;
// Items
const UNDRIAS_LETTER: i32 = 1088;
const CEREMONIAL_DAGGER: i32 = 1089;
const DREVIANT_WINE: i32 = 1090;
const GARMIEL_SCRIPTURE: i32 = 1091;
/// `Race.DARK_ELF`.
const DARK_ELF: i32 = 2;

pub struct Q00166MassOfDarkness;

impl Q00166MassOfDarkness {
    /// Iria / Dorankus / Trudy: hand out one of the three items.
    fn hand_out(
        ctx: &mut QuestCtx,
        item: i32,
        others: [i32; 2],
        first: &str,
        second: &str,
    ) -> String {
        let cond = ctx.cond();
        if cond == 1 && !ctx.has_quest_items(&[item]) {
            ctx.give_items(item, 1);
            if ctx.has_quest_items(&others) {
                ctx.set_cond(2, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
            first.into()
        } else if cond == 2 {
            second.into()
        } else {
            ctx.no_quest_html()
        }
    }
}

impl QuestScript for Q00166MassOfDarkness {
    fn id(&self) -> i32 {
        166
    }
    fn name(&self) -> &'static str {
        "Q00166_MassOfDarkness"
    }
    fn description(&self) -> &'static str {
        "Mass of Darkness"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00166_MassOfDarkness"
    }
    fn start_npcs(&self) -> &[i32] {
        &[UNDRIAS]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[UNDRIAS, IRIA, DORANKUS, TRUDY]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            UNDRIAS_LETTER,
            CEREMONIAL_DAGGER,
            DREVIANT_WINE,
            GARMIEL_SCRIPTURE,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30130-04.htm"
            && ctx.is_created()
            && ctx.player_race() == DARK_ELF
            && ctx.player_level() >= 2
        {
            ctx.start_quest();
            ctx.give_items(UNDRIAS_LETTER, 1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != DARK_ELF {
                    "30130-00.htm"
                } else if ctx.player_level() < 2 {
                    "30130-02.htm"
                } else {
                    "30130-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    UNDRIAS => {
                        if cond == 1 {
                            htmltext = "30130-05.htm".into();
                        } else if cond == 2 {
                            htmltext = "30130-06.htm".into();
                            ctx.take_items(CEREMONIAL_DAGGER, -1);
                            ctx.take_items(DREVIANT_WINE, -1);
                            ctx.take_items(GARMIEL_SCRIPTURE, -1);
                            ctx.take_items(UNDRIAS_LETTER, -1);
                            ctx.give_adena(500, true);
                            ctx.add_exp_and_sp(500, 0);
                            ctx.exit_quest(false, true);
                        }
                    }
                    IRIA => {
                        htmltext = Self::hand_out(
                            ctx,
                            CEREMONIAL_DAGGER,
                            [DREVIANT_WINE, GARMIEL_SCRIPTURE],
                            "30135-01.htm",
                            "30135-02.htm",
                        );
                    }
                    DORANKUS => {
                        htmltext = Self::hand_out(
                            ctx,
                            DREVIANT_WINE,
                            [CEREMONIAL_DAGGER, GARMIEL_SCRIPTURE],
                            "30139-01.htm",
                            "30139-02.htm",
                        );
                    }
                    TRUDY => {
                        htmltext = Self::hand_out(
                            ctx,
                            GARMIEL_SCRIPTURE,
                            [CEREMONIAL_DAGGER, DREVIANT_WINE],
                            "30143-01.htm",
                            "30143-02.htm",
                        );
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
