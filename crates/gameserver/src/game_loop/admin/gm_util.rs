//! Various commands for GMs: messages and announcements, the list of GMs, debugging,
//! reloading of data, settings, and buttons of the menus.

use crate::game_loop::admin::find_online_player;
use crate::game_loop::combat::target;
use crate::game_loop::helpers::{send_message, send_sm_bare_to_client};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::{clans, helpers, npc, skills};
use crate::model::Player;
use crate::model::components::player::AdminFlags;
use crate::model::components::social::PartyRef;
use crate::model::npc::Npc;
use crate::network::server_packets::{self, sm_ids};
use crate::session::ClientSession;
use crate::world::World;

/// `//gmliston` and `//gmlistoff`: they only send a message and change nothing. The list is
/// in [`super::handle_request_gm_list`].
pub(super) fn admin_gmlist(world: &mut World, client_id: u32, on: bool) {
    send_message(
        world,
        client_id,
        if on {
            "Registered into GM list."
        } else {
            "Removed from GM list."
        },
    );
    super::menu::show_admin_html(world, client_id, "gm_menu.htm");
}

/// `//diet on|off`: the weight that the GM carries no longer matters.
pub(super) fn admin_diet(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let mut flags = world
        .objects
        .get_component::<AdminFlags>(&object_id)
        .copied()
        .unwrap_or_default();
    match args.first().copied() {
        Some("on") => flags.diet = true,
        Some("off") => flags.diet = false,
        _ => {
            send_message(world, client_id, "Usage: //diet on|off");
            return;
        }
    }
    world.objects.add_components(&object_id, flags);
    send_message(
        world,
        client_id,
        if flags.diet {
            "Diet mode on."
        } else {
            "Diet mode off."
        },
    );
}

/// `//worldchat shout <message>`: sends a text to every player online.
pub(super) fn admin_worldchat(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    match args.first().copied() {
        Some("shout") => {
            let text = args[1..].join(" ");
            if text.is_empty() {
                send_message(world, client_id, "Usage: //worldchat shout <message>");
                return;
            }
            let name = helpers::player_name_or_empty(world, object_id);
            broadcast_text(world, &format!("{name}: {text}"));
        }
        _ => send_message(world, client_id, "Usage: //worldchat shout <message>"),
    }
}

/// `//online`: how many players are online.
pub(super) fn admin_online(world: &mut World, client_id: u32) {
    let mut total = 0;
    let mut gms = 0;
    for cs in world.clients.values() {
        if let ClientSession::InGame(s) = cs {
            total += 1;
            if world
                .objects
                .get_component::<Player>(&s.player_object_id())
                .is_some_and(|p| p.is_gm(&world.data))
            {
                gms += 1;
            }
        }
    }
    send_message(world, client_id, "=== Online ===");
    send_message(
        world,
        client_id,
        &format!("Players online: {total} (GMs: {gms})"),
    );
}

/// `//targetsay <text>`: lets the target say something.
pub(super) fn admin_targetsay(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(target) = target::current(world, object_id) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    if args.is_empty() {
        send_message(world, client_id, "Usage: //targetsay <text>");
        return;
    }
    let text = args.join(" ");
    let name = if let Some(p) = world.objects.get_component::<Player>(&target) {
        p.name.clone()
    } else if let Some(npc) = world.objects.get_component::<Npc>(&target) {
        world
            .data
            .npc_data
            .get(npc.npc_id)
            .map(|t| t.name.clone())
            .unwrap_or_default()
    } else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    let say = server_packets::creature_say(target, crate::enums::ChatType::General, &name, &text);
    broadcast::broadcast_including_self(world, target, &say);
}

/// `//msg <id>`: sends the system message with this number to the GM.
pub(super) fn admin_msg(world: &mut World, client_id: u32, args: &[&str]) {
    let Some(id) = helpers::nth_arg::<i16>(args, 0) else {
        send_message(world, client_id, "Command format: //msg <SYSTEM_MSG_ID>");
        return;
    };
    send_sm_bare_to_client(world, client_id, id);
}

