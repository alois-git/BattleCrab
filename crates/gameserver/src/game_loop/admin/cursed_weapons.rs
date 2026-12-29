//! The `//cw_*` commands for cursed weapons: information, reload, go to, give and remove.
//! How the weapons drop and how their time ends is in
//! [`crate::game_loop::items::cursed_weapon`].

use crate::db::DbCommand;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::{send_message, send_to_client};
use crate::model::Player;
use crate::model::components::space::Position;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

use crate::game_loop::character::inventory::send_inventory_item_list;
use crate::game_loop::combat::pvp::get_karma_and_pk;
use crate::game_loop::combat::target;
pub(crate) use commons::util::now_millis;

/// Stores who holds this weapon.
pub(crate) fn save_data(world: &World, idx: usize) {
    let cw = &world.cursed_weapons[idx];
    let _ = world.db.send(DbCommand::StoreCursedWeapon {
        item_id: cw.item_id,
        char_id: cw.player_id,
        karma: cw.player_karma,
        pk_kills: cw.player_pk_kills,
        nb_kills: cw.nb_kills,
        end_time: cw.end_time,
    });
}

/// The index of the cursed weapon with this item id.
pub(crate) fn idx_by_item(world: &World, item_id: i32) -> Option<usize> {
    world
        .cursed_weapons
        .iter()
        .position(|cw| cw.item_id == item_id)
}

fn resolve(world: &World, arg: &str) -> Option<usize> {
    if arg.chars().all(|c| c.is_ascii_digit()) {
        let id: i32 = arg.parse().ok()?;
        world.cursed_weapons.iter().position(|cw| cw.item_id == id)
    } else {
        let needle = arg.replace('_', " ").to_ascii_lowercase();
        world
            .cursed_weapons
            .iter()
            .position(|cw| cw.name.to_ascii_lowercase().contains(&needle))
    }
}

/// `//cw_info`: writes the state of all cursed weapons into the chat.
pub(super) fn admin_cw_info(world: &mut World, client_id: u32) {
    send_message(world, client_id, "====== Cursed Weapons: ======");
    let now = now_millis();
    let lines: Vec<String> = {
        let mut out = Vec::new();
        for cw in &world.cursed_weapons {
            out.push(format!("> {} ({})", cw.name, cw.item_id));
            if cw.is_activated {
                let holder = world
                    .objects
                    .get_component::<Player>(&cw.player_id)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| "null".to_string());
                out.push(format!("  Player holding: {holder}"));
                out.push(format!("    Player Karma: {}", cw.player_karma));
                out.push(format!(
                    "    Time Remaining: {} min.",
                    cw.time_left(now) / 60000
                ));
                out.push(format!("    Kills : {}", cw.nb_kills));
            } else if cw.is_dropped {
                out.push("  Lying on the ground.".to_string());
                out.push(format!(
                    "    Time Remaining: {} min.",
                    cw.time_left(now) / 60000
                ));
                out.push(format!("    Kills : {}", cw.nb_kills));
            } else {
                out.push("  Don't exist in the world.".to_string());
            }
            out.push(String::new()); // marks the EMPTY_3 divider slot
        }
        out
    };
    for line in lines {
        if line.is_empty() {
            send_to_client(
                world,
                client_id,
                server_packets::system_message_with(sm_ids::EMPTY_3, &[]),
            );
        } else {
            send_message(world, client_id, &line);
        }
    }
}

