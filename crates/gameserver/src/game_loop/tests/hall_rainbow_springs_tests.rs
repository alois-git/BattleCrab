//! Rainbow Springs Château: registration with War Decrees, the selection of
//! the clans, the arena game (letters, words, Hot Spring items, gourds), and
//! the `//chsiege_*` admin commands.

use super::*;
use std::collections::HashMap;

use crate::db::DbCommand;
use crate::game_loop::hall_siege::{self, rainbow_springs as rs};
use crate::game_loop::npc::spawn_npc_at;
use crate::game_loop::quests;
use crate::model::clan::Clan;
use crate::model::hall_siege::{
    DEVASTATED_CASTLE, HallSiegeStatus, HallSiegeStep, RAINBOW_SPRINGS,
};
use crate::network::server_packets::sm_ids;
use crate::scheduler::ScheduledTask;
use models::entity::siegable_clanhall;

const OWNER_LEADER: i32 = 100;
const OWNER_CLAN: i32 = 10;
const RED_LEADER: i32 = 200;
const RED_CLAN: i32 = 20;
const RED_MEMBERS: [i32; 4] = [201, 202, 203, 204];
const BLUE_LEADER: i32 = 300;
const BLUE_CLAN: i32 = 30;
const GREEN_LEADER: i32 = 400;
const GREEN_CLAN: i32 = 40;
const GRAY_LEADER: i32 = 500;
const GRAY_CLAN: i32 = 50;
const GM: i32 = 900;

const WAR_DECREES: i32 = 8034;
const NECTAR: i32 = 8030;
const LETTER_A: i32 = 8035;
const LETTER_I: i32 = 8043;
const LETTER_N: i32 = 8047;
const LETTER_O: i32 = 8048;
const LETTER_R: i32 = 8050;
const LETTER_T: i32 = 8052;

const MESSENGER_AT: (i32, i32, i32) = (143944, -119196, -2133);
const CARETAKER_AT: (i32, i32, i32) = (152924, -126604, -2304);
/// The second arena's yeti.
const SECOND_YETI_AT: (i32, i32, i32) = (153129, -125337, -2221);

fn hall_row(id: i32, owner: i32, next_siege: i64) -> siegable_clanhall::Model {
    siegable_clanhall::Model {
        clan_hall_id: id,
        name: None,
        owner_id: Some(owner),
        desc: None,
        location: None,
        next_siege: Some(next_siege),
        siege_length: Some(3_600_000),
        schedule_config: Some("14;0;0;12;00".into()),
    }
}

/// A level-5 clan of five.
fn clan(id: i32, leader: i32) -> Clan {
    let mut members = vec![clan_leader(leader)];
    members.extend((1..5).map(|i| clan_member_p(leader + i)));
    Clan {
        members,
        level: 5,
        ..test_clan(id, leader)
    }
}

struct Springs {
    world: World,
    db: db::CmdRx,
    rxs: HashMap<i32, UnboundedReceiver<bytes::Bytes>>,
    messenger: i32,
    caretaker: i32,
}

