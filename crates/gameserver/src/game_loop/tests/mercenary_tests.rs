//! Castle owners post mercenaries with tickets, and the mercenaries fight in the
//! next siege.

use super::*;
use crate::game_loop::character::inventory;

use crate::data::mercenary_tickets::{MercenaryTicket, MercenaryTickets, StrifeOwner};
use crate::data::zone_data::{Zone, ZoneKind};
use crate::game_loop::siege::{handle_mercenary_confirm, use_mercenary_ticket};
use crate::model::Player;
use crate::model::clan::Clan;

const CASTLE: i32 = 3;
const LORD: i32 = 9601;
const CID: u32 = 1;
const CLAN: i32 = 77;
/// A stationary sword mercenary of Giran.
const TICKET: i32 = 6064;
const GUARD_NPC: i32 = 35030;
const TELEPORTER_TICKET: i32 = 3996;
const DAWN_TICKET: i32 = 6135;
const DUSK_TICKET: i32 = 6195;

fn siege_zone(castle_id: i32) -> Zone {
    Zone {
        id: 0,
        name: format!("test_siege_{castle_id}"),
        kind: ZoneKind::Siege,
        territory: Territory {
            form: crate::data::spawn_data::ZoneForm::Cuboid {
                x1: -2000,
                x2: 2000,
                y1: -2000,
                y2: 2000,
            },
            min_z: -2000,
            max_z: 2000,
        },
        castle_id,
        clan_hall_id: 0,
        town_id: 0,
        effect: None,
        damage: None,
        swamp: None,
        condition: None,
        mother_tree: None,
    }
}

/// The lord stands in the siege zone of the castle with some tickets.
fn merc_world(max_posted: i32) -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, ..) = test_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4600_0000..0x4600_0200;
    world.data.zone_data.insert(siege_zone(CASTLE));
    world.data.mercenary_tickets = MercenaryTickets::load_from(crate::data::DIST_GAME);
    world.data.mercenary_tickets.insert(MercenaryTicket {
        castle_id: CASTLE,
        item_id: TICKET,
        npc_id: GUARD_NPC,
        max_posted,
        spacing: 50,
        strife_owner: StrifeOwner::NoneOrDawn,
    });
    world.castles = vec![castle_row(CASTLE, "Giran")];
    // Ownership lives on the clan (`Clan.castle_id`), which is what the
    // handler's `owns` check reads.
    world.clans.insert(
        CLAN,
        Clan {
            id: CLAN,
            name: "Owners".into(),
            leader_id: LORD,
            level: 5,
            reputation_score: 0,
            castle_id: CASTLE,
            members: Vec::new(),
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
            blood_alliance_count: 0,
        },
    );

    let rx = ingame_player(&mut world, CID, LORD, 0, 0, 0);
    if let Some(p) = world.objects.get_component_mut::<Player>(&LORD) {
        p.clan_id = CLAN;
    }
    inventory::add_inventory_item(&mut world, LORD, TICKET, 5).unwrap();
    // Mercenaries are posted only during the seal validation.
    world.seven_signs.period = crate::model::seven_signs::Period::SealValidation;
    (world, rx)
}

fn ticket_oid(world: &World) -> i32 {
    item_oid(world, LORD, TICKET)
}

fn place(world: &mut World) {
    place_ticket(world, TICKET);
}

fn place_ticket(world: &mut World, item_id: i32) {
    let obj = item_oid(world, LORD, item_id);
    use_mercenary_ticket(world, CID, LORD, obj, item_id);
    handle_mercenary_confirm(world, LORD, true);
}

fn move_lord_to_x(world: &mut World, x: i32) {
    world
        .objects
        .get_component_mut::<Position>(&LORD)
        .unwrap()
        .x = x;
}

fn postings(world: &World) -> usize {
    world.mercenaries.get(&CASTLE).map_or(0, Vec::len)
}

fn give(world: &mut World, item_id: i32) {
    inventory::add_inventory_item(world, LORD, item_id, 1).unwrap();
}

