//! Recommendations: giving one to another player, and the daily reset at 13:00. Offline
//! players get theirs when they next log in.

use crate::game_loop::helpers::send_sm_to_player as send_sm;
use crate::game_loop::time::{
    MILLIS_PER_DAY, MILLIS_PER_HOUR, next_local_time_of_day, ticks_until_next_daily_run, wall_clock,
};
use crate::model::Player;
use crate::network::server_packets::sm_ids;
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// A recommendation day starts at 13:00.
const RESTART_HOUR: i64 = 13;

pub(crate) fn clamp_reco(value: i32) -> i32 {
    value.clamp(0, 255)
}

fn update_user_info(world: &World, object_id: i32) {
    super::player_info::send_user_info(world, object_id);
}

/// Starts a new recommendation day. The player gets new recommendations to give, by level,
/// loses some of those received, and may recommend everyone again.
///
/// The stored time keeps the current minutes and seconds, so the next reset at login can
/// come up to an hour after 13:00.
pub(crate) fn restart(world: &mut World, player_oid: i32, now_millis: i64) {
    let alt_recommend = world.cfg.character.alt_recommend;
    let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) else {
        return;
    };
    p.recommended.clear();
    let (left, have_lost) = match p.level {
        ..10 => (0, 0),
        10..20 => (3, 1),
        20..40 => (6, 2),
        _ => (9, 3),
    };
    p.rec_left = left;
    p.rec_have = (p.rec_have - have_lost).max(0);
    let hour = wall_clock(now_millis).rem_euclid(MILLIS_PER_DAY) / MILLIS_PER_HOUR;
    let mut stamp = now_millis + (RESTART_HOUR - hour) * MILLIS_PER_HOUR;
    if hour < RESTART_HOUR {
        stamp -= MILLIS_PER_DAY;
    }
    p.last_recom_date = stamp;
    if !alt_recommend {
        let _ = world.db.send(crate::db::DbCommand::ClearRecommends {
            char_id: player_oid,
        });
    }
}

/// At login, a character of level 10 or more whose day started over 24 hours ago gets a new
/// day. It gets only one, no matter how long it was away.
pub(crate) fn check_on_enter_world(world: &mut World, player_oid: i32) {
    let now = commons::util::now_millis();
    if world.cfg.character.alt_recommend
        && let Some(p) = world.objects.get_component_mut::<Player>(&player_oid)
    {
        // With `AltRecommend` the list starts empty at every login.
        p.recommended.clear();
    }
    let due = world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.level >= 10 && p.last_recom_date + MILLIS_PER_DAY <= now);
    if due {
        restart(world, player_oid, now);
    }
}

/// Schedules the reset for the next 13:00.
pub(crate) fn schedule_recommend_reset(world: &mut World) {
    let now = commons::util::now_millis();
    let delay_ms = next_local_time_of_day(now, RESTART_HOUR * MILLIS_PER_HOUR) - now;
    world.scheduler.schedule(
        world.tick + ms_to_ticks(delay_ms),
        ScheduledTask::RecommendReset,
    );
}

/// Gives every online player a new recommendation day.
pub(crate) fn handle_recommend_reset(world: &mut World) {
    let now = commons::util::now_millis();
    let online: Vec<i32> = world.in_game_player_oids().collect();
    for oid in online {
        restart(world, oid, now);
        update_user_info(world, oid);
    }
    let ticks = ticks_until_next_daily_run(now, RESTART_HOUR * MILLIS_PER_HOUR);
    world
        .scheduler
        .schedule(world.tick + ticks, ScheduledTask::RecommendReset);
}

/// `RequestEvaluate`: recommends the current target. The target id in the packet is
/// ignored. Each target can be recommended once a day, unless `AltRecommend` is on.
pub(crate) fn handle_request_evaluate(world: &mut World, client_id: u32, body: &[u8]) {
    let mut r = commons::network::PacketReader::new(body);
    if r.read_i32().is_none() {
        return;
    }
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(target) = crate::game_loop::combat::target::current_player(world, player) else {
        send_sm(world, player, sm_ids::SELECT_TARGET, &[]);
        return;
    };
    let Some((level, rec_left)) = world
        .objects
        .get_component::<Player>(&player)
        .map(|p| (p.level, p.rec_left))
    else {
        return;
    };
    if level < 10 {
        send_sm(
            world,
            player,
            sm_ids::ONLY_CHARACTERS_OF_LEVEL_10_OR_ABOVE_ARE_AUTHORIZED_TO_MAKE_RECOMMENDATIONS,
            &[],
        );
        return;
    }
    if target == player {
        send_sm(world, player, sm_ids::YOU_CANNOT_RECOMMEND_YOURSELF, &[]);
        return;
    }
    if rec_left <= 0 {
        send_sm(
            world,
            player,
            sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_MAKE_FURTHER_RECOMMENDATIONS_AT_THIS_TIME_YOU_WILL_RECEIVE_MORE_RECOMMENDATION_CREDITS_EACH_DAY_AT_1_P_M,
            &[],
        );
        return;
    }
    let target_have = world
        .objects
        .get_component::<Player>(&target)
        .map_or(0, |p| p.rec_have);
    if target_have >= 255 {
        send_sm(
            world,
            player,
            sm_ids::YOUR_SELECTED_TARGET_CAN_NO_LONGER_RECEIVE_A_RECOMMENDATION,
            &[],
        );
        return;
    }

    let alt_recommend = world.cfg.character.alt_recommend;
    let already_recommended = world
        .objects
        .get_component::<Player>(&player)
        .is_some_and(|p| p.recommended.contains(&target));
    if !alt_recommend && already_recommended {
        send_sm(
            world,
            player,
            sm_ids::THAT_CHARACTER_HAS_ALREADY_BEEN_RECOMMENDED,
            &[],
        );
        return;
    }

    if let Some(t) = world.objects.get_component_mut::<Player>(&target) {
        t.rec_have = clamp_reco(t.rec_have + 1);
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&player) {
        p.rec_left = clamp_reco(p.rec_left - 1);
        if !p.recommended.contains(&target) {
            p.recommended.push(target);
        }
    }
    if !alt_recommend {
        let _ = world.db.send(crate::db::DbCommand::AddRecommend {
            char_id: player,
            target_id: target,
        });
    }

    let target_name = crate::game_loop::helpers::player_name_or_empty(world, target);
    let player_name = crate::game_loop::helpers::player_name_or_empty(world, player);
    send_sm(
        world,
        player,
        sm_ids::YOU_HAVE_RECOMMENDED_S1_YOU_ARE_AUTHORIZED_TO_MAKE_S2_MORE_RECOMMENDATIONS,
        &[
            crate::network::server_packets::SmParam::PlayerName(target_name),
            crate::network::server_packets::SmParam::Int(rec_left - 1),
        ],
    );
    send_sm(
        world,
        target,
        sm_ids::YOU_HAVE_BEEN_RECOMMENDED_BY_S1,
        &[crate::network::server_packets::SmParam::PlayerName(
            player_name,
        )],
    );
    update_user_info(world, player);
    super::player_info::broadcast_user_info(world, target);
}
