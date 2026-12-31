//! Command channels (MPCC): the ask/accept/oust flow, the propagation rules,
//! CC chat, and the MPCC matching rooms.

use super::*;
use crate::game_loop::character::inventory;
use crate::game_loop::items::ground_items;
use crate::game_loop::party;
use crate::game_loop::party::command_channel;
use crate::game_loop::social::chat;
use crate::network::server_packets::opcodes;
use crate::network::server_packets::sm_ids;

const STRATEGY_GUIDE: i32 = 8871;

fn name_body(name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_string(name);
    w.into_bytes()
}

fn i32_body(v: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(v);
    w.into_bytes()
}

/// Two two-man parties: A = 3001 (leader) + 3002, B = 3003 (leader) + 3004.
/// Returns the four receivers in that order.
fn two_parties(world: &mut World) -> Vec<UnboundedReceiver<bytes::Bytes>> {
    // Item object ids for the Strategy Guide `add_inventory_item` (the bare
    // `test_world` pool is empty).
    world.id_pool = 0x2000_0000..0x2000_1000;
    let mut rxs = Vec::new();
    for (cid, oid) in [(1u32, 3001), (2, 3002), (3, 3003), (4, 3004)] {
        rxs.push(ingame_player(world, cid, oid, 0, 0, 0));
    }
    make_party(world, &[3001, 3002], LootRule::FindersKeepers);
    make_party(world, &[3003, 3004], LootRule::FindersKeepers);
    for rx in &mut rxs {
        drain(rx);
    }
    rxs
}

fn learn_clan_imperium(world: &mut World, player: i32) {
    const CLAN_IMPERIUM: i32 = 391;
    world
        .objects
        .get_component_mut::<SkillBook>(&player)
        .unwrap()
        .0
        .insert(CLAN_IMPERIUM, 1);
}

/// The player 3001 invites the party of the named player.
fn invite_to_channel(world: &mut World, name: &str) {
    let invitation = ex_packet(cp::ex_opcodes::REQUEST_EX_ASK_JOIN_MPCC, &name_body(name));
    on_packet(world, 1, invitation);
}

fn answer_invitation(world: &mut World, response: i32) {
    let answer = ex_packet(
        cp::ex_opcodes::REQUEST_EX_ACCEPT_JOIN_MPCC,
        &i32_body(response),
    );
    on_packet(world, 3, answer);
}

fn channel_messages(rx: &mut UnboundedReceiver<bytes::Bytes>) -> Vec<i16> {
    ids_after_opcode(&drain(rx), opcodes::SYSTEM_MESSAGE)
}

/// Invite B (via its member P3004 — the dialog must land on leader P3003) and
/// accept, forming a channel led by 3001.
fn form_channel(world: &mut World) {
    learn_clan_imperium(world, 3001);
    invite_to_channel(world, "P3004");
    on_packet(
        world,
        3,
        ex_packet(cp::ex_opcodes::REQUEST_EX_ACCEPT_JOIN_MPCC, &i32_body(1)),
    );
}

