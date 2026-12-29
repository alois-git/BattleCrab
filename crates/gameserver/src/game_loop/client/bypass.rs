//! `RequestBypassToServer` (0x23): the player clicked a link or button on an html page.
//! This sends the command to the code that handles it.
//!
//! A command is only accepted if an open page offers it and the player is still near the
//! NPC that showed the page. A few commands come from the client itself without a page, so
//! they skip this check.

use crate::game_loop::combat::target::can_interact;
use crate::game_loop::helpers::{
    send_action_failed, send_item_html, send_npc_html, validate_html_action,
};
use crate::game_loop::items::augment;
use crate::game_loop::npc::{teleporter, view};
use crate::game_loop::space::position;
use crate::model::components::player::LastFolkNpc;
use crate::network::client_packets as cp;
use crate::world::World;
use tracing::warn;

/// Commands that the client sends without a page: the community board, the hero windows,
/// the Olympiad arenas and the manor menu.
const NON_HTML_COMMAND_PREFIXES: &[&str] = &[
    "item_",
    "_bbs",
    "bbs",
    "_mail",
    "_friend",
    "_match",
    "_diary",
    "OlympiadArenaChange",
    "manor_menu_select",
    "report",
];

pub(crate) fn handle_request_bypass_to_server(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(command) = cp::social::read_bypass_command(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };

    if command.is_empty() {
        warn!("Bypass: client {client_id} sent empty bypass, dropped.");
        return;
    }
    let needs_validation = !NON_HTML_COMMAND_PREFIXES
        .iter()
        .any(|prefix| command.starts_with(prefix));
    let page_origin = if needs_validation {
        let Some(origin) = offered_action_origin(world, client_id, object_id, &command) else {
            return;
        };
        origin
    } else {
        0
    };
    route_bypass(world, client_id, object_id, page_origin, &command);
    crate::game_loop::quests::notify_player_bypass(world, object_id, &command);
}

/// The NPC whose open page offers `action`, if the player is still near it. The page stays
/// open when the player walks away, so being too far is normal and not logged.
fn offered_action_origin(world: &World, client_id: u32, player: i32, action: &str) -> Option<i32> {
    let origin = validate_html_action(world, client_id, action)?;
    let in_reach = origin <= 0
        || crate::geo::distance::within_3d(
            world,
            player,
            origin,
            crate::game_loop::combat::target::INTERACTION_DISTANCE,
        );
    in_reach.then_some(origin)
}

