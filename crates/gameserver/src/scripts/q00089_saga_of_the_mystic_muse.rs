//! Saga of the Mystic Muse (89) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00089_SagaOfTheMysticMuse/Q00089_SagaOfTheMysticMuse.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 89,
        name: "Q00089_SagaOfTheMysticMuse",
        description: "Saga of the Mystic Muse",
        html_dir: "quests/Q00089_SagaOfTheMysticMuse",
        npc: [30174, 31627, 31283, 31283, 31643, 31646, 31648, 31651, 31654, 31655, 31658, 31283],
        items: [7080, 7530, 7081, 7504, 7287, 7318, 7349, 7380, 7411, 7442, 7083, 0],
        mob: [27251, 27238, 27255],
        guardian: 27215,
        class_id: 103,
        prev_class: 27,
        x: [119518, 181227, 181215],
        y: [-28658, 36703, 36676],
        z: [-3811, -4816, -4812],
        text: [
            "Are you PLAYERNAME? Oh! I have the Resonance Amulet!",
            "You're feistier than I thought! I'll stop here today.",
            "Aargh! I can't believe I lost...",
            "Are you the one who's been bothering my minions, PLAYERNAME?",
            "Yikes! You're tough!",
            "Mind your own business!",
            "I'll stop here today.",
            "I'll get you this time!",
            "Damn! It's too much by myself...PLAYERNAME! Give me a hand!",
            "PLAYERNAME! Hurry, we'll miss him.",
            "PLAYERNAME! Hurry, please!",
            "I gotta' go follow him now.",
            "Are you running away? Stop!",
            "See you next time~",
            "Do you think you can stop me?",
            "You're so weak. I gotta' go now...",
            "You're PLAYERNAME! Good. I'll help you.",
            "PLAYERNAME! You're stronger than I thought. See you next time.",
        ],
    }
}
