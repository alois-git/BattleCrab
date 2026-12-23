//! The recommendation system (CT_0 `Recommendations`): recommending another
//! player (`RequestEvaluate`), the per-day list of who was recommended, and
//! the daily restart (`check` at login, `DailyResetManager.resetRecommends`
//! at 13:00 for online players).
//!
//! The counters and the day stamp live on the `Player` component and are
//! saved in `characters.rec_have` / `rec_left` / `last_recom_date`; the list
//! is `character_recommends`, written as it changes.

use crate::game_loop::helpers::send_sm_to_player as send_sm;
use crate::game_loop::time::MILLIS_PER_DAY;
use crate::model::Player;
use crate::network::server_packets::sm_ids;
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

const MILLIS_PER_HOUR: i64 = 3_600_000;
/// CT_0's recommendation day starts at 13:00.
const RESTART_HOUR: i64 = 13;
/// 24 h between online restarts, in 100 ms ticks.
const RECOMMEND_RESET_PERIOD_TICKS: u64 = 864_000;

/// Java `Player.setRecomHave`/`setRecomLeft`: clamp to `0..=255`.
pub(crate) fn clamp_reco(value: i32) -> i32 {
    value.clamp(0, 255)
}

/// Java `Player.updateUserInfo()` — a fresh `UserInfo` to the player themselves
/// (no `CharInfo` broadcast; that's `broadcastUserInfo`).
fn update_user_info(world: &World, object_id: i32) {
    super::player_info::send_user_info(world, object_id);
}

/// Port of `handlers/effecthandlers/GiveRecommendation.instant` — grant the
/// effected player up to `amount` recommendations received (`rec_have`, capped
/// at 255). When the target is already maxed, the effector is told "Nothing
/// happened."
pub(crate) fn apply_give_recommendation(
    world: &mut World,
    effector_oid: i32,
    effected_oid: i32,
    amount: i32,
) {
    // Java: only players receive recommendations.
    let Some(rec_have) = world
        .objects
        .get_component::<Player>(&effected_oid)
        .map(|p| p.rec_have)
    else {
        return;
    };
    let recommendations_given = if rec_have + amount >= 255 {
        255 - rec_have
    } else {
        amount
    };
    if recommendations_given > 0 {
        if let Some(p) = world.objects.get_component_mut::<Player>(&effected_oid) {
            p.rec_have = clamp_reco(p.rec_have + recommendations_given);
        }
        crate::game_loop::helpers::send_message_to_player(
            world,
            effected_oid,
            &format!("You obtained {recommendations_given} Recommendation(s)."),
        );
        update_user_info(world, effected_oid);
    } else if world
        .objects
        .get_component::<Player>(&effector_oid)
        .is_some()
    {
        send_sm(world, effector_oid, sm_ids::NOTHING_HAPPENED, &[]);
    }
}

/// CT_0 `Recommendations.restart`: a new recommendation day. Clears the
/// list (and its rows unless `AltRecommend`), gives the day's
/// recommendations by level and takes some received ones away, then stamps
/// the day's 13:00.
///
/// Kept from CT_0: `Calendar.set(HOUR_OF_DAY, 13)` leaves the minutes and
/// seconds of "now" in the stamp, so the next login restart can come up to an
/// hour after 13:00.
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
    let hour = now_millis.rem_euclid(MILLIS_PER_DAY) / MILLIS_PER_HOUR;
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

/// CT_0 `Recommendations.check` at login: a character of level 10 or more
/// whose day began more than 24 h ago gets a new day. Only one, however many
/// days it was away (CT_0).
pub(crate) fn check_on_enter_world(world: &mut World, player_oid: i32) {
    let now = commons::util::now_millis();
    if world.cfg.character.alt_recommend
        && let Some(p) = world.objects.get_component_mut::<Player>(&player_oid)
    {
        // CT_0 does not restore the list with `AltRecommend` on.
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

/// Arm the first `RecommendReset` for the next 13:00 UTC (CT_0
/// `DailyResetManager`, `TimeUtil.getNextTime(13, 0)`).
pub(crate) fn schedule_recommend_reset(world: &mut World) {
    let now = commons::util::now_millis();
    let mut delay_ms = RESTART_HOUR * MILLIS_PER_HOUR - now.rem_euclid(MILLIS_PER_DAY);
    if delay_ms < 0 {
        delay_ms += MILLIS_PER_DAY;
    }
    world.scheduler.schedule(
        world.tick + ms_to_ticks(delay_ms),
        ScheduledTask::RecommendReset,
    );
}

/// `ScheduledTask::RecommendReset` → CT_0 `DailyResetManager.resetRecommends`:
/// every online player gets a new day and a `UserInfo`. Offline characters
/// catch up at their next login.
pub(crate) fn handle_recommend_reset(world: &mut World) {
    let now = commons::util::now_millis();
    let online: Vec<i32> = world.in_game_player_oids().collect();
    for oid in online {
        restart(world, oid, now);
        update_user_info(world, oid);
    }
    world.scheduler.schedule(
        world.tick + RECOMMEND_RESET_PERIOD_TICKS,
        ScheduledTask::RecommendReset,
    );
}

/// CT_0 `RequestEvaluate` (`readInt()` target id, ignored — the player's
/// current target decides). Gives one recommendation to the targeted player,
/// once a day per target unless `AltRecommend`.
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

    // `Recommendations.give(target)`.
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