impl Springs {
    /// Rainbow Springs a week before its game, owned by `owner` (0 for
    /// none), its messenger and coordinator standing, and every clan's
    /// leader at the messenger.
    fn new(owner: i32) -> Self {
        let (mut world, db, _link) = quest_test_world();
        world.data.npc_data = dist::npcs_owned();
        world.data.item_data = dist::items_owned();
        world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
        world.data.map_region = crate::data::MapRegionData::load_from(crate::data::DIST_GAME);
        world.data.admin = crate::data::AdminData::load_from(crate::data::DIST_GAME);
        world.clan_halls = crate::data::clan_hall_data::load_clan_halls(crate::data::DIST_GAME);
        for (id, leader) in [
            (OWNER_CLAN, OWNER_LEADER),
            (RED_CLAN, RED_LEADER),
            (BLUE_CLAN, BLUE_LEADER),
            (GREEN_CLAN, GREEN_LEADER),
            (GRAY_CLAN, GRAY_LEADER),
        ] {
            world.clans.insert(id, clan(id, leader));
        }
        let week = commons::util::now_millis() + 7 * 86_400_000;
        hall_siege::apply_loaded(
            &mut world,
            vec![
                hall_row(RAINBOW_SPRINGS, owner, week),
                hall_row(DEVASTATED_CASTLE, 0, week),
            ],
            Vec::new(),
            Vec::new(),
        );
        rs::apply_loaded(&mut world, Vec::new());
        let (mx, my, mz) = MESSENGER_AT;
        let messenger = spawn_npc_at(&mut world, rs::MESSENGER, mx, my, mz, 0).unwrap();
        let (cx, cy, cz) = CARETAKER_AT;
        let caretaker = spawn_npc_at(&mut world, rs::CARETAKER, cx, cy, cz, 0).unwrap();
        let mut springs = Springs {
            world,
            db,
            rxs: HashMap::new(),
            messenger,
            caretaker,
        };
        for (oid, clan_id) in [
            (OWNER_LEADER, OWNER_CLAN),
            (RED_LEADER, RED_CLAN),
            (BLUE_LEADER, BLUE_CLAN),
            (GREEN_LEADER, GREEN_CLAN),
            (GRAY_LEADER, GRAY_CLAN),
        ] {
            springs.spawn(oid, clan_id, true, MESSENGER_AT);
        }
        for oid in RED_MEMBERS {
            springs.spawn(oid, RED_CLAN, false, MESSENGER_AT);
        }
        drain_db(&mut springs.db);
        springs
    }

    fn spawn(&mut self, oid: i32, clan_id: i32, leader: bool, (x, y, z): (i32, i32, i32)) {
        let rx = ingame_player(&mut self.world, oid as u32, oid, x, y, z);
        if let Some(p) = self.world.objects.get_component_mut::<Player>(&oid) {
            p.clan_id = clan_id;
            p.clan_leader = leader;
        }
        self.rxs.insert(oid, rx);
    }

    fn out(&mut self, oid: i32) -> Vec<Vec<u8>> {
        drain(self.rxs.get_mut(&oid).unwrap())
    }

    fn move_to(&mut self, oid: i32, (x, y, z): (i32, i32, i32)) {
        set_position(&mut self.world, oid, (x, y, z));
    }

    /// The page the script answers `event` with, asked of `npc`.
    fn ask(&mut self, player: i32, npc: i32, event: &str) -> String {
        self.out(player);
        let link = format!("npc_{npc}_Script RainbowSpringsChateau {event}");
        bypass_from_open_page(&mut self.world, player as u32, &link);
        served_html(self.rxs.get_mut(&player).unwrap()).unwrap_or_default()
    }

    fn first_talk(&mut self, player: i32, npc: i32) -> String {
        self.out(player);
        let npc_id = crate::game_loop::npc::npc_id_of(&self.world, npc).unwrap();
        quests::notify_first_talk(&mut self.world, player as u32, player, npc, npc_id);
        served_html(self.rxs.get_mut(&player).unwrap()).unwrap_or_default()
    }

    fn rainbow(&self) -> &crate::model::hall_siege::RainbowSprings {
        &self.world.hall_sieges[&RAINBOW_SPRINGS].rainbow
    }

    fn status(&self) -> HallSiegeStatus {
        self.world.hall_sieges[&RAINBOW_SPRINGS].status
    }

    fn count(&self, oid: i32, item_id: i32) -> i64 {
        inventory::count_of(&self.world, oid, item_id)
    }

    /// Registers `clan_id`'s leader with `decrees` War Decrees.
    fn register(&mut self, leader: i32, decrees: i64) {
        give_item(&mut self.world, leader, leader * 10, WAR_DECREES, decrees);
        let messenger = self.messenger;
        self.ask(leader, messenger, "Register");
    }

    fn pending_step(&self) -> Option<HallSiegeStep> {
        let generation = self.world.hall_sieges[&RAINBOW_SPRINGS].timer_generation;
        self.world
            .scheduler
            .pending_tasks_for_test()
            .into_iter()
            .find_map(|task| match task {
                ScheduledTask::HallSiege {
                    hall_id: RAINBOW_SPRINGS,
                    step,
                    generation: g,
                } if g == generation => Some(step),
                _ => None,
            })
    }

