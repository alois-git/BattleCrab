//! Saga of the Dominator (77) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00077_SagaOfTheDominator/Q00077_SagaOfTheDominator.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 77,
        name: "Q00077_SagaOfTheDominator",
        description: "Saga of the Dominator",
        html_dir: "quests/Q00077_SagaOfTheDominator",
        npc: [31336, 31624, 31371, 31290, 31636, 31646, 31648, 31653, 31654, 31655, 31656, 31290],
        items: [7080, 7539, 7081, 7492, 7275, 7306, 7337, 7368, 7399, 7430, 7100, 0],
        mob: [27294, 27226, 27262],
        guardian: 27215,
        class_id: 115,
        prev_class: 51,
        x: [162268, 47429, 47391],
        y: [-76107, -56923, -56929],
        z: [-3192, -2383, -2370],
        text: [
            "PLAYERNAME, Akkan, you can't be my rival! I'll kill everything! I'll be the king!",
            "Ha! I'll show mercy on you this time. I know well of your technique!",
            "I have in me the blood of a king! How could I lose?!",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "Are you....tyrant!",
            "You're not a king! You're just a tyrant! PLAYERNAME, we must fight together!",
            "Such rule is ruining the country! PLAYERNAME, I can't bear this tyranny any longer!",
            "PLAYERNAME, leaders must always resist tyranny!",
            "I stayed too long. I'll be punished for being away so long.",
            "He got away, Dammit! We must catch this dark soul!",
            "What is a king? What must one do to be a good king? Think it over.",
            "Kneel down before me! Foolish people!",
            "It's time for the king to leave! Bow your head and say goodbye!",
            "PLAYERNAME! You dare to fight me? A king's power must be great to rule!",
            "You would fight the king, PLAYERNAME? Traitor!",
        ],
    }
}
