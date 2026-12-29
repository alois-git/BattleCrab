//! Saga of the Dreadnoughts (74) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00074_SagaOfTheDreadnought/Q00074_SagaOfTheDreadnought.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 74,
        name: "Q00074_SagaOfTheDreadnought",
        description: "Saga of the Dreadnoughts",
        html_dir: "quests/Q00074_SagaOfTheDreadnought",
        npc: [30850, 31624, 31298, 31276, 31595, 31646, 31648, 31650, 31654, 31655, 31657, 31522],
        items: [7080, 7538, 7081, 7489, 7272, 7303, 7334, 7365, 7396, 7427, 7097, 6480],
        mob: [27290, 27223, 27282],
        guardian: 27215,
        class_id: 89,
        prev_class: 3,
        x: [191046, 46087, 46066],
        y: [-40640, -36372, -36396],
        z: [-3042, -1685, -1685],
        text: [
            "In the name of gods, I punish you, PLAYERNAME! You can't rival us all, no matter how strong you think you are!",
            "I have to stop for now, but I'll defeat the power of the dragon yet!",
            "It is...The power that shouldn't live!",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "Isn't it unwise for an angel to interfere in Human affairs?",
            "This is tough! PLAYERNAME, would you help me?",
            "PLAYERNAME! He's keeping an eye on all those in succession to the blood of dragons, including you!",
            "Attack the rear, PLAYERNAME! If I'm killed, you're next!",
            "I can't stay any longer. There are too many eyes on us. Farewell!",
            "Get away? You're still alive. But...",
            "If we can't avoid this fight, we'll need great strength. It's the only way to peace.",
            "Warlord, you'll never learn the techniques of the dragon!",
            "Hey, why bother with this. Isn't it your mother's business?",
            "PLAYERNAME! Are you against your mother's wishes? You're not worthy of the secrets of Shilen's children!",
            "Excellent technique, PLAYERNAME. Unfortunately, you're the one destined for tragedy!",
        ],
    }
}
