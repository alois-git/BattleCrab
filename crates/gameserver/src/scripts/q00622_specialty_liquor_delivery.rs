//! Quest 622: Specialty Liquor Delivery.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const JEREMY: i32 = 31521;
const PULIN: i32 = 31543;
const NAFF: i32 = 31544;
const CROCUS: i32 = 31545;
const KUBER: i32 = 31546;
const BEOLIN: i32 = 31547;
const LIETTA: i32 = 31267;
// Items
const SPECIAL_DRINK: i32 = 7197;
const FEE_OF_SPECIAL_DRINK: i32 = 7198;
const HASTE_POTION: i32 = 734;
const ADENA: i32 = 57;
const RECIPES: [i32; 3] = [6847, 6849, 6851];
const MIN_LEVEL: i32 = 68;
/// The delivery order: the egg route backwards, Beolin first.
const STOPS: [i32; 5] = [BEOLIN, KUBER, CROCUS, NAFF, PULIN];

fn delivery_talk(
    ctx: &mut QuestCtx,
    item: i32,
    stops: &[i32],
    last: i32,
    jeremy: fn(i32) -> Option<&'static str>,
) -> String {
    let mut htmltext = ctx.no_quest_html();
    match ctx.state() {
        state::CREATED => {
            htmltext = if ctx.player_level() < MIN_LEVEL {
                "31521-03.htm"
            } else {
                "31521-01.htm"
            }
            .into();
        }
        state::STARTED => {
            let cond = ctx.cond();
            let npc_id = ctx.npc_id;
            if npc_id == JEREMY {
                if let Some(page) = jeremy(cond) {
                    htmltext = page.into();
                }
            } else if npc_id == last {
                if cond == 7 {
                    htmltext = format!("{last}-01.htm");
                }
            } else if let Some(stop) = stops.iter().position(|&id| id == npc_id) {
                // The n-th stop takes the n-th delivery (cond n + 1) while the
                // player still has 5 - n of them.
                let step = stop as i32 + 1;
                if cond == step && ctx.quest_items_count(item) >= i64::from(6 - step) {
                    htmltext = format!("{npc_id}-01.htm");
                } else if cond > step {
                    htmltext = format!("{npc_id}-03.htm");
                }
            }
        }
        _ => {}
    }
    htmltext
}

/// A delivery stop's bypass `{npc}-02.htm`: hand over one item for a fee.
fn deliver(
    ctx: &mut QuestCtx,
    stops: &[i32],
    event: &str,
    item: i32,
    fee: i32,
    sound_on_cond: bool,
) -> bool {
    let Some(step) = stops.iter().position(|id| event == format!("{id}-02.htm")) else {
        return false;
    };
    let cond = step as i32 + 1;
    if ctx.is_cond(cond) && ctx.has_quest_items(&[item]) {
        if sound_on_cond {
            ctx.set_cond(cond + 1, true);
        } else {
            ctx.set_cond(cond + 1, false);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
        ctx.take_items(item, 1);
        ctx.give_items(fee, 1);
    }
    true
}

pub struct Q00622SpecialtyLiquorDelivery;

impl QuestScript for Q00622SpecialtyLiquorDelivery {
    fn id(&self) -> i32 {
        622
    }

    fn name(&self) -> &'static str {
        "Q00622_SpecialtyLiquorDelivery"
    }

    fn description(&self) -> &'static str {
        "Specialty Liquor Delivery"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00622_SpecialtyLiquorDelivery"
    }

    fn start_npcs(&self) -> &[i32] {
        &[JEREMY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[JEREMY, PULIN, NAFF, CROCUS, KUBER, BEOLIN, LIETTA]
    }

    fn quest_items(&self) -> &[i32] {
        &[SPECIAL_DRINK, FEE_OF_SPECIAL_DRINK]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if deliver(
            ctx,
            &STOPS,
            event,
            SPECIAL_DRINK,
            FEE_OF_SPECIAL_DRINK,
            true,
        ) {
            return Some(htmltext);
        }
        match event {
            "31521-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.give_items(SPECIAL_DRINK, 5);
                }
            }
            "31521-06.htm" => {
                if ctx.is_cond(6) && ctx.quest_items_count(FEE_OF_SPECIAL_DRINK) >= 5 {
                    ctx.set_cond(7, true);
                    ctx.take_items(FEE_OF_SPECIAL_DRINK, -1);
                }
            }
            "31267-02.htm" => {
                if ctx.is_cond(7) {
                    if ctx.roll(5) < 1 {
                        let recipe = RECIPES[ctx.roll(3) as usize];
                        ctx.give_items(recipe, 1);
                    } else {
                        ctx.reward_items(ADENA, 18800);
                        ctx.reward_items(HASTE_POTION, 1);
                    }
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        Some(delivery_talk(
            ctx,
            SPECIAL_DRINK,
            &STOPS,
            LIETTA,
            |cond| match cond {
                1..=5 => Some("31521-04.htm"),
                6 => Some("31521-05.htm"),
                7 => Some("31521-06.htm"),
                _ => None,
            },
        ))
    }
}