/// `//announce_crit` and `//announce_screen <message>`: sends a text to all players, the
/// second one in the middle of the screen for 10 seconds.
pub(super) fn admin_announce_variant(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
    screen: bool,
) {
    if args.is_empty() {
        send_message(world, client_id, "Usage: //announce_screen <message>");
        return;
    }
    let text = args.join(" ");
    if screen {
        broadcast_packet(
            world,
            server_packets::ex_show_screen_message(&text, 2, 10_000),
        );
    } else {
        // An announcement on the screen has no name.
        let text = with_announcer_name(world, object_id, text);
        broadcast_text(world, &text);
    }
}

/// Adds the name of the GM if `GMAnnouncerName` is on.
pub(super) fn with_announcer_name(world: &World, object_id: i32, text: String) -> String {
    if !world.cfg.general.gm_announcer_name {
        return text;
    }
    match world.objects.get_component::<Player>(&object_id) {
        Some(p) => format!("{text} [{}]", p.name),
        None => text,
    }
}

/// `//html <path>` and `//loadhtml <path>`: shows an admin page.
pub(super) fn admin_html(world: &mut World, client_id: u32, args: &[&str]) {
    let Some(path) = args.first() else {
        send_message(world, client_id, "Usage: //html path");
        return;
    };
    super::menu::show_admin_html(world, client_id, path);
}

/// `//showdoors`: lists the doors nearby.
pub(super) fn admin_showdoors(world: &mut World, client_id: u32, object_id: i32) {
    let Some(region) = position::region_cell_of(world, object_id) else {
        return;
    };
    let ids = world.doors_visible_from(region);
    send_message(
        world,
        client_id,
        &format!("=== Doors in view ({}) ===", ids.len()),
    );
    for oid in ids {
        if let Some(d) = world
            .objects
            .get_component::<crate::model::door::Door>(&oid)
        {
            send_message(
                world,
                client_id,
                &format!("  door {} (obj {oid})", d.door_id),
            );
        }
    }
}

/// `//debug [packets|doors|geodata|movement] [on|off] [menu]`: switches a kind of debugging
/// on or off. Without an argument the page with the four switches opens. The drawings are
/// in `admin::debug_draw`.
pub(super) fn admin_debug(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(&sub) = args.first() else {
        return show_debug_menu(world, client_id, object_id);
    };
    // The buttons of the page add `menu`, and then the page is shown again.
    let menu = args.contains(&"menu");
    match sub {
        "packet" | "packets" => {
            let on = match args.get(1).copied() {
                Some("on") => true,
                Some("off") => false,
                _ => !world.debug_packets,
            };
            world.debug_packets = on;
            send_message(
                world,
                client_id,
                &format!(
                    "Packet debugging on console is {}.",
                    if on { "enabled" } else { "disabled" }
                ),
            );
            if menu {
                show_debug_menu(world, client_id, object_id);
            }
        }
        "door" | "doors" | "geo" | "geodata" | "move" | "movement" | "path" | "pathfind" => {
            let kind = match sub {
                "door" | "doors" => "doors",
                "geo" | "geodata" => "geodata",
                _ => "movement",
            };
            let (doors, geo, movement) = super::debug_draw::flags(world, object_id);
            let current = match kind {
                "doors" => doors,
                "geodata" => geo,
                _ => movement,
            };
            let on = match args.get(1).copied() {
                Some("on") => true,
                Some("off") => false,
                _ => !current,
            };
            super::debug_draw::set_debug(world, client_id, object_id, kind, on);
            if menu {
                show_debug_menu(world, client_id, object_id);
            }
        }
        _ => send_message(world, client_id, "Usage: //debug <parameter> <value>"),
    }
}