/// `page_origin` is the object whose page offered the command, or 0 if there is none.
fn route_bypass(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    page_origin: i32,
    command: &str,
) {
    if let Some(rest) = command.strip_prefix("npc_") {
        // `npc_<objectId>_<command>`
        if let Some((id_str, npc_command)) = rest.split_once('_')
            && let Ok(npc_object_id) = id_str.parse::<i32>()
            && world
                .objects
                .has_component::<crate::model::npc::Npc>(&npc_object_id)
            && can_interact(world, object_id, npc_object_id)
        {
            npc_bypass(world, client_id, object_id, npc_object_id, npc_command);
        }
        send_action_failed(world, client_id);
    } else if command == "Quest"
        || command.starts_with("Quest ")
        || command == "Script"
        || command.starts_with("Script ")
    {
        // `Script <Name> [<event>]`: a link of a quest page. Some pages write `Quest`
        // instead.
        script_link_on_last_folk_npc(world, client_id, object_id, command);
    } else if let Some(html_path) = command.strip_prefix("Link ") {
        let npc_object_id = Some(page_origin)
            .filter(|id| world.objects.has_component::<crate::model::npc::Npc>(id))
            .unwrap_or(0);
        handle_link(world, client_id, npc_object_id, html_path.trim());
    } else if command.starts_with("player_help ") {
        // The help pages, which link to each other. Books use them too.
        handle_player_help(world, client_id, command);
    } else if command == "NpcViewMod" || command.starts_with("NpcViewMod ") {
        // The buttons of the NPC info window. The NPC may be far away.
        view::handle_npc_view_bypass(world, client_id, object_id, command);
    } else if command.starts_with("admin_") {
        // Buttons on the pages for game masters. They work like the `//command` bar.
        crate::game_loop::admin::use_admin_command(world, client_id, command, true);
    } else if command.starts_with("sellbuff") {
        // The pages of a buff shop.
        let (cmd, rest) = command.split_once(' ').unwrap_or((command, ""));
        crate::game_loop::commerce::sell_buffs::handle_bypass(
            world, client_id, object_id, cmd, rest,
        );
    } else if command.starts_with("_bbs") {
        // The community board.
        crate::game_loop::community_board::handle_parse_command(world, client_id, command);
    } else if let Some(arg) = command.strip_prefix("OlympiadArenaChange ") {
        // `OlympiadArenaChange <index>`: an observer switches to another arena. The first
        // one is 0.
        if crate::game_loop::olympiad::is_observing(world, object_id)
            && let Ok(arena) = arg.trim().parse::<i32>()
        {
            crate::game_loop::olympiad::enter_observer(world, client_id, object_id, arena);
        }
    } else if let Some(args) = command.strip_prefix("_diary") {
        // `_diary?class=<classId>&page=<n>`: the diary of a hero.
        crate::game_loop::olympiad::show_hero_diary(world, client_id, args);
    } else if let Some(args) = command.strip_prefix("_match") {
        // `_match?class=<classId>&page=<n>`: the fights of a hero.
        crate::game_loop::olympiad::show_hero_fights(world, client_id, args);
    } else if command.starts_with("refresh_fishing") {
        crate::game_loop::activities::fishing::championship::show_this_week(world, object_id);
    } else if command.starts_with("manor_menu_select") {
        // The manor buttons of the chamberlain.
        crate::game_loop::manor::handle_manor_menu_select(world, client_id, object_id, command);
    } else {
        // Client-controlled, so the echo is bounded and deduped per connection
        // rather than written per request (see `super::probes`).
        super::dispatch::report_probe(world, client_id, super::probes::Probe::Bypass(command));
    }
}

/// Runs a quest link without an NPC id with the NPC the player last talked to, if it is
/// still near.
pub(crate) fn script_link_on_last_folk_npc(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    command: &str,
) {
    let Some(&LastFolkNpc(npc_object_id)) = world.objects.get_component::<LastFolkNpc>(&object_id)
    else {
        return;
    };
    if world
        .objects
        .has_component::<crate::model::npc::Npc>(&npc_object_id)
        && can_interact(world, object_id, npc_object_id)
    {
        npc_bypass(world, client_id, object_id, npc_object_id, command);
    }
}

/// The only pages that a `Link` command can open. For any other one the player gets an
/// empty page.
const VALID_LINKS: &[&str] = &[
    "adventurer_guildsman/AboutHighLevelGuilds.htm",
    "adventurer_guildsman/AboutNewLifeCrystals.htm",
    "common/augmentation_01.htm",
    "common/augmentation_02.htm",
    "common/crafting_01.htm",
    "common/duals_01.htm",
    "common/duals_02.htm",
    "common/duals_03.htm",
    "common/g_cube_warehouse001.htm",
    "common/weapon_sa_01.htm",
    "common/welcomeback002.htm",
    "common/welcomeback003.htm",
    "default/BlessingOfProtection.htm",
    "default/SupportMagic.htm",
    "fisherman/fishing_championship.htm",
    "fortress/foreman.htm",
    "olympiad/hero_main2.htm",
    "seven_signs/blkmrkt_1.htm",
    "seven_signs/blkmrkt_2.htm",
    "seven_signs/mammblack_1a.htm",
    "seven_signs/mammblack_1b.htm",
    "seven_signs/mammblack_1c.htm",
    "seven_signs/mammblack_2a.htm",
    "seven_signs/mammblack_2b.htm",
    "seven_signs/mammmerch_1.htm",
    "seven_signs/mammmerch_1a.htm",
    "seven_signs/mammmerch_1b.htm",
    "warehouse/clanwh.htm",
    "warehouse/privatewh.htm",
];

