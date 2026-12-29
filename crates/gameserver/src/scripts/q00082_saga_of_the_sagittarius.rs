//! Saga of the Sagittarius (82) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00082_SagaOfTheSagittarius/Q00082_SagaOfTheSagittarius.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 82,
        name: "Q00082_SagaOfTheSagittarius",
        description: "Saga of the Sagittarius",
        html_dir: "quests/Q00082_SagaOfTheSagittarius",
        npc: [30702, 31627, 31604, 31640, 31633, 31646, 31647, 31650, 31654, 31655, 31657, 31641],
        items: [7080, 7519, 7081, 7497, 7280, 7311, 7342, 7373, 7404, 7435, 7105, 0],
        mob: [27296, 27231, 27305],
        guardian: 27214,
        class_id: 92,
        prev_class: 9,
        x: [191046, 46066, 46066],
        y: [-40640, -36396, -36396],
        z: [-3042, -1685, -1685],
        text: [
            "PLAYERNAME! How could you desecrate a holy place?",
            "Get out before you're punished!",
            "Einhasad, please don't give up on me!",
            "PLAYERNAME, are you looking for me?",
            "A mere mortal is killing me!",
            "Mind your own business!",
            "Mortal, don't you recognize my greatness?",
            "I'll get you this time.",
            "I'll never forget the taste of his steel, PLAYERNAME! Let's fight him together!",
            "PLAYERNAME! Pull yourself together. We'll miss him!",
            "PLAYERNAME! He's trying to get away.",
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
