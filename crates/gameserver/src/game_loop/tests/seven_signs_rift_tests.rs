//! The Dimensional Rift: entering from a rift post, the room monsters, the
//! jumps, giving up, and what sends a party back to the waiting room.

use super::*;
use crate::game_loop::seven_signs::rift;
use crate::model::components::space::Position;
use crate::model::rift::{DIMENSIONAL_FRAGMENT, RiftTimer};
use models::entity::dimensional_rift;

const LEADER: i32 = 100;
const MEMBERS: [i32; 3] = [100, 101, 102];
const RIFT_POST_RECRUIT: i32 = 31488;
const POST: i32 = 700;
const RECRUITS: u8 = 1;
const RECRUIT_COST: i64 = 18;
const WAITING_ROOM: (i32, i32, i32) = (-114790, -180576, -6752);
const RIFT_QUEST: &str = "Q00635_IntoTheDimensionalRift";

/// The rooms that every new database starts with.
fn seeded_rooms() -> Vec<dimensional_rift::Model> {
    let starting_rows = include_str!("../../../../migration/src/base/data.sql");
    starting_rows
        .split("INSERT INTO \"dimensional_rift\"")
        .nth(1)
        .and_then(|rest| rest.split(';').next())
        .expect("the dimensional_rift rows")
        .lines()
        .filter_map(|line| line.strip_prefix("    ("))
        .map(|row| {
            let v: Vec<i32> = row
                .trim_end_matches([')', ','])
                .split(", ")
                .map(|n| n.parse().unwrap())
                .collect();
            dimensional_rift::Model {
                r#type: v[0],
                room_id: v[1],
                x_min: v[2],
                x_max: v[3],
                y_min: v[4],
                y_max: v[5],
                z_min: v[6],
                z_max: v[7],
                x_t: v[8],
                y_t: v[9],
                z_t: v[10],
                boss: v[11],
            }
        })
        .collect()
}

struct Rift {
    world: World,
    rxs: Vec<UnboundedReceiver<bytes::Bytes>>,
    next_item_oid: i32,
    _db: db::CmdRx,
}

impl Rift {
    /// Three players in one party led by [`LEADER`], in the waiting room
    /// beside the Recruits' rift post, each with enough fragments.
    fn new() -> Self {
        let (mut world, db, _link) = quest_test_world();
        world.data.item_data = dist::items_owned();
        world.data.npc_data = dist::npcs_owned();
        world.data.dimensional_rift =
            crate::data::DimensionalRiftData::load_from(crate::data::DIST_GAME);
        world.cfg.general.rift.min_party_size = 2;
        rift::apply_loaded(&mut world, seeded_rooms());
        let mut rxs = Vec::new();
        for (index, &member) in MEMBERS.iter().enumerate() {
            let (x, y, z) = WAITING_ROOM;
            rxs.push(ingame_player(
                &mut world,
                index as u32 + 1,
                member,
                x + 20 * index as i32,
                y,
                z,
            ));
        }
        let (x, y, z) = WAITING_ROOM;
        add_test_npc(
            &mut world,
            POST,
            RIFT_POST_RECRUIT,
            "Folk",
            70,
            x + 50,
            y,
            z,
        );
        let mut rift = Rift {
            world,
            rxs,
            next_item_oid: 9000,
            _db: db,
        };
        rift.form_party(&MEMBERS);
        for member in MEMBERS {
            rift.give(member, DIMENSIONAL_FRAGMENT, 20);
        }
        rift
    }

    fn form_party(&mut self, members: &[i32]) {
        use crate::model::components::social::PartyRef;
        use crate::model::party::{LootRule, Party};
        let party_id = self.world.next_party_id;
        self.world.next_party_id += 1;
        let mut party = Party::new(members[0], LootRule::FindersKeepers, 0);
        party.members.extend_from_slice(&members[1..]);
        self.world.parties.insert(party_id, party);
        for &member in members {
            self.world
                .objects
                .add_components(&member, PartyRef(party_id));
        }
    }

    fn party_id(&self) -> u32 {
        crate::game_loop::party::command_channel::party_id_of(&self.world, LEADER).unwrap()
    }

