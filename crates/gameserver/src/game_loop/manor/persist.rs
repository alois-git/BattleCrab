//! Every change of a manor is saved at once, like the adena and items that were
//! paid for it.

use super::castle_owner_clan_id;
use crate::game_loop::helpers::send_sm_bare_to_player;
use crate::world::World;

/// The castle no longer has an owner, so nobody pays for its plans.
pub(crate) fn clear_plans(world: &mut World, castle_id: i32) {
    for next_period in [false, true] {
        world
            .manor
            .set_seed_production(castle_id, next_period, Vec::new());
        world
            .manor
            .set_crop_procure(castle_id, next_period, Vec::new());
    }
    store_manor(world, castle_id);
}

pub(super) fn store_manor(world: &World, castle_id: i32) {
    let mut production = Vec::new();
    let mut procure = Vec::new();
    for next_period in [false, true] {
        production.extend(
            world
                .manor
                .seed_production(castle_id, next_period)
                .iter()
                .map(|sp| crate::db::ManorProductionRow {
                    castle_id,
                    seed_id: sp.seed_id,
                    amount: sp.amount,
                    start_amount: sp.start_amount,
                    price: sp.price,
                    next_period,
                }),
        );
        procure.extend(
            world
                .manor
                .crop_procure(castle_id, next_period)
                .iter()
                .map(|cp| crate::db::ManorProcureRow {
                    castle_id,
                    crop_id: cp.crop_id,
                    amount: cp.amount,
                    start_amount: cp.start_amount,
                    price: cp.price,
                    reward_type: cp.reward_type,
                    next_period,
                }),
        );
    }
    let _ = world.db.send(crate::db::DbCommand::StoreManor {
        castle_id,
        production,
        procure,
    });
}

/// Java's `clanLeader.isOnline()` notification — send `message_id` to the owner
/// clan's leader if they are logged in.
pub(super) fn notify_leader(world: &World, castle_id: i32, message_id: i16) {
    let Some(leader_oid) = castle_owner_clan_id(world, castle_id)
        .and_then(|clan_id| world.clans.get(&clan_id))
        .map(|clan| clan.leader_id)
        .filter(|&oid| oid != 0)
    else {
        return;
    };
    send_sm_bare_to_player(world, leader_oid, message_id);
}