/// Opens one of the pages in [`VALID_LINKS`]. The new page belongs to the NPC the player
/// clicked on, or to the one that showed the old page (0 if there is none).
fn handle_link(world: &mut World, client_id: u32, npc_object_id: i32, html_path: &str) {
    if html_path.is_empty() || html_path.contains("..") {
        warn!("Bypass: client {client_id} sent invalid link html [{html_path}].");
        return;
    }
    let content = if VALID_LINKS.contains(&html_path) {
        crate::data::htm_cache::read_htm_for_client(
            world,
            client_id,
            format!("{}data/html/{html_path}", world.data.root),
        )
    } else {
        None
    };
    let html = content
        .map(|c| c.replace("%objectId%", &npc_object_id.to_string()))
        .unwrap_or_default();
    send_npc_html(world, client_id, npc_object_id, &html);
}

/// `player_help <page>`: opens a help page. The name can end with `#<itemId>`. The page
/// then belongs to that item, and the client keeps it open when the player clicks on a link
/// in it.
fn handle_player_help(world: &mut World, client_id: u32, command: &str) {
    let path = &command["player_help ".len()..];
    if path.is_empty() || path.contains("..") {
        return;
    }
    // The name of the page, with an item id after `#` if there is one.
    let token = path.split_whitespace().next().unwrap_or("");
    let (page, item_id) = match token.split_once('#') {
        Some((page, id)) => (page, id.parse::<i32>().unwrap_or(0)),
        None => (token, 0),
    };
    let html = crate::data::htm_cache::read_htm_for_client(
        world,
        client_id,
        format!("{}data/html/help/{page}", world.data.root),
    )
    .unwrap_or_default();
    send_item_html(world, client_id, 0, item_id, &html);
}

/// Shows who owns the castle of this area and its tax rate. This is the nearest castle, so
/// it also works far from its siege zone.
fn handle_territory_status(world: &mut World, client_id: u32, npc_object_id: i32) {
    let Some(pos) = position::maybe_position(world, npc_object_id) else {
        return;
    };
    let Some(castle_id) = world.data.zone_data.nearest_castle_at(pos.x, pos.y, pos.z) else {
        return;
    };
    let owner = crate::game_loop::siege::owner_clan_id_opt(world, castle_id);
    let file = if owner.is_some() {
        "territorystatus.htm"
    } else {
        "territorynoclan.htm"
    };
    let Some(mut html) = crate::data::htm_cache::read_htm_for_client(
        world,
        client_id,
        format!("{}data/html/{file}", world.data.root),
    ) else {
        return;
    };
    if let Some(clan_id) = owner
        && let Some(clan) = world.clans.get(&clan_id)
    {
        let leader = clan
            .members
            .iter()
            .find(|m| m.char_id == clan.leader_id)
            .map(|m| m.name.clone())
            .unwrap_or_default();
        html = html
            .replace("%clanname%", &clan.name)
            .replace("%clanleadername%", &leader);
    }
    let castle_name = world
        .castle(castle_id)
        .map(|c| c.name.clone())
        .unwrap_or_default();
    let tax = crate::game_loop::siege::treasury::tax_percent(world, castle_id);
    // Castles 1..=6 are Aden, 7..=9 (Goddard, Rune, Schuttgart) are Elmore.
    let territory = if castle_id > 6 {
        "The Kingdom of Elmore"
    } else {
        "The Kingdom of Aden"
    };
    let html = html
        .replace("%castlename%", &castle_name)
        .replace("%taxpercent%", &tax.to_string())
        .replace("%objectId%", &npc_object_id.to_string())
        .replace("%territory%", territory);
    send_npc_html(world, client_id, npc_object_id, &html);
}