/// The page with the four switches and their current state.
fn show_debug_menu(world: &World, client_id: u32, object_id: i32) {
    let toggle = |on: bool, noun: &str| {
        if on {
            ("Disable", format!("{noun} off"))
        } else {
            ("Enable", format!("{noun} on"))
        }
    };
    let (doors, geo, movement) = super::debug_draw::flags(world, object_id);
    let (packets_status, packets_cmd) = toggle(world.debug_packets, "packets");
    let (doors_status, doors_cmd) = toggle(doors, "doors");
    let (geo_status, geo_cmd) = toggle(geo, "geodata");
    let (move_status, move_cmd) = toggle(movement, "movement");
    super::menu::show_admin_html_replace(
        world,
        client_id,
        "debug.htm",
        &[
            ("packets_status", packets_status.to_string()),
            ("packets", packets_cmd),
            ("doors_status", doors_status.to_string()),
            ("doors", doors_cmd),
            ("geodata_status", geo_status.to_string()),
            ("geodata", geo_cmd),
            ("movement_status", move_status.to_string()),
            ("movement", move_cmd),
        ],
    );
}

/// `//stats`: numbers about the whole server.
pub(super) fn admin_stats(world: &mut World, client_id: u32) {
    let online = world
        .clients
        .values()
        .filter(|c| matches!(c, ClientSession::InGame(_)))
        .count();
    let npcs: usize = world.npc_regions.values().map(|v| v.len()).sum();
    send_message(world, client_id, "=== Stats ===");
    send_message(
        world,
        client_id,
        &format!(
            "Online: {online}  NPCs: {npcs}  Parties: {}  Tick: {}",
            world.parties.len(),
            world.tick
        ),
    );
}

/// `//kick_non_gm`: kicks every player who is not a GM.
pub(super) fn admin_kick_non_gm(world: &mut World, client_id: u32) {
    let targets: Vec<i32> = world
        .in_game_player_oids()
        .filter(|oid| {
            !world
                .objects
                .get_component::<Player>(oid)
                .is_some_and(|p| p.is_gm(&world.data))
        })
        .collect();
    let n = targets.len();
    for oid in targets {
        helpers::disconnect_player(world, oid);
    }
    send_message(world, client_id, &format!("Kicked {n} non-GM player(s)."));
}

/// The button of the character page carries a name, which counts first. Without a name it
/// is the target of the GM.
fn resolve_named_or_target(world: &World, object_id: i32, args: &[&str]) -> Option<i32> {
    match args.first() {
        Some(name) => find_online_player(world, name),
        None => target::current_player(world, object_id),
    }
}

/// `//recall_party_menu <name>`: teleports the whole party of the player to the GM. Without
/// a name it is the target. A player without a party comes alone.
pub(super) fn admin_recall_party(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(target) = resolve_named_or_target(world, object_id, args) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    let Some(PartyRef(pid)) = world.objects.get_component::<PartyRef>(&target).copied() else {
        send_message(world, client_id, "Player is not in party.");
        recall_all(world, object_id, &[target]);
        return;
    };
    let members = world
        .parties
        .get(&pid)
        .map(|p| p.members.clone())
        .unwrap_or_default();
    recall_all(world, object_id, &members);
    send_message(
        world,
        client_id,
        &format!("Recalled {} party member(s).", members.len()),
    );
}

/// `//recall_clan_menu <name>`: teleports the online members of the player's clan to the
/// GM. The name works as in [`admin_recall_party`].
pub(super) fn admin_recall_clan(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(target) = resolve_named_or_target(world, object_id, args) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    let Some(clan_id) = clans::clan_of(world, target) else {
        send_message(world, client_id, "Player is not in a clan.");
        recall_all(world, object_id, &[target]);
        return;
    };
    let members: Vec<i32> = world
        .in_game_player_oids()
        .filter(|oid| {
            world
                .objects
                .get_component::<Player>(oid)
                .map(|p| p.clan_id)
                == Some(clan_id)
        })
        .collect();
    recall_all(world, object_id, &members);
    send_message(
        world,
        client_id,
        &format!("Recalled {} clan member(s).", members.len()),
    );
}

