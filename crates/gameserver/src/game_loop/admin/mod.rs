//! The commands of GMs. They come from the `//` line (`SendBypassBuildCmd`, 0x74) or from
//! the buttons of the admin pages.
//!
//! [`AdminData`](crate::data::AdminData) says which access level a command needs and
//! whether it must be confirmed. [`dispatch`] then calls the right function in one of the
//! modules below.

use crate::game_loop::helpers::{maybe_object_name, send_message, send_to_client};
use commons::audit;
use serde_json::json;
use tracing::warn;

use crate::enums::AdminTeleportType;
use crate::model::Player;
use crate::model::inventory::PaperdollSlot;
use crate::network::server_packets::{self, sm_ids};
use crate::session::ClientSession;
use crate::world::World;

pub(crate) mod announcements;
mod castle;
mod ch_siege;
mod character;
pub(crate) mod cursed_weapons;
pub(crate) mod debug_draw;
mod editchar;
pub(crate) mod effects;
mod events;
mod flags;
mod geo_editor;
mod gm_util;
mod grand_boss;
mod guard;
pub(crate) mod hero;
mod info_pages;
mod instance;
mod items;
mod manor;
mod menu;
pub(crate) mod missing_htmls;
mod mobgroup;
pub(crate) mod moderation;
pub(crate) mod mounts;
pub(crate) mod npc_info;
mod pforge;
pub(crate) mod zone_builder;

/// A GM with this right sees invisible players, see
/// [`COND_OVERRIDES`](gm_util::COND_OVERRIDES).
pub(crate) const SEE_ALL_PLAYERS_ORDINAL: u8 = 13;
mod pledge;
mod points;
pub(crate) mod premium;
mod skills;
mod spawn;
mod teleport;
pub(crate) mod vitals;
mod world_cmds;

use character::*;
use cursed_weapons::*;
use editchar::*;
use effects::*;
use flags::*;
use gm_util::*;
use grand_boss::*;
use hero::*;
use manor::*;
use menu::*;

pub(crate) use flags::apply_gm_startup;
pub(crate) use gm_util::{
    DESTROY_ALL_ITEMS_ORDINAL, DROP_ALL_ITEMS_ORDINAL, ITEM_CONDITIONS_ORDINAL,
    SKILL_CONDITIONS_ORDINAL, all_exceptions_mask,
};
pub(crate) use skills::refresh_skill_list;
pub(crate) use world_cmds::{begin_shutdown, server_shutdown_tick};

use instance::*;
use items::*;
use mobgroup::*;
use moderation::*;
use mounts::*;
use pledge::*;
use points::*;
use premium::*;
use skills::*;
use spawn::*;
use teleport::*;
use vitals::*;
use world_cmds::*;

use crate::game_loop::combat::{death, target};
use crate::game_loop::space::position::region_cell_of;
use crate::game_loop::space::visibility;
use crate::game_loop::{clans, helpers, party};
/// Runs a command. `full` is the whole text with its `admin_` prefix, for example
/// `"admin_heal 100"`.
pub(crate) fn use_admin_command(world: &mut World, client_id: u32, full: &str, use_confirm: bool) {
    let Some(ClientSession::InGame(session)) = world.clients.get(&client_id) else {
        return;
    };
    let object_id = session.player_object_id();
    let Some(player) = world.objects.get_component::<Player>(&object_id) else {
        return;
    };

    // Others get no answer.
    if !player.is_gm(&world.data) {
        return;
    }
    let access_level = player.access_level;

    // The first word is the command, and upper and lower case make no difference.
    let command = full
        .split_whitespace()
        .next()
        .unwrap_or(full)
        .to_ascii_lowercase();
    let display = command
        .strip_prefix("admin_")
        .unwrap_or(&command)
        .to_string();

    // A command that is missing in `AdminCommands.xml` can still be used with the highest
    // access level.
    if !world.data.admin.has_command(&command)
        && !world.data.admin.has_access(&command, access_level)
    {
        send_message(
            world,
            client_id,
            &format!("The command '{display}' does not exist!"),
        );
        warn!("No handler registered for admin command '{command}'.");
        return;
    }

    if !world.data.admin.has_access(&command, access_level) {
        send_message(
            world,
            client_id,
            "You don't have the access rights to use this command!",
        );
        warn!("Object {object_id} tried admin command '{command}' without proper access level.");
        return;
    }

    // Some commands ask first. They then run in `handle_dlg_answer`.
    if use_confirm && world.data.admin.require_confirm(&command) {
        send_to_client(
            world,
            client_id,
            server_packets::confirm_dlg_text(&format!(
                "Are you sure you want to execute command '{display}' ?"
            )),
        );
        if let Some(ClientSession::InGame(session)) = world.clients.get_mut(&client_id) {
            session.set_admin_confirm(full.to_string());
        }
        return;
    }

    // With `GMAudit` every command is written to the audit log, together with the target.
    if world.cfg.general.gm_audit {
        let target = target_display_name(world, object_id);
        if let Some(p) = world.objects.get_component::<Player>(&object_id) {
            audit::record(
                audit::Category::GmAudit,
                json!({
                    "gm": p.name,
                    "gm_oid": object_id,
                    "command": full,
                    "target": target,
                }),
            );
        }
    }

    if !dispatch(world, client_id, object_id, &command, full) {
        send_message(
            world,
            client_id,
            &format!("Admin command '{display}' is not implemented yet."),
        );
    }
}

/// `RequestGmList` (0x8B), the command `/gmlist`. A GM sees every GM, the hidden ones
/// marked with "(invis)". Other players only see those who are not hidden, see
/// [`flags::register_gm`].
pub(crate) fn handle_request_gm_list(world: &mut World, client_id: u32) {
    let Some(asker) = world.player_oid(client_id) else {
        return;
    };
    let include_hidden = world
        .objects
        .get_component::<Player>(&asker)
        .is_some_and(|p| p.is_gm(&world.data));
    // Sorted by name.
    let mut names: Vec<String> = world
        .in_game_player_oids()
        .filter_map(|oid| world.objects.get_component::<Player>(&oid))
        .filter(|p| p.is_gm(&world.data))
        .filter(|p| include_hidden || !p.gm_hidden)
        .map(|p| {
            if p.gm_hidden {
                format!("{} (invis)", p.name)
            } else {
                p.name.clone()
            }
        })
        .collect();
    names.sort();
    if names.is_empty() {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::THERE_ARE_NO_GMS_CURRENTLY_VISIBLE_IN_THE_PUBLIC_LIST_AS_THEY_MAY_BE_PERFORMING_OTHER_FUNCTIONS_AT_THE_MOMENT,
        );
        return;
    }
    helpers::send_sm_bare_to_client(world, client_id, sm_ids::GM_LIST);
    for name in names {
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::GM_S1,
            &[server_packets::SmParam::Text(name)],
        );
    }
}