#[test]
fn ask_accept_forms_a_channel_with_the_right_packets() {
    let (mut world, ..) = test_world();
    let mut rxs = two_parties(&mut world);

    // Without the skill Clan Imperium no invitation is sent.
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_EX_ASK_JOIN_MPCC,
            &name_body("P3003"),
        ),
    );
    assert!(
        ids_after_opcode(&drain(&mut rxs[0]), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::YOU_DO_NOT_HAVE_AUTHORITY_TO_INVITE_SOMEONE_TO_THE_COMMAND_CHANNEL)
    );
    assert!(drain(&mut rxs[2]).is_empty());

    // A non-leader inviter: SM 1593.
    on_packet(
        &mut world,
        2,
        ex_packet(
            cp::ex_opcodes::REQUEST_EX_ASK_JOIN_MPCC,
            &name_body("P3003"),
        ),
    );
    assert!(
        ids_after_opcode(&drain(&mut rxs[1]), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::YOU_DO_NOT_HAVE_AUTHORITY_TO_INVITE_SOMEONE_TO_THE_COMMAND_CHANNEL)
    );

    // With the skill, inviting through *member* P3004: the dialog goes to B's leader P3003.
    learn_clan_imperium(&mut world, 3001);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_EX_ASK_JOIN_MPCC,
            &name_body("P3004"),
        ),
    );
    let leader_pkts = drain(&mut rxs[2]);
    assert!(
        leader_pkts
            .iter()
            .any(|p| is_ex(p, opcodes::EX_ASK_JOIN_MPCC)),
        "ExAskJoinMPCC lands on the target party's leader"
    );
    assert!(
        drain(&mut rxs[3]).is_empty(),
        "the clicked member gets nothing"
    );

    // Accept: the channel forms around A, B joins.
    on_packet(
        &mut world,
        3,
        ex_packet(cp::ex_opcodes::REQUEST_EX_ACCEPT_JOIN_MPCC, &i32_body(1)),
    );
    assert_eq!(world.command_channels.len(), 1);
    let cc = world.command_channels.values().next().unwrap();
    assert_eq!(cc.leader, 3001);
    assert_eq!(cc.parties.len(), 2);

    let a_pkts = drain(&mut rxs[0]);
    assert!(
        ids_after_opcode(&a_pkts, opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::THE_COMMAND_CHANNEL_HAS_BEEN_FORMED)
    );
    assert!(a_pkts.iter().any(|p| is_ex(p, opcodes::EX_OPEN_MPCC)));
    // B's side: joined SM + open window.
    let b_pkts = drain(&mut rxs[2]);
    assert!(
        ids_after_opcode(&b_pkts, opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::YOU_HAVE_JOINED_THE_COMMAND_CHANNEL)
    );
    assert!(b_pkts.iter().any(|p| is_ex(p, opcodes::EX_OPEN_MPCC)));

    // Re-inviting an already-channelled party: SM 1594.
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_EX_ASK_JOIN_MPCC,
            &name_body("P3003"),
        ),
    );
    assert!(
        ids_after_opcode(&drain(&mut rxs[0]), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::S1_S_PARTY_IS_ALREADY_A_MEMBER_OF_THE_COMMAND_CHANNEL)
    );
}

#[test]
fn a_strategy_guide_is_used_up_when_the_channel_is_formed() {
    let (mut world, ..) = test_world();
    let mut rxs = two_parties(&mut world);
    inventory::add_inventory_item(&mut world, 3001, STRATEGY_GUIDE, 1);
    let guide_count = |world: &World| {
        let inventory = world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&3001);
        inventory.unwrap().count_of(STRATEGY_GUIDE)
    };

    invite_to_channel(&mut world, "P3003");
    answer_invitation(&mut world, 1);
    assert!(
        world.command_channels.is_empty(),
        "owning the guide is not enough"
    );

    crate::game_loop::combat::target::set_target(&mut world, 1, 3001, Some(3004));
    command_channel::use_strategy_guide(&mut world, 3001);
    drain(&mut rxs[0]);
    answer_invitation(&mut world, 0);
    assert!(
        channel_messages(&mut rxs[0]).contains(&sm_ids::S1_HAS_DECLINED_THE_CHANNEL_INVITATION)
    );
    assert_eq!(guide_count(&world), 1);

    command_channel::use_strategy_guide(&mut world, 3001);
    answer_invitation(&mut world, 1);
    assert_eq!(world.command_channels.len(), 1);
    assert_eq!(guide_count(&world), 0);
}

#[test]
fn an_unanswered_channel_invitation_is_reported() {
    let (mut world, ..) = test_world();
    let mut rxs = two_parties(&mut world);
    learn_clan_imperium(&mut world, 3001);
    invite_to_channel(&mut world, "P3003");
    invite_to_channel(&mut world, "P3003");
    assert!(channel_messages(&mut rxs[0]).contains(&sm_ids::WAITING_FOR_ANOTHER_REPLY));
    advance_ticks(&mut world, party::REQUEST_TIMEOUT_TICKS + 1);
    assert!(
        channel_messages(&mut rxs[0])
            .contains(&sm_ids::SINCE_S1_DID_NOT_RESPOND_YOUR_CHANNEL_INVITATION_HAS_FAILED)
    );
    answer_invitation(&mut world, 1);
    assert!(
        channel_messages(&mut rxs[2])
            .contains(&sm_ids::NO_USER_HAS_BEEN_INVITED_TO_THE_COMMAND_CHANNEL)
    );
    assert!(world.command_channels.is_empty());
}

