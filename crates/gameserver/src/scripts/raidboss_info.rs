//! "Raid Monster Information" at the Adventure Guildsmen. The player picks a raid boss from
//! a list by level, and its spawn point is marked on the map.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const ADVENTURE_GUILDSMEN: [i32; 82] = [
    31729, 31730, 31731, 31732, 31733, 31734, 31735, 31736, 31737, 31738, 31775, 31776, 31777,
    31778, 31779, 31780, 31781, 31782, 31783, 31784, 31785, 31786, 31787, 31788, 31789, 31790,
    31791, 31792, 31793, 31794, 31795, 31796, 31797, 31798, 31799, 31800, 31801, 31802, 31803,
    31804, 31805, 31806, 31807, 31808, 31809, 31810, 31811, 31812, 31813, 31814, 31815, 31816,
    31817, 31818, 31819, 31820, 31821, 31822, 31823, 31824, 31825, 31826, 31827, 31828, 31829,
    31830, 31831, 31832, 31833, 31834, 31835, 31836, 31837, 31838, 31839, 31840, 31841, 31991,
    31992, 31993, 31994, 31995,
];

pub struct RaidbossInfo;

impl QuestScript for RaidbossInfo {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "RaidbossInfo"
    }

    fn html_dir(&self) -> &'static str {
        "custom/RaidbossInfo"
    }

    fn start_npcs(&self) -> &[i32] {
        &ADVENTURE_GUILDSMEN
    }

    fn talk_npcs(&self) -> &[i32] {
        &ADVENTURE_GUILDSMEN
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some("info.htm".to_string())
    }

    /// A number is the id of a raid boss to mark. Anything else is the name of a page.
    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let Ok(boss_id) = event.parse() else {
            return Some(event.to_string());
        };
        if let Some((x, y, z)) = ctx.any_spawn_location(boss_id) {
            ctx.add_radar(x, y, z);
        }
        None
    }
}