/// The answer to a question window. If it was the question of a command and the answer is
/// yes, the command runs without asking again.
pub(crate) fn handle_dlg_answer(
    world: &mut World,
    client_id: u32,
    answer: crate::network::client_packets::social::DlgAnswer,
) {
    if answer.message_id != server_packets::S1_3_MESSAGE_ID {
        return;
    }
    let pending = match world.clients.get_mut(&client_id) {
        Some(ClientSession::InGame(session)) => session.take_admin_confirm(),
        _ => return,
    };
    let Some(command) = pending else { return };
    if answer.answer == 1 {
        use_admin_command(world, client_id, &command, false);
    }
}

/// Calls the function for the command. Returns `false` if there is none.
fn dispatch(world: &mut World, client_id: u32, object_id: i32, command: &str, full: &str) -> bool {
    let args: Vec<&str> = full.split_whitespace().skip(1).collect();
    match command {
        // The pages of `//admin`.
        "admin_admin" | "admin_admin1" | "admin_admin2" | "admin_admin3" | "admin_admin4"
        | "admin_admin5" | "admin_admin6" | "admin_admin7" => {
            admin_admin(world, client_id, command)
        }
        "admin_serverinfo" => admin_serverinfo(world, client_id),
        "admin_manor" => admin_manor(world, client_id),
        "admin_instance" | "admin_instances" => admin_instance_panel(world, client_id),
        "admin_instancelist" | "admin_listinstances" | "admin_instancezones" => {
            admin_instance_list(world, client_id, &args)
        }
        "admin_instancecreate" => admin_instance_create(world, client_id, object_id, &args),
        "admin_instanceteleport" => admin_instance_teleport(world, client_id, object_id, &args),
        "admin_instancedestroy" => admin_instance_destroy(world, client_id, &args),
        "admin_event_start" => events::admin_event_start(world, client_id, &args),
        "admin_event_stop" => events::admin_event_stop(world, client_id, &args),
        "admin_event_bypass" => events::admin_event_bypass(world, client_id, object_id, &args),
        "admin_heal" => admin_heal(world, client_id, object_id, &args),
        "admin_kill" => admin_kill(world, client_id, object_id, &args, false),
        "admin_kill_monster" => admin_kill(world, client_id, object_id, &args, true),
        "admin_res" => admin_res(world, client_id, object_id, &args),
        "admin_res_monster" => admin_res_monster(world, client_id, object_id, &args),
        "admin_gmspeed" => admin_gmspeed(world, client_id, object_id, &args),
        "admin_superhaste" | "admin_speed" => admin_superhaste(world, client_id, object_id, &args),
        "admin_superhaste_menu" | "admin_speed_menu" => {
            show_admin_html(world, client_id, "gm_menu.htm")
        }
        "admin_gonorth" => admin_go(world, client_id, object_id, "north", &args),
        "admin_gosouth" => admin_go(world, client_id, object_id, "south", &args),
        "admin_goeast" => admin_go(world, client_id, object_id, "east", &args),
        "admin_gowest" => admin_go(world, client_id, object_id, "west", &args),
        "admin_goup" => admin_go(world, client_id, object_id, "up", &args),
        "admin_godown" => admin_go(world, client_id, object_id, "down", &args),
        "admin_walk" => admin_walk(world, client_id, object_id, &args),
        "admin_sendhome" => admin_sendhome(world, client_id, object_id, &args),
        "admin_teleport_character" => admin_teleport_character(world, client_id, object_id, &args),
        "admin_recall_npc" => admin_recall_npc(world, client_id, object_id),
        // `admin_tele` opens a page and does not teleport.
        "admin_show_moves" | "admin_show_moves_other" | "admin_show_teleport" | "admin_tele" => {
            admin_teleport_menu(world, client_id, command)
        }
        "admin_ride_strider" => admin_ride(world, client_id, object_id, Mount::Strider),
        "admin_ride_wyvern" => admin_ride(world, client_id, object_id, Mount::Wyvern),
        "admin_unride" | "admin_unride_strider" | "admin_unride_wyvern" => {
            admin_unride(world, object_id)
        }
        "admin_move_to" => admin_move_to(world, client_id, object_id, &args),
        "admin_teleport" => admin_teleport_coords(world, client_id, object_id, &args),
        "admin_recall" => admin_recall(world, client_id, object_id, &args),
        "admin_teleportto" => admin_teleportto(world, client_id, object_id, &args),
        // Ways to move by a click, from the row "Move:" of `move.htm`. Most of them are
        // written as `//teleto <word>`.
        "admin_instant_move" => {
            admin_teleto_mode(world, client_id, object_id, AdminTeleportType::Demonic)
        }
        "admin_teleto" => match args.first().copied() {
            Some("sayune") => {
                admin_teleto_mode(world, client_id, object_id, AdminTeleportType::Sayune)
            }
            Some("charge") => {
                admin_teleto_mode(world, client_id, object_id, AdminTeleportType::Charge)
            }
            Some("end") => {
                admin_teleto_mode(world, client_id, object_id, AdminTeleportType::Normal)
            }
            _ => admin_teleto(world, client_id, object_id),
        },
        // To the target. `//teleportto <name>` above goes to a named player.
        "admin_teleport_to_character" => admin_teleto(world, client_id, object_id),
        "admin_create_item" => admin_create_item(world, client_id, object_id, &args),
        "admin_create_coin" => admin_create_coin(world, client_id, object_id, &args),
        "admin_itemcreate" => admin_item_menu(world, client_id, "itemcreation.htm"),
        "admin_enchant" => admin_item_menu(world, client_id, "enchant.htm"),
        // Only the `all` commands also destroy what the GM wears.
        "admin_destroy_all_items" | "admin_destroyallitems" => {
            admin_destroy_items(world, client_id, object_id, true)
        }
        "admin_destroy_items" | "admin_destroyitems" => {
            admin_destroy_items(world, client_id, object_id, false)
        }
        "admin_delete_item" => admin_delete_item(world, client_id, &args),
        "admin_delete_quest_item" => admin_delete_quest_item(world, client_id, object_id, &args),
        "admin_give_item_target" => admin_give_item_target(world, client_id, object_id, &args),
        "admin_give_item_to_all" => admin_give_item_to_all(world, client_id, &args),
        "admin_kick" => admin_kick(world, client_id, object_id, &args),
        "admin_add_exp_sp" => admin_add_exp_sp(world, client_id, object_id, &args),
        "admin_remove_exp_sp" => admin_remove_exp_sp(world, client_id, object_id, &args),
        "admin_add_exp_sp_to_character" => admin_add_exp_sp_menu(world, client_id, object_id),
        "admin_add_level" => admin_change_level(world, client_id, object_id, &args, false),
        "admin_set_level" => admin_change_level(world, client_id, object_id, &args, true),
        "admin_gmchat" => admin_gmchat(world, client_id, object_id, &args),
        "admin_changelvl" => admin_changelvl(world, client_id, object_id, &args),
        "admin_gm" => admin_gm(world, client_id, object_id),
        "admin_character_disconnect" => admin_character_disconnect(world, client_id, object_id),
        "admin_jail" => admin_jail(world, client_id, object_id, &args),
        "admin_unjail" => admin_unjail(world, client_id, &args),
        "admin_ban_char" | "admin_ban" => admin_ban_char(world, client_id, object_id, &args),
        "admin_unban_char" | "admin_unban" => admin_unban_char(world, client_id, &args),
        "admin_ban_acc" => admin_ban_acc(world, client_id, object_id, &args),
        "admin_unban_acc" => admin_unban_acc(world, client_id, &args),
        "admin_ban_chat" | "admin_chatban" => admin_ban_chat(world, client_id, object_id, &args),
        "admin_unban_chat" | "admin_chatunban" => admin_unban_chat(world, client_id, &args),
        "admin_ban_party" | "admin_partyban" => admin_ban_party(world, client_id, object_id, &args),
        "admin_unban_party" | "admin_partyunban" => admin_unban_party(world, client_id, &args),
        "admin_view_petitions" => super::moderation::petition::send_pending_list(world, object_id),
        "admin_view_petition" => {
            if let Some(id) = args.first().and_then(|a| a.parse().ok()) {
                super::moderation::petition::view_petition(world, object_id, id);
            }
        }
        "admin_accept_petition" => {
            if let Some(id) = args.first().and_then(|a| a.parse().ok()) {
                super::moderation::petition::accept_petition(world, object_id, id);
            }
        }
        "admin_reject_petition" => {
            if let Some(id) = args.first().and_then(|a| a.parse().ok()) {
                super::moderation::petition::reject_petition(world, object_id, id);
            }
        }
        "admin_reset_petitions" => super::moderation::petition::reset_petitions(world, object_id),
        "admin_login_ban" => admin_login_ban(world, client_id, &args),
        "admin_login_unban" => admin_login_unban(world, client_id, &args),
        "admin_find_ip" => admin_find_ip(world, client_id, &args),
        "admin_find_dualbox" => admin_find_dualbox(world, client_id, &args, false),
        "admin_tracert" => admin_tracert(world, client_id, object_id, &args),
        "admin_snoop" => admin_snoop(world, client_id, object_id, &args),
        "admin_hwid" | "admin_hwinfo" => admin_hwid(world, client_id, object_id, &args),
        "admin_repair" | "admin_restore" => admin_repair_char(world, client_id, &args),
        "admin_announce" => admin_announce(world, client_id, object_id, &args),
        "admin_spawn" | "admin_spawn_monster" | "admin_spawn_once" => {
            admin_spawn(world, client_id, object_id, &args)
        }
        "admin_spawnat" => admin_spawnat(world, client_id, object_id, &args),
        "admin_show_spawns" | "admin_show_npcs" | "admin_spawn_debug_menu" => {
            admin_spawn_menu(world, client_id, command)
        }
        "admin_spawn_index" => admin_spawn_index(world, client_id, &args),
        "admin_npc_index" => admin_npc_index(world, client_id, &args),
        "admin_pccafepoints" => admin_pccafepoints(world, client_id, object_id, &args),
        "admin_primepoints" => admin_primepoints(world, client_id, object_id, &args),
        "admin_premium_menu"
        | "admin_premium_add1"
        | "admin_premium_add2"
        | "admin_premium_add3"
        | "admin_premium_info"
        | "admin_premium_remove" => admin_premium(world, client_id, object_id, command, &args),
        "admin_list_spawns" => admin_list_spawns(world, client_id, object_id, &args, false),
        "admin_list_positions" => admin_list_spawns(world, client_id, object_id, &args, true),
        "admin_top_spawn_count" | "admin_topspawncount" => {
            admin_top_spawn_count(world, client_id, &args)
        }
        "admin_spawn_debug_print" | "admin_spawn_debug_print_menu" => {
            admin_spawn_debug_print(world, client_id, object_id)
        }
        "admin_scan" => admin_scan(world, client_id, object_id, &args),
        "admin_deletenpcbyobjectid" => {
            admin_delete_npc_by_object_id(world, client_id, object_id, &args)
        }
        "admin_summon" => admin_summon(world, client_id, object_id, &args),
        "admin_delete" => admin_delete(world, client_id, object_id),
        "admin_target" => admin_target(world, client_id, object_id, &args),
        "admin_invul" => toggle_flag(world, client_id, object_id, GmFlag::Invul),
        "admin_setinvul" => toggle_flag_on_target(world, client_id, object_id, GmFlag::Invul),
        "admin_undying" => toggle_flag(world, client_id, object_id, GmFlag::Undying),
        "admin_setundying" => toggle_flag_on_target(world, client_id, object_id, GmFlag::Undying),
        "admin_hide" => admin_hide(world, client_id, object_id),
        "admin_ave_abnormal" => admin_ave_abnormal(world, client_id, object_id, &args),
        "admin_silence" => admin_silence(world, client_id, object_id),
        "admin_add_skill" => admin_add_skill(world, client_id, object_id, &args),
        "admin_remove_skill" => admin_remove_skill(world, client_id, object_id, &args),
        "admin_setskill" => admin_setskill(world, client_id, object_id, &args),
        "admin_give_all_skills" | "admin_give_all_skills_fs" => {
            admin_give_all_skills(world, client_id, object_id)
        }
        "admin_give_clan_skills" => admin_give_clan_skills(world, client_id, object_id, false),
        "admin_give_all_clan_skills" => admin_give_clan_skills(world, client_id, object_id, true),
        "admin_remove_all_skills" => admin_remove_all_skills(world, client_id, object_id),
        "admin_reset_skills" => admin_reset_skills(world, client_id, object_id),
        "admin_get_skills" => admin_get_skills(world, client_id, object_id),
        "admin_cast" | "admin_castnow" => admin_cast(world, client_id, object_id, &args),
        // This is the page of the player's skills and not the list of all skills.
        "admin_show_skills" => {
            let target = target::current(world, object_id)
                .filter(|oid| world.objects.has_component::<Player>(oid))
                .unwrap_or(object_id);
            show_char_skills(world, client_id, target)
        }
        "admin_skill_list" | "admin_skill_index" | "admin_remove_skills" => {
            admin_skill_menu(world, client_id, command, &args)
        }
        // `//set<slot> <0..127>` enchants the item in this slot.
        "admin_seteh" => admin_set_enchant(world, client_id, object_id, PaperdollSlot::Head, &args),
        "admin_setec" => {
            admin_set_enchant(world, client_id, object_id, PaperdollSlot::Chest, &args)
        }
        "admin_seteg" => {
            admin_set_enchant(world, client_id, object_id, PaperdollSlot::Gloves, &args)
        }
        "admin_setel" => admin_set_enchant(world, client_id, object_id, PaperdollSlot::Legs, &args),
        "admin_seteb" => admin_set_enchant(world, client_id, object_id, PaperdollSlot::Feet, &args),
        "admin_setew" => {
            admin_set_enchant(world, client_id, object_id, PaperdollSlot::RHand, &args)
        }
        "admin_setes" => {
            admin_set_enchant(world, client_id, object_id, PaperdollSlot::LHand, &args)
        }
        "admin_setle" => admin_set_enchant(world, client_id, object_id, PaperdollSlot::LEar, &args),
        "admin_setre" => admin_set_enchant(world, client_id, object_id, PaperdollSlot::REar, &args),
        "admin_setlf" => {
            admin_set_enchant(world, client_id, object_id, PaperdollSlot::LFinger, &args)
        }
        "admin_setrf" => {
            admin_set_enchant(world, client_id, object_id, PaperdollSlot::RFinger, &args)
        }
        "admin_seten" => admin_set_enchant(world, client_id, object_id, PaperdollSlot::Neck, &args),
        "admin_setun" => {
            admin_set_enchant(world, client_id, object_id, PaperdollSlot::Under, &args)
        }
        "admin_setba" => {
            admin_set_enchant(world, client_id, object_id, PaperdollSlot::Cloak, &args)
        }
        "admin_buff" => admin_buff(world, client_id, object_id, &args),
        "admin_getbuffs" => admin_getbuffs(world, client_id, object_id, &args),
        "admin_getbuffs_ps" => admin_getbuffs_ps(world, client_id, object_id, &args),
        "admin_areacancel" => admin_areacancel(world, client_id, object_id, &args),
        "admin_removereuse" => admin_removereuse(world, client_id, object_id, &args),
        "admin_stopbuff" => admin_stopbuff(world, client_id, object_id, &args),
        "admin_stopallbuffs" => admin_stopallbuffs(world, client_id, object_id, &args),
        "admin_setkarma" => set_int_field(world, client_id, object_id, IntField::Karma, &args),
        "admin_nokarma" => set_field_value(world, client_id, object_id, IntField::Karma, 0),
        "admin_setpk" => set_int_field(world, client_id, object_id, IntField::Pk, &args),
        "admin_setpvp" => set_int_field(world, client_id, object_id, IntField::Pvp, &args),
        "admin_fullfood" => admin_fullfood(world, client_id, object_id),
        "admin_settitle" => admin_set_title(world, client_id, object_id, &args),
        "admin_setcolor" => admin_set_color(world, client_id, object_id, &args, false),
        "admin_settcolor" => admin_set_color(world, client_id, object_id, &args, true),
        "admin_setsex" => admin_set_sex(world, client_id, object_id),
        "admin_set_hp" => set_vital(world, client_id, object_id, Vital::Hp, &args),
        "admin_set_mp" => set_vital(world, client_id, object_id, Vital::Mp, &args),
        "admin_set_cp" => set_vital(world, client_id, object_id, Vital::Cp, &args),
        "admin_setclass" => admin_setclass(world, client_id, object_id, &args),
        "admin_setsubclass" => admin_setsubclass(world, client_id, object_id, &args),
        "admin_changesubclass" => admin_changesubclass(world, client_id, object_id, &args),

        "admin_current_player" => admin_character_info(world, client_id, object_id, &args, true),
        "admin_character_info" => admin_character_info(world, client_id, object_id, &args, false),
        "admin_character_list" | "admin_show_characters" => {
            admin_character_list(world, client_id, &args)
        }
        "admin_find_character" => admin_find_character(world, client_id, object_id, &args),
        "admin_find_account" => admin_find_account(world, client_id, &args),
        "admin_edit_character" => admin_edit_character(world, client_id, object_id),
        "admin_changename" => admin_changename(world, client_id, object_id, &args),
        "admin_set_pvp_flag" => admin_set_pvp_flag(world, client_id, object_id),
        "admin_partyinfo" => admin_partyinfo(world, client_id, object_id, &args),
        "admin_remove_clan_penalty" => admin_remove_clan_penalty(world, client_id, &args),
        "admin_setparam" => admin_setparam(world, client_id, object_id, &args, true),
        "admin_unsetparam" => admin_setparam(world, client_id, object_id, &args, false),

        "admin_gmliston" => admin_gmlist(world, client_id, true),
        "admin_gmlistoff" => admin_gmlist(world, client_id, false),
        // This command does nothing.
        "admin_gmon" => {}
        "admin_diet" => admin_diet(world, client_id, object_id, &args),
        "admin_worldchat" => admin_worldchat(world, client_id, object_id, &args),
        "admin_online" => admin_online(world, client_id),
        "admin_targetsay" => admin_targetsay(world, client_id, object_id, &args),
        "admin_msg" => admin_msg(world, client_id, &args),
        "admin_announce_screen" => admin_announce_variant(world, client_id, object_id, &args, true),
        "admin_announce_crit" => admin_announce_variant(world, client_id, object_id, &args, false),
        "admin_html" | "admin_loadhtml" => admin_html(world, client_id, &args),
        "admin_showdoors" => admin_showdoors(world, client_id, object_id),
        "admin_debug" => admin_debug(world, client_id, object_id, &args),
        "admin_stats" => admin_stats(world, client_id),
        "admin_config_server" => admin_config_server(world, client_id),
        "admin_setconfig" => admin_setconfig(world, client_id, &args),
        "admin_skill_test" => admin_skill_test(world, client_id, object_id, &args),
        "admin_server_login" => admin_server_login(world, client_id),
        "admin_instance_spawns" => admin_instance_spawns(world, client_id, &args),
        "admin_instancezone" => admin_instancezone(world, client_id, object_id, &args),
        "admin_instancezone_clear" => admin_instancezone_clear(world, client_id, object_id, &args),
        "admin_kick_non_gm" => admin_kick_non_gm(world, client_id),
        "admin_gmchat_menu" => show_admin_html(world, client_id, "gm_menu.htm"),
        // Buttons of the character page.
        "admin_char_manage" => admin_character_info(world, client_id, object_id, &args, false),
        "admin_goto_char_menu" => admin_goto_char(world, client_id, object_id, &args),
        "admin_recall_char_menu" => admin_recall(world, client_id, object_id, &args),
        "admin_recall_party_menu" => admin_recall_party(world, client_id, object_id, &args),
        "admin_recall_clan_menu" => admin_recall_clan(world, client_id, object_id, &args),
        "admin_kick_menu" => admin_kick(world, client_id, object_id, &args),
        "admin_kill_menu" => admin_kill(world, client_id, object_id, &args, false),
        "admin_teleport_character_to_menu" => show_admin_html(world, client_id, "teleports.htm"),

        "admin_open" => admin_door(world, client_id, object_id, true, false, &args),
        "admin_close" => admin_door(world, client_id, object_id, false, false, &args),
        "admin_openall" => admin_door(world, client_id, object_id, true, true, &args),
        "admin_closeall" => admin_door(world, client_id, object_id, false, true, &args),
        "admin_zones" | "admin_zone_check" => admin_zones(world, client_id, object_id),
        "admin_zone_visual" => admin_zone_visual(world, client_id, object_id, &args),
        "admin_zone_visual_clear" => admin_zone_visual_clear(world, client_id),
        "admin_buy" => admin_buy(world, client_id, object_id, &args),
        "admin_gmshop" => show_admin_html(world, client_id, "gmshops.htm"),
        "admin_clan_info" => admin_clan_info(world, client_id, object_id),
        "admin_pledge" => admin_pledge(world, client_id, object_id, &args),
        "admin_clan_show_pending" => admin_clan_show_pending(world, client_id),
        "admin_clan_force_pending" => admin_clan_force_pending(world, client_id, &args),
        "admin_grandboss" => admin_grandboss(world, client_id, &args),
        "admin_grandboss_skip"
        | "admin_grandboss_respawn"
        | "admin_grandboss_minions"
        | "admin_grandboss_abort" => admin_grandboss_action(world, client_id, command, &args),
        "admin_cw_info" => admin_cw_info(world, client_id),
        "admin_cw_info_menu" => admin_cw_info_menu(world, client_id),
        "admin_cw_reload" => admin_cw_reload(world),
        "admin_cw_add" => admin_cw_add(world, client_id, object_id, &args),
        "admin_cw_remove" => admin_cw_remove(world, client_id, &args),
        "admin_cw_goto" => admin_cw_goto(world, client_id, object_id, &args),
        "admin_sethero" => admin_sethero(world, client_id, object_id),
        "admin_setnoble" => admin_setnoble(world, client_id, object_id),
        "admin_givehero" => admin_givehero(world, client_id, object_id),
        "admin_announces"
        | "admin_list_announcements"
        | "admin_list_critannouncements"
        | "admin_list_autoannouncements" => announcements::show_page(world, client_id, command),
        "admin_add_announcement" | "admin_add_critannouncement" | "admin_add_autoann" => {
            announcements::add(world, client_id, command, &args)
        }
        "admin_del_announcement" => announcements::delete(world, client_id, &args),
        "admin_announce_announcements" => announcements::announce_all(world, client_id),
        "admin_reload_autoann" => announcements::reload(world, client_id),
        "admin_zone_build"
        | "admin_zone_build_toggle"
        | "admin_zone_build_clear"
        | "admin_zone_build_delete"
        | "admin_zone_build_save" => {
            zone_builder::zone_build(world, client_id, object_id, command, &args)
        }
        "admin_set_mod" => admin_set_mod(world, client_id, &args),
        "admin_skill_class" => admin_skill_class(world, client_id, &args),
        "admin_fight_calculator_show" | "admin_fight_calculator" | "admin_fcs" => {
            info_pages::admin_fight_calculator(world, client_id, object_id)
        }
        "admin_help" => show_admin_html(world, client_id, "help.htm"),
        "admin_commands" => info_pages::admin_commands(world, client_id, object_id, &args),
        "admin_search" => info_pages::admin_search(world, client_id, &args),
        "admin_show_inv" => info_pages::admin_show_inventory(world, client_id, object_id, &args),
        "admin_mammon_find" => info_pages::admin_mammon_find(world, client_id, object_id, &args),
        "admin_mammon_respawn" => info_pages::admin_mammon_respawn(world, client_id),
        "admin_checkolympiad" => info_pages::admin_check_olympiad(world, client_id),
        "admin_geo_type" | "admin_geo_nswe" => {
            info_pages::admin_geo_info(world, client_id, object_id, command)
        }
        "admin_reload_menu" => info_pages::admin_reload_menu(world, client_id),
        "admin_account_level" => admin_account_level(world, client_id, &args),
        "admin_siege"
        | "admin_add_attacker"
        | "admin_add_defender"
        | "admin_add_guard"
        | "admin_list_siege_clans"
        | "admin_clear_siege_list"
        | "admin_move_defenders"
        | "admin_restore_doors"
        | "admin_startsiege"
        | "admin_endsiege"
        | "admin_setsiegetime"
        | "admin_setcastle"
        | "admin_removecastle" => castle::admin_castle(world, client_id, object_id, command, &args),
        "admin_clanhall"
        | "admin_clanhallset"
        | "admin_clanhalldel"
        | "admin_clanhallopendoors"
        | "admin_clanhallclosedoors"
        | "admin_clanhallteleportself" => {
            castle::admin_clan_hall(world, client_id, object_id, command, &args)
        }
        "admin_chsiege_siegablehall"
        | "admin_chsiege_startsiege"
        | "admin_chsiege_endssiege"
        | "admin_chsiege_setsiegedate"
        | "admin_chsiege_addattacker"
        | "admin_chsiege_removeattacker"
        | "admin_chsiege_clearattackers"
        | "admin_chsiege_listattackers"
        | "admin_chsiege_forwardsiege" => {
            ch_siege::admin_chsiege(world, client_id, object_id, command, &args)
        }
        "admin_geo_pos" | "admin_geo_z" | "admin_geo_position" => {
            admin_geo_pos(world, client_id, object_id, false)
        }
        "admin_geo_spawn_pos" => admin_geo_pos(world, client_id, object_id, true),
        "admin_geo_can_move" | "admin_geo_can_see" | "admin_geo_los" => {
            admin_geo_can_see(world, client_id, object_id)
        }
        // The short forms are the buttons on the page of a cell. They carry `<geoX> <geoY>`
        // and open the page again.
        "admin_geomap" => admin_geomap(world, client_id, object_id),
        "admin_geocell" => admin_geocell(world, client_id, object_id),
        "admin_geoenablenorth" | "admin_en" => geo_editor::admin_geo_nswe(
            world,
            client_id,
            object_id,
            crate::geo::NSWE_NORTH,
            true,
            &args,
            command == "admin_en",
        ),
        "admin_geoenablesouth" | "admin_es" => geo_editor::admin_geo_nswe(
            world,
            client_id,
            object_id,
            crate::geo::NSWE_SOUTH,
            true,
            &args,
            command == "admin_es",
        ),
        "admin_geoenableeast" | "admin_ee" => geo_editor::admin_geo_nswe(
            world,
            client_id,
            object_id,
            crate::geo::NSWE_EAST,
            true,
            &args,
            command == "admin_ee",
        ),
        "admin_geoenablewest" | "admin_ew" => geo_editor::admin_geo_nswe(
            world,
            client_id,
            object_id,
            crate::geo::NSWE_WEST,
            true,
            &args,
            command == "admin_ew",
        ),
        "admin_geodisablenorth" | "admin_dn" => geo_editor::admin_geo_nswe(
            world,
            client_id,
            object_id,
            crate::geo::NSWE_NORTH,
            false,
            &args,
            command == "admin_dn",
        ),
        "admin_geodisablesouth" | "admin_ds" => geo_editor::admin_geo_nswe(
            world,
            client_id,
            object_id,
            crate::geo::NSWE_SOUTH,
            false,
            &args,
            command == "admin_ds",
        ),
        "admin_geodisableeast" | "admin_de" => geo_editor::admin_geo_nswe(
            world,
            client_id,
            object_id,
            crate::geo::NSWE_EAST,
            false,
            &args,
            command == "admin_de",
        ),
        "admin_geodisablewest" | "admin_dw" => geo_editor::admin_geo_nswe(
            world,
            client_id,
            object_id,
            crate::geo::NSWE_WEST,
            false,
            &args,
            command == "admin_dw",
        ),
        "admin_forge" => pforge::admin_forge(world, client_id),
        "admin_forge_values" => pforge::admin_forge_values(world, client_id, &args),
        "admin_forge_send" => pforge::admin_forge_send(world, client_id, object_id, &args),
        "admin_geomap_missing_htmls" => {
            missing_htmls::admin_geomap_missing_htmls(world, client_id, object_id)
        }
        "admin_world_missing_htmls" => missing_htmls::admin_world_missing_htmls(world, client_id),
        "admin_next_missing_html" => {
            missing_htmls::admin_next_missing_html(world, client_id, object_id)
        }
        "admin_geosave" => geo_editor::admin_geosave(world, client_id, object_id),
        "admin_geosaveall" => geo_editor::admin_geosaveall(world, client_id),
        "admin_geogrid" => debug_draw::admin_geogrid(world, client_id, object_id, &args),
        "admin_geoedit" => geo_editor::admin_geoedit(world, client_id, object_id),
        "admin_ge" => geo_editor::admin_ge(world, client_id, object_id, &args),
        "admin_path_find" => admin_path_find(world, client_id, object_id),

        "admin_mobmenu" => admin_mobmenu(world, client_id),
        "admin_mobgroup_list" => admin_mobgroup_list(world, client_id),
        "admin_mobgroup_create" => admin_mobgroup_create(world, client_id, &args),
        "admin_mobgroup_remove" | "admin_mobgroup_delete" => {
            admin_mobgroup_remove(world, client_id, object_id, &args)
        }
        "admin_mobgroup_spawn" => admin_mobgroup_spawn(world, client_id, object_id, &args),
        "admin_mobgroup_unspawn" => admin_mobgroup_unspawn(world, client_id, &args),
        "admin_mobgroup_kill" => admin_mobgroup_kill(world, client_id, object_id, &args),
        "admin_mobgroup_teleport" => admin_mobgroup_teleport(world, client_id, object_id, &args),
        "admin_mobgroup_invul" => admin_mobgroup_invul(world, client_id, &args),
        "admin_mobgroup_idle" => admin_mobgroup_state(world, client_id, object_id, "idle", &args),
        "admin_mobgroup_rnd" => admin_mobgroup_state(world, client_id, object_id, "rnd", &args),
        "admin_mobgroup_nomove" => {
            admin_mobgroup_state(world, client_id, object_id, "nomove", &args)
        }
        "admin_mobgroup_attack" => {
            admin_mobgroup_state(world, client_id, object_id, "attack", &args)
        }
        "admin_mobgroup_attackgrp" => {
            admin_mobgroup_state(world, client_id, object_id, "attackgrp", &args)
        }
        "admin_mobgroup_follow" => {
            admin_mobgroup_state(world, client_id, object_id, "follow", &args)
        }
        "admin_mobgroup_return" => {
            admin_mobgroup_state(world, client_id, object_id, "return", &args)
        }
        "admin_mobgroup_casting" => {
            admin_mobgroup_state(world, client_id, object_id, "casting", &args)
        }

        "admin_social" | "admin_social_menu" => admin_social(world, client_id, object_id, &args),
        "admin_effect" | "admin_npc_use_skill" | "admin_effect_menu" => {
            admin_effect(world, client_id, object_id, &args)
        }
        "admin_earthquake" | "admin_earthquake_menu" => {
            admin_earthquake(world, client_id, object_id, &args)
        }
        "admin_atmosphere" | "admin_atmosphere_menu" => admin_atmosphere(world, client_id, &args),
        "admin_play_sound" => admin_play_sound(world, client_id, object_id, &args),
        "admin_setteam" => admin_setteam(world, client_id, object_id, &args, false),
        "admin_setteam_close" => admin_setteam(world, client_id, object_id, &args, true),
        "admin_clearteams" => admin_clearteams(world, client_id, object_id),
        "admin_settargetable" => admin_settargetable(world, client_id, object_id),
        "admin_para" | "admin_para_menu" => {
            admin_para(world, client_id, object_id, &args, true, false)
        }
        "admin_unpara" | "admin_unpara_menu" => {
            admin_para(world, client_id, object_id, &args, false, false)
        }
        "admin_para_all" | "admin_para_all_menu" => {
            admin_para(world, client_id, object_id, &args, true, true)
        }
        "admin_unpara_all" | "admin_unpara_all_menu" => {
            admin_para(world, client_id, object_id, &args, false, true)
        }
        "admin_bighead" => admin_bighead(world, client_id, object_id, true),
        "admin_shrinkhead" => admin_bighead(world, client_id, object_id, false),
        "admin_event_trigger" => admin_event_trigger(world, client_id, object_id, &args),
        "admin_set_displayeffect" | "admin_set_displayeffect_menu" => {
            admin_set_displayeffect(world, client_id, object_id, &args)
        }
        // `//invis` hides, `//vis` shows. The other two switch.
        "admin_invis" | "admin_invisible" => set_hidden(world, client_id, object_id, true),
        "admin_vis" | "admin_visible" => set_hidden(world, client_id, object_id, false),
        "admin_setinvis" => admin_setinvis(world, client_id, object_id),
        "admin_rec" => admin_rec(world, client_id, object_id, &args),
        "admin_unsummon" => admin_unsummon(world, client_id, object_id),
        "admin_summon_info" => admin_summon_info(world, client_id, object_id),
        "admin_summon_setlvl" => admin_summon_setlvl(world, client_id, object_id, &args),
        "admin_show_pet_inv" => admin_show_pet_inv(world, client_id, object_id, &args),
        // Finds the same as the normal search.
        "admin_strict_find_dualbox" => admin_find_dualbox(world, client_id, &args, true),
        "admin_punishment" => admin_punishment(world, client_id, object_id, &args),
        "admin_punishment_add" => admin_punishment_add(world, client_id, object_id, &args),
        "admin_punishment_remove" => admin_punishment_remove(world, client_id, &args),
        "admin_ban_menu" => admin_ban_menu(world, client_id, object_id, &args),
        "admin_server_shutdown" => admin_server_shutdown(world, client_id, &args, false),
        "admin_server_restart" => admin_server_shutdown(world, client_id, &args, true),
        "admin_server_abort" => admin_server_abort(world, client_id),
        "admin_server_gm_only"
        | "admin_server_all"
        | "admin_server_max_player"
        | "admin_server_list_age"
        | "admin_server_list_clock"
        | "admin_server_list_type" => admin_server_status(world, client_id, command, &args),
        "admin_endolympiad" => {
            let text = if super::olympiad::request_season_end(world) {
                "Heroes formed."
            } else {
                "The season ends when the running matches are over."
            };
            send_message(world, client_id, text);
        }
        "admin_saveolymp" => {
            super::olympiad::save_all(world);
            send_message(world, client_id, "Olympiad system saved.");
        }
        // `//charquestmenu` is about the quests of a player, `//show_quests` about the
        // scripts of an NPC.
        "admin_charquestmenu" => admin_charquestmenu(world, client_id, object_id, &args),
        "admin_show_quests" => admin_show_quests(world, client_id, object_id),
        "admin_setcharquest" => admin_setcharquest(world, client_id, &args),
        "admin_tradeoff" => admin_tradeoff(world, client_id, object_id, &args),
        "admin_exceptions" => admin_exceptions(world, client_id, object_id),
        "admin_set_exception" => admin_set_exception(world, client_id, object_id, &args),
        "admin_quest_info" => admin_quest_info(world, client_id, &args),
        "admin_reload" => admin_reload(world, client_id, &args),
        "admin_switch_gm_buffs" => admin_switch_gm_buffs(world, client_id),

        "admin_spawnnight" => admin_spawn_phase(world, client_id, true),
        "admin_spawnday" => admin_spawn_phase(world, client_id, false),
        "admin_unspawnall" => admin_unspawnall(world, client_id),
        "admin_respawnall" => admin_respawnall(world, client_id),
        "admin_spawn_reload" => admin_spawn_reload(world, client_id),
        "admin_clan_changeleader" => admin_clan_changeleader(world, client_id, object_id, &args),
        "admin_add_clan_skill" => admin_add_clan_skill(world, client_id, object_id, &args),
        "admin_play_sounds" => admin_play_sounds(world, client_id, &args),
        "admin_event_menu" | "admin_event_start_menu" | "admin_event_stop_menu" => {
            admin_event_menu(world, client_id)
        }
        "admin_bbs" => admin_bbs(world, client_id, object_id),

        "admin_unban_menu" => admin_unban_menu(world, client_id, &args),
        "admin_force_peti" => {
            let text = args.join(" ");
            match target::current_player(world, object_id) {
                _ if text.is_empty() => send_message(world, client_id, "Usage: //force_peti text"),
                Some(target) => {
                    if !super::moderation::petition::force_petition(world, object_id, target, &text)
                    {
                        send_message(world, client_id, "That player already has a petition.");
                    }
                }
                None => helpers::send_sm_bare_to_client(
                    world,
                    client_id,
                    sm_ids::THAT_IS_THE_INCORRECT_TARGET,
                ),
            }
        }

        "admin_invis_menu" => admin_invis_menu(world, client_id, object_id),
        _ => return false,
    }
    show_effects_main_page(world, client_id, command);
    true
}

