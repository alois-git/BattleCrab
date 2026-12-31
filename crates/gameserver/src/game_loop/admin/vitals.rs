//! Commands about life and death: heal, resurrect, kill, and setting HP, MP or CP.

use crate::game_loop::admin::{find_online_player, target_player};
use crate::game_loop::combat::{death, target};
use crate::game_loop::helpers::{nth_arg, send_message, send_sm_bare_to_client};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::region_cell_of;
use crate::model::Player;
use crate::model::components::stats::{PlayerVitals, Vitals};
use crate::model::npc::Npc;
use crate::network::server_packets::{self, status_update_type as sut};
use crate::world::World;

/// `//heal [name|radius]`: fills the HP and MP, and the CP of players. Without an argument
/// it is the target or the GM, and with a radius every player and NPC in it. The dead stay
/// dead.
pub(super) fn admin_heal(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let mut obj = target::current(world, object_id);
    if let Some(&arg) = args.first() {
        if let Some(named) = find_online_player(world, arg) {
            obj = Some(named);
        } else if let Ok(radius) = arg.parse::<i32>() {
            for oid in super::creatures_in_range(world, object_id, radius, true, true) {
                heal_creature(world, oid);
            }
            send_message(
                world,
                client_id,
                &format!("Healed within {radius} unit radius."),
            );
            return;
        }
        // Any other text: the target or the GM.
    }
    let target = obj.unwrap_or(object_id);
    if world.objects.has_component::<Vitals>(&target) {
        heal_creature(world, target);
    } else {
        send_sm_bare_to_client(world, client_id, server_packets::sm_ids::INVALID_TARGET);
    }
}

/// Fills the HP, MP and CP of one living creature. The community board uses this too.
pub(crate) fn heal_creature(world: &mut World, target: i32) {
    if super::helpers::is_dead(world, target) {
        return;
    }
    let is_player = world.objects.has_component::<Player>(&target);
    let (max_hp, max_mp) = {
        let Some(v) = world.objects.get_component_mut::<Vitals>(&target) else {
            return;
        };
        v.cur_hp = v.max_hp as f64;
        v.cur_mp = v.max_mp as f64;
        (v.max_hp, v.max_mp)
    };
    let mut updates = vec![(sut::CUR_HP, max_hp), (sut::CUR_MP, max_mp)];
    if is_player && let Some(pv) = world.objects.get_component_mut::<PlayerVitals>(&target) {
        pv.cur_cp = pv.max_cp as f64;
        updates.push((sut::CUR_CP, pv.max_cp));
    }
    let packet = server_packets::status_update(target, &updates);
    if is_player {
        super::helpers::send_to_player(world, target, packet);
        super::party::notify_party_vitals(world, target);
    } else {
        broadcast::broadcast_from(world, target, &packet);
    }
}

/// `//res [name|radius]`: resurrects the target, whatever it is, or the GM, a named player,
/// or all players in the radius.
pub(super) fn admin_res(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    if let Some(arg) = args.first() {
        if let Some(named) = find_online_player(world, arg) {
            res_creature(world, named);
            return;
        }
        let Some(radius) = arg.parse::<i32>().ok() else {
            send_message(world, client_id, "Enter a valid player name or radius.");
            return;
        };
        for oid in super::creatures_in_range(world, object_id, radius, true, false) {
            res_creature(world, oid);
        }
        send_message(
            world,
            client_id,
            &format!("Resurrected all players within a {radius} unit radius."),
        );
        return;
    }
    let target = target::current(world, object_id).unwrap_or(object_id);
    res_creature(world, target);
}

/// `//res_monster [radius]`: brings the selected NPC back to life, or all NPCs in the
/// radius.
pub(super) fn admin_res_monster(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    if let Some(radius) = nth_arg::<i32>(args, 0) {
        for oid in super::creatures_in_range(world, object_id, radius, false, true) {
            res_creature(world, oid);
        }
        send_message(
            world,
            client_id,
            &format!("Resurrected all non-players within a {radius} unit radius."),
        );
        return;
    }
    let Some(target) =
        target::current(world, object_id).filter(|oid| world.objects.has_component::<Npc>(oid))
    else {
        send_sm_bare_to_client(world, client_id, server_packets::sm_ids::INVALID_TARGET);
        return;
    };
    res_creature(world, target);
}