    /// Registration closes, and the game starts when its timer fires;
    /// returns the timer's generation.
    fn start_game(&mut self) -> u64 {
        hall_siege::prepare_owner(&mut self.world, RAINBOW_SPRINGS);
        assert_eq!(self.pending_step(), Some(HallSiegeStep::Start));
        let generation = self.world.hall_sieges[&RAINBOW_SPRINGS].timer_generation;
        hall_siege::handle_timer(
            &mut self.world,
            RAINBOW_SPRINGS,
            HallSiegeStep::Start,
            generation,
        );
        generation
    }

    fn gourd(&self, arena: usize) -> i32 {
        self.rainbow().gourds[arena].expect("the arena's gourd")
    }

    fn yeti(&self, arena: usize) -> i32 {
        self.rainbow().yetis[arena].expect("the arena's yeti")
    }

    fn admin(&mut self, command: &str) -> Vec<Vec<u8>> {
        self.out(GM);
        crate::game_loop::admin::use_admin_command(&mut self.world, GM as u32, command, false);
        self.out(GM)
    }
}

fn is_spawned(world: &World, oid: i32) -> bool {
    world.objects.get_component::<Position>(&oid).is_some()
}

fn position(world: &World, oid: i32) -> (i32, i32) {
    let p = world.objects.get_component::<Position>(&oid).unwrap();
    (p.x, p.y)
}

/// A leader hands in all their decrees once; cancelling only deletes the
/// saved row, and the refund gives half the decrees back.
#[test]
fn war_decrees_register_a_clan_once_and_half_come_back() {
    let mut s = Springs::new(0);
    s.register(RED_LEADER, 7);
    assert_eq!(s.count(RED_LEADER, WAR_DECREES), 0, "every decree is taken");
    assert_eq!(s.rainbow().war_decrees.get(&RED_CLAN), Some(&7));
    assert!(
        s.world.hall_sieges[&RAINBOW_SPRINGS]
            .attackers
            .contains(&RED_CLAN)
    );
    assert!(drain_db(&mut s.db).iter().any(|c| matches!(
        c,
        DbCommand::SaveRainbowSpringsAttacker {
            clan_id: RED_CLAN,
            war_decrees: 7
        }
    )));
    let messenger = s.messenger;
    assert!(
        s.ask(RED_LEADER, messenger, "Register")
            .contains("already registered")
    );
    assert!(
        s.ask(RED_MEMBERS[0], messenger, "Register")
            .contains("Clan Leader has to come")
    );
    assert!(
        s.ask(BLUE_LEADER, messenger, "Register")
            .contains("Clan Hall War Decrees, and you")
    );

    assert!(
        s.ask(RED_LEADER, messenger, "Cancel")
            .contains("all the applications back")
    );
    assert!(drain_db(&mut s.db).iter().any(|c| matches!(
        c,
        DbCommand::RemoveRainbowSpringsAttacker { clan_id: RED_CLAN }
    )));
    assert!(
        rs::has_decrees(&s.world, RED_CLAN),
        "CT_0 keeps the clan listed"
    );

    assert!(
        s.ask(RED_LEADER, messenger, "Unregister")
            .contains("here is your application")
    );
    assert_eq!(s.count(RED_LEADER, WAR_DECREES), 3);
    assert!(!rs::has_decrees(&s.world, RED_CLAN));
}

/// A clan of four and a clan that owns a hall are turned away.
#[test]
fn a_small_clan_or_a_hall_owner_cannot_register() {
    let mut s = Springs::new(OWNER_CLAN);
    s.world.clans.get_mut(&BLUE_CLAN).unwrap().members.pop();
    s.register(BLUE_LEADER, 5);
    assert_eq!(s.count(BLUE_LEADER, WAR_DECREES), 5);
    let messenger = s.messenger;
    assert!(
        s.ask(BLUE_LEADER, messenger, "Register")
            .contains("more than five members")
    );
    s.register(OWNER_LEADER, 5);
    assert_eq!(s.count(OWNER_LEADER, WAR_DECREES), 5);
    assert!(
        s.ask(OWNER_LEADER, messenger, "Register")
            .contains("already own a Clan Hall")
    );
    let page = s.first_talk(RED_LEADER, messenger);
    assert!(page.contains("Clan10"), "the owner's name: {page}");
}