/// The commands behind the buttons of the effects page. After them the page is shown again.
/// It is a list, because other commands also end in `_menu`.
const EFFECTS_PANEL_MENU_COMMANDS: &[&str] = &[
    "admin_earthquake_menu",
    "admin_para_menu",
    "admin_unpara_menu",
    "admin_para_all_menu",
    "admin_unpara_all_menu",
    "admin_effect_menu",
    "admin_social_menu",
    "admin_atmosphere_menu",
    "admin_set_displayeffect_menu",
];

/// Shows the effects page again after one of its buttons. "Social" has a page of its own.
fn show_effects_main_page(world: &mut World, client_id: u32, command: &str) {
    if !EFFECTS_PANEL_MENU_COMMANDS.contains(&command) {
        return;
    }
    let file = if command.contains("social") {
        "social.htm"
    } else {
        "effects_menu.htm"
    };
    show_admin_html(world, client_id, file);
}

/// The targeted player, or the GM without one.
pub(super) fn target_player(world: &World, object_id: i32) -> i32 {
    target::current_player(world, object_id).unwrap_or(object_id)
}

// Input box of the menu: `main_menu.htm` has a text box, and its buttons send the text with
// their command. If the box is empty, the selected target is meant. The functions below do
// this for NPCs and characters.

/// The NPC id for an id or a name. In a name `_` stands for a space, and upper and lower
/// case make no difference.
pub(super) fn resolve_npc_id(world: &World, token: &str) -> Option<i32> {
    if !token.is_empty() && token.bytes().all(|b| b.is_ascii_digit()) {
        let id = token.parse::<i32>().ok()?;
        return world.data.npc_data.get(id).map(|_| id);
    }
    world
        .data
        .npc_data
        .get_by_name(&token.replace('_', " "))
        .map(|t| t.id)
}

