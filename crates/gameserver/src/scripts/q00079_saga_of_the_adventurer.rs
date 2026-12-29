//! Saga of the Adventurer (79) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00079_SagaOfTheAdventurer/Q00079_SagaOfTheAdventurer.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 79,
        name: "Q00079_SagaOfTheAdventurer",
        description: "Saga of the Adventurer",
        html_dir: "quests/Q00079_SagaOfTheAdventurer",
        npc: [31603, 31584, 31579, 31615, 31619, 31646, 31647, 31651, 31654, 31655, 31658, 31616],
        items: [7080, 7516, 7081, 7494, 7277, 7308, 7339, 7370, 7401, 7432, 7102, 0],
        mob: [27299, 27228, 27302],
        guardian: 27214,
        class_id: 93,
        prev_class: 8,
        x: [119518, 181205, 181215],
        y: [-28658, 36676, 36676],
        z: [-3811, -4816, -4812],
        text: [
            "Get out of here! This place is forbidden by god.",
            "Einhasad is calling me.",
            "You killed me! Aren't you afraid of god's curse?",
            "You bother my minions, PLAYERNAME. Do you want to die?",
            "What the hell... I lost.",
            "Who are you? Why are you interfering in our business?",
            "You're strong. I'll get you next time!",
            "We meet again. I'll have you this time!",
            "A worthy opponent. PLAYERNAME. Help me!",
            "PLAYERNAME! Hurry before he gets away!",
            "I'll kill you!",
            "Why don't you fight me someday?",
            "I missed again. Dammit!",
            "I'm sure we'll meet again someday.",
            "Curse those who defy the gods!",
            "Einhasad is calling me.",
            "You would fight me, a messenger of the gods?",
            "PLAYERNAME! I won't forget you.",
        ],
    }
}