/// Registration closes: the owner and the three clans with the most decrees
/// play; a clan being dissolved loses its decrees.
#[test]
fn registration_closes_with_the_owner_and_the_most_decrees() {
    let mut s = Springs::new(OWNER_CLAN);
    s.register(RED_LEADER, 7);
    s.register(BLUE_LEADER, 3);
    s.register(GREEN_LEADER, 9);
    s.register(GRAY_LEADER, 12);
    s.world
        .clans
        .get_mut(&GRAY_CLAN)
        .unwrap()
        .dissolving_expiry_time = commons::util::now_millis() + 86_400_000;
    drain_db(&mut s.db);
    s.out(RED_LEADER);

    hall_siege::prepare_owner(&mut s.world, RAINBOW_SPRINGS);
    assert_eq!(
        s.rainbow().accepted,
        vec![OWNER_CLAN, GREEN_CLAN, RED_CLAN, BLUE_CLAN]
    );
    assert!(!rs::has_decrees(&s.world, GRAY_CLAN));
    assert_eq!(s.status(), HallSiegeStatus::WaitingBattle);
    assert_eq!(s.pending_step(), Some(HallSiegeStep::Start));
    assert_eq!(hall_siege::owner_of(&s.world, RAINBOW_SPRINGS), OWNER_CLAN);
    assert!(drain_db(&mut s.db).iter().any(|c| matches!(
        c,
        DbCommand::SaveRainbowSpringsAttacker {
            clan_id: OWNER_CLAN,
            war_decrees: 10_000
        }
    )));
    let out = s.out(RED_LEADER);
    assert!(has_sm(
        &out,
        sm_ids::YOU_HAVE_BEEN_REGISTERED_FOR_A_CLAN_HALL_WAR_PLEASE_MOVE_TO_THE_LEFT_SIDE_OF_THE_CLAN_HALL_S_ARENA_AND_GET_READY
    ));
    let messenger = s.messenger;
    assert!(
        s.ask(BLUE_LEADER, messenger, "Register")
            .contains("Registration for the Clan Hall war game is finished")
    );
}

/// With a single clan the game is cancelled. The clan keeps its decrees for the
/// next game, which is held without a restart.
#[test]
fn a_game_with_one_clan_is_cancelled_and_the_next_one_planned() {
    let mut s = Springs::new(0);
    s.register(RED_LEADER, 7);
    drain_db(&mut s.db);
    s.out(BLUE_LEADER);
    s.start_game();
    assert!(has_sm(
        &s.out(BLUE_LEADER),
        sm_ids::THE_SIEGE_OF_S1_HAS_BEEN_CANCELED_DUE_TO_LACK_OF_INTEREST
    ));
    assert!(s.rainbow().accepted.is_empty());
    assert_eq!(s.status(), HallSiegeStatus::Registering);
    assert!(
        !drain_db(&mut s.db)
            .iter()
            .any(|c| matches!(c, DbCommand::ClearRainbowSpringsAttackers)),
        "the saved decrees stay"
    );
    assert_eq!(npc_count(&mut s.world, rs::GOURDS[0]), 0);

    s.register(BLUE_LEADER, 3);
    let (step, _) = run_next_hall_step(&mut s.world, RAINBOW_SPRINGS);
    assert_eq!(step, HallSiegeStep::PrepareOwner);
    run_next_hall_step(&mut s.world, RAINBOW_SPRINGS);
    assert_eq!(s.rainbow().accepted, vec![RED_CLAN, BLUE_CLAN]);
    assert_eq!(s.pending_step(), Some(HallSiegeStep::FinishGame));
}

