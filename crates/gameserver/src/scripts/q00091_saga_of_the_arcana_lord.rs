//! Saga of the Arcana Lord (91) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00091_SagaOfTheArcanaLord/Q00091_SagaOfTheArcanaLord.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 91,
        name: "Q00091_SagaOfTheArcanaLord",
        description: "Saga of the Arcana Lord",
        html_dir: "quests/Q00091_SagaOfTheArcanaLord",
        npc: [31605, 31622, 31585, 31608, 31586, 31646, 31647, 31651, 31654, 31655, 31658, 31608],
        items: [7080, 7604, 7081, 7506, 7289, 7320, 7351, 7382, 7413, 7444, 7110, 0],
        mob: [27313, 27240, 27310],
        guardian: 27214,
        class_id: 96,
        prev_class: 14,
        x: [119518, 181215, 181227],
        y: [-28658, 36676, 36703],
        z: [-3811, -4812, -4816],
        text: [
            "You carouse with evil spirits, PLAYERNAME! You're not worthy of the holy wisdom!",
            "You're so stubborn! I can't boss you around any more, can I?",
            "How could it happen? Defeated by a Human!",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "My master sent me here! I'll give you a hand.",
            "Meow~! Master PLAYERNAME, help me!",
            "Master PLAYERNAME. Punish him so he can't bother Belinda!",
            "Master PLAYERNAME, We'll miss him!",
            "Meow~! My master is calling. Meow! I gotta' go now~!",
            "Meow~! I missed him. Meow!",
            "Good luck! Meow~! I gotta' go now.",
            "Curiosity killed the cat? I'll show you!",
            "That's all for today...!",
            "Are you trying to take Belinda from me, PLAYERNAME? I'll show you!",
            "Belinda! I love you! Yikes!!!",
        ],
    }
}
