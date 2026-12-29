//! The beginner shots that the starting quests give on top of their reward.

use super::QuestCtx;

const SOULSHOT_FOR_BEGINNERS: i32 = 5789;
const SPIRITSHOT_FOR_BEGINNERS: i32 = 5790;
const BEGINNER_LEVELS: std::ops::RangeInclusive<i32> = 6..=25;
const RACE_ORC: i32 = 3;

impl QuestCtx<'_> {
    /// Any character of level 6 to 25 before the second class change (aCis
    /// `Player.isNewbie(true)`). The newbie buffer has another rule: it only helps
    /// the first character of an account (`character::is_newbie`).
    pub fn is_beginner(&self) -> bool {
        BEGINNER_LEVELS.contains(&self.player_level()) && self.player_class_level() <= 1
    }

    /// aCis `Quest.rewardNewbieShots`: a beginner gets the shots of his class, once
    /// per quest, also when he can repeat the quest. A count of 0 means that the
    /// quest has no shots for that kind of class. Orc mystics get soulshots.
    pub fn reward_beginner_shots(&mut self, soulshots: i64, spiritshots: i64) {
        let shots_given = format!("BEGINNER_SHOTS_GIVEN_{}", self.quest_id());
        if !self.is_beginner() || self.player_var_int(&shots_given, 0) != 0 {
            return;
        }
        let uses_spiritshots = self.is_mage_class() && self.player_race() != RACE_ORC;
        let (item, count, voice) = if uses_spiritshots {
            (SPIRITSHOT_FOR_BEGINNERS, spiritshots, "tutorial_voice_027")
        } else {
            (SOULSHOT_FOR_BEGINNERS, soulshots, "tutorial_voice_026")
        };
        if count > 0 {
            self.tutorial_show_question_mark(26);
            self.reward_items(item, count);
            self.play_tutorial_voice(voice);
        }
        self.set_player_var_int(&shots_given, 1);
    }
}
