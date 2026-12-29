//! Saga of the Shillien Templar (97) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00097_SagaOfTheShillienTemplar/Q00097_SagaOfTheShillienTemplar.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 97,
        name: "Q00097_SagaOfTheShillienTemplar",
        description: "Saga of the Shillien Templar",
        html_dir: "quests/Q00097_SagaOfTheShillienTemplar",
        npc: [31580, 31623, 31285, 31285, 31610, 31646, 31648, 31652, 31654, 31655, 31659, 31285],
        items: [7080, 7526, 7081, 7512, 7295, 7326, 7357, 7388, 7419, 7450, 7091, 0],
        mob: [27271, 27246, 27273],
        guardian: 27215,
        class_id: 106,
        prev_class: 33,
        x: [161719, 124355, 124376],
        y: [-92823, 82155, 82127],
        z: [-1893, -2803, -2796],
        text: [
            "PLAYERNAME? Wake up! Time to die!",
            "You're tougher than I thought!  I'll be back!",
            "I lost? It can't be!",
            "Are you the one who's been bothering my minions, PLAYERNAME?",
            "Dammit! I can't believe you beat me!",
            "Who are you? Mind your own business, coward.",
            "How weak. I'll forgive you this time because you made me laugh.",
            "You're a cunning fiend. I won't fail again.",
            "PLAYERNAME! It's after you! Fight!",
            "PLAYERNAME! You have to fight better than that if you expect to survive!",
            "PLAYERNAME! Pull yourself together. Fight!",
            "I'll catch the cunning fiend.",
            "I missed him again! He's clever!",
            "Don't cower like a puppy next time!",
            "I have only one goal. Get out of my way.",
            "Just wait. You'll get yours!",
            "PLAYERNAME! You're a coward, aren't you!",
            "PLAYERNAME! I'll kill you next time.",
        ],
    }
}
