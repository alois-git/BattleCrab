//! Quest 234: Fate's Whisper.
//!
//! The weapon exchange needs condition 10, where Maestro Reorin offers the lists. Without
//! this check, a player who had only talked to him could trade a B-grade weapon for an
//! A-grade one and the Star of Destiny.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// Items
const REIRIA_SOUL_ORB: i32 = 4666;
const KERMON_INFERNIUM_SCEPTER: i32 = 4667;
const GOLKONDA_INFERNIUM_SCEPTER: i32 = 4668;
const HALLATE_INFERNIUM_SCEPTER: i32 = 4669;
const INFERNIUM_VARNISH: i32 = 4672;
const REORIN_HAMMER: i32 = 4670;
const REORIN_MOLD: i32 = 4671;
const PIPETTE_KNIFE: i32 = 4665;
const RED_PIPETTE_KNIFE: i32 = 4673;
const CRYSTAL_B: i32 = 1460;
// Reward
const STAR_OF_DESTINY: i32 = 5011;
// Baium
const BAIUM: i32 = 29020;
const WHO_DARES_TO_STEAL_MY_NOBLE_BLOOD: i32 = 23434;
/// Each boss and the chest that appears when it dies.
const CHEST_SPAWN: [(i32, i32); 4] = [
    (25035, 31027),
    (25054, 31028),
    (25126, 31029),
    (25220, 31030),
];
/// Weapons: the B-grade weapons Reorin takes, with their names.
const WEAPONS: [(i32, &str); 13] = [
    (79, "Sword of Damascus"),
    (97, "Lance"),
    (171, "Deadman's Glory"),
    (175, "Art of Battle Axe"),
    (210, "Staff of Evil Spirits"),
    (234, "Demon Dagger"),
    (268, "Bellion Cestus"),
    (287, "Bow of Peril"),
    (2626, "Samurai Dual-sword"),
    (7883, "Guardian Sword"),
    (7889, "Wizard's Tear"),
    (7893, "Kaim Vanul's Bones"),
    (7901, "Star Buster"),
];
/// Rewards offered by 31002-AGradeList.htm
const A_GRADE_WEAPONS: [i32; 12] = [
    80, 98, 150, 212, 235, 269, 288, 2504, 5233, 7884, 7894, 7899,
];

fn weapon_name(id: i32) -> Option<&'static str> {
    WEAPONS
        .iter()
        .find(|(w, _)| *w == id)
        .map(|(_, name)| *name)
}

fn numeric(s: &str) -> Option<i32> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

pub struct Q00234FatesWhisper;

