//! The daily reset and the clan leader change on Wednesday.

use super::*;

use crate::game_loop::upkeep::daily_tasks;
use crate::model::Player;
use crate::scheduler::ScheduledTask;

#[test]
fn the_daily_reset_schedules_the_next_one() {
    let (mut world, ..) = test_world();
    daily_tasks::handle_daily_reset(&mut world);
    assert!(
        world
            .scheduler
            .pending_tasks_for_test()
            .iter()
            .any(|t| matches!(t, ScheduledTask::DailyReset))
    );
}

#[test]
fn the_planned_member_becomes_clan_leader() {
    let (mut world, _tx, _db_rx, _link) = test_world();
    let _a = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let _b = ingame_player(&mut world, 2, 3002, 0, 0, 0);
    let clan_id = pending_transfer_clan(&mut world, 3001, 3002);

    daily_tasks::apply_planned_leader_changes(&mut world);
    assert_eq!(world.clans[&clan_id].leader_id, 3002, "leadership moved");
    assert_eq!(world.clans[&clan_id].new_leader_id, 0, "stamp cleared");
    assert!(
        world
            .objects
            .get_component::<Player>(&3002)
            .unwrap()
            .clan_leader,
        "the new leader's flag is set"
    );
}

#[test]
fn a_transfer_to_a_departed_member_is_skipped_not_cleared() {
    let (mut world, _tx, _db_rx, _link) = test_world();
    let _a = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let clan_id = pending_transfer_clan(&mut world, 3001, 3002);
    // The nominee leaves the clan before Wednesday.
    world
        .clans
        .get_mut(&clan_id)
        .unwrap()
        .members
        .retain(|m| m.char_id != 3002);

    daily_tasks::apply_planned_leader_changes(&mut world);

    assert_eq!(
        world.clans[&clan_id].leader_id, 3001,
        "leadership unchanged"
    );
    assert_eq!(
        world.clans[&clan_id].new_leader_id, 3002,
        "the planned change stays"
    );
}

/// A clan carrying a pending transfer, leader `leader` and nominee `nominee`.
fn pending_transfer_clan(world: &mut World, leader: i32, nominee: i32) -> i32 {
    let clan_id = 0x4100_0001;
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: "Pending".into(),
            leader_id: leader,
            level: 5,
            reputation_score: 0,
            castle_id: 0,
            members: vec![clan_member_p(leader), clan_member_p(nominee)],
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: nominee,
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
    for oid in [leader, nominee] {
        if let Some(p) = world.objects.get_component_mut::<Player>(&oid) {
            p.clan_id = clan_id;
            p.clan_leader = oid == leader;
        }
    }
    clan_id
}