/// The game: a gourd and a yeti for each clan, a sweeper yeti in every arena,
/// and ten treasure boxes and two mimics in each arena in play.
#[test]
fn the_game_sets_up_gourds_yetis_and_chests() {
    let mut s = Springs::new(0);
    s.register(RED_LEADER, 7);
    s.register(BLUE_LEADER, 3);
    s.start_game();
    assert_eq!(s.rainbow().accepted, vec![RED_CLAN, BLUE_CLAN]);
    assert_eq!(npc_count(&mut s.world, rs::GOURDS[0]), 1);
    assert_eq!(npc_count(&mut s.world, rs::GOURDS[1]), 1);
    assert_eq!(npc_count(&mut s.world, rs::GOURDS[2]), 0);
    assert_eq!(npc_count(&mut s.world, rs::YETIS[1]), 1);
    assert_eq!(npc_count(&mut s.world, 35600), 4, "the sweeper yetis");
    assert_eq!(s.pending_step(), Some(HallSiegeStep::FinishGame));
    assert_eq!(s.status(), HallSiegeStatus::WaitingBattle, "never running");
    let gourd = s.gourd(0);
    assert!(
        s.world
            .objects
            .has_component::<crate::model::components::combat::Immobilized>(&gourd)
    );

    let generation = s.rainbow().chest_task_generation;
    rs::refill_chests(&mut s.world, generation);
    rs::refill_chests(&mut s.world, generation);
    assert_eq!(npc_count(&mut s.world, rs::TREASURE_BOX), 20);
    assert_eq!(npc_count(&mut s.world, rs::CHEST), 2);
    assert_eq!(npc_count(&mut s.world, rs::CHEST_MIMIC_B), 2);
    let page = s.first_talk(RED_LEADER, s.caretaker);
    assert!(page.contains("Enter the arena"), "{page}");
}

/// The coordinator sends a party of five clan members led by the clan leader
/// into the clan's arena, without their buffs and servitors.
#[test]
fn the_coordinator_sends_a_full_clan_party_into_its_arena() {
    let mut s = Springs::new(0);
    s.register(RED_LEADER, 7);
    s.register(BLUE_LEADER, 9);
    s.start_game();
    for oid in [
        RED_LEADER,
        RED_MEMBERS[0],
        RED_MEMBERS[1],
        RED_MEMBERS[2],
        RED_MEMBERS[3],
    ] {
        s.move_to(oid, CARETAKER_AT);
    }
    s.move_to(BLUE_LEADER, CARETAKER_AT);
    let caretaker = s.caretaker;
    assert!(
        s.ask(RED_LEADER, caretaker, "GoToArena")
            .contains("more members")
    );
    let party = make_party(
        &mut s.world,
        &[RED_LEADER, RED_MEMBERS[0], RED_MEMBERS[1], BLUE_LEADER],
        LootRule::FindersKeepers,
    );
    assert!(
        s.ask(RED_LEADER, caretaker, "GoToArena")
            .contains("non-clan member")
    );
    s.world.parties.get_mut(&party).unwrap().members = vec![
        RED_LEADER,
        RED_MEMBERS[0],
        RED_MEMBERS[1],
        RED_MEMBERS[2],
        RED_MEMBERS[3],
    ];
    s.world.objects.remove_component::<PartyRef>(&BLUE_LEADER);
    for oid in [RED_MEMBERS[2], RED_MEMBERS[3]] {
        s.world.objects.add_components(&oid, PartyRef(party));
    }
    assert!(
        s.ask(RED_MEMBERS[0], caretaker, "GoToArena")
            .contains("Clan Leader must be the one")
    );
    s.ask(RED_LEADER, caretaker, "GoToArena");
    assert_eq!(s.rainbow().players_on_arena.len(), 5);
    let (x, y) = position(&s.world, RED_MEMBERS[3]);
    assert!(
        (x - 153141).abs() < 500 && (y + 125335).abs() < 500,
        "the second arena: {x},{y}"
    );

    // Two minutes after the game, the arena empties.
    rs::finish_game(&mut s.world);
    rs::send_players_home(&mut s.world);
    assert!(s.rainbow().players_on_arena.is_empty());
    let (x, _) = position(&s.world, RED_MEMBERS[3]);
    assert!((x - 153141).abs() > 500, "back to town");
}