#[test]
fn ousting_the_second_party_disbands_the_channel() {
    let (mut world, ..) = test_world();
    let mut rxs = two_parties(&mut world);
    form_channel(&mut world);
    for rx in &mut rxs {
        drain(rx);
    }

    // Only the leader of the channel can dismiss a party.
    on_packet(
        &mut world,
        3,
        ex_packet(
            cp::ex_opcodes::REQUEST_EX_OUST_FROM_MPCC,
            &name_body("P3001"),
        ),
    );
    assert!(
        ids_after_opcode(&drain(&mut rxs[2]), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::ONLY_THE_CREATOR_OF_A_CHANNEL_CAN_USE_THE_CHANNEL_DISMISS_COMMAND)
    );
    assert_eq!(world.command_channels.len(), 1);

    // The CC leader ousts B (named by its member): both parties' windows
    // close and the channel dies (fewer than two parties remain).
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_EX_OUST_FROM_MPCC,
            &name_body("P3004"),
        ),
    );
    assert!(world.command_channels.is_empty());
    let b_pkts = drain(&mut rxs[3]);
    assert!(b_pkts.iter().any(|p| is_ex(p, opcodes::EX_CLOSE_MPCC)));
    assert!(
        ids_after_opcode(&b_pkts, opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::YOU_WERE_DISMISSED_FROM_THE_COMMAND_CHANNEL)
    );
    let a_pkts = drain(&mut rxs[0]);
    assert!(
        ids_after_opcode(&a_pkts, opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::THE_COMMAND_CHANNEL_HAS_BEEN_DISBANDED)
    );
    assert!(a_pkts.iter().any(|p| is_ex(p, opcodes::EX_CLOSE_MPCC)));
}

#[test]
fn party_collapse_of_the_leading_party_kills_the_channel() {
    let (mut world, ..) = test_world();
    let mut rxs = two_parties(&mut world);
    form_channel(&mut world);
    for rx in &mut rxs {
        drain(rx);
    }

    // 3002 leaves party A → A collapses (2 members) → the CC leader's party
    // is gone → the whole channel disbands.
    party::remove_party_member(&mut world, 1, 3002, party::LeaveType::Left);
    assert!(world.command_channels.is_empty());
    assert!(
        drain(&mut rxs[2])
            .iter()
            .any(|p| is_ex(p, opcodes::EX_CLOSE_MPCC))
    );
}

#[test]
fn roster_query_answers_with_the_party_members() {
    let (mut world, ..) = test_world();
    let mut rxs = two_parties(&mut world);
    form_channel(&mut world);
    for rx in &mut rxs {
        drain(rx);
    }

    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_EX_MPCC_SHOW_PARTY_MEMBERS_INFO,
            &i32_body(3003),
        ),
    );
    let pkts = drain(&mut rxs[0]);
    let info = pkts
        .iter()
        .find(|p| is_ex(p, opcodes::EX_MPCC_SHOW_PARTY_MEMBER_INFO))
        .expect("roster answer");
    let mut r = commons::network::PacketReader::new(&info[3..]);
    assert_eq!(r.read_i32().unwrap(), 2, "two members in party B");
    assert_eq!(r.read_string().unwrap(), "P3003", "leader first");
}