/// **The posting loop.** Using a ticket asks for confirmation; answering yes
/// records the mercenary, drops the ticket that marks the spot, and spends one
/// from the bag.
#[test]
fn a_confirmed_ticket_posts_a_mercenary() {
    let (mut world, mut rx) = merc_world(5);
    drain(&mut rx);

    let obj = ticket_oid(&world);
    use_mercenary_ticket(&mut world, CID, LORD, obj, TICKET);

    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::CONFIRM_DLG),
        "the placement is confirmed first"
    );
    assert!(
        world.mercenaries.get(&CASTLE).is_none_or(|v| v.is_empty()),
        "and nothing is posted until it is answered"
    );

    handle_mercenary_confirm(&mut world, LORD, true);

    let posted = world.mercenaries.get(&CASTLE).expect("posted");
    assert_eq!(posted.len(), 1);
    assert_eq!(
        posted[0].spot.npc_id, GUARD_NPC,
        "the guard the ticket names"
    );
    assert_ne!(posted[0].ticket_oid, 0, "the ticket marks the spot");
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&LORD)
            .unwrap()
            .count_of(TICKET),
        4,
        "one ticket spent"
    );
}

/// Declining leaves everything as it was — Java destroys the item only on the
/// yes branch.
#[test]
fn a_declined_ticket_is_kept() {
    let (mut world, _rx) = merc_world(5);
    let obj = ticket_oid(&world);

    use_mercenary_ticket(&mut world, CID, LORD, obj, TICKET);
    handle_mercenary_confirm(&mut world, LORD, false);

    assert!(world.mercenaries.get(&CASTLE).is_none_or(|v| v.is_empty()));
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&LORD)
            .unwrap()
            .count_of(TICKET),
        5,
        "the ticket is still in the bag"
    );
}

/// A ticket keeps the next one 50 units away, that of a caster or teleporter 100.
#[test]
fn mercenaries_need_space_around_them() {
    let (mut world, mut rx) = merc_world(5);
    place(&mut world);
    move_lord_to_x(&mut world, 49);
    drain(&mut rx);
    place(&mut world);
    assert_eq!(postings(&world), 1);
    assert!(has_system_message(
        &drain(&mut rx),
        server_packets::sm_ids::POSITIONING_CANNOT_BE_DONE_HERE_BECAUSE_THE_DISTANCE_BETWEEN_MERCENARIES_IS_TOO_SHORT
    ));

    move_lord_to_x(&mut world, 50);
    give(&mut world, TELEPORTER_TICKET);
    place_ticket(&mut world, TELEPORTER_TICKET);
    assert_eq!(postings(&world), 2);

    move_lord_to_x(&mut world, 149);
    place(&mut world);
    assert_eq!(postings(&world), 2);
    move_lord_to_x(&mut world, 150);
    place(&mut world);
    assert_eq!(postings(&world), 3);
}

/// `isAtNpcLimit` — the `<guard>` row's `npcMaxAmount` caps how many of that
/// ticket a castle may field.
#[test]
fn the_guard_row_caps_how_many_can_be_posted() {
    let (mut world, _rx) = merc_world(1);
    place(&mut world);

    if let Some(p) = world.objects.get_component_mut::<Position>(&LORD) {
        p.x = 500;
    }
    place(&mut world);

    assert_eq!(
        world.mercenaries[&CASTLE].len(),
        1,
        "npcMaxAmount = 1 means one"
    );
}

/// Only the owning clan, and only with `CS_MERCENARIES`.
#[test]
fn an_outsider_cannot_post_mercenaries() {
    let (mut world, mut rx) = merc_world(5);
    // Not in the owning clan any more.
    if let Some(p) = world.objects.get_component_mut::<Player>(&LORD) {
        p.clan_id = 0;
    }
    drain(&mut rx);

    let obj = ticket_oid(&world);
    use_mercenary_ticket(&mut world, CID, LORD, obj, TICKET);

    assert!(
        drain(&mut rx)
            .iter()
            .all(|p| p[0] != server_packets::opcodes::CONFIRM_DLG),
        "no prompt for someone with no authority"
    );
    assert!(world.mercenaries.get(&CASTLE).is_none_or(|v| v.is_empty()));
}

