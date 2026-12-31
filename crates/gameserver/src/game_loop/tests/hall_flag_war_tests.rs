//! The flag-war clan halls, Bandit Stronghold and Wild Beast Reserve:
//! registration at the messenger, the two rounds, the restart inside the hall
//! and the teleporters.

use super::*;
use std::collections::HashMap;

use crate::db::DbCommand;
use crate::game_loop::hall_siege::{self, flag_war, warriors};
use crate::model::clan::Clan;
use crate::model::hall_siege::{BANDIT_STRONGHOLD, BEAST_FARM, HallSiegeStatus, HallSiegeStep};
use crate::scheduler::ScheduledTask;
use models::entity::siegable_clanhall;

const OWNER_LEADER: i32 = 100;
const OWNER_CLAN: i32 = 10;
const RED_LEADER: i32 = 200;
const RED_CLAN: i32 = 20;
const BLUE_LEADER: i32 = 300;
const BLUE_CLAN: i32 = 30;
const RED_MEMBER: i32 = 201;

const ADENA: i32 = 57;
const FEE: i64 = 200_000;
const FLAG_RED: i32 = 35423;
const ROYAL_FLAG: i32 = 35422;
const BERSERKER: i32 = 35428;
const SCOUT: i32 = 35429;

/// Far from every hall.
const ELSEWHERE: (i32, i32, i32) = (83000, 148000, -3400);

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

fn clan(id: i32, leader: i32) -> Clan {
    Clan {
        members: vec![clan_leader(leader)],
        level: 5,
        ..test_clan(id, leader)
    }
}

struct FlagWar {
    world: World,
    db: db::CmdRx,
    rxs: HashMap<i32, UnboundedReceiver<bytes::Bytes>>,
}

impl FlagWar {
    /// Both flag-war halls half an hour before the battle, without an owner, and
    /// three clans whose leaders carry the fee.
    fn new() -> Self {
        let (mut world, db, _link) = quest_test_world();
        world.data.npc_data = dist::npcs_owned();
        world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
        world.clan_halls = crate::data::clan_hall_data::load_clan_halls(crate::data::DIST_GAME);
        for (id, leader) in [
            (OWNER_CLAN, OWNER_LEADER),
            (RED_CLAN, RED_LEADER),
            (BLUE_CLAN, BLUE_LEADER),
        ] {
            world.clans.insert(id, clan(id, leader));
        }
        let soon = commons::util::now_millis() + 30 * 60_000;
        hall_siege::apply_loaded(
            &mut world,
            vec![
                hall_row(BANDIT_STRONGHOLD, 0, soon),
                hall_row(BEAST_FARM, 0, soon),
            ],
            Vec::new(),
            Vec::new(),
        );
        for hall_id in [BANDIT_STRONGHOLD, BEAST_FARM] {
            hall_siege::prepare_owner(&mut world, hall_id);
        }
        let mut war = FlagWar {
            world,
            db,
            rxs: HashMap::new(),
        };
        for (oid, clan_id) in [
            (OWNER_LEADER, OWNER_CLAN),
            (RED_LEADER, RED_CLAN),
            (BLUE_LEADER, BLUE_CLAN),
        ] {
            war.spawn(oid, clan_id, true);
            give_item(&mut war.world, oid, oid * 10, ADENA, FEE);
        }
        war.spawn(RED_MEMBER, RED_CLAN, false);
        drain_db(&mut war.db);
        war
    }

    fn spawn(&mut self, oid: i32, clan_id: i32, leader: bool) {
        let (x, y, z) = ELSEWHERE;
        let rx = ingame_player(&mut self.world, oid as u32, oid, x, y, z);
        if let Some(p) = self.world.objects.get_component_mut::<Player>(&oid) {
            p.clan_id = clan_id;
            p.clan_leader = leader;
            p.clan_privs = crate::model::clan::ALL_CLAN_PRIVILEGES;
        }
        self.rxs.insert(oid, rx);
    }

    /// Hands `hall_id` to the owner clan.
    fn give_hall(&mut self, hall_id: i32) {
        if let Some(h) = self.world.clan_halls.get_mut(&hall_id) {
            h.owner_id = OWNER_CLAN;
        }
        if let Some(s) = self.world.hall_sieges.get_mut(&hall_id) {
            s.flag_war.winner = OWNER_CLAN;
        }
    }

    fn siege(&self, hall_id: i32) -> &crate::model::hall_siege::HallSiege {
        &self.world.hall_sieges[&hall_id]
    }