/// The yeti calls a word; the letters of the word earn a Hot Spring item.
/// TRITON wants an O that it does not take.
#[test]
fn a_spelled_word_earns_a_hot_spring_item() {
    let mut s = Springs::new(0);
    s.register(BLUE_LEADER, 9);
    s.register(RED_LEADER, 7);
    s.start_game();
    s.move_to(RED_LEADER, SECOND_YETI_AT);
    let yeti = s.yeti(1);
    assert!(
        s.first_talk(RED_LEADER, yeti)
            .contains("I brought the word")
    );
    assert!(s.first_talk(BLUE_LEADER, yeti).contains("nothing with you"));
    assert!(s.ask(RED_LEADER, yeti, "seeItem").contains("Undecided"));
    assert_eq!(
        s.ask(RED_LEADER, yeti, "getItem"),
        "",
        "nothing before the first word"
    );

    s.out(RED_LEADER);
    s.world.force_roll(5);
    let generation = s.rainbow().word_task_generation;
    let (x, y, _) = SECOND_YETI_AT;
    rs::call_word(&mut s.world, yeti, x, y, Some(generation));
    assert!(
        find_ex_opcode(
            s.rxs.get_mut(&RED_LEADER).unwrap(),
            server_packets::opcodes::EX_SHOW_SCREEN_MESSAGE
        )
        .is_some(),
        "the word is shown near the yeti"
    );
    assert!(s.ask(RED_LEADER, yeti, "seeItem").contains("TRITON"));
    for (n, (item, count)) in [(LETTER_T, 2), (LETTER_R, 1), (LETTER_I, 1), (LETTER_N, 1)]
        .into_iter()
        .enumerate()
    {
        give_item(&mut s.world, RED_LEADER, 7000 + n as i32, item, count);
    }
    assert!(
        s.ask(RED_LEADER, yeti, "getItem")
            .contains("enough characters")
    );
    give_item(&mut s.world, RED_LEADER, 7010, LETTER_O, 1);
    s.world.force_roll(0);
    assert!(
        s.ask(RED_LEADER, yeti, "getItem")
            .contains("native to our Clan Hall")
    );
    assert_eq!(s.count(RED_LEADER, NECTAR), 1);
    assert_eq!(s.count(RED_LEADER, LETTER_T), 0);
    assert_eq!(s.count(RED_LEADER, LETTER_O), 1, "CT_0 leaves the O");
}

/// Nectar on the clan's own yeti hurts its gourd; breaking it wins the hall,
/// which the owner loses either way.
#[test]
fn breaking_the_own_gourd_wins_the_hall() {
    let mut s = Springs::new(OWNER_CLAN);
    s.register(RED_LEADER, 7);
    s.start_game();
    assert_eq!(s.rainbow().accepted, vec![OWNER_CLAN, RED_CLAN]);
    let gourd = s.gourd(1);
    s.world
        .objects
        .get_component_mut::<crate::model::components::stats::Vitals>(&gourd)
        .unwrap()
        .cur_hp = 1500.0;
    s.move_to(RED_LEADER, SECOND_YETI_AT);
    let yeti = s.yeti(1);
    s.world.force_roll(50);
    quests::notify_skill_see(&mut s.world, RED_LEADER, yeti, rs::YETIS[1], 2240, true);
    assert_eq!(hp_of(&s.world, gourd), 500.0);
    assert_eq!(hall_siege::owner_of(&s.world, RAINBOW_SPRINGS), OWNER_CLAN);

    // Out of reach, the item does nothing.
    s.move_to(RED_LEADER, (153129 + 200, -125337, -2221));
    quests::notify_skill_see(&mut s.world, RED_LEADER, yeti, rs::YETIS[1], 2240, true);
    assert_eq!(hp_of(&s.world, gourd), 500.0);

    s.move_to(RED_LEADER, SECOND_YETI_AT);
    s.world.force_roll(50);
    quests::notify_skill_see(&mut s.world, RED_LEADER, yeti, rs::YETIS[1], 2240, true);
    assert_eq!(hall_siege::owner_of(&s.world, RAINBOW_SPRINGS), RED_CLAN);
    assert_eq!(s.status(), HallSiegeStatus::Registering);
    assert_eq!(s.pending_step(), Some(HallSiegeStep::PrepareOwner));
    assert!(!is_spawned(&s.world, yeti), "the yetis go");
    assert_eq!(npc_count(&mut s.world, 35600), 0, "the sweepers go");
    assert!(
        s.world
            .scheduler
            .pending_tasks_for_test()
            .iter()
            .any(|t| matches!(t, ScheduledTask::RainbowSpringsArenaExit))
    );
}