fn recall_all(world: &mut World, gm_oid: i32, members: &[i32]) {
    let Some(pos) = maybe_position(world, gm_oid) else {
        return;
    };
    for &oid in members {
        super::death::teleport_player(world, oid, pos.x, pos.y, pos.z);
    }
}

/// Sends a line of text to every player online.
fn broadcast_text(world: &World, text: &str) {
    broadcast_packet(
        world,
        server_packets::system_message_with(
            sm_ids::S1_2,
            &[server_packets::SmParam::Text(text.to_string())],
        ),
    );
}

fn broadcast_packet(world: &World, packet: Vec<u8>) {
    world.broadcast_to_all_online(&packet);
}

/// `//play_sounds [page]`: the pages with songs (`songs/songs.htm` and so on). Their
/// buttons use `//play_sound`.
pub(super) fn admin_play_sounds(world: &World, client_id: u32, args: &[&str]) {
    let page = args.first().copied().unwrap_or("");
    let file = if page.is_empty() {
        "songs/songs.htm".to_string()
    } else {
        format!("songs/songs{page}.htm")
    };
    super::menu::show_admin_html(world, client_id, &file);
}

/// `//event_menu`: lists the events with buttons to start and stop them.
pub(super) fn admin_event_menu(world: &World, client_id: u32) {
    let mut list = String::new();
    for name in crate::game_loop::events::EVENT_NAMES {
        list.push_str(&format!(
            "<tr><td>{name}</td>\
             <td><button value=\"Start\" action=\"bypass -h admin_event_start {name}\" \
             width=65 height=21 back=\"L2UI_CT1.Button_DF_Down\" fore=\"L2UI_CT1.Button_DF\"></td>\
             <td><button value=\"Stop\" action=\"bypass -h admin_event_stop {name}\" \
             width=65 height=21 back=\"L2UI_CT1.Button_DF_Down\" fore=\"L2UI_CT1.Button_DF\"></td></tr>"
        ));
    }
    super::menu::show_admin_html_replace(world, client_id, "gm_events.htm", &[("LIST", list)]);
}

/// `//bbs`: opens the community board.
pub(super) fn admin_bbs(world: &mut World, client_id: u32, object_id: i32) {
    crate::game_loop::community_board::open_home_for_admin(world, client_id, object_id);
}

/// The numbers of the rules that a GM can be allowed to ignore, see [`COND_OVERRIDES`].
/// This one is about items.
pub(crate) const ITEM_CONDITIONS_ORDINAL: u8 = 1;

/// Conditions of skills.
pub(crate) const SKILL_CONDITIONS_ORDINAL: u8 = 2;

/// Destroying items that cannot be destroyed.
pub(crate) const DESTROY_ALL_ITEMS_ORDINAL: u8 = 12;

/// Dropping items that cannot be dropped. This is not the same as
/// [`ITEM_CONDITIONS_ORDINAL`], which counts for trading.
pub(crate) const DROP_ALL_ITEMS_ORDINAL: u8 = 15;

/// All rules at once. A GM who has never used `//set_exception` starts with it.
pub(crate) fn all_exceptions_mask() -> u64 {
    COND_OVERRIDES.iter().map(|&(o, _)| 1u64 << o).sum()
}

/// The number of each rule, which is also its bit, and the text on the page.
pub(crate) const COND_OVERRIDES: &[(u8, &str)] = &[
    (0, "Overrides maximum states conditions"),
    (1, "Overrides item usage conditions"),
    (2, "Overrides skill usage conditions"),
    (3, "Overrides zone conditions"),
    (4, "Overrides castle conditions"),
    (5, "Overrides fortress conditions"),
    (6, "Overrides clan hall conditions"),
    (7, "Overrides floods conditions"),
    (8, "Overrides chat conditions"),
    (9, "Overrides instance conditions"),
    (10, "Overrides quest conditions"),
    (11, "Overrides death penalty conditions"),
    (12, "Overrides item destroy conditions"),
    (13, "Overrides the conditions to see hidden players"),
    (14, "Overrides target conditions"),
    (15, "Overrides item drop conditions"),
];