/// The NPC that a command means: the id or name that was typed, or the selected NPC if
/// nothing was typed or nothing fits. `words` must not contain the further arguments of the
/// command.
pub(super) fn quick_box_npc_id(world: &World, object_id: i32, words: &[&str]) -> Option<i32> {
    let typed = words.join(" ");
    let typed = typed.trim();
    if !typed.is_empty()
        && let Some(id) = resolve_npc_id(world, typed)
    {
        return Some(id);
    }
    let target = target::current_npc(world, object_id)?;
    world
        .objects
        .get_component::<crate::model::npc::Npc>(&target)
        .map(|npc| npc.npc_id)
}

/// The character that a command means: the name that was typed, or that of the selected
/// player if the box is empty. In lower case.
pub(super) fn quick_box_player_name(
    world: &World,
    object_id: i32,
    words: &[&str],
) -> Option<String> {
    let typed = words.join(" ");
    let typed = typed.trim();
    if !typed.is_empty() {
        return Some(typed.to_lowercase());
    }
    let target = target::current_player(world, object_id)?;
    world
        .objects
        .get_component::<Player>(&target)
        .map(|p| p.name.to_lowercase())
}

/// The name of the target for the audit log, or "no-target".
fn target_display_name(world: &World, gm_object_id: i32) -> String {
    let Some(target_id) = target::current(world, gm_object_id) else {
        return "no-target".to_string();
    };
    maybe_object_name(world, target_id).unwrap_or(format!("object:{target_id}"))
}