    fn give(&mut self, player: i32, item_id: i32, count: i64) {
        self.next_item_oid += 1;
        give_item(&mut self.world, player, self.next_item_oid, item_id, count);
    }

    fn client(player: i32) -> u32 {
        MEMBERS.iter().position(|&m| m == player).unwrap() as u32 + 1
    }

    fn rx(&mut self, player: i32) -> &mut UnboundedReceiver<bytes::Bytes> {
        let index = MEMBERS.iter().position(|&m| m == player).unwrap();
        &mut self.rxs[index]
    }

    /// A link of the rift post, through the bypass router.
    fn post_link(&mut self, player: i32, command: &str) -> Vec<Vec<u8>> {
        drain(self.rx(player));
        bypass_from_open_page(
            &mut self.world,
            Self::client(player),
            &format!("npc_{POST}_{command}"),
        );
        drain(self.rx(player))
    }

    fn post_page(&mut self, player: i32, command: &str) -> Option<String> {
        self.post_link(player, command)
            .iter()
            .find_map(|p| decode_npc_html(p))
    }

    /// A link of an NPC in the room the party is in (a Guardian of the
    /// Border): the handler is called directly, past the distance check.
    fn guardian_link(&mut self, player: i32, command: &str) -> Option<String> {
        drain(self.rx(player));
        rift::npc_bypass(&mut self.world, Self::client(player), player, POST, command);
        drain(self.rx(player))
            .iter()
            .find_map(|p| decode_npc_html(p))
    }

    fn enter(&mut self) {
        self.post_link(LEADER, "EnterRift 1");
        assert!(self.run().is_some(), "the party entered");
    }

    fn run(&self) -> Option<&crate::model::rift::RiftRun> {
        self.world.rift.runs.get(&self.party_id())
    }

    fn room(&self) -> u8 {
        self.run().unwrap().room.unwrap()
    }

    fn position(&self, player: i32) -> (i32, i32) {
        let p = self
            .world
            .objects
            .get_component::<Position>(&player)
            .unwrap();
        (p.x, p.y)
    }

    fn timer(&mut self, timer: RiftTimer) {
        let run = self.run().unwrap();
        let generation = match timer {
            RiftTimer::Spawn { .. } => run.spawn_generation,
            RiftTimer::Jump | RiftTimer::Earthquake => run.jump_generation,
        };
        let party_id = self.party_id();
        rift::handle_timer(&mut self.world, party_id, timer, generation);
    }

    fn spawn_monsters(&mut self) {
        let room = self.room();
        self.timer(RiftTimer::Spawn { room });
    }

    fn living_monsters(&self, room: u8) -> usize {
        self.world
            .rift
            .room(RECRUITS, room)
            .unwrap()
            .spawns
            .iter()
            .filter_map(|s| s.oid)
            .filter(|oid| self.world.objects.contains_id(oid))
            .count()
    }

    fn in_waiting_room(&self, player: i32) -> bool {
        let (x, y) = self.position(player);
        (-115440..-114160).contains(&x) && (-182160..-178048).contains(&y)
    }
}

fn page(file: &str) -> String {
    std::fs::read_to_string(format!(
        "{}data/html/seven_signs/rift/{file}",
        crate::data::DIST_GAME
    ))
    .unwrap_or_else(|_| panic!("{file} ships"))
}

fn same_page(served: &str, expected: &str) -> bool {
    let squash = |s: &str| s.split_whitespace().collect::<String>();
    squash(served) == squash(expected)
}

fn post_page(file: &str) -> String {
    page(file).replace("%npc_name%", "Rift Post Recruit")
}

#[test]
fn the_rooms_and_their_monsters_load() {
    let rift = Rift::new();
    assert_eq!(
        rift.world.rift.rooms.len(),
        7,
        "the waiting area and six areas"
    );
    let recruits = &rift.world.rift.rooms[&RECRUITS];
    assert_eq!(recruits.len(), 9);
    assert!(recruits[&9].is_boss_room);
    let room1 = &recruits[&1];
    assert_eq!(room1.spawns.len(), 8, "2 + 4 + 2 invaders");
    for spawn in &room1.spawns {
        assert!((room1.x_min + 128..=room1.x_max - 128).contains(&spawn.x));
        assert!((room1.y_min + 128..=room1.y_max - 128).contains(&spawn.y));
        assert_eq!(spawn.z, room1.teleport.2);
    }
    assert_eq!(room1.spawns[0].respawn_ms, 90_000);
}