/// `//tradeoff on|off|status`: refuses trades with the GM.
pub(super) fn admin_tradeoff(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    match args.first().copied() {
        Some("on") | Some("off") => {
            let on = args[0] == "on";
            if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
                p.trade_refusal = on;
            }
            send_message(
                world,
                client_id,
                if on {
                    "Trade refusal enabled"
                } else {
                    "Trade refusal disabled"
                },
            );
        }
        _ => {
            let on = world
                .objects
                .get_component::<Player>(&object_id)
                .is_some_and(|p| p.trade_refusal);
            send_message(
                world,
                client_id,
                &format!(
                    "Trade refusal now {}",
                    if on { "enabled" } else { "disabled" }
                ),
            );
        }
    }
}

/// `//exceptions`: the page with the rules that the GM ignores.
pub(super) fn admin_exceptions(world: &mut World, client_id: u32, object_id: i32) {
    let mask = world
        .objects
        .get_component::<Player>(&object_id)
        .map_or(0, |p| p.cond_overrides);
    let mut rows = String::new();
    for &(ord, descr) in COND_OVERRIDES {
        let on = mask & (1u64 << ord) != 0;
        rows.push_str(&format!(
            "<tr><td fixwidth=\"180\">{descr}:</td><td><a action=\"bypass -h \
             admin_set_exception {ord}\">{}</a></td></tr>",
            if on { "Disable" } else { "Enable" }
        ));
    }
    super::menu::show_admin_html_replace(
        world,
        client_id,
        "cond_override.htm",
        &[("cond_table", rows)],
    );
}

/// `//set_exception <ordinal|enable_all|disable_all>`.
pub(super) fn admin_set_exception(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let Some(&token) = args.first() else {
        send_message(
            world,
            client_id,
            "Usage: //set_exception <id|enable_all|disable_all>",
        );
        return;
    };
    let all_mask: u64 = all_exceptions_mask();
    match token {
        "enable_all" => {
            if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
                p.cond_overrides = all_mask;
            }
            send_message(
                world,
                client_id,
                "All condition exceptions have been enabled.",
            );
        }
        "disable_all" => {
            if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
                p.cond_overrides = 0;
            }
            send_message(
                world,
                client_id,
                "All condition exceptions have been disabled.",
            );
        }
        t => {
            let Some(&(ord, descr)) = t
                .parse::<u8>()
                .ok()
                .and_then(|n| COND_OVERRIDES.iter().find(|&&(o, _)| o == n))
            else {
                send_message(
                    world,
                    client_id,
                    "Usage: //set_exception <id|enable_all|disable_all>",
                );
                return;
            };
            let now = {
                let Some(p) = world.objects.get_component_mut::<Player>(&object_id) else {
                    return;
                };
                p.cond_overrides ^= 1u64 << ord;
                p.cond_overrides & (1u64 << ord) != 0
            };
            send_message(
                world,
                client_id,
                &format!(
                    "You've {} {descr}",
                    if now { "enabled" } else { "disabled" }
                ),
            );
        }
    }
    admin_exceptions(world, client_id, object_id);
}

/// `//show_quests`: lists the scripts and quests that belong to the selected NPC, with
/// links to `//quest_info`. The "Quests" button of the NPC page uses it. For the quests of
/// a player there is `//charquestmenu`.
pub(super) fn admin_show_quests(world: &mut World, client_id: u32, object_id: i32) {
    let Some(target) = target::current(world, object_id) else {
        send_message(world, client_id, "Get a target first.");
        return;
    };
    let npc_id = npc::npc_id_of(world, target);
    if npc_id.is_none() && !world.objects.has_component::<Player>(&target) {
        send_message(world, client_id, "Invalid Target.");
        return;
    }
    // A player has no scripts, so the list is empty.
    let mut rows = String::new();
    if let Some(npc_id) = npc_id {
        for name in world.quests.clone().scripts_for_npc(npc_id) {
            rows.push_str(&format!(
                "<tr><td colspan=\"4\"><font color=\"LEVEL\">\
                 <a action=\"bypass -h admin_quest_info {name}\">{name}</a></font></td></tr>"
            ));
        }
    }
    super::menu::show_admin_html_replace(
        world,
        client_id,
        "npc-quests.htm",
        &[
            ("quests", rows),
            ("objid", target.to_string()),
            ("questName", String::new()),
        ],
    );
}