    /// The messenger's reply to `event` from `player`.
    fn ask(&mut self, hall_id: i32, player: i32, event: &str) -> String {
        let clan_id = self
            .world
            .objects
            .get_component::<Player>(&player)
            .map_or(0, |p| p.clan_id);
        let is_leader = self
            .world
            .objects
            .get_component::<Player>(&player)
            .is_some_and(|p| p.clan_leader);
        let pages = vec![
            ("35437-14.htm".to_string(), "next %nextSiege%".to_string()),
            (
                "35437-13.htm".to_string(),
                "%clan1% %clanMem1% %clan2% %clanMem2% %clan3% %clan4%".to_string(),
            ),
        ];
        let asker = flag_war::Asker {
            client_id: player as u32,
            player,
            trophy_allowed: hall_id != BANDIT_STRONGHOLD,
            clan_id,
            is_leader,
            pages: &pages,
        };
        match flag_war::on_event(&mut self.world, hall_id, &asker, event).0 {
            flag_war::Reply::Page(page) | flag_war::Reply::Html(page) => page,
            flag_war::Reply::Sent => String::new(),
        }
    }

    /// Registers the clan of `leader` with the fee and picks `warrior`.
    fn register(&mut self, hall_id: i32, leader: i32, warrior: i32) {
        self.ask(hall_id, leader, "Register wFee");
        self.ask(hall_id, leader, &format!("Select_NPC {warrior}"));
    }

    fn run_next_step(&mut self) -> (HallSiegeStep, u64) {
        run_next_hall_step(&mut self.world, BANDIT_STRONGHOLD)
    }

    fn open_registration(&mut self) {
        assert_eq!(self.run_next_step().0, HallSiegeStep::PrepareOwner);
    }

    /// Runs Bandit Stronghold from the registration to the battle.
    fn start_battle(&mut self) {
        if self.siege(BANDIT_STRONGHOLD).is_registering() {
            self.open_registration();
        }
        assert_eq!(self.run_next_step().0, HallSiegeStep::Start);
        assert_eq!(self.run_next_step(), (HallSiegeStep::Engage, 300_000));
    }

    fn owner(&self) -> i32 {
        self.world.clan_halls[&BANDIT_STRONGHOLD].owner_id
    }

    fn warrior_of(&self, clan_id: i32) -> i32 {
        self.siege(BANDIT_STRONGHOLD).flag_war.clans[&clan_id]
            .warrior_oid
            .expect("the clan's warrior")
    }

    fn kill_warrior(&mut self, clan_id: i32, killer: i32) {
        let warrior = self.warrior_of(clan_id);
        crate::game_loop::npc::npc_do_die(&mut self.world, warrior, killer);
    }

    /// Both challengers in the battle: the berserker of Red and the scout of Blue.
    fn in_battle() -> Self {
        let mut war = FlagWar::new();
        war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
        war.register(BANDIT_STRONGHOLD, BLUE_LEADER, SCOUT);
        war.start_battle();
        war
    }

    fn move_next_to(&mut self, oid: i32, other: i32) {
        let place = *self
            .world
            .objects
            .get_component::<Position>(&other)
            .unwrap();
        crate::game_loop::combat::death::restart::teleport_player(
            &mut self.world,
            oid,
            place.x + 50,
            place.y,
            place.z,
        );
    }

    fn look_around(&mut self, clan_id: i32) {
        let warrior = self.warrior_of(clan_id);
        warriors::look_around(&mut self.world, BANDIT_STRONGHOLD, warrior);
    }

    fn target_of(&self, clan_id: i32) -> Option<i32> {
        self.world
            .objects
            .get_component::<crate::model::npc::AggroList>(&self.warrior_of(clan_id))?
            .most_hated()
    }

    fn set_health(&mut self, clan_id: i32, share: f64) {
        let warrior = self.warrior_of(clan_id);
        let vitals = self
            .world
            .objects
            .get_component_mut::<crate::model::components::stats::Vitals>(&warrior)
            .unwrap();
        vitals.cur_hp = f64::from(vitals.max_hp) * share;
    }

    fn is_running_away(&self, clan_id: i32) -> bool {
        let clan = &self.siege(BANDIT_STRONGHOLD).flag_war.clans[&clan_id];
        clan.warrior_flees_until_tick > self.world.tick
    }

    fn position(&self, oid: i32) -> (i32, i32) {
        let p = self.world.objects.get_component::<Position>(&oid).unwrap();
        (p.x, p.y)
    }
}

#[test]
fn a_clan_registers_with_the_fee_and_gets_the_next_flag() {
    let mut war = FlagWar::new();

    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, RED_LEADER, "Register wFee"),
        "35437-15.htm"
    );
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, BLUE_LEADER, "Register wFee"),
        "35437-16.htm"
    );

    let clans = &war.siege(BANDIT_STRONGHOLD).flag_war.clans;
    assert_eq!(clans[&RED_CLAN].flag, FLAG_RED);
    assert_eq!(clans[&BLUE_CLAN].flag, FLAG_RED + 1);
    assert_eq!(clans[&RED_CLAN].players, vec![RED_LEADER]);
    assert!(war.siege(BANDIT_STRONGHOLD).is_attacker(RED_CLAN));
    assert_eq!(
        crate::game_loop::character::inventory::count_of(&war.world, RED_LEADER, ADENA),
        0
    );
    let saved: Vec<DbCommand> = drain_db(&mut war.db);
    assert!(saved.iter().any(|c| matches!(
        c,
        DbCommand::SaveFlagWarClan {
            hall_id: BANDIT_STRONGHOLD,
            flag: FLAG_RED,
            clan_id: RED_CLAN
        }
    )));
    assert!(saved.iter().any(|c| matches!(
        c,
        DbCommand::SaveFlagWarMember {
            clan_id: RED_CLAN,
            object_id: RED_LEADER,
            ..
        }
    )));
}