#[test]
fn the_leader_pays_and_the_party_lands_in_a_room() {
    let mut rift = Rift::new();
    rift.enter();
    let room = rift.room();
    let room_data = rift.world.rift.room(RECRUITS, room).unwrap().clone();
    assert!(room_data.party_inside);
    for member in MEMBERS {
        assert_eq!(
            count_of_item(&rift.world, member, DIMENSIONAL_FRAGMENT),
            20 - RECRUIT_COST
        );
        assert_eq!(
            rift.position(member),
            (room_data.teleport.0, room_data.teleport.1)
        );
        assert_eq!(quest_cond(&rift.world, member, RIFT_QUEST), Some(1));
        assert!(quest_started(&rift.world, member, RIFT_QUEST));
    }
    assert_eq!(rift.living_monsters(room), 0, "the monsters come later");
    rift.spawn_monsters();
    assert_eq!(rift.living_monsters(room), room_data.spawns.len());
}

#[test]
fn entering_needs_a_party_its_leader_and_everyone_in_the_waiting_room() {
    let mut rift = Rift::new();
    let not_leader = rift.post_page(101, "EnterRift 1").expect("a page");
    assert!(same_page(&not_leader, &post_page("NotPartyLeader.htm")));

    rift.world.cfg.general.rift.min_party_size = 4;
    let small = rift.post_page(LEADER, "EnterRift 1").expect("a page");
    assert!(same_page(
        &small,
        &post_page("SmallParty.htm").replace("%count%", "4")
    ));
    rift.world.cfg.general.rift.min_party_size = 2;

    crate::game_loop::combat::death::restart::teleport_player(&mut rift.world, 102, 0, 0, 0);
    let away = rift.post_page(LEADER, "EnterRift 1").expect("a page");
    assert!(same_page(&away, &post_page("NotInWaitingRoom.htm")));
    let (x, y, z) = WAITING_ROOM;
    crate::game_loop::combat::death::restart::teleport_player(&mut rift.world, 102, x, y, z);

    let fragments = count_of_item(&rift.world, 102, DIMENSIONAL_FRAGMENT);
    let client = Rift::client(102);
    crate::game_loop::character::inventory::take_items(
        &mut rift.world,
        client,
        102,
        DIMENSIONAL_FRAGMENT,
        fragments - 5,
    );
    let poor = rift.post_page(LEADER, "EnterRift 1").expect("a page");
    assert!(same_page(
        &poor,
        &post_page("NoFragments.htm").replace("%count%", "18")
    ));
    assert_eq!(
        count_of_item(&rift.world, LEADER, DIMENSIONAL_FRAGMENT),
        20,
        "nobody paid"
    );
    assert!(rift.run().is_none());
}

#[test]
fn a_player_without_a_party_is_told_so() {
    let mut rift = Rift::new();
    let party_id = rift.party_id();
    // The leader quitting disbands the party.
    crate::game_loop::party::remove_party_member(
        &mut rift.world,
        party_id,
        LEADER,
        crate::game_loop::party::LeaveType::Left,
    );
    assert!(rift.world.parties.is_empty());
    let alone = rift.post_page(LEADER, "EnterRift 1").expect("a page");
    assert!(same_page(&alone, &post_page("NoParty.htm")));
}

#[test]
fn one_room_of_an_area_always_stays_free() {
    let mut rift = Rift::new();
    for room in 1..=8 {
        rift.world
            .rift
            .room_mut(RECRUITS, room)
            .unwrap()
            .party_inside = true;
    }
    let out = rift.post_link(LEADER, "EnterRift 1");
    let texts: Vec<String> = out.iter().filter_map(|p| system_message_text(p)).collect();
    assert!(
        texts.contains(&"Rift is full. Try later.".to_string()),
        "{texts:?}"
    );
    assert!(rift.run().is_none());
}