/// `//quest_info [name]`: lists the quests and scripts, or shows one of them.
pub(super) fn admin_quest_info(world: &mut World, client_id: u32, args: &[&str]) {
    let quests = world.quests.clone();
    if let Some(&name) = args.first() {
        let Some(script) = quests.by_name(name) else {
            send_message(
                world,
                client_id,
                &format!("Couldn't find quest or script: {name}"),
            );
            return;
        };
        let html = format!(
            "<html><title>{}</title><body>ID: {}<br>Start NPCs: {:?}<br>Talk NPCs: {:?}<br>\
             First-talk NPCs: {:?}<br></body></html>",
            script.name(),
            script.id(),
            script.start_npcs(),
            script.talk_npcs(),
            script.first_talk_npcs(),
        );
        super::menu::send_admin_html_content(world, client_id, &html);
        return;
    }
    let mut rows = String::new();
    for name in quests.names() {
        rows.push_str(&format!(
            "<tr><td><a action=\"bypass -h admin_quest_info {name}\">{name}</a></td></tr>"
        ));
    }
    let html = format!(
        "<html><title>Quest scripts</title><body><table width=270>{rows}</table></body></html>"
    );
    super::menu::send_admin_html_content(world, client_id, &html);
}

/// `//clanhall [id [give|take]]`: lists the clan halls and their owners, gives one to the
/// clan of the target, or takes it away.
pub(super) fn admin_clanhall(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(hall_id) = helpers::nth_arg::<i32>(args, 0) else {
        let mut halls: Vec<_> = world.clan_halls.values().collect();
        halls.sort_by_key(|h| h.id);
        let rows: String = halls
            .iter()
            .map(|h| {
                let owner = if h.owner_id == 0 {
                    "free".to_string()
                } else {
                    world
                        .clans
                        .get(&h.owner_id)
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|| h.owner_id.to_string())
                };
                format!(
                    "<tr><td>{}</td><td>{}</td><td>{owner}</td></tr>",
                    h.id, h.name
                )
            })
            .collect();
        let html = format!(
            "<html><title>Clan Halls</title><body><table width=270>\
             <tr><td>Id</td><td>Name</td><td>Owner</td></tr>{rows}</table>\
             <br>//clanhall &lt;id&gt; give|take</body></html>"
        );
        super::menu::send_admin_html_content(world, client_id, &html);
        return;
    };
    if !world.clan_halls.contains_key(&hall_id) {
        send_message(world, client_id, "No such clan hall.");
        return;
    }
    match args.get(1).copied() {
        Some("give") => {
            let clan_id =
                target::current(world, object_id).and_then(|oid| clans::clan_of(world, oid));
            let Some(clan_id) = clan_id else {
                send_message(world, client_id, "Target a member of the receiving clan.");
                return;
            };
            if clans::hall_ownership::owns_a_hall(world, clan_id) {
                send_message(world, client_id, "That clan already owns a hall.");
                return;
            }
            clans::hall_ownership::give_hall(world, hall_id, clan_id);
            send_message(
                world,
                client_id,
                &format!("Clan hall {hall_id} given to clan {clan_id}."),
            );
        }
        Some("take") => {
            clans::hall_ownership::free_hall(world, hall_id);
            send_message(
                world,
                client_id,
                &format!("Clan hall {hall_id} is now free."),
            );
        }
        _ => send_message(world, client_id, "Usage: //clanhall <id> give|take"),
    }
}