/// Handles a command for an NPC. The caller has checked that the NPC exists and is near
/// enough.
fn npc_bypass(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    npc_object_id: i32,
    command: &str,
) {
    if crate::game_loop::seven_signs::dungeons::npc_bypass(
        world,
        client_id,
        object_id,
        npc_object_id,
        command,
    ) {
        return;
    }
    if crate::game_loop::activities::fishing::fisherman::npc_bypass(
        world,
        client_id,
        object_id,
        npc_object_id,
        command,
    ) {
        return;
    }
    if crate::game_loop::npc::clan_hall::npc_bypass(
        world,
        client_id,
        object_id,
        npc_object_id,
        command,
    ) {
        return;
    }
    if crate::game_loop::seven_signs::rift::npc_bypass(
        world,
        client_id,
        object_id,
        npc_object_id,
        command,
    ) {
        return;
    }
    let raw_verb = command.split(' ').next().unwrap_or("");
    if crate::game_loop::seven_signs::festival::guide::is_festival_link(raw_verb)
        && crate::game_loop::seven_signs::festival::guide::npc_bypass(
            world,
            client_id,
            object_id,
            npc_object_id,
            command,
        )
    {
        return;
    }
    // Most commands can be written with any mix of upper and lower case, and the pages do
    // that. Change them to the spelling used below. A few commands of special NPCs are not
    // in the list, because for them the case matters.
    let verb = canonical_handler_verb(raw_verb).unwrap_or(raw_verb);
    // Write the command as the code below expects it, because the handlers cut off its
    // first word.
    let recased;
    let command = if verb == raw_verb {
        command
    } else {
        recased = format!("{verb}{}", &command[raw_verb.len()..]);
        recased.as_str()
    };
    match verb {
        "Quest" | "Script" => crate::game_loop::quests::quest_link(
            world,
            client_id,
            object_id,
            npc_object_id,
            command,
        ),
        // `Link <page>`: opens a page of general information.
        "Link" => {
            let html_path = command.strip_prefix("Link").unwrap_or("").trim();
            handle_link(world, client_id, npc_object_id, html_path);
        }
        // "See the local lord and tax rate".
        "TerritoryStatus" => handle_territory_status(world, client_id, npc_object_id),
        // The seats of the Broadcasting Tower.
        "observe" | "observesiege" | "observeoracle" => {
            let args = command.strip_prefix(verb).unwrap_or("").trim();
            crate::game_loop::space::observation::handle_bypass(
                world,
                client_id,
                object_id,
                npc_object_id,
                verb,
                args,
            );
        }
        "Loto" => crate::game_loop::activities::lottery::loto_bypass(
            world,
            client_id,
            object_id,
            npc_object_id,
            command,
        ),
        // The Race Manager of the Monster Race Track.
        "BuyTicket" | "ShowOdds" | "ShowInfo" | "ShowTickets" | "ShowTicket" | "CalculateWin"
        | "ViewHistory" => crate::game_loop::activities::monster_race::race_bypass(
            world,
            client_id,
            object_id,
            npc_object_id,
            command,
        ),
        // `Chat <n>`: opens page `n` of the NPC. The priests of the Seven Signs always go
        // back to their first page.
        "Chat" if crate::game_loop::seven_signs::priests::handles_chat(world, npc_object_id) => {
            crate::game_loop::seven_signs::priests::show_chat_window(
                world,
                client_id,
                object_id,
                npc_object_id,
            );
        }
        "SevenSignsDesc" | "SevenSigns"
            if crate::game_loop::seven_signs::priests::handles(world, npc_object_id) =>
        {
            crate::game_loop::seven_signs::priests::npc_bypass(
                world,
                client_id,
                object_id,
                npc_object_id,
                command,
            )
        }
        "Chat" => {
            let value = command
                .strip_prefix("Chat")
                .and_then(|s| s.trim().parse::<i32>().ok())
                .unwrap_or(0);
            let npc_id = world
                .objects
                .get_component::<crate::model::npc::Npc>(&npc_object_id)
                .map_or(0, |n| n.npc_id);
            if value == 0
                && crate::game_loop::quests::notify_first_talk(
                    world,
                    client_id,
                    object_id,
                    npc_object_id,
                    npc_id,
                )
            {
                return;
            }
            crate::game_loop::combat::target::show_chat_window(
                world,
                client_id,
                npc_object_id,
                value,
            );
        }
        // The Olympiad manager.
        "OlympiadDesc" | "OlympiadNoble" | "Olympiad"
            if crate::game_loop::olympiad::manager::is_olympiad_manager(world, npc_object_id) =>
        {
            crate::game_loop::olympiad::manager::npc_bypass(
                world,
                client_id,
                object_id,
                npc_object_id,
                command,
            );
        }
        // If `AllowWarehouse` is off, the buttons are still there but do nothing.
        "WithdrawP" | "DepositP" | "WithdrawC" | "DepositC"
            if !world.cfg.general.allow_warehouse => {}
        "WithdrawP" => {
            crate::game_loop::commerce::warehouse::set_active(
                world,
                object_id,
                crate::model::components::commerce::ActiveWarehouse::Private,
            );
            crate::game_loop::commerce::warehouse::open_withdraw_window(world, client_id);
        }
        "DepositP" => {
            crate::game_loop::commerce::warehouse::set_active(
                world,
                object_id,
                crate::model::components::commerce::ActiveWarehouse::Private,
            );
            crate::game_loop::commerce::warehouse::open_deposit_window(world, client_id);
        }
        "WithdrawC" => {
            crate::game_loop::commerce::warehouse::open_clan(world, client_id, object_id, true)
        }
        "DepositC" => {
            crate::game_loop::commerce::warehouse::open_clan(world, client_id, object_id, false)
        }
        // Freight: items sent between the characters of an account.
        "package_withdraw" => {
            crate::game_loop::commerce::warehouse::open_freight_withdraw(world, client_id)
        }
        "package_deposit" => {
            crate::game_loop::commerce::warehouse::open_freight_send(world, client_id)
        }
        // `Augment 1` opens the window to augment a weapon, `Augment 2` the one to remove
        // the augmentation.
        "Augment" => {
            if let Some(arg) = command.get(8..9).and_then(|a| a.trim().parse().ok()) {
                augment::open_window(world, client_id, arg);
            }
        }
        // The gatekeepers.
        "showTeleports" | "showTeleportsHunting" | "teleport" | "showNoblesSelect"
            if teleporter::is_teleporter(world, npc_object_id) =>
        {
            teleporter::handle_bypass(world, client_id, object_id, npc_object_id, command);
        }
        "open_doors" | "close_doors" | "tele"
            if crate::game_loop::npc::doorman::is_doorman(world, npc_object_id) =>
        {
            crate::game_loop::npc::doorman::handle_bypass(
                world,
                client_id,
                object_id,
                npc_object_id,
                command,
            );
        }
        "Buy" if crate::game_loop::commerce::shop::is_merchant(world, npc_object_id) => {
            if let Some(list_id) = command
                .strip_prefix("Buy")
                .and_then(|s| s.trim().parse::<i32>().ok())
            {
                crate::game_loop::commerce::shop::show_buy_window(
                    world,
                    client_id,
                    object_id,
                    npc_object_id,
                    list_id,
                );
            }
        }
        "Sell" if crate::game_loop::commerce::shop::is_merchant(world, npc_object_id) => {
            crate::game_loop::commerce::shop::show_sell_window(world, client_id, object_id);
        }
        // `Wear <list>`: tries on items of a shop, if `AllowWear` is on.
        "Wear" => {
            if let Some(list_id) = command
                .split(' ')
                .nth(1)
                .and_then(|s| s.trim().parse::<i32>().ok())
            {
                crate::game_loop::commerce::shop::show_wear_window(
                    world, client_id, object_id, list_id,
                );
            }
        }
        // The Blessing of Protection for new players.
        "GiveBlessing" => crate::game_loop::npc::support_magic::give_blessing(
            world,
            client_id,
            object_id,
            npc_object_id,
        ),
        "SupportMagic" => crate::game_loop::npc::support_magic::support_magic(
            world,
            client_id,
            object_id,
            npc_object_id,
        ),
        // `multisell <id>` opens an exchange window. `exc_multisell <id>` only lists what
        // the player has the items for.
        "multisell" | "exc_multisell" => {
            if let Some(list_id) = command
                .split_once(' ')
                .and_then(|(_, rest)| rest.trim().parse::<i32>().ok())
            {
                crate::game_loop::commerce::multisell::separate_and_send(
                    world,
                    client_id,
                    object_id,
                    Some(npc_object_id),
                    list_id,
                    verb == "exc_multisell",
                );
            } else {
                warn!("Bypass: bad multisell command [{command}].");
            }
        }
        "exchange" => crate::game_loop::servitor::evolve::handle_exchange(
            world,
            client_id,
            object_id,
            npc_object_id,
            command,
        ),
        "evolve" => crate::game_loop::servitor::evolve::handle_evolve(
            world,
            client_id,
            object_id,
            npc_object_id,
            command,
        ),
        "restore" => crate::game_loop::servitor::evolve::handle_restore(
            world,
            client_id,
            object_id,
            npc_object_id,
            command,
        ),
        // The button of a trainer to learn skills.
        "SkillList" => crate::game_loop::skills::trainer::skill_list_bypass(
            world,
            client_id,
            object_id,
            npc_object_id,
            command,
        ),
        // The button of a trainer or warehouse keeper to enchant a skill.
        "EnchantSkillList" => crate::game_loop::skills::enchant::show_enchant_skill_list_bypass(
            world,
            client_id,
            object_id,
            npc_object_id,
        ),
        // The client knows the quests itself. The packet only opens the window.
        "questlist" => {
            if crate::game_loop::npc::npc_template(world, npc_object_id)
                .is_some_and(|t| t.type_name == "Adventurer")
            {
                crate::game_loop::helpers::send_to_client(
                    world,
                    client_id,
                    crate::network::server_packets::ex_show_quest_info(),
                );
            }
        }
        "BuyShadowItem" => show_shadow_weapon_page(world, client_id, object_id, npc_object_id),
        // Same treatment as the top-level router's fallback: an unrecognised
        // verb is a client statement, deduped and bounded per connection.
        _ => super::dispatch::report_probe(world, client_id, super::probes::Probe::Bypass(command)),
    }
}