/// Finds an online player by name. Upper and lower case make no difference.
pub(super) fn find_online_player(world: &World, name: &str) -> Option<i32> {
    world.clients.values().find_map(|cs| match cs {
        ClientSession::InGame(s) => {
            let oid = s.player_object_id();
            world
                .objects
                .get_component::<Player>(&oid)
                .filter(|p| p.name.eq_ignore_ascii_case(name))
                .map(|_| oid)
        }
        _ => None,
    })
}

/// The players and NPCs within `radius` of the center, measured in 2D and without the
/// center itself.
pub(super) fn creatures_in_range(
    world: &World,
    center_oid: i32,
    radius: i32,
    include_players: bool,
    include_npcs: bool,
) -> Vec<i32> {
    use crate::model::components::space::Position;
    let Some(&center) = world.objects.get_component::<Position>(&center_oid) else {
        return Vec::new();
    };
    let r = radius as f64;
    let mut out = Vec::new();
    if include_players {
        for cs in world.clients.values() {
            if let ClientSession::InGame(s) = cs {
                let oid = s.player_object_id();
                if oid == center_oid {
                    continue;
                }
                if world
                    .objects
                    .get_component::<Position>(&oid)
                    .is_some_and(|p| p.distance_2d(&center) <= r)
                {
                    out.push(oid);
                }
            }
        }
    }
    if include_npcs && let Some(region) = region_cell_of(world, center_oid) {
        for oid in world.npcs_visible_from(region) {
            if world
                .objects
                .get_component::<Position>(&oid)
                .is_some_and(|p| p.distance_2d(&center) <= r)
            {
                out.push(oid);
            }
        }
    }
    out
}