#[test]
fn registration_refusals_follow_ct0() {
    let mut war = FlagWar::new();
    war.give_hall(BANDIT_STRONGHOLD);
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, RED_MEMBER, "Register wFee"),
        "35437-03.htm"
    );
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, OWNER_LEADER, "Register wFee"),
        "35437-06.htm"
    );
    war.ask(BANDIT_STRONGHOLD, OWNER_LEADER, "RegisterMember");
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, OWNER_LEADER, "Register wFee"),
        "35437-06.htm",
        "the owner is on the list, but gets the page for owners"
    );
    // Bandit Stronghold's trophy needs Q504 at its last step.
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, RED_LEADER, "Register wQuest"),
        "35437-07.htm"
    );
    war.ask(BANDIT_STRONGHOLD, RED_LEADER, "Register wFee");
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, RED_LEADER, "Register wFee"),
        "35437-05.htm"
    );
    // Without the fee.
    assert!(crate::game_loop::character::inventory::take_items(
        &mut war.world,
        BLUE_LEADER as u32,
        BLUE_LEADER,
        ADENA,
        1
    ));
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, BLUE_LEADER, "Register wFee"),
        "35437-08.htm"
    );
    // A clan on one hall's list is busy for the other.
    assert_eq!(war.ask(BEAST_FARM, RED_LEADER, "Register wFee"), "");
}

#[test]
fn wild_beast_reserve_takes_the_q655_trophy() {
    let mut war = FlagWar::new();
    give_item(&mut war.world, RED_LEADER, 9001, 8293, 1);
    assert!(flag_war::registration_open(&war.world, BEAST_FARM));
    // Its messenger takes no adena, even if the client asks for it.
    war.ask(BEAST_FARM, RED_LEADER, "Register wFee");
    assert!(!war.siege(BEAST_FARM).is_attacker(RED_CLAN));

    assert_eq!(
        war.ask(BEAST_FARM, RED_LEADER, "Register wQuest"),
        "35627-16.htm"
    );

    assert!(war.siege(BEAST_FARM).is_attacker(RED_CLAN));
    assert_eq!(
        crate::game_loop::character::inventory::count_of(&war.world, RED_LEADER, 8293),
        0
    );
}

#[test]
fn the_leader_picks_a_warrior_and_lists_members() {
    let mut war = FlagWar::new();
    war.give_hall(BANDIT_STRONGHOLD);
    war.ask(BANDIT_STRONGHOLD, RED_LEADER, "Register wFee");

    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, RED_LEADER, "View"),
        "35437-11.htm"
    );
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, RED_MEMBER, "RegisterMember"),
        "35437-11.htm"
    );
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, RED_MEMBER, "Select_NPC 35429"),
        "35437-09.htm"
    );
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, RED_LEADER, "Select_NPC 35429"),
        "35437-16a.htm"
    );
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, RED_LEADER, "View"),
        "35437-16a.htm"
    );
    // Listed once only.
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, RED_MEMBER, "RegisterMember"),
        "35437-05.htm"
    );

    let red = &war.siege(BANDIT_STRONGHOLD).flag_war.clans[&RED_CLAN];
    assert_eq!(red.npc, SCOUT);
    assert_eq!(red.players, vec![RED_LEADER, RED_MEMBER]);
    // The owner joins the list as soon as it lists a member, with the
    // winner's flag.
    war.ask(BANDIT_STRONGHOLD, OWNER_LEADER, "RegisterMember");
    assert_eq!(
        war.siege(BANDIT_STRONGHOLD).flag_war.clans[&OWNER_CLAN].flag,
        ROYAL_FLAG
    );
    assert_eq!(
        war.ask(BANDIT_STRONGHOLD, BLUE_LEADER, "Attackers"),
        "Owner 1 Red 2 Empty pos. Empty pos."
            .replace("Owner", &war.world.clans[&OWNER_CLAN].name)
            .replace("Red", &war.world.clans[&RED_CLAN].name)
    );
}

