//! Saga of the Shillien Saint (98) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00098_SagaOfTheShillienSaint/Q00098_SagaOfTheShillienSaint.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 98,
        name: "Q00098_SagaOfTheShillienSaint",
        description: "Saga of the Shillien Saint",
        html_dir: "quests/Q00098_SagaOfTheShillienSaint",
        npc: [31581, 31626, 31588, 31287, 31621, 31646, 31647, 31651, 31654, 31655, 31658, 31287],
        items: [7080, 7525, 7081, 7513, 7296, 7327, 7358, 7389, 7420, 7451, 7090, 0],
        mob: [27270, 27247, 27277],
        guardian: 27214,
        class_id: 112,
        prev_class: 43,
        x: [119518, 181215, 181227],
        y: [-28658, 36676, 36703],
        z: [-3811, -4812, -4816],
        text: [
            "PLAYERNAME! How foolish to act against the will of god.",
            "Your faith is stronger than I thought. I'll get you next time.",
            "Tanakia, forgive me! I couldn't fulfill your dream!",
            "Are you the one who's been bothering my minions, PLAYERNAME?",
            "Dammit! I can't believe you beat me!",
            "Who are you? Mind your own business, you coward!",
            "How weak. I'll forgive you this time because you made me laugh.",
            "Tanakia, your lie has already been exposed!",
            "PLAYERNAME! Help me overcome this.",
            "PLAYERNAME! We can't defeat Tanakia this way.",
            "PLAYERNAME! Here's our chance. Don't squander the opportunity!",
            "Goodbye. We'll meet again if fate allows.",
            "I'll follow Tanakia to correct this falsehood.",
            "I'll be back if fate allows.",
            "For Shilen!",
            "I'll be back. You'll pay.",
            "PLAYERNAME! Are you trying to spoil my plan?",
            "PLAYERNAME! I won't forget you. You'll pay.",
        ],
    }
}
