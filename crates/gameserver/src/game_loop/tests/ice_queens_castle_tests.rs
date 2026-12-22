//! CT_0 `ai/areas/FrozenLabyrinth/IceQueensCastle`.

use super::*;

use crate::game_loop::quests;
use model::components::space::Position;

const STEWARD: i32 = 32029;
const GARDEN_SCULPTURE: i32 = 32030;
const GARDEN_MONSTERS: [i32; 5] = [22100, 22102, 22104, 29060, SIRRA];
const SIRRA: i32 = 29056;
const SILVER_HEMOCYTE: i32 = 8057;
const PETRIFICATION_SCROLL: i32 = 8379;
const LEADER: i32 = 3001;
const MEMBER: i32 = 3002;
const STRANGER: i32 = 3003;
const STEWARD_POST: (i32, i32, i32) = (115451, -125706, -3448);
const GARDEN_ENTRANCE: (i32, i32, i32) = (113533, -126159, -3488);
const ONE_SECOND_TICKS: u64 = 10;

struct Castle {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    rxs: Vec<UnboundedReceiver<bytes::Bytes>>,
    steward: i32,
}

fn castle() -> Castle {
    let (mut world, _db, _link) = quest_test_world();
    world.data.spawn_data = crate::data::dist::spawns().clone();
    add_quest_items(
        &mut world,
        &[
            (SILVER_HEMOCYTE, "Silver Hemocyte", false),
            (PETRIFICATION_SCROLL, "Petrification Scroll", false),
        ],
    );
    for (npc_id, type_name) in [(STEWARD, "Folk"), (GARDEN_SCULPTURE, "Folk")]
        .into_iter()
        .chain(GARDEN_MONSTERS.map(|id| (id, "Monster")))
    {
        let mut template = crate::data::npc_data::default_template(npc_id);
        template.type_name = type_name.into();
        template.base_hp_max = 1000.0;
        world.data.npc_data.insert_for_test(template);
    }
    let (x, y, z) = STEWARD_POST;
    let steward = crate::game_loop::npc::spawn_npc_at(&mut world, STEWARD, x, y, z, 0).unwrap();
    crate::game_loop::npc::spawn_npc_at(&mut world, GARDEN_SCULPTURE, 111664, -126304, -2992, 0)
        .unwrap();
    let rxs = vec![
        ingame_player(&mut world, 1, LEADER, x + 50, y, z),
        ingame_player(&mut world, 2, MEMBER, x + 100, y, z),
        ingame_player(&mut world, 3, STRANGER, x + 150, y, z),
    ];
    make_party(&mut world, &[LEADER, MEMBER], LootRule::Random);
    Castle {
        world,
        _db,
        _link,
        rxs,
        steward,
    }
}

fn page(file: &str) -> String {
    crate::data::htm_cache::read_htm(format!(
        "{}data/scripts/ai/areas/FrozenLabyrinth/IceQueensCastle/{file}",
        crate::data::DIST_GAME
    ))
    .unwrap_or_else(|| panic!("missing {file}"))
}

fn first_talk(castle: &mut Castle, client: u32) -> Option<String> {
    let player = [LEADER, MEMBER, STRANGER][client as usize - 1];
    let script = castle.world.quests.by_name("IceQueensCastle").unwrap();
    let mut ctx = quests::QuestCtx::new_for_test(
        &mut castle.world,
        client,
        player,
        castle.steward,
        script.clone(),
    );
    script.on_first_talk(&mut ctx)
}

fn enter(castle: &mut Castle, client: u32) -> Option<String> {
    let player = [LEADER, MEMBER, STRANGER][client as usize - 1];
    let script = castle.world.quests.by_name("IceQueensCastle").unwrap();
    let mut ctx = quests::QuestCtx::new_for_test(
        &mut castle.world,
        client,
        player,
        castle.steward,
        script.clone(),
    );
    script.on_event(&mut ctx, "enter")
}

fn garden_population(castle: &Castle) -> usize {
    GARDEN_MONSTERS
        .iter()
        .map(|id| castle.world.npcs_by_id.get(id).map_or(0, Vec::len))
        .sum()
}

fn position(world: &World, oid: i32) -> (i32, i32, i32) {
    let pos = world.objects.get_component::<Position>(&oid).unwrap();
    (pos.x, pos.y, pos.z)
}