/// The clan is checked when it registers, for both ways to pay.
#[test]
fn a_clan_with_a_residence_or_below_level_four_cannot_register() {
    const TROPHY: i32 = 8293;
    let mut war = FlagWar::new();
    give_item(&mut war.world, RED_LEADER, 9001, TROPHY, 1);
    for payment in ["Register wFee", "Register wQuest"] {
        war.world.clans.get_mut(&RED_CLAN).unwrap().level = 3;
        assert_eq!(war.ask(BEAST_FARM, RED_LEADER, payment), "35627-23.htm");
        war.world.clans.get_mut(&RED_CLAN).unwrap().level = 4;

        war.world.clans.get_mut(&RED_CLAN).unwrap().castle_id = 1;
        assert_eq!(war.ask(BEAST_FARM, RED_LEADER, payment), "35627-25.htm");
        war.world.clans.get_mut(&RED_CLAN).unwrap().castle_id = 0;

        war.world
            .clan_halls
            .get_mut(&BANDIT_STRONGHOLD)
            .unwrap()
            .owner_id = RED_CLAN;
        assert_eq!(war.ask(BEAST_FARM, RED_LEADER, payment), "35627-25.htm");
        war.world
            .clan_halls
            .get_mut(&BANDIT_STRONGHOLD)
            .unwrap()
            .owner_id = 0;
    }
    assert!(!war.siege(BEAST_FARM).is_attacker(RED_CLAN));
    let count =
        |item| crate::game_loop::character::inventory::count_of(&war.world, RED_LEADER, item);
    assert_eq!((count(ADENA), count(TROPHY)), (FEE, 1), "nothing is paid");

    assert_eq!(
        war.ask(BEAST_FARM, RED_LEADER, "Register wQuest"),
        "35627-16.htm"
    );
}

/// Without a challenger the owner keeps the hall, registration opens again and
/// the next battle is held without a restart.
#[test]
fn a_battle_without_a_challenger_is_cancelled_and_the_next_one_planned() {
    let mut war = FlagWar::new();
    war.give_hall(BANDIT_STRONGHOLD);
    drain_db(&mut war.db);

    assert_eq!(war.run_next_step().0, HallSiegeStep::Start);

    assert_eq!(war.owner(), OWNER_CLAN);
    let siege = war.siege(BANDIT_STRONGHOLD);
    assert_eq!(siege.status, HallSiegeStatus::Registering);
    assert!(siege.attackers.is_empty());
    assert!(siege.flag_war.clans.is_empty());
    assert!(drain_db(&mut war.db).iter().any(|c| matches!(
        c,
        DbCommand::ClearFlagWar {
            hall_id: BANDIT_STRONGHOLD
        }
    )));

    // Nobody registers until the last hour before the next battle.
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    assert!(!war.siege(BANDIT_STRONGHOLD).is_attacker(RED_CLAN));
    war.open_registration();
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    war.start_battle();
    assert!(war.siege(BANDIT_STRONGHOLD).is_in_siege());
}

/// A single challenger gets a hall without an owner, because no other warrior stands. The
/// official C4 server never lets a single challenger win.
#[test]
fn a_lone_challenger_takes_a_free_hall() {
    let mut war = FlagWar::new();
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    war.start_battle();
    assert_eq!(war.owner(), RED_CLAN);
    assert_eq!(
        war.siege(BANDIT_STRONGHOLD).status,
        HallSiegeStatus::Registering
    );
}

#[test]
fn a_battle_without_any_warrior_is_a_draw() {
    let mut war = FlagWar::new();
    war.give_hall(BANDIT_STRONGHOLD);
    war.ask(BANDIT_STRONGHOLD, RED_LEADER, "Register wFee");
    war.start_battle();
    assert_eq!(war.run_next_step().0, HallSiegeStep::End);
    assert_eq!(war.owner(), OWNER_CLAN);
}

/// Blue picks no warrior, so Red has won the first round. The owner picks none
/// either, so Red wins the final round too.
#[test]
fn clans_without_a_warrior_neither_block_a_round_nor_win_it() {
    let mut war = FlagWar::new();
    war.give_hall(BANDIT_STRONGHOLD);
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    war.ask(BANDIT_STRONGHOLD, BLUE_LEADER, "Register wFee");

    war.start_battle();
    let clans = &war.siege(BANDIT_STRONGHOLD).flag_war.clans;
    assert!(!clans.contains_key(&BLUE_CLAN));

    assert_eq!(war.run_next_step(), (HallSiegeStep::FinalRound, 300_000));
    assert_eq!(war.owner(), RED_CLAN);
}

/// C4 keeps the winner's warrior on the list for the next siege.
#[test]
fn an_owner_that_picks_no_warrior_fights_with_its_last_one() {
    let mut war = FlagWar::new();
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    war.start_battle();
    assert_eq!(war.owner(), RED_CLAN);

    war.open_registration();
    war.register(BANDIT_STRONGHOLD, BLUE_LEADER, SCOUT);
    war.start_battle();
    assert_eq!(war.run_next_step().0, HallSiegeStep::FinalRound);

    let red = &war.siege(BANDIT_STRONGHOLD).flag_war.clans[&RED_CLAN];
    assert_eq!((red.flag, red.npc), (ROYAL_FLAG, BERSERKER));
    war.kill_warrior(BLUE_CLAN, RED_LEADER);
    assert_eq!(war.owner(), RED_CLAN);
}