#[test]
fn cc_chat_channels_gate_on_leadership() {
    let (mut world, ..) = test_world();
    let mut rxs = two_parties(&mut world);
    form_channel(&mut world);
    for rx in &mut rxs {
        drain(rx);
    }
    let commander = crate::enums::ChatType::PartyroomCommander.client_id();
    let all = crate::enums::ChatType::PartyroomAll.client_id();

    // The command channel chat needs at least five parties.
    chat::handle_say2(&mut world, 1, &say2_body("early", commander, None));
    let early = drain(&mut rxs[0]);
    assert!(!early.iter().any(|p| p[0] == opcodes::CREATURE_SAY));
    assert!(ids_after_opcode(&early, opcodes::SYSTEM_MESSAGE).contains(
        &sm_ids::THE_COMMAND_CHANNEL_IS_ACTIVATED_ONLY_WHEN_THERE_ARE_AT_LEAST_5_PARTIES_PARTICIPATING
    ));
    // Pad the channel to five parties (three one-man filler parties).
    let mut _fillers = Vec::new();
    for (cid, oid) in [(11u32, 3011), (12, 3012), (13, 3013)] {
        _fillers.push(ingame_player(&mut world, cid, oid, 0, 0, 0));
        let pid = make_party(&mut world, &[oid], LootRule::FindersKeepers);
        world
            .command_channels
            .values_mut()
            .next()
            .unwrap()
            .parties
            .push(pid);
    }

    // Channel 15: only the CC leader; every member of every party hears it.
    chat::handle_say2(&mut world, 1, &say2_body("go", commander, None));
    for rx in &mut rxs {
        assert!(
            drain(rx).iter().any(|p| p[0] == opcodes::CREATURE_SAY),
            "every CC member hears the commander line"
        );
    }
    chat::handle_say2(&mut world, 3, &say2_body("no", commander, None));
    assert!(
        drain(&mut rxs[0]).is_empty(),
        "a party leader who isn't the CC leader can't use channel 15"
    );

    // Channel 16: any party leader, but not a plain member.
    chat::handle_say2(&mut world, 3, &say2_body("ok", all, None));
    assert!(
        drain(&mut rxs[1])
            .iter()
            .any(|p| p[0] == opcodes::CREATURE_SAY)
    );
    for rx in &mut rxs {
        drain(rx);
    }
    chat::handle_say2(&mut world, 4, &say2_body("no", all, None));
    assert!(drain(&mut rxs[0]).is_empty(), "member may not speak on 16");
}

/// Register `npc_id` with one guaranteed drop of `drop_item` and spawn it.
fn spawn_dropper(world: &mut World, npc_oid: i32, npc_id: i32, type_name: &str, drop_item: i32) {
    let mut t = crate::data::npc_data::default_template(npc_id);
    t.type_name = type_name.into();
    t.level = 20;
    t.base_hp_max = 100.0;
    t.base_mp_max = 50.0;
    t.drop_groups.push(crate::data::npc_data::DropGroup {
        chance: 100.0,
        items: vec![crate::data::npc_data::DropHolder {
            item_id: drop_item,
            min: 1,
            max: 1,
            chance: 100.0,
        }],
    });
    world.data.npc_data.insert_for_test(t);
    world
        .data
        .item_data
        .insert_for_test(crate::data::item_data::template::ItemTemplate {
            item_id: drop_item,
            name: "Raid Loot".into(),
            kind: crate::data::item_data::kinds::ItemKind::Etc,
            is_stackable: false,
            is_sellable: true,
            price: 10,
            ..Default::default()
        });
    add_test_npc(world, npc_oid, npc_id, type_name, 20, 0, 0, 0);
}

fn the_ground_item(world: &World) -> i32 {
    let ids: Vec<i32> = world
        .ground_item_regions
        .values()
        .flat_map(|v| v.iter().copied())
        .collect();
    assert_eq!(ids.len(), 1, "exactly one ground drop expected");
    ids[0]
}