fn let_the_party_in(castle: &mut Castle) {
    give_item(&mut castle.world, LEADER, 900_001, SILVER_HEMOCYTE, 10);
    give_item(&mut castle.world, MEMBER, 900_002, SILVER_HEMOCYTE, 12);
    assert_eq!(enter(castle, 1).as_deref(), Some("32029-05.html"));
}

#[test]
fn only_a_party_leader_with_hemocytes_for_everyone_gets_in() {
    let mut castle = castle();
    assert_eq!(first_talk(&mut castle, 1).as_deref(), Some("32029.html"));
    assert_eq!(
        enter(&mut castle, 3).as_deref(),
        Some("32029-06.html"),
        "no party"
    );
    assert_eq!(
        enter(&mut castle, 2).as_deref(),
        Some("32029-02.html"),
        "not the leader"
    );
    give_item(&mut castle.world, LEADER, 900_001, SILVER_HEMOCYTE, 10);
    let short = enter(&mut castle, 1).unwrap();
    assert_eq!(short, page("32029-03.html").replace("%name%", "P3002"));

    give_item(&mut castle.world, MEMBER, 900_002, SILVER_HEMOCYTE, 12);
    assert_eq!(enter(&mut castle, 1).as_deref(), Some("32029-05.html"));
    assert_eq!(count_of_item(&castle.world, LEADER, SILVER_HEMOCYTE), 0);
    assert_eq!(count_of_item(&castle.world, MEMBER, SILVER_HEMOCYTE), 2);
    assert_eq!(
        count_of_item(&castle.world, LEADER, PETRIFICATION_SCROLL),
        3
    );

    assert_eq!(
        first_talk(&mut castle, 2).as_deref(),
        Some("32029-party.html")
    );
    assert_eq!(first_talk(&mut castle, 3).as_deref(), Some("32029-01.html"));
    assert_eq!(
        enter(&mut castle, 3).as_deref(),
        Some("32029-01.html"),
        "one party at a time"
    );
}

#[test]
fn the_garden_fills_and_opens_again_when_sirra_falls() {
    let mut castle = castle();
    let_the_party_in(&mut castle);
    advance_ticks(&mut castle.world, 120 * ONE_SECOND_TICKS);
    assert_eq!(garden_population(&castle), 5);
    let (sx, sy, sz) = STEWARD_POST;
    assert_eq!(
        position(&castle.world, LEADER),
        (sx + 50, sy, sz),
        "still waiting"
    );

    advance_ticks(&mut castle.world, 5 * ONE_SECOND_TICKS);
    let (x, y, z) = GARDEN_ENTRANCE;
    assert_eq!(position(&castle.world, LEADER), (x, y, z + 5));
    assert_eq!(position(&castle.world, MEMBER), (x, y, z + 5));
    assert_ne!(position(&castle.world, STRANGER), (x, y, z + 5));

    let sirra = castle.world.npcs_by_id[&SIRRA][0];
    quests::notify_kill(&mut castle.world, LEADER, sirra, SIRRA, false);
    assert_eq!(garden_population(&castle), 0);
    assert_eq!(first_talk(&mut castle, 1).as_deref(), Some("32029.html"));
    for rx in &mut castle.rxs {
        drain(rx);
    }
}

#[test]
fn sirra_leaves_after_about_35_minutes() {
    let mut castle = castle();
    let_the_party_in(&mut castle);
    advance_ticks(&mut castle.world, 120 * ONE_SECOND_TICKS);
    assert_eq!(garden_population(&castle), 5);
    advance_ticks(&mut castle.world, 2070 * ONE_SECOND_TICKS);
    assert_eq!(garden_population(&castle), 0);
    assert_eq!(first_talk(&mut castle, 1).as_deref(), Some("32029.html"));
}

#[test]
fn a_bigger_party_than_the_one_that_paid_is_sent_away() {
    let mut castle = castle();
    let_the_party_in(&mut castle);
    let party = castle
        .world
        .objects
        .get_component::<PartyRef>(&LEADER)
        .unwrap()
        .0;
    castle
        .world
        .parties
        .get_mut(&party)
        .unwrap()
        .members
        .push(STRANGER);
    castle
        .world
        .objects
        .add_components(&STRANGER, PartyRef(party));
    advance_ticks(&mut castle.world, 125 * ONE_SECOND_TICKS);
    assert_eq!(garden_population(&castle), 0);
    let (sx, sy, sz) = STEWARD_POST;
    assert_eq!(
        position(&castle.world, LEADER),
        (sx + 50, sy, sz),
        "nobody is let in"
    );
}