/// `//cw_info_menu`: shows the same as a page with buttons.
pub(super) fn admin_cw_info_menu(world: &mut World, client_id: u32) {
    let now = now_millis();
    let mut body = String::new();
    for cw in &world.cursed_weapons {
        body.push_str(&format!(
            "<table width=270><tr><td>Name:</td><td>{}</td></tr>",
            cw.name
        ));
        if cw.is_activated {
            let holder = world
                .objects
                .get_component::<Player>(&cw.player_id)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "null".to_string());
            body.push_str(&format!("<tr><td>Weilder:</td><td>{holder}</td></tr>"));
            body.push_str(&format!(
                "<tr><td>Karma:</td><td>{}</td></tr>",
                cw.player_karma
            ));
            body.push_str(&format!(
                "<tr><td>Kills:</td><td>{}/{}</td></tr>",
                cw.player_pk_kills, cw.nb_kills
            ));
            body.push_str(&format!(
                "<tr><td>Time remaining:</td><td>{} min.</td></tr>",
                cw.time_left(now) / 60000
            ));
            body.push_str(&format!(
                "<tr><td><button value=\"Remove\" action=\"bypass -h admin_cw_remove {0}\" width=73 height=21 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td><td><button value=\"Go\" action=\"bypass -h admin_cw_goto {0}\" width=73 height=21 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td></tr>",
                cw.item_id
            ));
        } else if cw.is_dropped {
            body.push_str("<tr><td>Position:</td><td>Lying on the ground</td></tr>");
            body.push_str(&format!(
                "<tr><td>Time remaining:</td><td>{} min.</td></tr>",
                cw.time_left(now) / 60000
            ));
            body.push_str(&format!("<tr><td>Kills:</td><td>{}</td></tr>", cw.nb_kills));
            body.push_str(&format!(
                "<tr><td><button value=\"Remove\" action=\"bypass -h admin_cw_remove {0}\" width=73 height=21 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td><td><button value=\"Go\" action=\"bypass -h admin_cw_goto {0}\" width=73 height=21 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td></tr>",
                cw.item_id
            ));
        } else {
            body.push_str(&format!(
                "<tr><td>Position:</td><td>Doesn't exist.</td></tr><tr><td><button value=\"Give to Target\" action=\"bypass -h admin_cw_add {}\" width=130 height=21 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td><td></td></tr>",
                cw.item_id
            ));
        }
        body.push_str("</table><br>");
    }
    super::menu::show_admin_html_replace(world, client_id, "cwinfo.htm", &[("cwinfo", body)]);
}

/// `//cw_reload`: reads `CursedWeapons.xml` again. Who holds a weapon does not change.
pub(super) fn admin_cw_reload(world: &mut World) {
    let fresh = crate::data::CursedWeaponData::load_from(&world.data.root);
    for cfg in fresh.weapons {
        if let Some(cw) = world
            .cursed_weapons
            .iter_mut()
            .find(|c| c.item_id == cfg.item_id)
        {
            cw.name = cfg.name;
            cw.skill_id = cfg.skill_id;
            cw.disappear_chance = cfg.disappear_chance;
            cw.drop_rate = cfg.drop_rate;
            cw.duration = cfg.duration;
            cw.duration_lost = cfg.duration_lost;
            cw.stage_kills = cfg.stage_kills;
        }
    }
    world.data.cursed_weapons = crate::data::CursedWeaponData::load_from(&world.data.root);
}

/// `//cw_goto <id|name>`: teleports the GM to whoever holds the weapon, or to the weapon on
/// the ground.
pub(super) fn admin_cw_goto(world: &mut World, client_id: u32, gm_object_id: i32, args: &[&str]) {
    let Some(idx) = args.first().and_then(|a| resolve(world, a)) else {
        send_message(
            world,
            client_id,
            "Usage: //cw_remove|//cw_goto|//cw_add <itemid|name>",
        );
        return;
    };
    let cw = &world.cursed_weapons[idx];
    let holder = cw.is_activated.then_some(cw.player_id);
    let dropped = (cw.is_dropped && cw.dropped_item_oid != 0).then_some(cw.dropped_item_oid);
    // To the bearer, otherwise to the weapon on the ground.
    for anchor in [holder, dropped].into_iter().flatten() {
        if crate::game_loop::death::teleport_to_object(world, gm_object_id, anchor) {
            return;
        }
    }
    let cw = &world.cursed_weapons[idx];
    let name = cw.name.clone();
    send_message(world, client_id, &format!("{name} isn't in the World."));
}