impl QuestScript for Q00234FatesWhisper {
    fn id(&self) -> i32 {
        234
    }
    fn name(&self) -> &'static str {
        "Q00234_FatesWhisper"
    }
    fn description(&self) -> &'static str {
        "Fate's Whisper"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00234_FatesWhisper"
    }
    fn start_npcs(&self) -> &[i32] {
        &[31002]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            31002, 30182, 30847, 30178, 30833, 31028, 31029, 31030, 31027,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        // The 4 bosses which spawn chests
        &[25035, 25054, 25126, 25220]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[BAIUM]
    }
    fn quest_items(&self) -> &[i32] {
        &[PIPETTE_KNIFE, RED_PIPETTE_KNIFE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31002-03.htm" && ctx.is_created() && ctx.player_level() >= 75 {
            ctx.start_quest();
        } else if event == "30182-01c.htm"
            && ctx.is_started()
            && !ctx.has_quest_items(&[INFERNIUM_VARNISH])
        {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            ctx.give_items(INFERNIUM_VARNISH, 1);
        } else if event == "30178-01a.htm" && ctx.is_cond(5) {
            ctx.set_cond(6, true);
        } else if event == "30833-01b.htm" && ctx.is_cond(6) {
            ctx.set_cond(7, true);
            ctx.give_items(PIPETTE_KNIFE, 1);
        } else if (event.starts_with("selectBGrade_")
            || event.starts_with("confirmWeapon")
            || event.starts_with("selectAGrade_"))
            && !ctx.is_cond(10)
        {
            return None;
        } else if let Some(b_grade_id) = event.strip_prefix("selectBGrade_") {
            if ctx.get_int("bypass") == 1 {
                return None;
            }
            let name = numeric(b_grade_id).and_then(weapon_name)?;
            ctx.set_var("weaponId", b_grade_id);
            htmltext = ctx.get_htm("31002-13.htm").replace("%weaponname%", name);
        } else if event.starts_with("confirmWeapon") {
            let name = weapon_name(ctx.get_int("weaponId"))?;
            ctx.set_var("bypass", "1");
            htmltext = ctx.get_htm("31002-14.htm").replace("%weaponname%", name);
        } else if let Some(a_grade_id) = event.strip_prefix("selectAGrade_") {
            if ctx.get_int("bypass") == 1 {
                let item_id = ctx.get_int("weaponId");
                if ctx.has_quest_items(&[item_id]) {
                    let a_grade_item_id =
                        numeric(a_grade_id).filter(|id| A_GRADE_WEAPONS.contains(id))?;
                    htmltext = ctx
                        .get_htm("31002-12.htm")
                        .replace("%weaponname%", &ctx.item_name(a_grade_item_id));
                    ctx.take_items(item_id, 1);
                    ctx.give_items(a_grade_item_id, 1);
                    ctx.give_items(STAR_OF_DESTINY, 1);
                    let player = ctx.player;
                    ctx.broadcast_social_action(player, 3);
                    ctx.exit_quest(false, true);
                } else {
                    htmltext = ctx
                        .get_htm("31002-15.htm")
                        .replace("%weaponname%", weapon_name(item_id).unwrap_or(""));
                }
            } else {
                htmltext = "31002-16.htm".into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 75 {
                    "31002-01.htm"
                } else {
                    "31002-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    31002 => {
                        if cond == 1 {
                            if !ctx.has_quest_items(&[REIRIA_SOUL_ORB]) {
                                htmltext = "31002-04b.htm".into();
                            } else {
                                htmltext = "31002-05.htm".into();
                                ctx.set_cond(2, true);
                                ctx.take_items(REIRIA_SOUL_ORB, -1);
                            }
                        } else if cond == 2 {
                            if !ctx.has_quest_items(&[KERMON_INFERNIUM_SCEPTER])
                                || !ctx.has_quest_items(&[GOLKONDA_INFERNIUM_SCEPTER])
                                || !ctx.has_quest_items(&[HALLATE_INFERNIUM_SCEPTER])
                            {
                                htmltext = "31002-05c.htm".into();
                            } else {
                                htmltext = "31002-06.htm".into();
                                ctx.set_cond(3, true);
                                ctx.take_items(GOLKONDA_INFERNIUM_SCEPTER, 1);
                                ctx.take_items(HALLATE_INFERNIUM_SCEPTER, 1);
                                ctx.take_items(KERMON_INFERNIUM_SCEPTER, 1);
                            }
                        } else if cond == 3 {
                            if !ctx.has_quest_items(&[INFERNIUM_VARNISH]) {
                                htmltext = "31002-06b.htm".into();
                            } else {
                                htmltext = "31002-07.htm".into();
                                ctx.set_cond(4, true);
                                ctx.take_items(INFERNIUM_VARNISH, -1);
                            }
                        } else if cond == 4 {
                            if !ctx.has_quest_items(&[REORIN_HAMMER]) {
                                htmltext = "31002-07b.htm".into();
                            } else {
                                htmltext = "31002-08.htm".into();
                                ctx.set_cond(5, true);
                                ctx.take_items(REORIN_HAMMER, -1);
                            }
                        } else if cond > 4 && cond < 8 {
                            htmltext = "31002-08b.htm".into();
                        } else if cond == 8 {
                            htmltext = "31002-09.htm".into();
                            ctx.set_cond(9, true);
                            ctx.take_items(REORIN_MOLD, -1);
                        } else if cond == 9 {
                            if ctx.quest_items_count(CRYSTAL_B) < 984 {
                                htmltext = "31002-09b.htm".into();
                            } else {
                                htmltext = "31002-BGradeList.htm".into();
                                ctx.set_cond(10, true);
                                ctx.take_items(CRYSTAL_B, 984);
                            }
                        } else if cond == 10 {
                            // If a weapon is selected
                            if ctx.get_int("bypass") == 1 {
                                // If you got it in the inventory
                                let item_id = ctx.get_int("weaponId");
                                let file = if ctx.has_quest_items(&[item_id]) {
                                    "31002-AGradeList.htm"
                                } else {
                                    "31002-15.htm"
                                };
                                htmltext = ctx
                                    .get_htm(file)
                                    .replace("%weaponname%", weapon_name(item_id).unwrap_or(""));
                            } else {
                                // B weapon is still not selected
                                htmltext = "31002-BGradeList.htm".into();
                            }
                        }
                    }
                    30182 => {
                        if cond == 3 {
                            htmltext = if !ctx.has_quest_items(&[INFERNIUM_VARNISH]) {
                                "30182-01.htm"
                            } else {
                                "30182-02.htm"
                            }
                            .into();
                        }
                    }
                    30847 => {
                        if cond == 4 && !ctx.has_quest_items(&[REORIN_HAMMER]) {
                            htmltext = "30847-01.htm".into();
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.give_items(REORIN_HAMMER, 1);
                        } else if cond >= 4 && ctx.has_quest_items(&[REORIN_HAMMER]) {
                            htmltext = "30847-02.htm".into();
                        }
                    }
                    30178 => {
                        if cond == 5 {
                            htmltext = "30178-01.htm".into();
                        } else if cond > 5 {
                            htmltext = "30178-02.htm".into();
                        }
                    }
                    30833 => {
                        if cond == 6 {
                            htmltext = "30833-01.htm".into();
                        } else if cond == 7 {
                            if ctx.has_quest_items(&[PIPETTE_KNIFE])
                                && !ctx.has_quest_items(&[RED_PIPETTE_KNIFE])
                            {
                                htmltext = "30833-02.htm".into();
                            } else {
                                htmltext = "30833-03.htm".into();
                                ctx.set_cond(8, true);
                                ctx.take_items(RED_PIPETTE_KNIFE, -1);
                                ctx.give_items(REORIN_MOLD, 1);
                            }
                        } else if cond > 7 {
                            htmltext = "30833-04.htm".into();
                        }
                    }
                    31027 => {
                        if cond == 1 && !ctx.has_quest_items(&[REIRIA_SOUL_ORB]) {
                            htmltext = "31027-01.htm".into();
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.give_items(REIRIA_SOUL_ORB, 1);
                        } else {
                            htmltext = "31027-02.htm".into();
                        }
                    }
                    npc_id @ 31028..=31030 => {
                        let item_id = npc_id - 26361;
                        if cond == 2 && !ctx.has_quest_items(&[item_id]) {
                            htmltext = format!("{npc_id}-01.htm");
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.give_items(item_id, 1);
                        } else {
                            htmltext = format!("{npc_id}-02.htm");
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
        if !ctx.has_qs() || !ctx.is_cond(7) {
            return;
        }
        if ctx.equipped_weapon_id() == PIPETTE_KNIFE && !ctx.has_quest_items(&[RED_PIPETTE_KNIFE]) {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            ctx.take_items(PIPETTE_KNIFE, 1);
            ctx.give_items(RED_PIPETTE_KNIFE, 1);
            ctx.npc_say(WHO_DARES_TO_STEAL_MY_NOBLE_BLOOD);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(&(_, chest)) = CHEST_SPAWN.iter().find(|(boss, _)| *boss == ctx.npc_id) else {
            return;
        };
        let Some((x, y, z, heading)) = ctx.npc_location(ctx.npc) else {
            return;
        };
        ctx.add_spawn(chest, x, y, z, heading, true, 120_000);
    }
}