/// A command channel of at least `RaidLootRightsCCSize` players that hits a raid boss first
/// owns its loot. Only the party of the channel's leader may pick it up. The loot falls to
/// the ground because `AutoLootRaids` is off.
#[test]
fn raid_loot_rights_protect_the_drop_for_the_channel() {
    let (mut world, ..) = test_world();
    world.cfg.character.auto_loot = true;
    world.cfg.character.auto_loot_raids = false;
    world.cfg.character.raid_loot_rights_cc_size = 4;
    let mut rxs = two_parties(&mut world);
    form_channel(&mut world);
    let mut outsider_rx = ingame_player(&mut world, 5, 3005, 0, 0, 0);
    spawn_dropper(&mut world, 9100, 39100, "RaidBoss", 9550);
    for rx in &mut rxs {
        drain(rx);
    }
    drain(&mut outsider_rx);

    // First CC hit: the claim + the announcement to every channel member.
    combat::npc_receive_damage(&mut world, 9100, 3004, 10.0, false);
    assert_eq!(
        command_channel::loot_rights_cc(&world, 9100),
        command_channel::party_id_of(&world, 3001)
            .and_then(|pid| command_channel::cc_id_of_party(&world, pid)),
        "the channel holds the claim"
    );
    for rx in &mut rxs {
        let messages = ids_after_opcode(&drain(rx), opcodes::SYSTEM_MESSAGE);
        assert!(messages.contains(&sm_ids::S1_S_COMMAND_CHANNEL_HAS_LOOTING_RIGHTS));
    }

    // Kill: the drop lands on the ground (AutoLootRaids=False beats
    // AutoLoot=True) owned by the CC leader.
    combat::npc_receive_damage(&mut world, 9100, 3004, 1_000_000.0, false);
    let ground = the_ground_item(&world);
    let g = world
        .objects
        .get_component::<model::components::commerce::GroundItem>(&ground)
        .unwrap()
        .clone();
    assert_eq!(g.owner_id, 3001, "owned by the CC leader");
    assert!(g.owner_until_tick > world.tick);
    for rx in &mut rxs {
        drain(rx);
    }

    // An outsider may not take it: ActionFailed + SM 56, item stays.
    ground_items::pickup_ground_item(&mut world, 5, 3005, ground);
    let pkts = drain(&mut outsider_rx);
    assert!(pkts.iter().any(|p| p[0] == opcodes::ACTION_FAIL));
    assert!(
        ids_after_opcode(&pkts, opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::YOU_HAVE_FAILED_TO_PICK_UP_S1)
    );
    assert!(
        world
            .objects
            .get_component::<model::components::commerce::GroundItem>(&ground)
            .is_some()
    );

    // Nor may the other party of the channel, although it killed the boss.
    ground_items::pickup_ground_item(&mut world, 4, 3004, ground);
    assert_eq!(count_of_item(&world, 3004, 9550), 0);

    ground_items::pickup_ground_item(&mut world, 2, 3002, ground);
    assert!(
        world
            .objects
            .get_component::<model::components::commerce::GroundItem>(&ground)
            .is_none()
    );
    assert_eq!(count_of_item(&world, 3002, 9550), 1);
}

#[test]
fn queen_ant_gives_her_loot_only_to_a_channel_of_36() {
    use crate::scripts::queen_ant::QUEEN_ANT;
    let (mut world, ..) = test_world();
    world.cfg.character.raid_loot_rights_cc_size = 4;
    let _rxs = two_parties(&mut world);
    form_channel(&mut world);
    spawn_dropper(&mut world, 9100, QUEEN_ANT, "GrandBoss", 9550);
    combat::npc_receive_damage(&mut world, 9100, 3004, 10.0, false);
    assert_eq!(command_channel::loot_rights_cc(&world, 9100), None);
}

/// Without a command channel, the drop of a raid boss belongs to the player who
/// dealt the most damage and to their party, for `RaidDropProtectionTime`.
#[test]
fn a_raid_drop_without_a_channel_is_kept_for_the_top_attacker() {
    let (mut world, ..) = test_world();
    world.cfg.character.auto_loot = true;
    world.cfg.character.auto_loot_raids = false;
    world.cfg.npc.raid_drop_protection_seconds = 300;
    let _party_rxs = two_parties(&mut world);
    let mut last_attacker_rx = ingame_player(&mut world, 5, 3005, 0, 0, 0);
    spawn_dropper(&mut world, 9100, 39100, "RaidBoss", 9550);

    combat::npc_receive_damage(&mut world, 9100, 3001, 60.0, false);
    combat::npc_receive_damage(&mut world, 9100, 3005, 40.0, false);
    let ground = the_ground_item(&world);
    drain(&mut last_attacker_rx);

    ground_items::pickup_ground_item(&mut world, 5, 3005, ground);
    assert!(
        ids_after_opcode(&drain(&mut last_attacker_rx), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::YOU_HAVE_FAILED_TO_PICK_UP_S1)
    );
    advance_ticks(&mut world, 2_990);
    ground_items::pickup_ground_item(&mut world, 5, 3005, ground);
    assert_eq!(count_of_item(&world, 3005, 9550), 0, "still reserved");
    advance_ticks(&mut world, 20);
    ground_items::pickup_ground_item(&mut world, 5, 3005, ground);
    assert_eq!(count_of_item(&world, 3005, 9550), 1);
}