#[test]
fn a_final_round_without_a_winner_takes_the_hall_from_its_owner() {
    let mut war = FlagWar::new();
    war.give_hall(BANDIT_STRONGHOLD);
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    war.ask(BANDIT_STRONGHOLD, OWNER_LEADER, "Select_NPC 35430");
    war.start_battle();
    assert_eq!(war.run_next_step().0, HallSiegeStep::FinalRound);
    assert_eq!(war.owner(), OWNER_CLAN);

    assert_eq!(war.run_next_step(), (HallSiegeStep::End, 40 * 60_000));

    assert_eq!(war.owner(), 0);
    let siege = war.siege(BANDIT_STRONGHOLD);
    assert_eq!(siege.status, HallSiegeStatus::Registering);
    assert!(siege.flag_war.clans.is_empty());
    let (_, step) = pending_hall_step(&war.world, BANDIT_STRONGHOLD).unwrap();
    assert_eq!(step, HallSiegeStep::PrepareOwner);
}

#[test]
fn the_last_challenger_takes_a_free_hall() {
    let mut war = FlagWar::new();
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    war.register(BANDIT_STRONGHOLD, BLUE_LEADER, SCOUT);

    war.start_battle();

    let siege = war.siege(BANDIT_STRONGHOLD);
    assert!(siege.is_in_siege());
    assert!(siege.flag_war.first_phase);
    // Each challenger at its own post.
    let red = war.warrior_of(RED_CLAN);
    let blue = war.warrior_of(BLUE_CLAN);
    assert_eq!(war.position(red), (83699, -17468));
    assert_eq!(war.position(blue), (82053, -17060));
    assert!(
        war.siege(BANDIT_STRONGHOLD).flag_war.clans[&RED_CLAN]
            .flag_oid
            .is_some()
    );

    war.kill_warrior(BLUE_CLAN, RED_LEADER);

    assert_eq!(war.world.clan_halls[&BANDIT_STRONGHOLD].owner_id, RED_CLAN);
    let siege = war.siege(BANDIT_STRONGHOLD);
    assert_eq!(siege.status, HallSiegeStatus::Registering);
    assert!(!siege.flag_war.clans.contains_key(&BLUE_CLAN));
    assert!(
        !war.world.objects.contains_id(&red),
        "the winner's warrior goes"
    );
}

#[test]
fn with_an_owner_the_last_challenger_meets_it_in_a_final_round() {
    let mut war = FlagWar::new();
    war.give_hall(BANDIT_STRONGHOLD);
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    war.register(BANDIT_STRONGHOLD, BLUE_LEADER, SCOUT);
    war.ask(BANDIT_STRONGHOLD, OWNER_LEADER, "Select_NPC 35430");

    war.start_battle();
    // The owner waits for the final round.
    assert!(
        war.siege(BANDIT_STRONGHOLD).flag_war.clans[&OWNER_CLAN]
            .warrior_oid
            .is_none()
    );
    let red = war.warrior_of(RED_CLAN);

    war.kill_warrior(BLUE_CLAN, RED_LEADER);

    let siege = war.siege(BANDIT_STRONGHOLD);
    assert!(!siege.flag_war.first_phase);
    assert!(!siege.zone_active);
    assert!(!war.world.objects.contains_id(&red), "the posts empty");
    assert_eq!(war.run_next_step(), (HallSiegeStep::FinalRound, 300_000));

    assert!(war.siege(BANDIT_STRONGHOLD).zone_active);
    assert_eq!(war.position(war.warrior_of(OWNER_CLAN)), (81981, -15708));
    assert_eq!(war.position(war.warrior_of(RED_CLAN)), (84375, -17060));

    war.kill_warrior(OWNER_CLAN, RED_LEADER);

    assert_eq!(war.world.clan_halls[&BANDIT_STRONGHOLD].owner_id, RED_CLAN);
    assert!(
        !war.siege(BANDIT_STRONGHOLD)
            .flag_war
            .clans
            .contains_key(&OWNER_CLAN)
    );
}

