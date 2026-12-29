//! Saga of the Storm Screamer (90) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00090_SagaOfTheStormScreamer/Q00090_SagaOfTheStormScreamer.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 90,
        name: "Q00090_SagaOfTheStormScreamer",
        description: "Saga of the Storm Screamer",
        html_dir: "quests/Q00090_SagaOfTheStormScreamer",
        npc: [30175, 31627, 31287, 31287, 31598, 31646, 31649, 31652, 31654, 31655, 31659, 31287],
        items: [7080, 7531, 7081, 7505, 7288, 7319, 7350, 7381, 7412, 7443, 7084, 0],
        mob: [27252, 27239, 27256],
        guardian: 27216,
        class_id: 110,
        prev_class: 40,
        x: [161719, 124376, 124355],
        y: [-92823, 82127, 82155],
        z: [-1893, -2796, -2803],
        text: [
            "Are you PLAYERNAME? Oh! I have a Resonance Amulet!",
            "Hey, you're more tenacious than I thought! I'll stop here today.",
            "Aargh! I can't believe I lost...",
            "Are you the one who's been bothering my minions, PLAYERNAME?",
            "Yikes! You're tough!",
            "Mind your own business!",
            "I'll stop here today.",
            "I won't miss you this time!",
            "Dammit! I can't do this alone, PLAYERNAME! Give me a hand!",
            "PLAYERNAME! Hurry or we'll miss him.",
            "PLAYERNAME! Hurry up!",
            "I gotta' follow him now.",
            "Hey, are you running? Stop!",
            "See you next time~",
            "Do you think you can stop me?",
            "You're so weak. I gotta' go now...",
            "Oh! You're PLAYERNAME! Good. I'll help you.",
            "PLAYERNAME. You're stronger than I thought. See you next time.",
        ],
    }
}