/// `RequestGMCommand` (0x7E): a GM looks at the data of a player, for example the inventory
/// or the skills. It needs the right `allowAltg`. Command 6, the warehouse, also accepts
/// the name of a clan.
pub(crate) fn handle_request_gm_command(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(gm_oid) = world.player_oid(client_id) else {
        return;
    };
    let Some(gm) = world.objects.get_component::<Player>(&gm_oid) else {
        return;
    };
    if !gm.is_gm(&world.data) || !world.data.admin.access_level(gm.access_level).allow_alt_g {
        return;
    }
    let mut r = commons::network::PacketReader::new(body);
    let Some(target_name) = r.read_string() else {
        return;
    };
    let Some(command) = r.read_i32() else { return };

    let target = find_online_player(world, &target_name);
    let clan_id = world
        .clans
        .values()
        .find(|c| c.name.eq_ignore_ascii_case(&target_name))
        .map(|c| c.id);
    if target.is_none() && (clan_id.is_none() || command != 6) {
        return;
    }

    match command {
        // The status window, with the dyes.
        1 => {
            let Some(t) = target else { return };
            send_character_info(world, client_id, t);
            send_henna_info(world, client_id, t);
        }
        2 => {
            let Some(t) = target else { return };
            let Some(cid) = clans::clan_of(world, t) else {
                return;
            };
            let Some(clan) = world.clans.get(&cid) else {
                return;
            };
            let pkt = server_packets::gm_view_pledge_info(
                clan,
                crate::game_loop::clans::clan_extras(world, cid),
                &target_name,
                &world.objects,
            );
            send_to_client(world, client_id, pkt);
        }
        3 => {
            let Some(t) = target else { return };
            send_skill_info(world, client_id, t, &target_name);
        }
        4 => {
            let Some(t) = target else { return };
            send_quest_info(world, client_id, t, &target_name);
        }
        // The inventory.
        5 => {
            let Some(t) = target else { return };
            let limit = crate::game_loop::stats::weight::inventory_limit(world, t);
            let Some(inv) = world
                .objects
                .get_component::<crate::model::inventory::Inventory>(&t)
            else {
                return;
            };
            let pkt = crate::network::enter_world::gm_view_item_list(
                &target_name,
                inv,
                &world.data,
                limit,
            );
            send_to_client(world, client_id, pkt);
            send_henna_info(world, client_id, t);
        }
        6 => send_warehouse(world, client_id, target, clan_id, &target_name),
        _ => {}
    }
}

