//! Saga of the Hell Knight (95) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00095_SagaOfTheHellKnight/Q00095_SagaOfTheHellKnight.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 95,
        name: "Q00095_SagaOfTheHellKnight",
        description: "Saga of the Hell Knight",
        html_dir: "quests/Q00095_SagaOfTheHellKnight",
        npc: [31582, 31623, 31297, 31297, 31599, 31646, 31647, 31653, 31654, 31655, 31656, 31297],
        items: [7080, 7532, 7081, 7510, 7293, 7324, 7355, 7386, 7417, 7448, 7086, 0],
        mob: [27258, 27244, 27263],
        guardian: 27214,
        class_id: 91,
        prev_class: 6,
        x: [162268, 47391, 47429],
        y: [-76107, -56929, -56923],
        z: [-3192, -2370, -2383],
        text: [
            "Are you... PLAYERNAME? I won't be like Waldstein!",
            "You're feistier than I thought! I'll stop here for today.",
            "Yikes! I can't believe I lost...",
            "Are you the one bothering my minions, PLAYERNAME?",
            "Yikes! You're tough!",
            "Mind your own business!",
            "I'll stop here for today.",
            "You can't commune with the Tablet of Vision! Give me the Resonance Amulet!",
            "Dammit! I can't do this alone, PLAYERNAME! Give me a hand!",
            "PLAYERNAME! Hurry or we'll miss him.",
            "PLAYERNAME! Please hurry!",
            "I gotta' go follow him.",
            "Are you running? Stop!",
            "See you next time.",
            "Are you betraying me? I thought something was wrong...I'll stop here.",
            "I gotta go now...",
            "You're... PLAYERNAME? Even two of you can't stop me!",
            "Dammit! My Resonance Amulet...PLAYERNAME, I'll never forget this.",
        ],
    }
}