/// `//cw_remove <id|name>`: takes the weapon out of the world.
pub(super) fn admin_cw_remove(world: &mut World, client_id: u32, args: &[&str]) {
    let Some(idx) = args.first().and_then(|a| resolve(world, a)) else {
        send_message(
            world,
            client_id,
            "Usage: //cw_remove|//cw_goto|//cw_add <itemid|name>",
        );
        return;
    };
    end_of_life(world, idx);
    redraw_panel(world, client_id);
}

/// `//cw_add <id|name>`: gives the weapon to the target, or to the GM.
pub(crate) fn admin_cw_add(world: &mut World, client_id: u32, gm_object_id: i32, args: &[&str]) {
    let Some(idx) = args.first().and_then(|a| resolve(world, a)) else {
        send_message(
            world,
            client_id,
            "Usage: //cw_remove|//cw_goto|//cw_add <itemid|name>",
        );
        return;
    };
    if world.cursed_weapons[idx].is_active() {
        send_message(world, client_id, "This cursed weapon is already active.");
        // The page still offered to give the weapon, so it is out of date and must be shown
        // again.
        redraw_panel(world, client_id);
        return;
    }
    let target = target::current_player(world, gm_object_id).unwrap_or(gm_object_id);
    // A player who already holds a cursed weapon cannot get a second one.
    if world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(|p| p.cursed_weapon_equipped_id != 0)
    {
        send_message(world, client_id, "Target already wields a cursed weapon.");
        return;
    }
    activate(world, idx, target);
    // The weapon starts with its full time.
    let duration = world.cursed_weapons[idx].duration as i64;
    world.cursed_weapons[idx].end_time = now_millis() + duration * 60_000;
    save_data(world, idx);
    super::super::items::cursed_weapon::arm_expiry(world, idx);
    redraw_panel(world, client_id);
}

/// Shows the page again after a change, because its buttons depend on the state of the
/// weapon.
fn redraw_panel(world: &mut World, client_id: u32) {
    admin_cw_info_menu(world, client_id);
}

/// The weapon takes possession of the player. The caller has checked that they hold no
/// other one.
pub(crate) fn activate(world: &mut World, idx: usize, target: i32) {
    let (item_id, duration) = {
        let cw = &world.cursed_weapons[idx];
        (cw.item_id, cw.duration)
    };
    let target_client = super::helpers::client_for_player(world, target);

    let Some((saved_karma, saved_pk)) = get_karma_and_pk(world, target) else {
        return;
    };
    let Some(item_oids) = inventory::add_inventory_item(world, target, item_id, 1) else {
        return;
    };
    let item_oid = item_oids[0];

    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.karma = 9_999_999;
        p.pk_kills = 0;
        p.cursed_weapon_equipped_id = item_id;
    }

    // The bearer of a cursed weapon has to leave the party.
    if let Some(crate::model::components::social::PartyRef(party_id)) = world
        .objects
        .get_component::<crate::model::components::social::PartyRef>(&target)
        .copied()
    {
        crate::game_loop::party::remove_party_member(
            world,
            party_id,
            target,
            crate::game_loop::party::LeaveType::Expelled,
        );
    }

    // The level of the skill depends on the number of kills.
    crate::game_loop::items::cursed_weapon::give_skill(world, idx, target);

    if let Some(tc) = target_client {
        crate::game_loop::items::use_equipable_item(world, tc, target, item_oid);
        send_to_client(
            world,
            tc,
            server_packets::system_message_with(
                sm_ids::YOU_HAVE_EQUIPPED_YOUR_S1,
                &[SmParam::ItemName(item_id)],
            ),
        );
    }

    super::vitals::heal_creature(world, target);

    let social = server_packets::social_action(target, 17);
    broadcast_to_visible(world, target, &social);

    // The end time stays as it is. It started when the weapon dropped, so lying on the
    // ground costs time as well.
    {
        let cw = &mut world.cursed_weapons[idx];
        cw.is_activated = true;
        cw.is_dropped = false;
        cw.player_id = target;
        cw.player_karma = saved_karma;
        cw.player_pk_kills = saved_pk;
        cw.nb_kills = 0;
    }
    save_data(world, idx);

    // Everyone reads in which region the new owner has appeared.
    let (x, y, z) = world
        .objects
        .get_component::<Position>(&target)
        .map_or((0, 0, 0), |p| (p.x, p.y, p.z));
    let announce = server_packets::system_message_with(
        sm_ids::THE_OWNER_OF_S2_HAS_APPEARED_IN_THE_S1_REGION,
        &[SmParam::ZoneName { x, y, z }, SmParam::ItemName(item_id)],
    );
    world.broadcast_to_all_online(&announce);
    // The caller starts the timer, because `//cw_add` still changes the end time after
    // this.
    let _ = duration;
}