/// `//reload <section>`: reads a part of the data files again. Scripts cannot be reloaded.
pub(super) fn admin_reload(world: &mut World, client_id: u32, args: &[&str]) {
    let Some(&what) = args.first() else {
        send_message(
            world,
            client_id,
            "Usage: //reload <config|access|npc|skill|item|multisell|buylist|teleport|fish|fishingmonsters|fishingrods|html>",
        );
        return;
    };
    let root = world.data.root.clone();
    let msg = match what {
        "config" => {
            world.cfg = crate::config::Config::load_from(&root).combat();
            "Configs reloaded."
        }
        "access" => {
            world.data.admin = crate::data::AdminData::load_from(&root);
            "Access levels reloaded."
        }
        "npc" => {
            world.data.npc_data = crate::data::NpcData::load_from(&root);
            "NPC templates reloaded (respawn with //respawnall to apply)."
        }
        "skill" => {
            world.data.skill_data = crate::data::SkillData::load_from(&root);
            "Skill data reloaded."
        }
        "item" => {
            world.data.item_data = crate::data::ItemData::load_from(&root);
            "Item templates reloaded."
        }
        "multisell" => {
            world.data.multisells = crate::data::MultisellData::load_from(
                &root,
                &world.data.item_data,
                world.cfg.general.custom_multisell_load,
                world.cfg.general.correct_prices,
            );
            "Multisell lists reloaded."
        }
        "buylist" => {
            // `//reload buylist` also uses the current `MaxEquipableItemGrade`, so a change
            // in the settings shows without a restart.
            let max_grade = world.cfg.character.max_equipable_item_grade;
            world.data.buy_lists = crate::data::BuyListData::load_from(
                &root,
                &world.data.item_data,
                max_grade,
                world.cfg.general.custom_buylist_load,
                world.cfg.general.correct_prices,
            );
            "Buylists reloaded."
        }
        "teleport" => {
            world.data.teleporters = crate::data::TeleporterData::load_from(&root);
            "Teleporter lists reloaded."
        }
        "fish" | "fishingmonsters" | "fishingrods" => {
            world.data.interlude_fishing =
                crate::data::interlude_fishing_data::InterludeFishingData::load_from(&root);
            "Fishing data reloaded."
        }
        "quest" | "script" => "Scripts are compiled in — rebuild and restart to change them.",
        "htm" | "html" => {
            admin_reload_html(world, client_id, &root, args.get(1).copied());
            return;
        }
        _ => {
            send_message(
                world,
                client_id,
                &format!("Unknown reload section '{what}'."),
            );
            return;
        }
    };
    send_message(world, client_id, msg);
}

/// `//reload html [path]`: reads one page, one folder or all pages again.
fn admin_reload_html(world: &World, client_id: u32, root: &str, path: Option<&str>) {
    use crate::data::htm_cache;
    let Some(path) = path else {
        let stats = htm_cache::reload_cache(root);
        send_message(
            world,
            client_id,
            &format!(
                "Cache[HTML]: {:.3} megabytes on {} files loaded",
                stats.megabytes(),
                stats.files
            ),
        );
        return;
    };
    let file = std::path::PathBuf::from(format!("{root}data/html/{path}"));
    let msg = match htm_cache::reload_cache_path(&file) {
        Some(_) => format!(
            "Reloaded Htm File:{}.",
            file.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        ),
        None => "File or Directory does not exist.".to_string(),
    };
    send_message(world, client_id, &msg);
}

/// `//switch_gm_buffs`: does nothing but answer.
pub(super) fn admin_switch_gm_buffs(world: &World, client_id: u32) {
    send_message(world, client_id, "There is nothing to switch.");
}

