//! Selecting a target, and what a second click on it does: attack, talk, open a shop.

use crate::game_loop::combat::pvp;
use crate::game_loop::helpers;
use crate::game_loop::helpers::send_npc_html;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::{components, npc};

use crate::game_loop::npc::{npc_template, teleporter, view};

use crate::network::client_packets as cp;
use crate::network::server_packets;
use crate::world::World;

use crate::game_loop::skills::cast::abort_cast;
use crate::model;

/// How close a player must be to talk to an NPC.
pub(crate) const INTERACTION_DISTANCE: f64 = 250.0;
const PET_WINDOW_DISTANCE: f64 = 150.0;

/// Whether the attacker may attack the target without Ctrl. Clicks, normal attacks and
/// harmful skills all use this.
///
/// - Player: the PvP rules decide.
/// - Pet or servitor: the same rules, asked about its owner. Nobody can attack their own
///   summon.
/// - Door: only a castle door during a siege.
/// - NPC: a monster, or a siege tower, flag or guard that the attacker may fight. A monster
///   does not attack other monsters.
pub(crate) fn is_auto_attackable(world: &World, attacker_oid: i32, target_oid: i32) -> bool {
    if world.objects.has_component::<model::Player>(&target_oid) {
        return pvp::is_player_auto_attackable(world, attacker_oid, target_oid);
    }
    if let Some(target_owner) = crate::game_loop::servitor::owner_of(world, target_oid) {
        let attacking_player =
            crate::game_loop::servitor::owner_of(world, attacker_oid).unwrap_or(attacker_oid);
        return pvp::is_player_auto_attackable(world, attacking_player, target_owner);
    }
    if world
        .objects
        .has_component::<model::door::Door>(&target_oid)
    {
        return crate::game_loop::siege::attackable_door(world, attacker_oid, target_oid);
    }
    // Monsters do not attack each other. Without this rule a harmful skill of a monster
    // could hit another one of its faction.
    let attacker_is_wild_monster = npc_template(world, attacker_oid)
        .is_some_and(|t| t.is_monster())
        // A summon may attack monsters.
        && !world
            .objects
            .has_component::<components::summons::ServitorOf>(&attacker_oid)
        && !world
            .objects
            .has_component::<components::summons::PetOf>(&attacker_oid);

    (!attacker_is_wild_monster
        && npc_template(world, target_oid).is_some_and(|t| t.is_auto_attackable()))
        || crate::game_loop::siege::attackable_siege_tower(world, target_oid, attacker_oid)
        || crate::game_loop::siege::attackable_siege_flag(world, target_oid)
        || crate::game_loop::siege::attackable_siege_guard(world, target_oid, attacker_oid)
}

/// Whether an NPC can be attacked with Ctrl. Pets, servitors, monsters and guards always
/// can, a holy artifact never, and all other NPCs only with `AltAttackableNpcs`. Siege
/// towers are handled in [`is_auto_attackable`].
///
/// Skills do not ask this.
pub(crate) fn npc_can_be_attacked(world: &World, target_oid: i32) -> bool {
    if helpers::is_playable(world, target_oid) {
        return true;
    }
    let Some(t) = npc_template(world, target_oid) else {
        return false;
    };
    if t.is_attackable_class() {
        return true;
    }
    match t.type_name.as_str() {
        "ControlTower" | "FlameTower" | "Artefact" => false,
        _ => world.cfg.npc.alt_attackable_npcs,
    }
}

/// Whether the player is close enough to the NPC to talk to it, alive and not sitting. The
/// buttons in the NPC's window are checked with it too.
pub(crate) fn can_interact(world: &World, player_object_id: i32, npc_object_id: i32) -> bool {
    if helpers::is_dead(world, player_object_id) {
        return false;
    }
    // A sitting player cannot talk to anybody and does not walk there either.
    if crate::game_loop::character::sit_stand::is_resting(world, player_object_id) {
        return false;
    }
    crate::geo::distance::within_3d(world, player_object_id, npc_object_id, INTERACTION_DISTANCE)
}

