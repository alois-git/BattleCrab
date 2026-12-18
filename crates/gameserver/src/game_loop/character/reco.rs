//! The recommendation ("vote") system: recommending another player
//! (`RequestVoteNew`), the over-time grant of recommendations-to-give
//! (`RecoGiveTask`), and the daily reset (`DailyTaskManager.resetRecommends`).
//!
//! Recommendation counts live on the `Player` component (`rec_have`/`rec_left`)
//! and are persisted in `character_reco_bonus` by the memory-first autosave; see
//! `db::load_reco_bonus` / `store_player_tx` / `create_character`.

use crate::game_loop::helpers::send_sm_to_player as send_sm;
use crate::model::Player;
use crate::network::server_packets::sm_ids;
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// Java `RecoGiveTask` initial delay: 2 h (`scheduleAtFixedRate(…, 7_200_000,
/// …)`), in 100 ms ticks.
pub(crate) const RECO_GIVE_INITIAL_DELAY: u64 = 72_000;
/// Java `RecoGiveTask` period: 1 h (`…, 3_600_000`), in 100 ms ticks.
const RECO_GIVE_PERIOD: u64 = 36_000;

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

/// `ScheduledTask::RecoGive` — Java `RecoGiveTask.run`. Hands out 10
/// recommendations-to-give on the first firing (2 h online), then 1 each
/// subsequent hour, and reschedules itself while the player stays online.
pub(crate) fn handle_reco_give(world: &mut World, player_object_id: i32, seq: u64) {
    // Stale (logged out, or relogged with a fresh seq) → no-op, cancelling the
    // per-session fixed-rate task.
    let Some(p) = world.objects.get_component::<Player>(&player_object_id) else {
        return;
    };
    if p.reco_give_seq != seq {
        return;
    }

    let reco_to_give = {
        let p = world
            .objects
            .get_component_mut::<Player>(&player_object_id)
            .expect("checked");
        // 10 to give out after 2 h logged in, then 1 more every hour.
        let amount = if !p.reco_two_hours_given {
            p.reco_two_hours_given = true;
            10
        } else {
            1
        };
        p.rec_left = clamp_reco(p.rec_left + amount);
        amount
    };

    crate::game_loop::helpers::send_message_to_player(
        world,
        player_object_id,
        &format!("You obtained {reco_to_give} Recommendation(s)."),
    );
    update_user_info(world, player_object_id);

    world.scheduler.schedule(
        world.tick + RECO_GIVE_PERIOD,
        ScheduledTask::RecoGive {
            player_object_id,
            seq,
        },
    );
}

/// Start the per-player `RecoGiveTask` at enter-world (Java `restore` →
/// `startRecoGiveTask`). A fresh `reco_give_seq` invalidates any task left over
/// from a previous session on this object id.
pub(crate) fn start_reco_give_task(world: &mut World, player_object_id: i32) {
    let seq = world.next_reco_give_seq();
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_object_id) {
        p.reco_give_seq = seq;
    }
    world.scheduler.schedule(
        world.tick + RECO_GIVE_INITIAL_DELAY,
        ScheduledTask::RecoGive {
            player_object_id,
            seq,
        },
    );
}

/// Java `DailyTaskManager.resetRecommends`: zero rec_left and decay rec_have for
/// online players (in memory, plus a packet refresh) and offline characters (via
/// a DB command). One sub-step of the daily reset (`daily_tasks`).
pub(crate) fn reset_recommends(world: &mut World) {
    // Offline population (Java's two UPDATE statements).
    let _ = world.db.send(crate::db::DbCommand::ResetRecommends);

    // Online players: `setRecomLeft(0)`, `setRecomHave(rec_have - 20)`, then
    // ExVoteSystemInfo + broadcastUserInfo.
    let online: Vec<i32> = world.in_game_player_oids().collect();
    for oid in online {
        if let Some(p) = world.objects.get_component_mut::<Player>(&oid) {
            p.rec_left = 0;
            p.rec_have = clamp_reco(p.rec_have - 20);
        }
        super::player_info::broadcast_user_info(world, oid);
    }
}

/// CT_0 `RequestEvaluate` (`readInt()` target id, ignored — the player's
/// current target decides). Gives one recommendation to the targeted player.
///
/// CT_0's per-day `Recommendations.canGive` list (`THAT_CHARACTER_HAS_ALREADY_BEEN_RECOMMENDED`)
/// is not tracked by the port, so the same player can be recommended more
/// than once per day while `rec_left` lasts.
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

    // `Recommendations.give(target)`.
    if let Some(t) = world.objects.get_component_mut::<Player>(&target) {
        t.rec_have = clamp_reco(t.rec_have + 1);
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&player) {
        p.rec_left = clamp_reco(p.rec_left - 1);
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