#[test]
fn a_fallen_flag_comes_back_during_the_battle() {
    let mut war = FlagWar::new();
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    war.register(BANDIT_STRONGHOLD, BLUE_LEADER, SCOUT);
    war.start_battle();
    let flag = war.siege(BANDIT_STRONGHOLD).flag_war.clans[&RED_CLAN]
        .flag_oid
        .unwrap();

    assert!(flag_war::on_npc_decayed(&mut war.world, flag));
    assert!(
        war.siege(BANDIT_STRONGHOLD).flag_war.clans[&RED_CLAN]
            .flag_oid
            .is_none()
    );
    let generation = war.siege(BANDIT_STRONGHOLD).timer_generation;
    flag_war::handle_flag_respawn(&mut war.world, BANDIT_STRONGHOLD, RED_CLAN, generation);

    let back = war.siege(BANDIT_STRONGHOLD).flag_war.clans[&RED_CLAN]
        .flag_oid
        .expect("respawned");
    assert_eq!(
        war.world
            .objects
            .get_component::<crate::model::npc::Npc>(&back)
            .unwrap()
            .npc_id,
        FLAG_RED
    );
}

#[test]
fn owners_and_challengers_restart_inside_the_hall() {
    let mut war = FlagWar::new();
    war.give_hall(BANDIT_STRONGHOLD);
    war.register(BANDIT_STRONGHOLD, BLUE_LEADER, SCOUT);
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    let hall = &war.world.clan_halls[&BANDIT_STRONGHOLD];
    assert!(
        !hall.challenger_restarts.is_empty(),
        "challenger spawns load"
    );
    let (owner_restart, red_restart) = (hall.owner_restart, hall.challenger_restarts[1]);

    assert_eq!(
        flag_war::inner_spawn(&war.world, BANDIT_STRONGHOLD, OWNER_LEADER),
        Some(owner_restart)
    );
    assert_eq!(
        flag_war::inner_spawn(&war.world, BANDIT_STRONGHOLD, RED_MEMBER),
        Some(red_restart)
    );
    assert_eq!(
        flag_war::inner_spawn(&war.world, BEAST_FARM, RED_LEADER),
        None
    );
}

#[test]
fn the_first_teleporter_refuses_during_the_first_round() {
    let mut war = FlagWar::new();
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    war.register(BANDIT_STRONGHOLD, BLUE_LEADER, SCOUT);
    war.start_battle();

    assert_eq!(
        flag_war::teleporter_first_talk(&mut war.world, BANDIT_STRONGHOLD, 35560).as_deref(),
        Some("35560-00.htm")
    );
    assert_eq!(
        flag_war::teleporter_first_talk(&mut war.world, BANDIT_STRONGHOLD, 35561).as_deref(),
        None,
        "the players are moved at once"
    );
    assert_eq!(
        flag_war::teleporter_first_talk(&mut war.world, BANDIT_STRONGHOLD, 35561).as_deref(),
        Some("35560-00.htm"),
        "it rests for a minute"
    );
    let queued = war
        .world
        .scheduler
        .pending_tasks_for_test()
        .into_iter()
        .filter(|t| {
            matches!(
                t,
                ScheduledTask::HallTeleporterReady {
                    hall_id: BANDIT_STRONGHOLD,
                    index: 1
                }
            )
        })
        .count();
    assert_eq!(queued, 1);
    assert!(
        war.world
            .data
            .zone_data
            .hall_teleport_zone(BANDIT_STRONGHOLD, 1)
            .is_some()
    );
}

#[test]
fn a_teleporter_moves_the_players_around_it() {
    let mut war = FlagWar::in_battle();
    let (x, y, z) = (83348, -18267, -1248);
    crate::game_loop::npc::spawn_unseen_npc_at(&mut war.world, 35561, x, y, z, 0).unwrap();
    for (oid, place) in [
        (RED_LEADER, (x + 200, y, z + 13)),
        (RED_MEMBER, (x + 300, y, z + 13)),
    ] {
        crate::game_loop::combat::death::restart::teleport_player(
            &mut war.world,
            oid,
            place.0,
            place.1,
            place.2,
        );
    }
    flag_war::teleporter_first_talk(&mut war.world, BANDIT_STRONGHOLD, 35561);
    assert!([(83526, -17596), (83754, -17722)].contains(&war.position(RED_LEADER)));
    assert_eq!(war.position(RED_MEMBER), (x + 300, y));
}

#[test]
fn a_warrior_is_an_enemy_of_all_other_clans() {
    let war = FlagWar::in_battle();
    let red = war.warrior_of(RED_CLAN);
    let blue = war.warrior_of(BLUE_CLAN);
    assert!(warriors::is_enemy(&war.world, red, blue));
    assert!(warriors::is_enemy(&war.world, red, BLUE_LEADER));
    assert!(!warriors::is_enemy(&war.world, red, RED_MEMBER));
    for (attacker, may_attack) in [(BLUE_LEADER, true), (RED_MEMBER, false), (blue, true)] {
        assert_eq!(
            crate::game_loop::combat::target::is_auto_attackable(&war.world, attacker, red),
            may_attack
        );
    }
}

