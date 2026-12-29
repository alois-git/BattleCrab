//! Saga of the Grand Khavatari (76) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00076_SagaOfTheGrandKhavatari/Q00076_SagaOfTheGrandKhavatari.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 76,
        name: "Q00076_SagaOfTheGrandKhavatari",
        description: "Saga of the Grand Khavatari",
        html_dir: "quests/Q00076_SagaOfTheGrandKhavatari",
        npc: [31339, 31624, 31589, 31290, 31637, 31646, 31647, 31652, 31654, 31655, 31659, 31290],
        items: [7080, 7539, 7081, 7491, 7274, 7305, 7336, 7367, 7398, 7429, 7099, 0],
        mob: [27293, 27226, 27284],
        guardian: 27214,
        class_id: 114,
        prev_class: 48,
        x: [161719, 124355, 124376],
        y: [-92823, 82155, 82127],
        z: [-1893, -2803, -2796],
        text: [
            "PLAYERNAME... Would you fight Uruz, who has reached the power of Azira?",
            "I can't handle the power of Azira yet. First...",
            "This can't be happening! I have the power of Azira! How could I fall so easily?",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "Azira, born from the Evil Flame, I'll kill you with my bare hands!",
            "PLAYERNAME! In the name of Khavatari Hubai, strike this evil with your fists!",
            "PLAYERNAME! Attack from both sides! Hit hard!",
            "PLAYERNAME! Strike with all your heart. It must work.",
            "Damn! It's time to go. Until next time.",
            "Evil spirit of flame! I won't give up!",
            "My fist works even on the evil spirit. Don't forget!",
            "Foolish Khavatari...Do you think your power will work on me? I'm the source of your martial art!",
            "No more games...",
            "PLAYERNAME...Are you next after Khavatari? Do you know who I am?",
            "PLAYERNAME...Kashu. Not a bad attack. I can't hold on much longer.",
        ],
    }
}