#[test]
fn mercenaries_cannot_be_posted_once_the_siege_starts() {
    let (mut world, mut rx) = merc_world(5);
    let obj = ticket_oid(&world);
    use_mercenary_ticket(&mut world, CID, LORD, obj, TICKET);
    let mut siege = model::siege::Siege::new(CASTLE);
    siege.in_progress = true;
    world.sieges.insert(CASTLE, siege);
    drain(&mut rx);

    handle_mercenary_confirm(&mut world, LORD, true);
    assert_eq!(
        postings(&world),
        0,
        "asked before the siege, answered during it"
    );
    assert!(has_system_message(
        &drain(&mut rx),
        server_packets::sm_ids::YOU_CANNOT_POSITION_MERCENARIES_DURING_A_SIEGE
    ));

    place(&mut world);
    assert_eq!(postings(&world), 0);
}

fn add_guard_template(world: &mut World) {
    let mut t = crate::data::npc_data::default_template(GUARD_NPC);
    t.type_name = "Defender".into();
    t.level = 60;
    t.base_hp_max = 3000.0;
    world.data.npc_data.insert_for_test(t);
}

/// The tickets are used up when the siege starts. The next siege needs new ones.
#[test]
fn mercenaries_fight_in_one_siege_only() {
    let (mut world, _rx) = merc_world(5);
    add_guard_template(&mut world);
    world.sieges.insert(CASTLE, siege_with_an_attacker(CASTLE));
    place(&mut world);
    let ticket_oid = world.mercenaries[&CASTLE][0].ticket_oid;

    crate::game_loop::siege::start_siege(&mut world, CASTLE);
    assert_eq!(npc_count(&mut world, GUARD_NPC), 1);
    assert_eq!(postings(&world), 0);
    assert!(
        !world
            .objects
            .has_component::<model::components::commerce::GroundItem>(&ticket_oid),
        "the ticket is gone from the ground"
    );

    crate::game_loop::siege::end_siege(&mut world, CASTLE);
    assert_eq!(npc_count(&mut world, GUARD_NPC), 0);
    world.sieges.insert(CASTLE, siege_with_an_attacker(CASTLE));
    crate::game_loop::siege::start_siege(&mut world, CASTLE);
    assert_eq!(npc_count(&mut world, GUARD_NPC), 0);
}

/// Who picks a ticket up has the ticket again, so the mercenary must not come.
#[test]
fn picking_the_ticket_up_cancels_the_mercenary() {
    let (mut world, _rx) = merc_world(5);
    place(&mut world);
    let ticket_oid = world.mercenaries[&CASTLE][0].ticket_oid;

    crate::game_loop::items::ground_items::pickup_ground_item(&mut world, CID, LORD, ticket_oid);

    assert_eq!(postings(&world), 0);
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&LORD)
            .unwrap()
            .count_of(TICKET),
        5
    );
}

#[test]
fn tickets_lie_on_the_ground_again_after_a_restart() {
    let (mut world, _rx) = merc_world(5);
    let spot = model::siege::SiegeSpawn {
        npc_id: GUARD_NPC,
        x: 10,
        y: 20,
        z: 30,
        heading: 40,
    };

    crate::game_loop::siege::restore_mercenary_postings(&mut world, vec![(CASTLE, spot)]);

    let posted = world.mercenaries[&CASTLE][0];
    assert_eq!((posted.item_id, posted.spot), (TICKET, spot));
    let ground = world
        .objects
        .get_component::<model::components::commerce::GroundItem>(&posted.ticket_oid)
        .expect("the ticket is on the ground");
    assert_eq!(ground.item_id, TICKET);
}

/// **The payoff.** A posting is only a row and a ticket on the ground until the
/// siege starts; then the mercenary stands up beside the stationed garrison
/// (`SiegeGuardManager.spawnSiegeGuard`'s hired half).
#[test]
fn posted_mercenaries_spawn_when_the_siege_starts() {
    let (mut world, _rx) = merc_world(5);
    let mut t = crate::data::npc_data::default_template(GUARD_NPC);
    t.type_name = "Defender".into();
    t.name = "Mercenary".into();
    t.level = 60;
    t.base_hp_max = 3000.0;
    world.data.npc_data.insert_for_test(t);
    world.sieges.insert(CASTLE, siege_with_an_attacker(CASTLE));
    place(&mut world);
    let spot = *world.objects.get_component::<Position>(&LORD).unwrap();

    let before = npc_count(&mut world, GUARD_NPC);
    crate::game_loop::siege::start_siege(&mut world, CASTLE);

    assert_eq!(
        npc_count(&mut world, GUARD_NPC),
        before + 1,
        "the hired mercenary is on the field"
    );
    // `npc.spawnMe(x, y, z + 20)`.
    let mut placed = None;
    world
        .objects
        .for_each_mut::<(&model::npc::Npc, &Position)>(|(npc, pos)| {
            if npc.npc_id == GUARD_NPC {
                placed = Some(*pos);
            }
        });
    let placed = placed.expect("spawned");
    assert_eq!(
        (placed.x, placed.y),
        (spot.x, spot.y),
        "where it was posted"
    );
    assert_eq!(placed.z, spot.z + 20, "lifted 20 units, as Java does");
}

