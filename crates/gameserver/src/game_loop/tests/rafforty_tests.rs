//! CT_0 `ai/areas/FrozenLabyrinth/Rafforty`.

use super::*;

use crate::game_loop::quests::QuestCtx;

const PLAYER: i32 = 3001;
const RAFFORTY: i32 = 32020;
const NECKLACE: i32 = 16025;
const BLESSED_NECKLACE: i32 = 16026;
const BOTTLE: i32 = 16027;

struct Lodge {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    rx: UnboundedReceiver<bytes::Bytes>,
}

fn lodge() -> Lodge {
    let (mut world, _db, _link) = quest_test_world();
    add_quest_items(
        &mut world,
        &[
            (NECKLACE, "Necklace", false),
            (BLESSED_NECKLACE, "Blessed Necklace", false),
            (BOTTLE, "Bottle", false),
        ],
    );
    let mut template = crate::data::npc_data::default_template(RAFFORTY);
    template.type_name = "Folk".into();
    world.data.npc_data.insert_for_test(template);
    let rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    add_test_npc(&mut world, NPC_OID, RAFFORTY, "Folk", 70, 50, 0, 0);
    Lodge {
        world,
        _db,
        _link,
        rx,
    }
}

fn event(lodge: &mut Lodge, event: &str) -> Option<String> {
    let script = lodge.world.quests.by_name("Rafforty").unwrap();
    let mut ctx = QuestCtx::new_for_test(&mut lodge.world, 1, PLAYER, NPC_OID, script.clone());
    script.on_event(&mut ctx, event)
}

#[test]
fn rafforty_welcomes_visitors() {
    let mut lodge = lodge();
    handle_action(&mut lodge.world, 1, &action_body(NPC_OID, 0));
    handle_action(&mut lodge.world, 1, &action_body(NPC_OID, 0));
    let page = crate::data::htm_cache::read_htm(format!(
        "{}data/scripts/ai/areas/FrozenLabyrinth/Rafforty/32020.html",
        crate::data::DIST_GAME
    ))
    .unwrap()
    .replace("%objectId%", &NPC_OID.to_string());
    assert_eq!(served_html(&mut lodge.rx), Some(page));
}

#[test]
fn rafforty_blesses_a_necklace_for_a_bottle() {
    let mut lodge = lodge();
    assert_eq!(
        event(&mut lodge, "32020-01.html").as_deref(),
        Some("32020-02.html")
    );
    assert_eq!(
        event(&mut lodge, "32020-07.html").as_deref(),
        Some("32020-08.html")
    );
    give_item(&mut lodge.world, PLAYER, 900_001, NECKLACE, 1);
    assert_eq!(
        event(&mut lodge, "32020-01.html").as_deref(),
        Some("32020-01.html")
    );
    assert_eq!(
        event(&mut lodge, "32020-04.html").as_deref(),
        Some("32020-05.html")
    );
    give_item(&mut lodge.world, PLAYER, 900_002, BOTTLE, 1);
    assert_eq!(
        event(&mut lodge, "32020-07.html").as_deref(),
        Some("32020-07.html")
    );
    assert_eq!(count_of_item(&lodge.world, PLAYER, NECKLACE), 0);
    assert_eq!(count_of_item(&lodge.world, PLAYER, BOTTLE), 0);
    assert_eq!(count_of_item(&lodge.world, PLAYER, BLESSED_NECKLACE), 1);
}