/// `//config_server`: shows the rates and lets the GM change them through `//setconfig`.
pub(super) fn admin_config_server(world: &World, client_id: u32) {
    let r = &world.cfg.rates;
    let row = |label: &str, value: f64, var: &str, key: &str| {
        format!(
            "<tr><td><font color=\"LEVEL\">{label}</font> = {value}</td>\
             <td><edit var=\"{var}\" width=40 height=15></td>\
             <td><button value=\"Set\" action=\"bypass -h admin_setconfig {key} ${var}\" \
             width=40 height=25 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td></tr>"
        )
    };
    let html = format!(
        "<html><title>L2J :: Config</title><body>\
         <center><table width=270><tr>\
         <td width=60><button value=\"Main\" action=\"bypass admin_admin\" width=60 height=25 \
         back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td>\
         <td width=150>Config Server Panel</td>\
         <td width=60><button value=\"Back\" action=\"bypass admin_admin4\" width=60 height=25 \
         back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td></tr></table></center><br>\
         <center><table width=260><tr><td width=140></td><td width=40></td><td width=40></td></tr>\
         <tr><td><font color=\"00AA00\">Drop:</font></td><td></td><td></td></tr>\
         {}{}{}\
         <tr><td width=140></td><td width=40></td><td width=40></td></tr>\
         </table></body></html>",
        row("Rate EXP", r.rate_xp, "param1", "RateXp"),
        row("Rate SP", r.rate_sp, "param2", "RateSp"),
        row(
            "Rate Drop Spoil",
            r.spoil_drop_chance_multiplier,
            "param4",
            "RateDropSpoil"
        ),
    );
    super::menu::send_admin_html_content(world, client_id, &html);
}

/// `//setconfig <parameter> <value>`: changes one of the three rates of the page. Any other
/// name is answered as if it had worked, but nothing changes.
pub(super) fn admin_setconfig(world: &mut World, client_id: u32, args: &[&str]) {
    let (Some(name), Some(raw)) = (args.first(), args.get(1)) else {
        send_message(world, client_id, "Usage: //setconfig <parameter> <value>");
        return;
    };
    let Ok(value) = raw.parse::<f64>() else {
        send_message(world, client_id, "Usage: //setconfig <parameter> <value>");
        return;
    };
    match *name {
        "RateXp" => world.cfg.rates.rate_xp = value,
        "RateSp" => world.cfg.rates.rate_sp = value,
        "RateDropSpoil" => world.cfg.rates.spoil_drop_chance_multiplier = value,
        // The message below comes all the same.
        _ => {}
    }
    send_message(
        world,
        client_id,
        &format!("Config parameter {name} set to {raw}"),
    );
    admin_config_server(world, client_id);
}

/// `//skill_test <id>`: plays the animation of a skill, from the target to the GM. The
/// skill is never really cast. Without a target only the usage is shown.
pub(super) fn admin_skill_test(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let usage = "Command format is //skill_test <ID>";
    let target = target::current(world, object_id);
    let (Some(skill_id), Some(target_oid)) = (helpers::nth_arg::<i32>(args, 0), target) else {
        send_message(world, client_id, usage);
        return;
    };
    // For a door or an item the GM plays it.
    let caster_oid = if helpers::is_playable(world, target_oid)
        || crate::game_loop::combat::is_npc_oid(target_oid)
    {
        target_oid
    } else {
        object_id
    };
    let Some(skill) = skills::skill_by_id(world, skill_id, 1) else {
        send_message(world, client_id, usage);
        return;
    };
    let (Some(caster_pos), Some(gm_pos)) = (
        maybe_position(world, caster_oid),
        maybe_position(world, object_id),
    ) else {
        return;
    };
    // The creature looks at the GM.
    if caster_oid == object_id {
        target::set_target(world, client_id, object_id, Some(object_id));
    } else {
        world.objects.add_components(
            &caster_oid,
            crate::model::components::combat::TargetRef(Some(object_id)),
        );
    }
    let pkt = server_packets::magic_skill_use_raw(
        (caster_oid, caster_pos.x, caster_pos.y, caster_pos.z),
        (object_id, gm_pos.x, gm_pos.y, gm_pos.z),
        skill_id,
        1,
        skill.hit_time,
    );
    broadcast::broadcast_including_self(world, caster_oid, &pkt);
}