fn send_character_info(world: &mut World, client_id: u32, target: i32) {
    let Some(view) = crate::model::PlayerView::of_world(world, target) else {
        return;
    };
    let is_gm = view.p.is_gm(&world.data);
    let state = crate::game_loop::character::player_info::char_info_state(world, target);
    let pkt = server_packets::gm_view_character_info(&view, &state, is_gm);
    send_to_client(world, client_id, pkt);
}

fn send_henna_info(world: &mut World, client_id: u32, target: i32) {
    let Some(slots) = world
        .objects
        .get_component::<crate::model::components::skills::HennaSlots>(&target)
        .cloned()
    else {
        return;
    };
    let sums = world.data.hennas.stat_sums(&slots.0);
    let dyes: Vec<i32> = slots.dye_ids().collect();
    let class_id = world
        .objects
        .get_component::<Player>(&target)
        .map_or(0, |p| p.class_id);
    let pkt = server_packets::gm_henna_info(
        [sums.int_, sums.str_, sums.con, sums.men, sums.dex, sums.wit],
        crate::game_loop::character::henna::max_slots(&world.data, class_id),
        &dyes,
    );
    send_to_client(world, client_id, pkt);
}

fn send_skill_info(world: &mut World, client_id: u32, target: i32, name: &str) {
    use crate::model::components::skills::{ClanSkills, SkillBook};
    let Some(book) = world.objects.get_component::<SkillBook>(&target) else {
        return;
    };
    let clan_ids: std::collections::HashSet<i32> = world
        .objects
        .get_component::<ClanSkills>(&target)
        .map(|c| c.0.keys().copied().collect())
        .unwrap_or_default();
    let rows: Vec<server_packets::GmSkillRow> = book
        .0
        .iter()
        .map(|(&id, &level)| {
            let passive = world.data.skill_data.get(id, level).is_some_and(|s| {
                s.operate_type == crate::model::skill::target::OperateType::Passive
            });
            server_packets::GmSkillRow {
                id,
                level,
                passive,
                clan_skill: clan_ids.contains(&id),
                enchantable: !world.data.skill_data.enchant_routes(id, level).is_empty(),
            }
        })
        .collect();
    // A clan with negative reputation cannot use its skills, so they are shown in grey.
    let clan_disabled = world
        .objects
        .get_component::<Player>(&target)
        .and_then(|p| world.clans.get(&p.clan_id))
        .is_some_and(|c| c.reputation_score < 0);
    let pkt = server_packets::gm_view_skill_info(name, &rows, clan_disabled);
    send_to_client(world, client_id, pkt);
}

