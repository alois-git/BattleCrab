//! Saga of the Phoenix Knight (70) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00070_SagaOfThePhoenixKnight/Q00070_SagaOfThePhoenixKnight.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 70,
        name: "Q00070_SagaOfThePhoenixKnight",
        description: "Saga of the Phoenix Knight",
        html_dir: "quests/Q00070_SagaOfThePhoenixKnight",
        npc: [30849, 31624, 31277, 30849, 31631, 31646, 31647, 31650, 31654, 31655, 31657, 31277],
        items: [7080, 7534, 7081, 7485, 7268, 7299, 7330, 7361, 7392, 7423, 7093, 6482],
        mob: [27286, 27219, 27278],
        guardian: 27214,
        class_id: 90,
        prev_class: 5,
        x: [191046, 46087, 46066],
        y: [-40640, -36372, -36396],
        z: [-3042, -1685, -1685],
        text: [
            "I came here, PLAYERNAME, to prove my strength. I'll kill you!",
            "Ha! You failed! Are you ready to quit?",
            "I'm the strongest! I lost everything to win!",
            "PLAYERNAME! Are you doing this because they're Halisha's minions?",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This fight is a waste of time. Goodbye!",
            "Every cloud has a silver lining, don't you think?",
            "PLAYERNAME! Don't listen to this demon.",
            "PLAYERNAME! Hesitation betrays your heart. Fight!",
            "PLAYERNAME! Isn't protecting somebody worthy? Isn't that justice?",
            "I have urgent business! I gotta go.",
            "Are my efforts in vain? Is this the end?",
            "Goodbye, friend. I hope to see you again.",
            "Knights are always foolish!",
            "I'll show mercy on you for now.",
            "PLAYERNAME! Your justice is just hypocrisy if you give up on what you've promised to protect.",
            "PLAYERNAME...Don't think you've won! Your dark shadow will always follow you...hypocrite!",
        ],
    }
}