#[test]
fn the_party_of_the_top_attacker_may_take_the_raid_drop() {
    let (mut world, ..) = test_world();
    world.cfg.character.auto_loot_raids = false;
    let _party_rxs = two_parties(&mut world);
    let _stranger_rx = ingame_player(&mut world, 5, 3005, 0, 0, 0);
    spawn_dropper(&mut world, 9100, 39100, "RaidBoss", 9550);

    combat::npc_receive_damage(&mut world, 9100, 3001, 1_000_000.0, false);
    let ground = the_ground_item(&world);
    ground_items::pickup_ground_item(&mut world, 5, 3005, ground);
    assert_eq!(count_of_item(&world, 3005, 9550), 0);
    ground_items::pickup_ground_item(&mut world, 2, 3002, ground);
    assert_eq!(count_of_item(&world, 3002, 9550), 1);
}

/// An ordinary kill with `AutoLoot` off drops killer-owned loot: strangers are
/// refused for 15 s, party members and the owner pass, and the protection
/// lapses afterwards.
#[test]
fn ordinary_drop_is_killer_protected_for_15s() {
    let (mut world, ..) = test_world();
    world.cfg.character.auto_loot = false;
    world.id_pool = 0x2100_0000..0x2100_1000;
    let mut killer_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut stranger_rx = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    spawn_dropper(&mut world, 9101, 39101, "Monster", 9551);
    drain(&mut killer_rx);
    drain(&mut stranger_rx);

    combat::npc_receive_damage(&mut world, 9101, 3001, 1_000_000.0, false);
    let ground = the_ground_item(&world);
    let g = world
        .objects
        .get_component::<model::components::commerce::GroundItem>(&ground)
        .unwrap()
        .clone();
    assert_eq!(g.owner_id, 3001, "killer-owned");
    assert_eq!(g.owner_until_tick, world.tick + 150, "15 s protection");

    // The stranger is refused while protected…
    ground_items::pickup_ground_item(&mut world, 2, 3002, ground);
    assert!(
        ids_after_opcode(&drain(&mut stranger_rx), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::YOU_HAVE_FAILED_TO_PICK_UP_S1)
    );
    // …and succeeds once the 15 s lapse.
    advance_ticks(&mut world, 151);
    ground_items::pickup_ground_item(&mut world, 2, 3002, ground);
    assert_eq!(count_of_item(&world, 3002, 9551), 1);
}

/// `AltCommandChannelFriends` protects the other parties from area skills only. A criminal
/// in the channel can still be attacked directly.
#[test]
fn area_skills_spare_the_command_channel_but_direct_attacks_do_not() {
    use crate::game_loop::combat::pvp::is_player_auto_attackable;
    use crate::game_loop::skills::affect::passes_affect_object;

    let (mut world, ..) = test_world();
    let _rxs = two_parties(&mut world);
    world
        .objects
        .get_component_mut::<Player>(&3003)
        .unwrap()
        .karma = 100;
    let area_skill_hits =
        |world: &World| passes_affect_object(world, 3001, 3003, AffectObject::NotFriend);
    assert!(area_skill_hits(&world));

    form_channel(&mut world);
    assert!(!area_skill_hits(&world));
    assert!(is_player_auto_attackable(&world, 3001, 3003));
    world.cfg.character.alt_command_channel_friends = false;
    assert!(area_skill_hits(&world));
}