#[test]
fn a_warrior_attacks_the_nearest_enemy_in_sight() {
    let mut war = FlagWar::in_battle();
    let red = war.warrior_of(RED_CLAN);
    let blue = war.warrior_of(BLUE_CLAN);
    war.look_around(RED_CLAN);
    assert_eq!(war.target_of(RED_CLAN), None, "nobody is in sight");

    war.move_next_to(RED_MEMBER, red);
    war.look_around(RED_CLAN);
    assert_eq!(war.target_of(RED_CLAN), None, "a member of its own clan");

    let red_place = *war.world.objects.get_component::<Position>(&red).unwrap();
    crate::game_loop::npc::teleport_in_view(
        &mut war.world,
        blue,
        (red_place.x + 200, red_place.y, red_place.z),
    );
    war.look_around(RED_CLAN);
    assert_eq!(war.target_of(RED_CLAN), Some(blue));
}

#[test]
fn a_warrior_killed_by_another_one_ends_the_round() {
    let mut war = FlagWar::in_battle();
    let red = war.warrior_of(RED_CLAN);
    war.kill_warrior(BLUE_CLAN, red);
    assert_eq!(war.owner(), RED_CLAN);
}

#[test]
fn only_some_warriors_run_away_with_little_health() {
    let mut war = FlagWar::in_battle();
    let red = war.warrior_of(RED_CLAN);
    let blue = war.warrior_of(BLUE_CLAN);
    warriors::on_hit(&mut war.world, blue, red);
    assert!(!war.is_running_away(BLUE_CLAN), "it is still healthy");
    for clan_id in [RED_CLAN, BLUE_CLAN] {
        war.set_health(clan_id, 0.2);
    }
    warriors::on_hit(&mut war.world, red, blue);
    warriors::on_hit(&mut war.world, blue, red);
    assert!(!war.is_running_away(RED_CLAN), "a berserker stays");
    assert!(war.is_running_away(BLUE_CLAN), "a scout runs");
    war.look_around(BLUE_CLAN);
    assert_eq!(war.target_of(BLUE_CLAN), None);
}

#[test]
fn the_messenger_greets_strangers_with_the_owner_name() {
    let mut war = FlagWar::new();
    war.give_hall(BANDIT_STRONGHOLD);
    war.ask(BANDIT_STRONGHOLD, RED_LEADER, "Register wFee");
    let messenger = 9300;
    let (x, y, z) = ELSEWHERE;
    add_test_npc(&mut war.world, messenger, 35437, "Folk", 70, x + 50, y, z);
    let page = |war: &mut FlagWar, oid: i32| {
        drain(war.rxs.get_mut(&oid).unwrap());
        assert!(crate::game_loop::quests::notify_first_talk(
            &mut war.world,
            oid as u32,
            oid,
            messenger,
            35437
        ));
        drain(war.rxs.get_mut(&oid).unwrap())
            .into_iter()
            .find(|p| p[0] == 0x0f)
            .map(|p| String::from_utf8_lossy(&p).replace('\0', ""))
            .expect("the messenger's page")
    };

    let stranger = page(&mut war, BLUE_LEADER);
    assert!(
        stranger.contains(&war.world.clans[&OWNER_CLAN].name),
        "{stranger}"
    );
    let listed = page(&mut war, RED_LEADER);
    assert!(!listed.contains("%clanName%"), "{listed}");
    assert_ne!(listed, stranger);
}

/// At boot the lists come before the clans. A registration survives this, unless its clan is
/// gone.
#[test]
fn registrations_survive_a_restart() {
    let mut war = FlagWar::new();
    let clans = std::mem::take(&mut war.world.clans);
    const DISBANDED_CLAN: i32 = 99;
    let row = |clan_id, flag| models::entity::siegable_hall_flagwar_attackers::Model {
        hall_id: BANDIT_STRONGHOLD,
        flag,
        npc: BERSERKER,
        clan_id,
    };
    let rows = vec![row(RED_CLAN, FLAG_RED), row(DISBANDED_CLAN, FLAG_RED + 1)];
    flag_war::apply_loaded(&mut war.world, rows, Vec::new());
    war.world.clans = clans;
    flag_war::drop_missing_clans(&mut war.world);

    let siege = &war.world.hall_sieges[&BANDIT_STRONGHOLD];
    assert!(siege.is_attacker(RED_CLAN));
    assert!(!siege.is_attacker(DISBANDED_CLAN));
    assert_eq!(flag_war::challengers(&war.world, BANDIT_STRONGHOLD), 1);
}

/// While a hall is free, its messenger has a page of its own that names no owner.
#[test]
fn the_messenger_of_a_free_hall_names_no_owner() {
    let war = FlagWar::new();
    for (hall, free_page) in [
        (BANDIT_STRONGHOLD, "35437-00a.htm"),
        (BEAST_FARM, "35627-00a.htm"),
    ] {
        let reply = flag_war::messenger_first_talk(&war.world, hall, BLUE_CLAN, "%clanName%");
        assert!(matches!(reply, flag_war::Reply::Page(p) if p == free_page));
    }
}

