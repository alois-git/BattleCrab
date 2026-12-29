//! Saga of the Spectral Dancer (96) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00096_SagaOfTheSpectralDancer/Q00096_SagaOfTheSpectralDancer.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 96,
        name: "Q00096_SagaOfTheSpectralDancer",
        description: "Saga of the Spectral Dancer",
        html_dir: "quests/Q00096_SagaOfTheSpectralDancer",
        npc: [31582, 31623, 31284, 31284, 31611, 31646, 31649, 31653, 31654, 31655, 31656, 31284],
        items: [7080, 7527, 7081, 7511, 7294, 7325, 7356, 7387, 7418, 7449, 7092, 0],
        mob: [27272, 27245, 27264],
        guardian: 27216,
        class_id: 107,
        prev_class: 34,
        x: [162268, 47429, 47391],
        y: [-76107, -56923, -56929],
        z: [-3192, -2383, -2370],
        text: [
            "You're PLAYERNAME? I'll kill you for Hallate!",
            "You're tougher than I thought, but you still can't rival me!",
            "Hallate! Forgive me! I can't help you.",
            "Are you the one who's been bothering my minions, PLAYERNAME?",
            "Dammit! I can't believe you beat me!",
            "Who are you? Mind your own business, coward.",
            "How weak. I'll forgive you this time because you made me laugh.",
            "Purgatory Lord, I won't fail this time.",
            "PLAYERNAME! Now's the time to put your training to the test!",
            "PLAYERNAME! Your sword skills can't be that bad.",
            "PLAYERNAME! Show your strength!",
            "I have some pressing business. I have to go.",
            "I missed him! Dammit.",
            "Try again sometime.",
            "I'll kill anyone who gets in my way!",
            "This is pathetic! You make me laugh.",
            "PLAYERNAME! Are you trying to get in my way?",
            "PLAYERNAME! When I come back, I'll kill you.",
        ],
    }
}
