//! Saga of the Elemental Master (92) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00092_SagaOfTheElementalMaster/Q00092_SagaOfTheElementalMaster.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 92,
        name: "Q00092_SagaOfTheElementalMaster",
        description: "Saga of the Elemental Master",
        html_dir: "quests/Q00092_SagaOfTheElementalMaster",
        npc: [30174, 31281, 31614, 31614, 31629, 31646, 31648, 31652, 31654, 31655, 31659, 31614],
        items: [7080, 7605, 7081, 7507, 7290, 7321, 7352, 7383, 7414, 7445, 7111, 0],
        mob: [27314, 27241, 27311],
        guardian: 27215,
        class_id: 104,
        prev_class: 28,
        x: [161719, 124376, 124355],
        y: [-92823, 82127, 82155],
        z: [-1893, -2796, -2803],
        text: [
            "You carouse with evil spirits, PLAYERNAME! You're not worthy of the holy wisdom!",
            "You're stubborn as a mule! Guess I can't boss you around any more!",
            "How could it be?...Defeated by an Elf!",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "I came to help you. It's the will of Radyss.",
            "PLAYERNAME! Fight with me!",
            "PLAYERNAME! We must defeat him!",
            "PLAYERNAME. There's no time. We must defeat him!",
            "Radyss is calling me. I gotta' go now.",
            "I was unable to avenge my brother.",
            "May you be blessed.",
            "The proud, repent! The foolish, awaken! Sinners, die!",
            "Hell's master is calling. Atonement will have to wait!",
            "PLAYERNAME, I'll remember your name, heathen.",
            "I won't forget the name of one who doesn't obey holy judgment, PLAYERNAME!",
        ],
    }
}