/// The page after the registration names the colour of the flag where the clan starts.
#[test]
fn the_registration_page_names_the_right_flag() {
    let npcs = dist::npcs_owned();
    for (script, first_page, red_flag) in [
        ("BanditStronghold/35437", 15, FLAG_RED),
        ("WildBeastReserve/35627", 16, 35607),
    ] {
        for i in 0..5 {
            let path = format!(
                "{}data/scripts/conquerablehalls/{script}-{}.htm",
                crate::data::DIST_GAME,
                first_page + i
            );
            let page = std::fs::read_to_string(&path).expect(&path);
            let flag = npcs
                .get(red_flag + i)
                .expect("the flag")
                .name
                .to_lowercase();
            let colour = flag.split(' ').next().unwrap();
            assert!(page.contains(colour), "{path}: {flag}");
        }
    }
}

/// A flag war as the players near the messenger see it.
#[test]
fn a_flag_war_is_announced_near_the_messenger() {
    let mut war = FlagWar::new();
    war.give_hall(BANDIT_STRONGHOLD);
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    war.register(BANDIT_STRONGHOLD, BLUE_LEADER, SCOUT);
    let (x, y, z) = ELSEWHERE;
    add_test_npc(&mut war.world, 9300, 35437, "Folk", 70, x + 5000, y, z);
    war.world.npcs_by_id.insert(35437, vec![9300]);
    let messages = |war: &mut FlagWar| -> Vec<i32> {
        drain(war.rxs.get_mut(&BLUE_LEADER).unwrap())
            .iter()
            .filter(|p| p[0] == 0x64)
            .map(|p| i32::from_le_bytes(p[1..5].try_into().unwrap()))
            .collect()
    };
    messages(&mut war);

    assert_eq!(war.run_next_step().0, HallSiegeStep::Start);
    assert!(messages(&mut war).starts_with(&[711, 815]));
    assert!(
        war.siege(BANDIT_STRONGHOLD).flag_war.clans[&RED_CLAN]
            .flag_oid
            .is_some(),
        "the flags show the posts"
    );
    let generation = war.siege(BANDIT_STRONGHOLD).timer_generation;
    hall_siege::count_down(&war.world, BANDIT_STRONGHOLD, 60, generation);
    hall_siege::count_down(&war.world, BANDIT_STRONGHOLD, 3, generation);
    assert_eq!(messages(&mut war), [1826, 1828]);

    war.run_next_step();
    assert!(messages(&mut war).contains(&789));
    hall_siege::count_down(&war.world, BANDIT_STRONGHOLD, 3, generation);
    assert!(
        !messages(&mut war).contains(&1828),
        "an old countdown is silent"
    );
    war.kill_warrior(BLUE_CLAN, RED_LEADER);
    let after_first_round = messages(&mut war);
    assert!(
        after_first_round.starts_with(&[857, 791]),
        "{after_first_round:?}"
    );
    war.run_next_step();
    assert!(messages(&mut war).contains(&790));
}

/// Everybody of a beaten clan who is on the battlefield leaves the hall, and
/// nobody else is moved.
#[test]
fn a_beaten_clan_leaves_the_battlefield() {
    let mut war = FlagWar::new();
    war.register(BANDIT_STRONGHOLD, BLUE_LEADER, SCOUT);
    war.register(BANDIT_STRONGHOLD, RED_LEADER, BERSERKER);
    war.register(BANDIT_STRONGHOLD, OWNER_LEADER, BERSERKER);
    war.start_battle();
    let post = (83699, -17468, -1774);
    assert_eq!(
        war.world
            .data
            .zone_data
            .siege_hall_at(post.0, post.1, post.2),
        Some(BANDIT_STRONGHOLD)
    );
    let place = |war: &mut FlagWar, oid: i32| {
        let p = war
            .world
            .objects
            .get_component_mut::<Position>(&oid)
            .unwrap();
        (p.x, p.y, p.z) = post;
    };
    place(&mut war, RED_MEMBER);
    place(&mut war, BLUE_LEADER);

    war.kill_warrior(RED_CLAN, BLUE_LEADER);

    let banish = war.world.clan_halls[&BANDIT_STRONGHOLD].banish;
    let (x, y) = war.position(RED_MEMBER);
    assert!(
        (x - banish.0).abs() <= 100 && (y - banish.1).abs() <= 100,
        "{x} {y}"
    );
    assert_eq!(war.position(BLUE_LEADER), (post.0, post.1));
    assert_eq!(war.position(RED_LEADER), (ELSEWHERE.0, ELSEWHERE.1));
}

#[test]
fn dates_are_shown_on_the_servers_clock() {
    crate::game_loop::time::set_test_zone_offset(3_600_000);
    let text = flag_war::siege_date_text(1_798_923_600_000);
    crate::game_loop::time::set_test_zone_offset(0);
    assert_eq!(text, "2027-01-02 22:00:00");
}