fn send_quest_info(world: &mut World, client_id: u32, target: i32, name: &str) {
    let Some(quests) = world
        .objects
        .get_component::<crate::model::components::social::Quests>(&target)
        .cloned()
    else {
        return;
    };
    // Only quests that are started.
    let registry = world.quests.clone();
    let mut rows: Vec<(i32, i32)> = quests
        .0
        .iter()
        .filter_map(|(qname, state)| {
            registry
                .by_name(qname)
                .map(|s| (s.id(), state.cond()))
                .filter(|&(id, _)| id > 0)
        })
        .collect();
    rows.sort_unstable();
    let quest_items: Vec<crate::model::inventory::ItemInstance> = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&target)
        .map(|inv| {
            inv.items()
                .iter()
                .filter(|i| {
                    world
                        .data
                        .item_data
                        .get(i.item_id)
                        .is_some_and(|t| t.is_quest_item)
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let pkt = server_packets::gm_view_quest_info(name, &rows, &quest_items, &world.data);
    send_to_client(world, client_id, pkt);
}

fn send_warehouse(
    world: &mut World,
    client_id: u32,
    target: Option<i32>,
    clan_id: Option<i32>,
    name: &str,
) {
    let (name, adena, items) = match target {
        Some(t) => {
            let Some(wh) = world
                .objects
                .get_component::<crate::model::inventory::Warehouse>(&t)
            else {
                return;
            };
            (name.to_string(), wh.0.adena(), wh.0.items().to_vec())
        }
        // The window of a clan has the name of its leader.
        None => {
            let Some(clan) = clan_id.and_then(|id| world.clans.get(&id)) else {
                return;
            };
            (
                clan.leader_name().to_string(),
                clan.warehouse.0.adena(),
                clan.warehouse.0.items().to_vec(),
            )
        }
    };
    let pkt = server_packets::gm_view_warehouse_withdraw_list(&name, adena, &items, &world.data);
    send_to_client(world, client_id, pkt);
}