/// A page about shadow weapons for the player's level, with a link to buy them.
fn show_shadow_weapon_page(world: &World, client_id: u32, player: i32, npc_object_id: i32) {
    if !crate::game_loop::commerce::shop::is_merchant(world, npc_object_id) {
        return;
    }
    let page = match crate::game_loop::helpers::level_of(world, player).unwrap_or(0) {
        ..40 => "shadow_item-lowlevel.htm",
        40..46 => "shadow_item_d.htm",
        46..52 => "shadow_item_c.htm",
        _ => "shadow_item_b.htm",
    };
    let path = format!("{}data/html/common/{page}", world.data.root);
    let Some(html) = crate::data::htm_cache::read_htm_for_client(world, client_id, path) else {
        warn!("Missing shadow weapon page: {page}");
        return;
    };
    let html = html.replace("%objectId%", &npc_object_id.to_string());
    send_npc_html(world, client_id, npc_object_id, &html);
}

/// The commands that may be written with any mix of upper and lower case, in the spelling
/// used by [`npc_bypass`].
fn canonical_handler_verb(verb: &str) -> Option<&'static str> {
    const HANDLER_VERBS: &[&str] = &[
        "Quest",
        "Script",
        "Link",
        "Chat",
        "Loto",
        "TerritoryStatus",
        "observe",
        "observesiege",
        "observeoracle",
        "Buy",
        "Sell",
        "Wear",
        "Augment",
        "multisell",
        "exc_multisell",
        "WithdrawP",
        "DepositP",
        "WithdrawC",
        "DepositC",
        "package_withdraw",
        "package_deposit",
        "GiveBlessing",
        "SupportMagic",
        "SkillList",
        "EnchantSkillList",
        "questlist",
        "BuyShadowItem",
    ];
    HANDLER_VERBS
        .iter()
        .find(|v| v.eq_ignore_ascii_case(verb))
        .copied()
}

/// `RequestLinkHtml` (0x22): the player clicked a `link` on a page, which opens another
/// page. An open page must offer the link, and the player must still be near its NPC. A
/// link with `..` is refused, so nobody can read files outside the html folder.
pub(crate) fn handle_request_link_html(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let mut r = commons::network::PacketReader::new(body);
    let Some(link) = r.read_string() else {
        return;
    };
    if link.is_empty() {
        warn!("Player {player} sent empty html link!");
        return;
    }
    if link.contains("..") {
        warn!("Player {player} sent invalid html link: link {link}");
        return;
    }
    let action = format!("link {link}");
    let Some(npc_object_id) = offered_action_origin(world, client_id, player, &action) else {
        return;
    };
    let path = format!("{}data/html/{link}", world.data.root);
    let Some(html) = crate::data::htm_cache::read_htm_for_client(world, client_id, path) else {
        warn!("Player {player} requested missing html link: {link}");
        return;
    };
    let html = html.replace("%objectId%", &npc_object_id.to_string());
    send_npc_html(world, client_id, npc_object_id, &html);
}