/// After 58 minutes without a broken gourd the game is a draw, and the
/// owner still loses the hall.
#[test]
fn the_game_ends_in_a_draw_and_the_owner_loses_the_hall() {
    let mut s = Springs::new(OWNER_CLAN);
    s.register(RED_LEADER, 7);
    s.start_game();
    s.out(BLUE_LEADER);
    let generation = s.world.hall_sieges[&RAINBOW_SPRINGS].timer_generation;
    hall_siege::handle_timer(
        &mut s.world,
        RAINBOW_SPRINGS,
        HallSiegeStep::FinishGame,
        generation,
    );
    assert!(has_sm(
        &s.out(BLUE_LEADER),
        sm_ids::THE_SIEGE_OF_S1_HAS_ENDED_IN_A_DRAW
    ));
    assert_eq!(hall_siege::owner_of(&s.world, RAINBOW_SPRINGS), 0);
    assert_eq!(s.status(), HallSiegeStatus::Registering);
    // CT_0 keeps the clans' decrees in memory after the game.
    assert!(rs::has_decrees(&s.world, RED_CLAN));
}

/// Mineral Water heals another arena's gourd. Water is meant to swap gourds,
/// but CT_0 rewrites the array it walks: the first gourd lands on the
/// second's spot and the second is forgotten, left standing after the game.
#[test]
fn mineral_water_heals_another_gourd_and_water_loses_one() {
    let mut s = Springs::new(0);
    s.register(GREEN_LEADER, 9);
    s.register(RED_LEADER, 7);
    s.register(BLUE_LEADER, 3);
    s.start_game();
    assert_eq!(s.rainbow().accepted, vec![GREEN_CLAN, RED_CLAN, BLUE_CLAN]);
    let (green, red, blue) = (s.gourd(0), s.gourd(1), s.gourd(2));
    s.world
        .objects
        .get_component_mut::<crate::model::components::stats::Vitals>(&blue)
        .unwrap()
        .cur_hp = 100_000.0;
    s.move_to(RED_LEADER, SECOND_YETI_AT);
    let yeti = s.yeti(1);
    // `rndEx` rolls again while it lands on the caster's own arena.
    s.world.force_rolls([1, 2]);
    quests::notify_skill_see(&mut s.world, RED_LEADER, yeti, rs::YETIS[1], 2241, true);
    assert_eq!(hp_of(&s.world, blue), 101_000.0);

    let red_spot = position(&s.world, red);
    s.world.force_roll(2);
    quests::notify_skill_see(&mut s.world, RED_LEADER, yeti, rs::YETIS[1], 2242, true);
    let (x, y) = position(&s.world, green);
    assert!((x - red_spot.0).abs() <= 200 && (y - red_spot.1).abs() <= 200);
    assert_eq!(s.rainbow().gourds[..2], [Some(green), Some(green)]);

    rs::finish_game(&mut s.world);
    assert!(!is_spawned(&s.world, green));
    assert!(is_spawned(&s.world, red), "the forgotten gourd stays");
}