/// Brings one creature back to life with full HP. A player gets back all XP that the death
/// cost. The body of an NPC does not disappear any more.
pub(super) fn res_creature(world: &mut World, target: i32) {
    if !world
        .objects
        .get_component::<Vitals>(&target)
        .is_some_and(|v| v.dead)
    {
        return;
    }
    if world.objects.has_component::<Player>(&target) {
        death::do_revive_with(world, target, 100, 100, 100, 100.0);
        full_restore(world, target);
    } else if let Some(owner) = crate::game_loop::servitor::owner_of(world, target) {
        death::revive_pet(world, owner, target, 0.0, 100, 100);
    } else if world.objects.has_component::<Npc>(&target)
        && let Some(region) = region_cell_of(world, target)
    {
        let max_hp = {
            let Some(v) = world.objects.get_component_mut::<Vitals>(&target) else {
                return;
            };
            v.dead = false;
            v.cur_hp = v.max_hp as f64;
            v.max_hp
        };
        crate::game_loop::boss_respawn::on_boss_revived(world, target);
        broadcast::broadcast_near_region(world, region, &server_packets::revive(target));
        broadcast::broadcast_near_region(
            world,
            region,
            &server_packets::status_update(target, &[(sut::MAX_HP, max_hp), (sut::CUR_HP, max_hp)]),
        );
    }
}

/// Fills HP, MP and CP of a player, also of a dead one. For `//heal` and `//res`.
fn full_restore(world: &mut World, target: i32) {
    let updates = {
        let Some((mut vitals, mut pvitals)) = world
            .objects
            .get_many_mut::<(&mut Vitals, &mut PlayerVitals)>(&target)
        else {
            return;
        };
        vitals.cur_hp = vitals.max_hp as f64;
        vitals.cur_mp = vitals.max_mp as f64;
        vitals.dead = false;
        pvitals.cur_cp = pvitals.max_cp as f64;
        [
            (sut::CUR_HP, vitals.max_hp),
            (sut::CUR_MP, vitals.max_mp),
            (sut::CUR_CP, pvitals.max_cp),
        ]
    };
    let packet = server_packets::status_update(target, &updates);
    super::helpers::send_to_player(world, target, packet);
    super::party::notify_party_vitals(world, target);
}

#[derive(Clone, Copy)]
pub(super) enum Vital {
    Hp,
    Mp,
    Cp,
}

/// `//set_hp`, `//set_mp` and `//set_cp <n>`: sets a value of the target or the GM, at most
/// its maximum.
pub(super) fn set_vital(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    vital: Vital,
    args: &[&str],
) {
    let Some(value) = nth_arg::<f64>(args, 0) else {
        send_message(world, client_id, "Usage: //set_hp <value>");
        return;
    };
    let target = match vital {
        Vital::Hp | Vital::Mp => target::current(world, object_id)
            .filter(|target| world.objects.has_component::<Vitals>(target))
            .unwrap_or(object_id),
        Vital::Cp => target_player(world, object_id),
    };
    if crate::game_loop::helpers::is_dead(world, target) {
        send_message(world, client_id, "The target is dead. Use //res first.");
        return;
    }
    let is_player = world.objects.has_component::<Player>(&target);
    let update = {
        match vital {
            Vital::Hp | Vital::Mp => {
                let Some(v) = world.objects.get_component_mut::<Vitals>(&target) else {
                    return;
                };
                match vital {
                    Vital::Hp => {
                        // Only `//kill` kills.
                        v.cur_hp = value.clamp(1.0, v.max_hp as f64);
                        (sut::CUR_HP, v.cur_hp as i32)
                    }
                    _ => {
                        v.cur_mp = value.clamp(0.0, v.max_mp as f64);
                        (sut::CUR_MP, v.cur_mp as i32)
                    }
                }
            }
            Vital::Cp => {
                let Some(pv) = world.objects.get_component_mut::<PlayerVitals>(&target) else {
                    return;
                };
                pv.cur_cp = value.clamp(0.0, pv.max_cp as f64);
                (sut::CUR_CP, pv.cur_cp as i32)
            }
        }
    };
    let packet = server_packets::status_update(target, &[update]);
    if is_player {
        super::helpers::send_to_player(world, target, packet);
        super::party::notify_party_vitals(world, target);
    } else {
        broadcast::broadcast_from(world, target, &packet);
    }
}

