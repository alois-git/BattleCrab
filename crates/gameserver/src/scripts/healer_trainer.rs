//! CT_0 `ai/others/HealerTrainer`: the priests who teach healers. Their
//! skill-transfer pages exist, but in CT_0 there is never a transfer skill to
//! learn or cleanse.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::player_class;
use crate::network::server_packets::sm_ids;

const HEALER_TRAINERS: [i32; 42] = [
    30022, 30030, 30032, 30036, 30067, 30068, 30116, 30117, 30118, 30119, //
    30144, 30145, 30188, 30194, 30293, 30330, 30375, 30377, 30464, 30473, //
    30476, 30680, 30701, 30720, 30721, 30858, 30859, 30860, 30861, 30864, //
    30906, 30908, 30912, 31280, 31281, 31287, 31329, 31330, 31335, 31969, //
    31970, 31976,
];

const MIN_LEVEL: i32 = 76;
const MIN_CLASS_LEVEL: i32 = 3;
const ADENA: i32 = 57;

pub struct HealerTrainer;

impl QuestScript for HealerTrainer {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "HealerTrainer"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/HealerTrainer"
    }
    fn start_npcs(&self) -> &[i32] {
        &HEALER_TRAINERS
    }
    fn talk_npcs(&self) -> &[i32] {
        &HEALER_TRAINERS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &HEALER_TRAINERS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(format!("{}.html", ctx.npc_id))
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        match event {
            "30032-1.html" | "30188-1.html" | "30680-1.html" | "30721-1.html" | "30864.html"
            | "30864-1.html" => Some(event.into()),
            "SkillTransfer" => Some("main.html".into()),
            "SkillTransferLearn" => {
                if !ctx.npc_can_teach_player() {
                    return Some(format!("{}-noteach.html", ctx.npc_id));
                }
                if !can_transfer_skills(ctx) {
                    return Some("learn-lowlevel.html".into());
                }
                ctx.send_sm(sm_ids::THERE_ARE_NO_OTHER_SKILLS_TO_LEARN);
                None
            }
            "SkillTransferCleanse" => {
                if !ctx.npc_can_teach_player() || !can_transfer_skills(ctx) {
                    return Some("cleanse-no.html".into());
                }
                if ctx.quest_items_count(ADENA) < ctx.world.cfg.character.fee_delete_transfer_skills
                {
                    ctx.send_message(
                        "You cannot reset the Skill Link because there is not enough Adena.",
                    );
                    return None;
                }
                // Come back when you have used all transfer skill items for this class.
                Some("cleanse-no_skills.html".into())
            }
            _ => None,
        }
    }
}

fn can_transfer_skills(ctx: &QuestCtx) -> bool {
    ctx.player_level() >= MIN_LEVEL && player_class::level(ctx.player_class_id()) >= MIN_CLASS_LEVEL
}
