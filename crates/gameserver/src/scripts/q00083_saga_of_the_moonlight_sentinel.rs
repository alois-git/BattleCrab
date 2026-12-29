//! Saga of the Moonlight Sentinel (83) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00083_SagaOfTheMoonlightSentinel/Q00083_SagaOfTheMoonlightSentinel.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 83,
        name: "Q00083_SagaOfTheMoonlightSentinel",
        description: "Saga of the Moonlight Sentinel",
        html_dir: "quests/Q00083_SagaOfTheMoonlightSentinel",
        npc: [30702, 31627, 31604, 31640, 31634, 31646, 31648, 31652, 31654, 31655, 31658, 31641],
        items: [7080, 7520, 7081, 7498, 7281, 7312, 7343, 7374, 7405, 7436, 7106, 0],
        mob: [27297, 27232, 27306],
        guardian: 27215,
        class_id: 102,
        prev_class: 24,
        x: [161719, 181227, 181215],
        y: [-92823, 36703, 36676],
        z: [-1893, -4816, -4812],
        text: [
            "PLAYERNAME! How could you desecrate a holy place?",
            "Get out before you're punished!",
            "Einhasad, don't give up on me!",
            "You are the one who's looking for me, PLAYERNAME?",
            "A mere mortal has killed me!",
            "Who are you? This is none of your business!",
            "Mortal, don't you recognize my greatness?",
            "I'll get you this time.",
            "I'll never forget the taste of his steel, PLAYERNAME! Let's fight him together!",
            "PLAYERNAME! Pull yourself together.",
            "PLAYERNAME! He'll get away!",
            "I missed again! Next time...",
            "Dammit! Failed again!",
            "I gotta' go now.",
            "Curse those who defy the gods!",
            "Einhasad is calling me.",
            "You would fight me, a messenger of the gods?",
            "PLAYERNAME! I won't forget you.",
        ],
    }
}