#[test]
fn the_party_jumps_to_unseen_rooms_then_goes_back() {
    let mut rift = Rift::new();
    rift.enter();
    let mut seen = vec![rift.room()];
    rift.spawn_monsters();
    for _ in 1..4 {
        let before = seen[seen.len() - 1];
        rift.timer(RiftTimer::Jump);
        assert_eq!(rift.living_monsters(before), 0, "the room empties");
        assert!(!rift.world.rift.room(RECRUITS, before).unwrap().party_inside);
        let now = rift.room();
        assert!(!seen.contains(&now), "a room not seen yet");
        let target = rift.world.rift.room(RECRUITS, now).unwrap().teleport;
        assert_eq!(rift.position(102), (target.0, target.1));
        seen.push(now);
        rift.spawn_monsters();
    }
    assert_eq!(rift.run().unwrap().jumps, 4);
    rift.timer(RiftTimer::Jump);
    assert!(rift.run().is_none(), "four rooms is the end");
    for member in MEMBERS {
        assert!(rift.in_waiting_room(member));
        assert_eq!(
            quest_cond(&rift.world, member, RIFT_QUEST),
            None,
            "Q635 ends with the trip"
        );
    }
    assert!(seen.iter().all(|&room| rift.living_monsters(room) == 0));
}

#[test]
fn a_jump_replaces_the_pending_timers() {
    let mut rift = Rift::new();
    rift.enter();
    let first_room = rift.room();
    let stale_jump = rift.run().unwrap().jump_generation;
    let stale_spawn = rift.run().unwrap().spawn_generation;
    rift.guardian_link(LEADER, "ChangeRiftRoom");
    assert_ne!(rift.room(), first_room);
    let party_id = rift.party_id();
    rift::handle_timer(
        &mut rift.world,
        party_id,
        RiftTimer::Spawn { room: first_room },
        stale_spawn,
    );
    assert_eq!(rift.living_monsters(first_room), 0, "the old spawn lapsed");
    rift::handle_timer(&mut rift.world, party_id, RiftTimer::Jump, stale_jump);
    assert_eq!(rift.run().unwrap().jumps, 2, "the old jump lapsed");
}

#[test]
fn the_leader_can_jump_early_until_the_jumps_are_used() {
    let mut rift = Rift::new();
    rift.enter();
    let not_leader = rift.guardian_link(101, "ChangeRiftRoom").expect("a page");
    assert!(same_page(&not_leader, &post_page("NotPartyLeader.htm")));
    for _ in 1..4 {
        rift.guardian_link(LEADER, "ChangeRiftRoom");
    }
    assert_eq!(rift.run().unwrap().jumps, 4);
    let used = rift
        .guardian_link(LEADER, "ChangeRiftRoom")
        .expect("a page");
    assert!(same_page(&used, &post_page("AlreadyTeleported.htm")));
}

#[test]
fn the_leader_can_give_up() {
    let mut rift = Rift::new();
    rift.enter();
    let room = rift.room();
    rift.spawn_monsters();
    rift.guardian_link(LEADER, "ExitRift");
    assert!(rift.run().is_none());
    assert!(MEMBERS.iter().all(|&m| rift.in_waiting_room(m)));
    assert_eq!(rift.living_monsters(room), 0);
    assert!(!rift.world.rift.room(RECRUITS, room).unwrap().party_inside);
}

#[test]
fn rift_links_from_outside_the_rift_are_cheating() {
    let mut rift = Rift::new();
    let cheat = rift.guardian_link(LEADER, "ExitRift").expect("a page");
    assert!(same_page(&cheat, &post_page("Cheater.htm")));
    rift.enter();
    let again = rift.guardian_link(LEADER, "EnterRift 1").expect("a page");
    assert!(
        same_page(&again, &post_page("Cheater.htm")),
        "a second entry"
    );
}

#[test]
fn a_party_all_dead_at_a_jump_goes_back() {
    let mut rift = Rift::new();
    rift.enter();
    for member in MEMBERS {
        rift::on_player_died(&mut rift.world, member);
    }
    rift::on_player_revived(&mut rift.world, 101);
    assert_eq!(
        rift.run().unwrap().dead_members.len(),
        2,
        "revived in the room"
    );
    rift::on_player_died(&mut rift.world, 101);
    rift.timer(RiftTimer::Jump);
    assert!(rift.run().is_none());
    assert!(MEMBERS.iter().all(|&m| rift.in_waiting_room(m)));
}