/// Whether the player must walk before a click opens the window of this NPC. For the
/// player's own pet the height does not matter, and a servitor opens from everywhere.
pub(crate) fn is_too_far_to_open(world: &World, player_object_id: i32, npc_object_id: i32) -> bool {
    if crate::game_loop::servitor::owner_of(world, npc_object_id) != Some(player_object_id) {
        return !can_interact(world, player_object_id, npc_object_id);
    }
    crate::game_loop::servitor::summon_type(world, npc_object_id) == 2
        && !crate::geo::distance::within_2d(
            world,
            player_object_id,
            npc_object_id,
            PET_WINDOW_DISTANCE,
        )
}

/// Whether the player has already selected this object. A second click then attacks, talks
/// or opens a shop.
pub(crate) fn is_targeting(world: &World, object_id: i32, other_object_id: i32) -> bool {
    current(world, object_id) == Some(other_object_id)
}

pub(crate) fn handle_action(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::combat::Action::read(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    let shift = pkt.action_id == 1;

    // A spectator, in a stadium or at a Broadcasting Tower, cannot act on what
    // the camera is pointed at.
    if crate::game_loop::space::observation::is_observing(world, object_id)
        || crate::game_loop::olympiad::is_observing(world, object_id)
    {
        helpers::send_sm_and_action_failed(
            world,
            client_id,
            server_packets::sm_ids::OBSERVERS_CANNOT_PARTICIPATE,
            &[],
        );
        return;
    }

    // A feared player cannot click anything.
    if crate::game_loop::abnormal::is_control_blocked(world, object_id) {
        helpers::send_action_failed(world, client_id);
        return;
    }

    // A dead player can still select somebody, but not talk, shop or pick anything up.
    let only_selects = !is_targeting(world, object_id, pkt.object_id)
        && !world
            .objects
            .has_component::<components::commerce::GroundItem>(&pkt.object_id);
    if helpers::is_dead(world, object_id) && !only_selects {
        helpers::send_action_failed(world, client_id);
        return;
    }

    // A taunted player cannot select another NPC, but can still select players and items.
    if let Some(locked) = world
        .objects
        .get_component::<components::combat::LockedTarget>(&object_id)
        .map(|l| l.0)
        && locked != pkt.object_id
        && world.objects.has_component::<npc::Npc>(&pkt.object_id)
    {
        helpers::send_sm_and_action_failed(
            world,
            client_id,
            server_packets::sm_ids::FAILED_TO_CHANGE_ATTACK_TARGET,
            &[],
        );
        return;
    }
    if world
        .objects
        .has_component::<components::commerce::GroundItem>(&pkt.object_id)
    {
        // A click on an item starts a walk to it. A player on a wyvern cannot pick anything
        // up.
        //
        // Mercenary tickets that lie on the ground of a castle can only be picked up by
        // members of the owning clan with the right to hire mercenaries.
        let ticket_refused = (|| {
            let pos = world
                .objects
                .get_component::<components::space::Position>(&pkt.object_id)?;
            let castle_id = world.data.zone_data.siege_castle_at(pos.x, pos.y, pos.z)?;
            let item_id = world
                .objects
                .get_component::<components::commerce::GroundItem>(&pkt.object_id)
                .map(|g| g.item_id)?;
            world.data.mercenary_tickets.of_castle(castle_id, item_id)?;
            let clan_id = world
                .objects
                .get_component::<model::Player>(&object_id)
                .map(|p| p.clan_id)?;
            let owns = clan_id != 0
                && world
                    .clans
                    .get(&clan_id)
                    .is_some_and(|c| c.castle_id == castle_id);
            let privileged = owns
                && crate::game_loop::clans::has_clan_privilege(
                    world,
                    object_id,
                    model::clan::CS_MERCENARIES,
                );
            (!privileged).then_some(())
        })()
        .is_some();
        if ticket_refused {
            helpers::send_sm_and_action_failed(
                world,
                client_id,
                server_packets::sm_ids::YOU_DO_NOT_HAVE_THE_AUTHORITY_TO_CANCEL_MERCENARY_POSITIONING,
                &[],
            );
        } else if !world
            .objects
            .get_component::<model::Player>(&object_id)
            .is_some_and(model::Player::is_flying)
        {
            crate::game_loop::combat::start_pickup_intent(world, object_id, pkt.object_id);
        }
    } else if world
        .objects
        .get_component::<components::player::AdminFlags>(&pkt.object_id)
        .is_some_and(|f| f.untargetable)
    {
        // A GM has made the player impossible to target with `//settargetable`.
        helpers::send_action_failed(world, client_id);
    } else if world.objects.has_component::<model::Player>(&pkt.object_id) {
        // A second click on a player with a private shop opens the shop.
        let already_targeted = is_targeting(world, object_id, pkt.object_id);
        // A buff shop comes first. It looks like a package sale, whose window would be
        // empty.
        if already_targeted
            && pkt.object_id != object_id
            && crate::game_loop::commerce::sell_buffs::on_action(
                world,
                client_id,
                object_id,
                pkt.object_id,
            )
        {
            // The list of buffs has been sent.
        } else if already_targeted
            && pkt.object_id != object_id
            && crate::game_loop::commerce::private_store::is_store_owner(world, pkt.object_id)
        {
            crate::game_loop::commerce::private_store::open_buyer_view(
                world,
                client_id,
                object_id,
                pkt.object_id,
            );
        } else if already_targeted
            && pkt.object_id != object_id
            && crate::game_loop::commerce::private_store::is_buy_store_owner(world, pkt.object_id)
        {
            // In a buy store the player who clicks is the seller.
            crate::game_loop::commerce::private_store::open_seller_view(
                world,
                client_id,
                object_id,
                pkt.object_id,
            );
        } else if already_targeted
            && pkt.object_id != object_id
            && crate::game_loop::commerce::crafting::is_manufacture_owner(world, pkt.object_id)
        {
            crate::game_loop::commerce::crafting::open_sell_list(
                world,
                client_id,
                object_id,
                pkt.object_id,
            );
        } else {
            set_target(world, client_id, object_id, Some(pkt.object_id));
        }
    } else if let Some(npc) = world.objects.get_component::<npc::Npc>(&pkt.object_id) {
        let targetable = npc.template(world).is_none_or(|t| t.targetable);
        if targetable {
            // The last clicked NPC answers the links that carry no NPC id.
            world
                .objects
                .add_components(&object_id, components::player::LastFolkNpc(pkt.object_id));
            // A shift-click shows a GM the admin window of the NPC. Other players see the
            // public view if `AltGameViewNpc` is on.
            let is_gm = world
                .objects
                .get_component::<model::Player>(&object_id)
                .is_some_and(|p| p.is_gm(&world.data));
            if shift && is_gm {
                set_target(world, client_id, object_id, Some(pkt.object_id));
                crate::game_loop::admin::npc_info::send_npc_info(
                    world,
                    client_id,
                    object_id,
                    pkt.object_id,
                );
            } else if shift && world.cfg.npc.alt_game_view_npc {
                set_target(world, client_id, object_id, Some(pkt.object_id));
                view::send_npc_view(world, client_id, pkt.object_id);
            } else {
                let already_targeted = is_targeting(world, object_id, pkt.object_id);
                // The first click selects the NPC, the second attacks or talks. A
                // shift-click only selects.
                if !already_targeted {
                    set_target(world, client_id, object_id, Some(pkt.object_id));
                } else if !shift {
                    interact_with_npc(world, client_id, object_id, pkt.object_id);
                }
            }
        }
    } else if world
        .objects
        .has_component::<model::door::Door>(&pkt.object_id)
    {
        // The first click selects the door, the second attacks it if it is a castle gate
        // during a siege. The difference in height must not be more than 400.
        let already_targeted = is_targeting(world, object_id, pkt.object_id);
        let z_ok = matches!(
            (
                world.objects.get_component::<components::space::Position>(&object_id),
                world.objects.get_component::<components::space::Position>(&pkt.object_id),
            ),
            (Some(a), Some(d)) if (a.z - d.z).abs() < 400
        );
        if already_targeted && !shift && z_ok && is_auto_attackable(world, object_id, pkt.object_id)
        {
            crate::game_loop::combat::start_attack_intent(
                world,
                client_id,
                object_id,
                pkt.object_id,
            );
        } else {
            set_target(world, client_id, object_id, Some(pkt.object_id));
        }
    } else if world
        .objects
        .has_component::<model::static_object::StaticObj>(&pkt.object_id)
    {
        crate::game_loop::space::static_objects::click_static_object(
            world,
            client_id,
            object_id,
            pkt.object_id,
            shift,
        );
    }
    helpers::send_action_failed(world, client_id);
}

/// `RequestTargetCanceld`: the player gives up the target, usually with Esc. If the player
/// is casting and has no target, the cast is aborted instead. An attack on the target ends
/// too.
pub(crate) fn handle_request_target_canceld(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::combat::RequestTargetCanceld::read(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    if world
        .objects
        .has_component::<components::combat::LockedTarget>(&object_id)
    {
        helpers::send_sm_and_action_failed(
            world,
            client_id,
            server_packets::sm_ids::FAILED_TO_CHANGE_ATTACK_TARGET,
            &[],
        );
        return;
    }
    let has_target = current(world, object_id).is_some();
    if pkt.unselect == 0
        && !has_target
        && world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
    {
        abort_cast(world, object_id);
        return;
    }
    if !has_target {
        return;
    }
    if matches!(
        world
            .objects
            .get_component::<components::combat::Intent>(&object_id),
        Some(components::combat::Intent(
            crate::model::PlayerIntent::Attack { .. }
        ))
    ) {
        world
            .objects
            .remove_component::<components::combat::Intent>(&object_id);
    }
    set_target(world, client_id, object_id, None);
}

/// What `set_target` needs to know about a new target.
struct TargetInfo {
    z: i32,
    max_hp: i32,
    cur_hp: i32,
    /// The color of the name in `MyTargetSelected`. It shows the level difference of a
    /// target that can be attacked.
    color: i16,
    is_npc: bool,
    heading: i32,
    x: i32,
    y: i32,
}

fn target_info(world: &World, viewer_level: i32, target_id: i32) -> Option<TargetInfo> {
    if world
        .objects
        .get_component::<model::Player>(&target_id)
        .is_some()
    {
        let pos = world
            .objects
            .get_component::<components::space::Position>(&target_id)?;
        let vitals = world
            .objects
            .get_component::<components::stats::Vitals>(&target_id)?;
        return Some(TargetInfo {
            z: pos.z,
            max_hp: vitals.max_hp,
            cur_hp: vitals.cur_hp as i32,
            color: 0,
            is_npc: false,
            heading: pos.heading,
            x: pos.x,
            y: pos.y,
        });
    }
    if let Some(door) = world.objects.get_component::<model::door::Door>(&target_id) {
        // A door shows its HP like an NPC.
        let pos = world
            .objects
            .get_component::<components::space::Position>(&target_id)?;
        let max_hp = world
            .data
            .door_data
            .get(door.door_id)
            .map(|t| t.hp_max)
            .unwrap_or(1);
        return Some(TargetInfo {
            z: pos.z,
            max_hp,
            cur_hp: door.current_hp,
            color: 0,
            is_npc: true,
            heading: pos.heading,
            x: pos.x,
            y: pos.y,
        });
    }
    if world
        .objects
        .has_component::<model::static_object::StaticObj>(&target_id)
    {
        // A town map, throne or signboard has no HP and never moves.
        let pos = world
            .objects
            .get_component::<components::space::Position>(&target_id)?;
        return Some(TargetInfo {
            z: pos.z,
            max_hp: 0,
            cur_hp: 0,
            color: 0,
            is_npc: true,
            heading: pos.heading,
            x: pos.x,
            y: pos.y,
        });
    }
    let npc = world.objects.get_component::<npc::Npc>(&target_id)?;
    let pos = world
        .objects
        .get_component::<components::space::Position>(&target_id)?;
    let vitals = world
        .objects
        .get_component::<components::stats::Vitals>(&target_id)?;
    let t = npc.template(world)?;
    Some(TargetInfo {
        z: pos.z,
        max_hp: vitals.max_hp,
        cur_hp: vitals.cur_hp as i32,
        color: if t.is_auto_attackable() {
            (viewer_level - t.level) as i16
        } else {
            0
        },
        is_npc: true,
        heading: pos.heading,
        x: pos.x,
        y: pos.y,
    })
}

/// Selects a target for the player, or none, and tells the clients.
pub(crate) fn set_target(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    new_target: Option<i32>,
) {
    let Some(player) = world.objects.get_component::<model::Player>(&object_id) else {
        return;
    };
    let previous = current(world, object_id);
    if previous == new_target {
        return;
    }
    let viewer_level = player.level;

    let Some(ppos) = maybe_position(world, object_id) else {
        return;
    };
    // `/target` must not find anybody far above or below.
    let new_target = new_target.filter(|&t| {
        target_info(world, viewer_level, t)
            .map(|i| (i.z - ppos.z).abs() <= 1000)
            .unwrap_or(false)
    });
    if previous == new_target {
        return;
    }

    let (px, py, pz) = (ppos.x, ppos.y, ppos.z);
    if let Some(t) = new_target {
        let Some(info) = target_info(world, viewer_level, t) else {
            return;
        };
        // Only for NPCs.
        if info.is_npc {
            helpers::send_to_client(
                world,
                client_id,
                server_packets::validate_location(t, info.x, info.y, info.z, info.heading),
            );
        }
        helpers::send_to_client(
            world,
            client_id,
            server_packets::my_target_selected(t, info.color),
        );
        helpers::send_to_client(
            world,
            client_id,
            server_packets::status_update(
                t,
                &[
                    (server_packets::status_update_type::MAX_HP, info.max_hp),
                    (server_packets::status_update_type::CUR_HP, info.cur_hp),
                ],
            ),
        );
        broadcast::broadcast_to_others(
            world,
            object_id,
            &server_packets::target_selected(object_id, t, px, py, pz),
        );
    } else {
        // The player's own client also needs this packet, or it keeps showing the target.
        let pkt = server_packets::target_unselected(object_id, px, py, pz);
        helpers::send_to_client(world, client_id, pkt.clone());
        broadcast::broadcast_to_others(world, object_id, &pkt);
    }

    set_ref(world, object_id, new_target);
}

/// The server takes the target away, for example because it has logged out or is out of
/// sight. The player's client is told as well.
///
/// Call this before the target's `DeleteObject`. Otherwise the client selects the object
/// again when it comes back.
pub(crate) fn drop_target_notify(world: &mut World, holder_object_id: i32) {
    if current(world, holder_object_id).is_none() {
        return;
    }
    set_ref(world, holder_object_id, None);
    let Some(pos) = maybe_position(world, holder_object_id) else {
        return;
    };
    let pkt = server_packets::target_unselected(holder_object_id, pos.x, pos.y, pos.z);
    helpers::send_to_player(world, holder_object_id, pkt.clone());
    broadcast::broadcast_to_others(world, holder_object_id, &pkt);
}

/// Takes this object away as the target of every player who has it selected, except the
/// object itself. It is used when a corpse disappears, an NPC teleports or a GM becomes
/// invisible.
///
/// Call this before the object's `DeleteObject`, see [`drop_target_notify`].
pub(crate) fn release_target_holders(world: &mut World, object_id: i32) {
    let mut holders: Vec<i32> = Vec::new();
    world
        .objects
        .for_each_mut::<(&model::Player, &components::combat::TargetRef)>(|(p, t)| {
            if t.0 == Some(object_id) && p.object_id != object_id {
                holders.push(p.object_id);
            }
        });
    for holder_oid in holders {
        drop_target_notify(world, holder_oid);
    }
}

/// A second click on the selected NPC. A monster is attacked, any other NPC opens its
/// window. If the NPC is too far away, the player first walks there, and this function runs
/// again on arrival.
pub(crate) fn interact_with_npc(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    npc_object_id: i32,
) {
    if world
        .objects
        .get_component::<model::Player>(&object_id)
        .is_none()
    {
        return;
    }
    // A click on one's own summon opens its status window. A pet farther than 150 units is
    // walked to first, a servitor is not. The Sin Eater also says something.
    if crate::game_loop::servitor::owner_of(world, npc_object_id) == Some(object_id) {
        let summon_type = crate::game_loop::servitor::summon_type(world, npc_object_id);
        if is_too_far_to_open(world, object_id, npc_object_id) {
            crate::game_loop::combat::start_interact_intent(world, object_id, npc_object_id);
            return;
        }
        helpers::send_to_player(
            world,
            object_id,
            crate::network::server_packets::pet_status_show(summon_type),
        );
        crate::scripts::sin_eater::on_summon_talk(world, npc_object_id);
        return;
    }
    let Some(npc) = world.objects.get_component::<npc::Npc>(&npc_object_id) else {
        return;
    };
    let Some(t) = npc.template(world) else { return };
    // A siege guard is attacked by a click, not talked to, if the player is an attacker.
    // The same is true for another player's summon if its owner can be attacked.
    let is_attackable_summon = crate::game_loop::servitor::owner_of(world, npc_object_id).is_some()
        && is_auto_attackable(world, object_id, npc_object_id);
    if t.is_auto_attackable()
        || is_attackable_summon
        || crate::game_loop::siege::attackable_siege_guard(world, npc_object_id, object_id)
    {
        let dead = helpers::is_dead(world, object_id);
        if !dead {
            crate::game_loop::combat::start_attack_intent(
                world,
                client_id,
                object_id,
                npc_object_id,
            );
        }
        return;
    }
    if is_too_far_to_open(world, object_id, npc_object_id) {
        crate::game_loop::combat::start_interact_intent(world, object_id, npc_object_id);
        return;
    }
    let npc_id = t.id;
    // A quest or script may answer the first talk to an NPC. The normal window then does
    // not open, not even an empty one.
    if crate::game_loop::quests::notify_first_talk(
        world,
        client_id,
        object_id,
        npc_object_id,
        npc_id,
    ) {
        return;
    }
    show_chat_window(world, client_id, npc_object_id, 0);
}

/// Shows the page `<id>-pk.htm` to a player with karma. Returns whether the NPC refuses
/// the player.
pub(crate) fn refuse_chaotic_player(world: &World, client_id: u32, npc_object_id: i32) -> bool {
    let has_karma = world
        .player_oid(client_id)
        .and_then(|player| world.objects.get_component::<model::Player>(&player))
        .is_some_and(|p| p.karma > 0);
    if !has_karma {
        return false;
    }
    let Some(html) = refusal_page_for_chaotic(world, client_id, npc_object_id) else {
        return false;
    };
    send_npc_html(world, client_id, npc_object_id, &html);
    helpers::send_action_failed(world, client_id);
    true
}

/// The page with which an NPC refuses players with karma. Settings decide which kinds of
/// NPC refuse them. An NPC without such a page serves everyone, for example Tyra in the Dark
/// Forest (C4 `merchant_for_chaotic`).
pub(crate) fn refusal_page_for_chaotic(
    world: &World,
    client_id: u32,
    npc_object_id: i32,
) -> Option<String> {
    let npc = world.objects.get_component::<npc::Npc>(&npc_object_id)?;
    let template = npc.template(world)?;
    let cfg = &world.cfg.character;
    let folder = match template.type_name.as_str() {
        "Merchant" if !cfg.alt_karma_player_can_shop => "merchant",
        "Teleporter" if !cfg.alt_karma_player_can_use_gk => "teleporter",
        "Warehouse" if !cfg.alt_karma_player_can_use_warehouse => "warehouse",
        "Fisherman" if !cfg.alt_karma_player_can_shop => "fisherman",
        _ => return None,
    };
    let path = format!(
        "{}data/html/{folder}/{}-pk.htm",
        world.data.root, template.id
    );
    crate::data::htm_cache::read_htm_for_client(world, client_id, path)
        .map(|html| html.replace("%objectId%", &npc_object_id.to_string()))
}

/// Shows a page of an NPC. Page 0 is the first one (`<id>.htm`), and page N is
/// `<id>-<N>.htm`, which the `Chat N` buttons open. Some NPCs refuse players with karma.
pub(crate) fn show_chat_window(world: &mut World, client_id: u32, npc_object_id: i32, value: i32) {
    let Some(npc) = world.objects.get_component::<npc::Npc>(&npc_object_id) else {
        return;
    };
    let Some(t) = npc.template(world) else { return };
    if !t.talkable {
        return;
    }
    let viewer_oid = match world.clients.get(&client_id) {
        Some(crate::session::ClientSession::InGame(s)) => s.player_object_id(),
        _ => 0,
    };
    // The priests of Dawn and Dusk have windows of their own.
    if crate::game_loop::seven_signs::priests::show_chat_window(
        world,
        client_id,
        viewer_oid,
        npc_object_id,
    ) {
        return;
    }
    if refuse_chaotic_player(world, client_id, npc_object_id) {
        return;
    }
    if crate::game_loop::npc::doorman::is_doorman(world, npc_object_id) {
        crate::game_loop::npc::doorman::show_chat_window(
            world,
            client_id,
            viewer_oid,
            npc_object_id,
        );
        return;
    }
    if value == 0
        && crate::game_loop::npc::clan_hall::show_chat_window(
            world,
            client_id,
            viewer_oid,
            npc_object_id,
        )
    {
        return;
    }
    use crate::game_loop::seven_signs::npc_pages;
    let seven_signs_page = npc_pages::landing_page(world, viewer_oid, t.id, value);
    // These NPCs are driven entirely by their own script windows.
    if matches!(t.id, 31093..=31094 | 31172..=31201 | 31239..=31254) {
        return;
    }
    if value == 0
        && crate::game_loop::olympiad::manager::show_first_page(
            world,
            client_id,
            viewer_oid,
            npc_object_id,
        )
    {
        return;
    }
    // A gatekeeper in a castle has three first pages: one for the owning clan, one while a
    // siege is running, and one for everyone else.
    if t.type_name == "Teleporter"
        && value == 0
        && let Some(file) = teleporter::castle_landing_page(world, npc_object_id, viewer_oid)
    {
        teleporter::send_teleporter_html(world, client_id, npc_object_id, &file);
        return;
    }
    let html = match seven_signs_page {
        Some(file) => crate::data::htm_cache::read_htm_for_client(
            world,
            client_id,
            format!("{}{file}", world.data.root),
        ),
        None => load_chat_window_html(world, client_id, &t.type_name, t.id, value),
    };
    let html = html
        .unwrap_or_else(|| "<html><body>My Text is missing:<br></body></html>".to_string())
        .replace("%npcname%", &t.name)
        .replace("%objectId%", &npc_object_id.to_string())
        .replace(
            "%festivalMins%",
            &crate::game_loop::seven_signs::festival::guide::next_registration_text(world),
        );
    send_npc_html(world, client_id, npc_object_id, &html);
}

/// The folder of `data/html/` that holds the pages of this NPC type. `None`
/// for the types that use `default/`.
pub(crate) fn own_html_folder(npc_type: &str) -> Option<&'static str> {
    match npc_type {
        "Merchant" => Some("merchant"),
        "Fisherman" => Some("fisherman"),
        "Teleporter" | "DungeonGatekeeper" => Some("teleporter"),
        "Warehouse" => Some("warehouse"),
        "Guard" => Some("guard"),
        "PetManager" => Some("petmanager"),
        "Trainer" => Some("trainer"),
        "Adventurer" => Some("adventurer_guildsman"),
        t if t.starts_with("VillageMaster") => Some("villagemaster"),
        _ => None,
    }
}

/// The text of an NPC page. Special types of NPC, such as merchants, have a folder of their
/// own. All others use `data/html/default/`, with `npcdefault.htm` for a missing page.
fn load_chat_window_html(
    world: &World,
    client_id: u32,
    type_name: &str,
    npc_id: i32,
    value: i32,
) -> Option<String> {
    let root = &world.data.root;
    let pom = if value == 0 {
        npc_id.to_string()
    } else {
        format!("{npc_id}-{value}")
    };
    let read = |p: String| crate::data::htm_cache::read_htm_for_client(world, client_id, p);
    match own_html_folder(type_name) {
        Some(folder) => read(format!("{root}data/html/{folder}/{pom}.htm")),
        None => read(format!("{root}data/html/default/{pom}.htm"))
            .or_else(|| read(format!("{root}data/html/npcdefault.htm"))),
    }
}

/// The object id this creature currently has selected, if any.
pub(crate) fn current(world: &World, object_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<components::combat::TargetRef>(&object_id)
        .and_then(|t| t.0)
}

/// Changes the stored target without telling any client. Otherwise use [`set_target`] or
/// [`drop_target_notify`].
pub(in crate::game_loop) fn set_ref(world: &mut World, object_id: i32, new_target: Option<i32>) {
    if let Some(t) = world
        .objects
        .get_component_mut::<components::combat::TargetRef>(&object_id)
    {
        t.0 = new_target;
    }
}

/// The current target, if it is a player.
pub(crate) fn current_player(world: &World, object_id: i32) -> Option<i32> {
    current(world, object_id).filter(|oid| world.objects.has_component::<model::Player>(oid))
}

/// The current target, but only when it is an NPC.
pub(crate) fn current_npc(world: &World, object_id: i32) -> Option<i32> {
    current(world, object_id).filter(|oid| world.objects.has_component::<npc::Npc>(oid))
}
