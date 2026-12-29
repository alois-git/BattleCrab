//! Saga of the Ghost Sentinel (84) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00084_SagaOfTheGhostSentinel/Q00084_SagaOfTheGhostSentinel.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 84,
        name: "Q00084_SagaOfTheGhostSentinel",
        description: "Saga of the Ghost Sentinel",
        html_dir: "quests/Q00084_SagaOfTheGhostSentinel",
        npc: [30702, 31587, 31604, 31640, 31635, 31646, 31649, 31652, 31654, 31655, 31659, 31641],
        items: [7080, 7521, 7081, 7499, 7282, 7313, 7344, 7375, 7406, 7437, 7107, 0],
        mob: [27298, 27233, 27307],
        guardian: 27216,
        class_id: 109,
        prev_class: 37,
        x: [161719, 124376, 124376],
        y: [-92823, 82127, 82127],
        z: [-1893, -2796, -2796],
        text: [
            "PLAYERNAME! How could you desecrate a holy place?",
            "Get out before you're punished!",
            "Einhasad, please don't forsake me!",
            "Looking for me, PLAYERNAME?",
            "A mere mortal is killing me!",
            "Who are you? This is none of your business!",
            "Mortal! Don't you recognize my greatness?",
            "I'll get you this time.",
            "I'll never forget the taste of his steel, PLAYERNAME! Let's fight him together!",
            "PLAYERNAME! Pull yourself together!",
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