/// A change of ownership wipes the former lord's postings — the rows, the
/// tickets on the ground, and the map entry (`deleteTickets` +
/// `removeSiegeGuards`).
#[test]
fn a_change_of_ownership_clears_the_postings() {
    let (mut world, _rx) = merc_world(5);
    place(&mut world);
    let ticket_ground_oid = world.mercenaries[&CASTLE][0].ticket_oid;
    assert!(
        world
            .objects
            .has_component::<model::components::commerce::GroundItem>(&ticket_ground_oid),
        "the ticket is on the ground"
    );

    crate::game_loop::siege::clear_castle_mercenaries(&mut world, CASTLE);

    assert!(
        world.mercenaries.get(&CASTLE).is_none_or(|v| v.is_empty()),
        "postings gone"
    );
    assert!(
        !world
            .objects
            .has_component::<model::components::commerce::GroundItem>(&ticket_ground_oid),
        "and the ticket with them"
    );
}

fn asked_to_confirm(world: &mut World) -> bool {
    world
        .objects
        .get_component::<Player>(&LORD)
        .is_some_and(|p| p.pending_mercenary_ticket.is_some())
}

/// Outside the seal validation no mercenary can be posted.
#[test]
fn mercenaries_wait_for_the_seal_validation() {
    let (mut world, mut rx) = merc_world(2);
    world.seven_signs.period = crate::model::seven_signs::Period::Competition;
    let obj = ticket_oid(&world);
    use_mercenary_ticket(&mut world, CID, LORD, obj, TICKET);
    assert!(!asked_to_confirm(&mut world));
    assert!(has_system_message(
        &drain(&mut rx),
        crate::network::server_packets::sm_ids::A_MERCENARY_CAN_BE_ASSIGNED_TO_A_POSITION_FROM_THE_BEGINNING_OF_THE_SEAL_VALIDATION_PERIOD_UNTIL_THE_TIME_WHEN_A_SIEGE_STARTS
    ));
}

#[test]
fn the_seal_of_strife_chooses_the_mercenaries() {
    use crate::model::seven_signs::{Cabal, Seal};
    let (mut world, mut rx) = merc_world(2);
    for item_id in [TELEPORTER_TICKET, DAWN_TICKET, DUSK_TICKET] {
        give(&mut world, item_id);
    }
    let mut accepted = |strife_owner: Cabal| {
        world.seven_signs.seal_owners[Seal::Strife.index()] = strife_owner;
        [TICKET, TELEPORTER_TICKET, DAWN_TICKET, DUSK_TICKET].map(|item_id| {
            drain(&mut rx);
            let obj = item_oid(&world, LORD, item_id);
            use_mercenary_ticket(&mut world, CID, LORD, obj, item_id);
            let asked = asked_to_confirm(&mut world);
            handle_mercenary_confirm(&mut world, LORD, false);
            let refused = has_system_message(
                &drain(&mut rx),
                server_packets::sm_ids::THIS_MERCENARY_CANNOT_BE_ASSIGNED_TO_A_POSITION_BY_USING_THE_SEAL_OF_STRIFE,
            );
            assert_ne!(asked, refused);
            asked
        })
    };
    assert_eq!(accepted(Cabal::None), [true, true, false, false]);
    assert_eq!(accepted(Cabal::Dawn), [true, true, true, false]);
    assert_eq!(accepted(Cabal::Dusk), [false, true, false, true]);
}