#[test]
fn nobody_leaves_or_joins_a_party_in_the_rift() {
    let mut rift = Rift::new();
    rift.enter();
    drain(rift.rx(101));
    crate::game_loop::party::handle_request_withdrawal_party(&mut rift.world, Rift::client(101));
    let texts: Vec<String> = drain(rift.rx(101))
        .iter()
        .filter_map(|p| system_message_text(p))
        .collect();
    assert!(texts.contains(&"You can't exit party when you are in Dimensional Rift.".to_string()));
    assert!(rift.run().is_some());
    assert_eq!(rift.world.parties[&rift.party_id()].members.len(), 3);
}

#[test]
fn a_member_leaving_sends_the_party_back() {
    let mut rift = Rift::new();
    rift.enter();
    let room = rift.room();
    let party_id = rift.party_id();
    crate::game_loop::party::remove_party_member(
        &mut rift.world,
        party_id,
        102,
        crate::game_loop::party::LeaveType::Expelled,
    );
    assert!(rift.world.rift.runs.is_empty());
    assert!(MEMBERS.iter().all(|&m| rift.in_waiting_room(m)));
    assert!(!rift.world.rift.room(RECRUITS, room).unwrap().party_inside);
}

#[test]
fn a_disbanded_party_goes_back() {
    let mut rift = Rift::new();
    rift.enter();
    let party_id = rift.party_id();
    // The leader quitting disbands the party.
    crate::game_loop::party::remove_party_member(
        &mut rift.world,
        party_id,
        LEADER,
        crate::game_loop::party::LeaveType::Left,
    );
    assert!(rift.world.parties.is_empty());
    assert!(rift.world.rift.runs.is_empty());
    assert!(MEMBERS.iter().all(|&m| rift.in_waiting_room(m)));
}

#[test]
fn the_party_sees_the_monsters_appear_in_its_room() {
    let mut rift = Rift::new();
    rift.enter();
    drain(rift.rx(LEADER));
    rift.spawn_monsters();
    let room = rift.room();
    let seen = npcs_shown(&drain(rift.rx(LEADER)));
    for spawn in &rift.world.rift.room(RECRUITS, room).unwrap().spawns {
        assert!(seen.contains(&spawn.oid.unwrap()));
    }
}

#[test]
fn a_room_monster_returns_after_its_delay_until_the_room_empties() {
    let mut rift = Rift::new();
    rift.enter();
    rift.spawn_monsters();
    let room = rift.room();
    let oid = rift.world.rift.room(RECRUITS, room).unwrap().spawns[0]
        .oid
        .unwrap();
    rift::on_monster_decayed(&mut rift.world, oid);
    crate::game_loop::npc::despawn_npc_by_oid(&mut rift.world, oid);
    let count = rift.world.rift.room(RECRUITS, room).unwrap().spawns.len();
    assert_eq!(rift.living_monsters(room), count - 1);
    let generation = rift.world.rift.room(RECRUITS, room).unwrap().generation;
    rift::handle_respawn(&mut rift.world, RECRUITS, room, 0, generation);
    assert_eq!(rift.living_monsters(room), count);

    // The respawned monster dies again; some rooms hold only one.
    let oid = rift.world.rift.room(RECRUITS, room).unwrap().spawns[0]
        .oid
        .unwrap();
    rift::on_monster_decayed(&mut rift.world, oid);
    crate::game_loop::npc::despawn_npc_by_oid(&mut rift.world, oid);
    rift.guardian_link(LEADER, "ExitRift");
    rift::handle_respawn(&mut rift.world, RECRUITS, room, 0, generation);
    assert_eq!(rift.living_monsters(room), 0, "the respawn lapsed");
}

#[test]
fn a_login_among_the_rooms_starts_in_the_waiting_room() {
    let mut rift = Rift::new();
    let room1 = rift.world.rift.room(RECRUITS, 1).unwrap().teleport;
    crate::game_loop::combat::death::restart::teleport_player(
        &mut rift.world,
        102,
        room1.0,
        room1.1,
        room1.2,
    );
    rift::on_enter_world(&mut rift.world, 102);
    assert!(rift.in_waiting_room(102));
}