/// The end of a cursed weapon, held by a player in the game or lying in the world: the
/// player gets their karma and PK count back, the weapon goes, and everyone is told.
pub(crate) fn end_of_life(world: &mut World, idx: usize) {
    let (item_id, name, is_activated, player_id, saved_karma, saved_pk) = {
        let cw = &world.cursed_weapons[idx];
        (
            cw.item_id,
            cw.name.clone(),
            cw.is_activated,
            cw.player_id,
            cw.player_karma,
            cw.player_pk_kills,
        )
    };

    if is_activated && world.objects.has_component::<Player>(&player_id) {
        let target_client = super::helpers::client_for_player(world, player_id);
        if let Some(p) = world.objects.get_component_mut::<Player>(&player_id) {
            p.karma = saved_karma;
            p.pk_kills = saved_pk;
            p.cursed_weapon_equipped_id = 0;
        }
        // The passive bonuses of the skill must go as well, not only the skill itself.
        let skill_id = world.cursed_weapons[idx].skill_id;
        crate::game_loop::skills::remove_player_skill(world, player_id, skill_id);
        for void in crate::game_loop::items::cursed_weapon::VOID_SKILLS {
            crate::game_loop::skills::remove_player_skill(world, player_id, void);
        }
        super::skills::refresh_skill_list(world, player_id);

        // The weapon is worn, so the stats and the look change too.
        crate::game_loop::items::destroy_item_by_id(world, player_id, item_id, 1);
        if let Some(tc) = target_client {
            send_inventory_item_list(world, player_id);
            // Without this the client would still show the weapon in the player's hand.
            crate::game_loop::items::refresh_equip_state(world, tc, player_id);
        }
        crate::game_loop::character::player_info::broadcast_user_info(world, player_id);
    } else if is_activated {
        // The player is offline, so everything is changed in the database: karma, weapon
        // and the skills of the curse. Otherwise they would come back with a karma of
        // 9999999. This happens when the time of the weapon ends while the player is away.
        let skill_ids = curse_granted_skill_ids(world, idx);
        let _ = world.db.send(DbCommand::RestoreOfflineCursedOwner {
            char_id: player_id,
            item_id,
            karma: saved_karma,
            pk_kills: saved_pk,
            skill_ids,
        });
    }

    let _ = world.db.send(DbCommand::RemoveCursedWeapon { item_id });
    let announce = server_packets::system_message_with(
        sm_ids::S1_HAS_DISAPPEARED,
        &[SmParam::ItemName(item_id)],
    );
    world.broadcast_to_all_online(&announce);
    let _ = name;

    world.cursed_weapons[idx].reset();
}

/// The skills that the curse gives: that of the weapon, Void Burst and Void Flow.
pub(crate) fn curse_granted_skill_ids(world: &World, idx: usize) -> Vec<i32> {
    let mut ids = vec![world.cursed_weapons[idx].skill_id];
    ids.extend(crate::game_loop::items::cursed_weapon::VOID_SKILLS);
    ids
}

/// Sends a packet to the player and to everyone nearby.
fn broadcast_to_visible(world: &World, subject: i32, pkt: &[u8]) {
    let targets = std::iter::once(subject)
        .chain(super::creatures_in_range(world, subject, 1400, true, false));
    for oid in targets {
        super::helpers::send_to_player(world, oid, pkt.to_vec());
    }
}