/// A box broken by a player in the game drops a letter and is refilled; one
/// broken by anyone else stays counted.
#[test]
fn treasure_boxes_drop_letters_for_the_players_in_the_game() {
    let mut s = Springs::new(0);
    s.register(RED_LEADER, 7);
    s.register(BLUE_LEADER, 3);
    s.start_game();
    let generation = s.rainbow().chest_task_generation;
    rs::refill_chests(&mut s.world, generation);
    let boxes: Vec<i32> = s
        .rainbow()
        .chests
        .iter()
        .filter(|c| c.npc_id == rs::TREASURE_BOX && c.arena == 0)
        .map(|c| c.oid)
        .collect();
    let ground_letters = |world: &World| {
        world
            .ground_item_regions
            .values()
            .flatten()
            .filter(|oid| {
                world
                    .objects
                    .get_component::<crate::model::components::commerce::GroundItem>(oid)
                    .is_some_and(|g| g.item_id == LETTER_A)
            })
            .count()
    };
    s.world.force_roll(3);
    quests::notify_kill(&mut s.world, RED_LEADER, boxes[0], rs::TREASURE_BOX, false);
    assert_eq!(ground_letters(&s.world), 1);
    quests::notify_kill(&mut s.world, GRAY_LEADER, boxes[1], rs::TREASURE_BOX, false);
    assert_eq!(ground_letters(&s.world), 1);
    let listed = |s: &Springs, oid| s.rainbow().chests.iter().any(|c| c.oid == oid);
    assert!(!listed(&s, boxes[0]));
    assert!(listed(&s, boxes[1]), "kept counted");
}

/// The `//chsiege_*` commands: the hall page, the siege date with CT_0's
/// checks, the attacker list, and the forward step.
#[test]
fn chsiege_commands_drive_a_hall_siege() {
    let mut s = Springs::new(OWNER_CLAN);
    let rx = ingame_player_access(&mut s.world, GM as u32, GM, 100);
    s.rxs.insert(GM, rx);

    let out = s.admin("admin_chsiege_siegablehall 62");
    let page = out
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("the hall page");
    assert!(page.contains("Clan10"), "{page}");
    assert!(page.contains("admin_chsiege_startSiege 62"));

    let year = commons::util::civil_from_millis(commons::util::now_millis()).0 + 1;
    let out = s.admin(&format!("admin_chsiege_setSiegeDate 62 10-01-{year};20:30"));
    assert!(
        sm_texts(&out).contains(&"Wrong day/month/year gave!".to_string()),
        "January"
    );
    s.admin(&format!("admin_chsiege_setSiegeDate 62 10-05-{year};20:30"));
    let expected = crate::game_loop::olympiad::days_from_civil(year, 5, 10) * 86_400_000
        + (20 * 60 + 30) * 60_000;
    let next = s.world.hall_sieges[&RAINBOW_SPRINGS].next_siege_ms;
    assert_eq!(next - next.rem_euclid(1000), expected);

    s.admin("admin_chsiege_addAttacker 34 Clan20");
    assert!(s.world.hall_sieges[&DEVASTATED_CASTLE].is_attacker(RED_CLAN));
    let out = s.admin("admin_chsiege_addAttacker 34 Clan20");
    assert!(sm_texts(&out).contains(&"The given clan is alredy participating!".to_string()));
    s.admin("admin_chsiege_removeAttacker 34 Clan20");
    assert!(!s.world.hall_sieges[&DEVASTATED_CASTLE].is_attacker(RED_CLAN));

    let out = s.admin("admin_chsiege_endsSiege 62");
    assert!(sm_texts(&out).contains(&"The requested clan hall is not in siege!".to_string()));
    s.admin("admin_chsiege_forwardSiege 62");
    assert_eq!(s.status(), HallSiegeStatus::WaitingBattle);
    assert_eq!(s.rainbow().accepted, vec![OWNER_CLAN]);

    let out = s.admin("admin_chsiege_startSiege 99");
    assert!(sm_texts(&out).contains(&"Could not find the clan hall.".to_string()));
}

fn sm_texts(out: &[Vec<u8>]) -> Vec<String> {
    out.iter().filter_map(|p| sysmsg_text(p)).collect()
}
