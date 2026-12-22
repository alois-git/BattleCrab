//! CT_0 `ai/areas/PrimevalIsle/Vervato`.

use super::*;

use model::components::space::Position;
use model::components::stats::Vitals;

const VERVATO: i32 = 32104;
const PAYER: i32 = 3001;
const NEAR_CORPSE: i32 = 3002;
const FAR_CORPSE: i32 = 3003;
const ADENA: i32 = 57;
const HUT: (i32, i32, i32) = (10500, -24000, -3640);
const GIRAN: (i32, i32, i32) = (83000, 148000, -3400);
const CORPSE_LOCATION: (i32, i32, i32) = (11320, -23504, -3640);

struct Island {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    payer_rx: UnboundedReceiver<bytes::Bytes>,
    _rxs: Vec<UnboundedReceiver<bytes::Bytes>>,
}

fn island() -> Island {
    let (mut world, _db, _link) = quest_test_world();
    world.data.map_region = crate::data::MapRegionData::load_from(crate::data::DIST_GAME);
    let mut template = crate::data::npc_data::default_template(VERVATO);
    template.type_name = "Folk".into();
    world.data.npc_data.insert_for_test(template);
    let (x, y, z) = HUT;
    add_test_npc(&mut world, NPC_OID, VERVATO, "Folk", 70, x, y, z);
    let payer_rx = ingame_player(&mut world, 1, PAYER, x + 50, y, z);
    let near_rx = ingame_player(&mut world, 2, NEAR_CORPSE, x + 300, y, z);
    let (gx, gy, gz) = GIRAN;
    let far_rx = ingame_player(&mut world, 3, FAR_CORPSE, gx, gy, gz);
    Island {
        world,
        _db,
        _link,
        payer_rx,
        _rxs: vec![near_rx, far_rx],
    }
}

fn page(file: &str) -> String {
    crate::data::htm_cache::read_htm(format!(
        "{}data/scripts/ai/areas/PrimevalIsle/Vervato/{file}",
        crate::data::DIST_GAME
    ))
    .unwrap_or_else(|| panic!("missing {file}"))
    .replace("%objectId%", &NPC_OID.to_string())
}

fn summon(island: &mut Island) -> Option<String> {
    drain(&mut island.payer_rx);
    handle_action(&mut island.world, 1, &action_body(NPC_OID, 0));
    handle_action(&mut island.world, 1, &action_body(NPC_OID, 0));
    drain(&mut island.payer_rx);
    handle_request_bypass_to_server(&mut island.world, 1, &bypass_body("Script Vervato SUMMON"));
    served_html(&mut island.payer_rx)
}

fn die(world: &mut World, oid: i32) {
    world
        .objects
        .get_component_mut::<Vitals>(&oid)
        .unwrap()
        .dead = true;
}

fn position(world: &World, oid: i32) -> (i32, i32, i32) {
    let pos = world.objects.get_component::<Position>(&oid).unwrap();
    (pos.x, pos.y, pos.z)
}

fn script_value(world: &World) -> i32 {
    world
        .objects
        .get_component::<model::npc::Npc>(&NPC_OID)
        .unwrap()
        .script_value
}

#[test]
fn vervato_needs_a_dead_party_member_in_his_region() {
    let mut island = island();
    assert_eq!(summon(&mut island), Some(page("32104-02.html")), "no party");
    make_party(
        &mut island.world,
        &[PAYER, NEAR_CORPSE, FAR_CORPSE],
        LootRule::Random,
    );
    assert_eq!(
        summon(&mut island),
        Some(page("32104-02.html")),
        "nobody is dead"
    );
    die(&mut island.world, FAR_CORPSE);
    assert_eq!(
        summon(&mut island),
        Some(page("32104-02.html")),
        "the dead one is in Giran"
    );
    die(&mut island.world, NEAR_CORPSE);
    assert_eq!(summon(&mut island), Some(page("32104-03.html")), "no adena");
}

#[test]
fn vervato_brings_the_bodies_one_summoning_at_a_time() {
    let mut island = island();
    make_party(
        &mut island.world,
        &[PAYER, NEAR_CORPSE, FAR_CORPSE],
        LootRule::Random,
    );
    die(&mut island.world, NEAR_CORPSE);
    die(&mut island.world, FAR_CORPSE);
    give_item(&mut island.world, PAYER, 900_001, ADENA, 450_000);

    assert_eq!(summon(&mut island), None);
    assert_eq!(count_of_item(&island.world, PAYER, ADENA), 250_000);
    assert_eq!(script_value(&island.world), PAYER);
    assert_eq!(summon(&mut island), Some(page("32104-05.html")), "busy");

    advance_ticks(&mut island.world, 1);
    let (x, y, z) = CORPSE_LOCATION;
    // A teleport lands 5 above the point (`teleToLocation`).
    assert_eq!(position(&island.world, NEAR_CORPSE), (x, y, z + 5));
    assert_eq!(position(&island.world, FAR_CORPSE), GIRAN);

    drain(&mut island.payer_rx);
    advance_ticks(&mut island.world, 30);
    assert_eq!(
        served_html(&mut island.payer_rx),
        Some(page("32104-04.html"))
    );
    assert_eq!(script_value(&island.world), 0);
}
