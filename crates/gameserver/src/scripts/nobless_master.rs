//! The Noblesse Master Kadmos (1003000), a custom NPC who makes any character of the
//! configured level a noble and can also give the Noblesse Tiara. `Enabled` in
//! `Custom/NoblessMaster.ini` switches him on.
//!
//! No spawn file places him, so he only appears through `//spawn 1003000`.

use crate::game_loop::quests::{QuestCtx, QuestScript};

pub struct NoblessMaster;

const NOBLESS_TIARA: i32 = 7694;
/// The script's NPC list must be known at compile time, so the `NpcId` setting has no
/// effect. All other settings work.
const NOBLESS_MASTER: i32 = 1003000;

impl QuestScript for NoblessMaster {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "NoblessMaster"
    }
    fn html_dir(&self) -> &'static str {
        "custom/NoblessMaster"
    }
    fn start_npcs(&self) -> &[i32] {
        &[NOBLESS_MASTER]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[NOBLESS_MASTER]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[NOBLESS_MASTER]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some("1003000.htm".to_string())
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        // A disabled master does not answer at all.
        if !ctx.world.cfg.custom_npc.nobless_master_enabled {
            return None;
        }
        if event != "noblesse" {
            return None;
        }
        let (is_noble, level) = ctx
            .world
            .objects
            .get_component::<crate::model::Player>(&ctx.player)
            .map(|p| (p.is_noble, p.level))
            .unwrap_or((false, 0));
        if is_noble {
            return Some("1003000-3.htm".to_string());
        }
        if level < ctx.world.cfg.custom_npc.nobless_master_level {
            return Some("1003000-2.htm".to_string());
        }
        let (price_id, price_count) = (
            ctx.world.cfg.custom_npc.nobless_master_item_id,
            ctx.world.cfg.custom_npc.nobless_master_item_count,
        );
        if price_count > 0 {
            if ctx.quest_items_count(price_id) < price_count {
                let item_name = ctx
                    .world
                    .data
                    .item_data
                    .get(price_id)
                    .map(|t| t.name.clone())
                    .unwrap_or_default();
                ctx.send_message(&format!(
                    "{price_count} unit(s) of the item {item_name} is/are required."
                ));
                return Some("1003000-4.htm".to_string());
            }
            ctx.take_items(price_id, price_count);
        }
        if ctx.world.cfg.custom_npc.nobless_master_tiara {
            ctx.give_items(NOBLESS_TIARA, 1);
        }
        // This also grants the noble skills and refreshes the client.
        crate::game_loop::admin::hero::set_noble(ctx.world, ctx.player, true);
        ctx.play_sound("ItemSound.quest_finish");
        Some("1003000-1.htm".to_string())
    }
}
