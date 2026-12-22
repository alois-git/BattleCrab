//! CT_0 `ai/others/CastleCourtMagician`.

use super::*;

use crate::data::zone_data::ZoneData;

const MEMBER: i32 = 3001;
const LEADER: i32 = 3002;
const CLAN_ID: i32 = 77;
const GLUDIO: i32 = 1;
const GLUDIO_COURT_MAGICIAN: i32 = 35648;
const MAGICIAN_POS: (i32, i32, i32) = (-18340, 108932, -2496);
const LEADER_POS: (i32, i32, i32) = (-14000, 120000, -3000);
const CLAN_GATE: i32 = 3632;
const EPAULETTE: i32 = 9912;
const BLUE_TALISMAN_OF_POWER: i32 = 9914;

struct Court {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    rx: UnboundedReceiver<bytes::Bytes>,
    _leader_rx: Option<UnboundedReceiver<bytes::Bytes>>,
}

fn court() -> Court {
    let (mut world, _db, _link) = quest_test_world();
    world.data.zone_data = ZoneData::load_from(crate::data::DIST_GAME);
    world.castles = vec![castle_row(GLUDIO, "Gludio")];
    world
        .sieges
        .insert(GLUDIO, crate::model::siege::Siege::new(GLUDIO));
    let (x, y, z) = MAGICIAN_POS;
    let rx = ingame_player(&mut world, 1, MEMBER, x + 50, y, z);
    add_test_npc(
        &mut world,
        NPC_OID,
        GLUDIO_COURT_MAGICIAN,
        "Folk",
        70,
        x,
        y,
        z,
    );
    Court {
        world,
        _db,
        _link,
        rx,
        _leader_rx: None,
    }
}

fn own_gludio(court: &mut Court) {
    let mut clan = test_clan(CLAN_ID, LEADER);
    clan.castle_id = GLUDIO;
    court.world.clans.insert(CLAN_ID, clan);
    court
        .world
        .objects
        .get_component_mut::<Player>(&MEMBER)
        .unwrap()
        .clan_id = CLAN_ID;
}

fn page(file: &str) -> String {
    crate::data::htm_cache::read_htm(format!(
        "{}data/scripts/ai/others/CastleCourtMagician/{file}",
        crate::data::DIST_GAME
    ))
    .unwrap_or_else(|| panic!("missing {file}"))
    .replace("%objectId%", &NPC_OID.to_string())
}

fn talk(court: &mut Court) -> Option<String> {
    drain(&mut court.rx);
    handle_action(&mut court.world, 1, &action_body(NPC_OID, 0));
    handle_action(&mut court.world, 1, &action_body(NPC_OID, 0));
    served_html(&mut court.rx)
}

fn click(court: &mut Court, event: &str) -> Option<String> {
    drain(&mut court.rx);
    handle_request_bypass_to_server(
        &mut court.world,
        1,
        &bypass_body(&format!("Script CastleCourtMagician {event}")),
    );
    served_html(&mut court.rx)
}

fn bring_the_leader(court: &mut Court, with_clan_gate: bool) {
    let (x, y, z) = LEADER_POS;
    court._leader_rx = Some(ingame_player(&mut court.world, 2, LEADER, x, y, z));
    court
        .world
        .objects
        .get_component_mut::<Player>(&LEADER)
        .unwrap()
        .clan_id = CLAN_ID;
    if with_clan_gate {
        let mut buffs = Buffs::default();
        buffs.0.push(model::skill::active_buff::ActiveBuff {
            skill_id: CLAN_GATE,
            skill_level: 1,
            slot: model::skill::BuffSlot::Uncapped,
            ..test_buff()
        });
        court.world.objects.add_components(&LEADER, buffs);
    }
}

#[test]
fn strangers_are_sent_away() {
    let mut court = court();
    assert_eq!(talk(&mut court), Some(page("courtmagician-01.html")));
    assert_eq!(
        click(&mut court, "courtmagician-03.html"),
        Some(page("courtmagician-01.html"))
    );
}

#[test]
fn the_owning_clan_gets_his_services() {
    let mut court = court();
    own_gludio(&mut court);
    assert_eq!(talk(&mut court), Some(page("courtmagician.html")));
    assert_eq!(
        click(&mut court, "courtmagician-03.html"),
        Some(page("courtmagician-03.html"))
    );
    assert_eq!(
        click(&mut court, "squadSkill"),
        Some(page("courtmagician-05.html"))
    );
    assert_eq!(
        click(&mut court, "giveTalisman"),
        Some(page("courtmagician-06.html"))
    );
    assert_eq!(click(&mut court, "courtmagician-02.html"), None);
}

#[test]
fn ten_epaulettes_buy_a_talisman() {
    let mut court = court();
    own_gludio(&mut court);
    for item_id in [EPAULETTE, BLUE_TALISMAN_OF_POWER] {
        court.world.data.item_data.insert_for_test(
            crate::data::item_data::template::ItemTemplate {
                item_id,
                name: format!("Item {item_id}"),
                kind: crate::data::item_data::kinds::ItemKind::Etc,
                is_stackable: true,
                ..crate::data::item_data::template::ItemTemplate::for_test()
            },
        );
    }
    talk(&mut court);
    inventory::add_inventory_item(&mut court.world, MEMBER, EPAULETTE, 15).unwrap();
    // A common talisman, the first of the list.
    court.world.force_rolls([50, 0]);
    assert_eq!(
        click(&mut court, "giveTalisman"),
        Some(page("courtmagician-04.html"))
    );
    assert_eq!(item_count(&court.world, MEMBER, EPAULETTE), 5);
    assert_eq!(item_count(&court.world, MEMBER, BLUE_TALISMAN_OF_POWER), 1);
}

#[test]
fn the_clan_gate_takes_a_member_to_the_leader() {
    let mut court = court();
    own_gludio(&mut court);
    talk(&mut court);
    assert_eq!(
        click(&mut court, "clanTeleport"),
        Some(page("courtmagician-02.html")),
        "leader offline"
    );
    bring_the_leader(&mut court, false);
    assert_eq!(
        click(&mut court, "clanTeleport"),
        Some(page("courtmagician-02.html")),
        "no clan gate"
    );
    bring_the_leader(&mut court, true);
    assert_eq!(click(&mut court, "clanTeleport"), None);
    let pos = *court
        .world
        .objects
        .get_component::<Position>(&MEMBER)
        .unwrap();
    let (x, y, _) = LEADER_POS;
    assert!(
        (pos.x - x).abs() <= 50 && (pos.y - y).abs() <= 50,
        "next to the leader: {pos:?}"
    );
}