/// `//kill [name|radius]`: kills the target, the named player, or everything in the radius.
/// `//kill_monster` spares players.
pub(super) fn admin_kill(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
    monster: bool,
) {
    if let Some(arg) = args.first() {
        if !monster && let Some(named) = find_online_player(world, arg) {
            // With a radius it kills the players around the named one.
            if let Some(radius) = nth_arg::<i32>(args, 1) {
                for oid in super::creatures_in_range(world, named, radius, true, false) {
                    kill_creature(world, oid, object_id);
                }
                send_message(
                    world,
                    client_id,
                    &format!("Killed all characters within a {radius} unit radius."),
                );
                return;
            }
            kill_creature(world, named, object_id);
            return;
        }
        let Some(radius) = arg.parse::<i32>().ok() else {
            send_message(
                world,
                client_id,
                if monster {
                    "Usage: //kill_monster <radius>"
                } else {
                    "Usage: //kill <player_name | radius>"
                },
            );
            return;
        };
        for oid in super::creatures_in_range(world, object_id, radius, !monster, true) {
            kill_creature(world, oid, object_id);
        }
        send_message(
            world,
            client_id,
            &format!("Killed all characters within a {radius} unit radius."),
        );
        return;
    }
    let Some(target) = target::current(world, object_id) else {
        send_sm_bare_to_client(world, client_id, server_packets::sm_ids::INVALID_TARGET);
        return;
    };
    if monster && world.objects.has_component::<Player>(&target) {
        send_sm_bare_to_client(world, client_id, server_packets::sm_ids::INVALID_TARGET);
        return;
    }
    kill_creature(world, target, object_id);
}

/// Kills a creature with a hit that is stronger than its HP. It must be real damage,
/// because the drop and the experience go to those who have hurt the monster. A player with
/// `//invul` survives.
fn kill_creature(world: &mut World, target: i32, killer_oid: i32) {
    use crate::game_loop::combat::apply_physical_damage;

    if world.objects.has_component::<Player>(&target) {
        // A buff that makes the player invulnerable must go first. GMs keep theirs.
        let target_is_gm = world
            .objects
            .get_component::<Player>(&target)
            .is_some_and(|p| p.is_gm(&world.data));
        if !target_is_gm {
            crate::game_loop::skills::effects::expire_buffs_where(world, target, |_, _| true);
        }
        let Some(max_hp) = world
            .objects
            .get_component::<Vitals>(&target)
            .map(|v| v.max_hp)
        else {
            return;
        };
        let max_cp = world
            .objects
            .get_component::<PlayerVitals>(&target)
            .map_or(0, |v| v.max_cp);
        let lethal = f64::from(max_hp) + f64::from(max_cp) + 1.0;
        apply_physical_damage(world, killer_oid, target, lethal, false, false);
    } else if world.objects.has_component::<Npc>(&target) {
        let Some(max_hp) = world
            .objects
            .get_component::<Vitals>(&target)
            .map(|v| v.max_hp)
        else {
            return;
        };
        let champion = world.cfg.champion.enable
            && world
                .objects
                .get_component::<Npc>(&target)
                .is_some_and(|n| n.champion);
        let lethal = if champion {
            f64::from(max_hp) * f64::from(world.cfg.champion.hp) + 1.0
        } else {
            f64::from(max_hp) + 1.0
        };
        apply_physical_damage(world, killer_oid, target, lethal, false, false);
    }
}
