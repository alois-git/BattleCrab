//! `RequestBypassToServer` (0x23) routing — the server side of every HTML
//! `action="bypass -h …"` button. Port of
//! `clientpackets/RequestBypassToServer.runImpl`.
//!
//! A command is accepted only when an open page the server sent offers it
//! (CT_0 `validateHtmlAction`, see `helpers::html`), and the object that
//! showed that page must still be within `INTERACTION_DISTANCE`. Commands
//! the client sends without a page (`_bbs…`, `_diary`, `manor_menu_select`,
//! …) skip the check, as in CT_0. Routes still re-check their own NPC and
//! range on top of it.
//!
//! Deviation from Java: an empty bypass logs and drops instead of
//! disconnecting.
//!
//! A bare `Script` command runs at the player's [`LastFolkNpc`], as CT_0
//! `Player.processScriptEvent` does.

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

/// CT_0 `RequestBypassToServer._possibleNonHtmlCommands`: commands a client
/// sends without a page offering them (community board, hero windows,
/// olympiad observer arena switch, manor menu), so they skip validation.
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

/// The origin object id of the open page that offers `action`, when that
/// object (if any) is still within `INTERACTION_DISTANCE`. Out of range is a
/// common case (the page stays open while the player walks away), so nothing
/// is logged for it.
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

/// `page_origin` is the object that showed the page offering `command`, 0 for
/// none (CT_0 passes it to the bypass handlers as their target).
fn route_bypass(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    page_origin: i32,
    command: &str,
) {
    if let Some(rest) = command.strip_prefix("npc_") {
        // `npc_<objectId>_<command>`: Java parses the id between the two
        // underscores and requires a command tail to act at all (the
        // ActionFailed terminator is sent regardless).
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
        // Bare quest link (`bypass -h Script <Name> [<event>]`), the form the
        // quest htmls use (CT_0 `ScriptLink`). Classic's `Quest` spelling is
        // still accepted.
        script_link_on_last_folk_npc(world, client_id, object_id, command);
    } else if let Some(html_path) = command.strip_prefix("Link ") {
        let npc_object_id = Some(page_origin)
            .filter(|id| world.objects.has_component::<crate::model::npc::Npc>(id))
            .unwrap_or(0);
        handle_link(world, client_id, npc_object_id, html_path.trim());
    } else if command.starts_with("player_help ") {
        // `bypasshandlers/PlayerHelp` — the in-game help book. 92 pages under
        // `data/html/help/` link to each other through it, and the `Book` item
        // handler opens the first one.
        handle_player_help(world, client_id, command);
    } else if command == "NpcViewMod" || command.starts_with("NpcViewMod ") {
        // `bypasshandlers/NpcViewMod`: the shift-click NPC info window's own
        // buttons (Show Drop / pages). Java resolves the target by object id
        // with no range check, so no `can_interact` gate here.
        view::handle_npc_view_bypass(world, client_id, object_id, command);
    } else if command.starts_with("admin_") {
        // Admin HTML-menu buttons (Java `RequestBypassToServer`'s `admin_`
        // branch) → the same entry as the `//command` bar, confirm enabled.
        crate::game_loop::admin::use_admin_command(world, client_id, command, true);
    } else if command.starts_with("sellbuff") {
        // `custom/SellBuff`'s bypass family — the buff shop's own menus. Java
        // registers these only when `SellBuffEnable` is on, which
        // `sell_buffs::handle_bypass` re-checks.
        let (cmd, rest) = command.split_once(' ').unwrap_or((command, ""));
        crate::game_loop::commerce::sell_buffs::handle_bypass(
            world, client_id, object_id, cmd, rest,
        );
    } else if command.starts_with("_bbs") {
        // Community-board buttons (`RequestBypassToServer`'s
        // `isCommunityBoardCommand` branch) — home, buffs, heal, teleport, …
        crate::game_loop::community_board::handle_parse_command(world, client_id, command);
    } else if let Some(arg) = command.strip_prefix("OlympiadArenaChange ") {
        // CT_0 `Olympiad.bypassChangeArena`: the observe page's arena links
        // carry the 0-based stadium index, and only move an observer.
        if crate::game_loop::olympiad::is_observing(world, object_id)
            && let Ok(arena) = arg.trim().parse::<i32>()
        {
            crate::game_loop::olympiad::enter_observer(world, client_id, object_id, arena);
        }
    } else if let Some(args) = command.strip_prefix("_diary") {
        // The hero-diary window (Java `Hero.showHeroDiary`): a hero-list link
        // `_diary?class=<classId>&page=<n>`.
        crate::game_loop::olympiad::show_hero_diary(world, client_id, args);
    } else if let Some(args) = command.strip_prefix("_match") {
        // The hero fight history (Java `Hero.showHeroFights`):
        // `_match?class=<classId>&page=<n>`.
        crate::game_loop::olympiad::show_hero_fights(world, client_id, args);
    } else if command.starts_with("refresh_fishing") {
        crate::game_loop::activities::fishing::championship::show_this_week(world, object_id);
    } else if command.starts_with("manor_menu_select") {
        // The chamberlain's manor.html buttons (Java `RequestBypassToServer`'s
        // `manor_menu_select` branch → `OnNpcManorBypass`). The folk NPC and
        // interaction range are re-derived/re-checked inside.
        crate::game_loop::manor::handle_manor_menu_select(world, client_id, object_id, command);
    } else {
        // Client-controlled, so the echo is bounded and deduped per connection
        // rather than written per request (see `super::probes`).
        super::dispatch::report_probe(world, client_id, super::probes::Probe::Bypass(command));
    }
}

/// A bare `Script <Name> [<event>]` command run against the player's last
/// folk NPC, when it is still in reach (CT_0 `Player.processScriptEvent`).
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

/// The `Link.java` whitelist (CT_0 Interlude's
/// `handlers/bypass/npc/Link.java` `VALID_LINKS`): only these files may be served through the
/// generic `Link <file>` bypass (everything else answers the empty-html
/// window, like Java's null content).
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

/// Port of `bypasshandlers/Link.java`: serve a whitelisted `data/html/`
/// page through a plain `NpcHtmlMessage`. The dialog anchor (`%objectId%`
/// and the html window's owner) is `useBypass`'s `target` — the NPC the
/// bypass was invoked on for the `npc_<id>_Link` form, and the NPC that
/// showed the page offering the link (0 when there is none) for the bare
/// form. The teleporter precaution is skipped (no teleporter pages are
/// in the whitelist).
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

/// Port of `bypasshandlers/PlayerHelp` — `bypass -h player_help <page>`.
///
/// The page name may carry an `#<itemId>` suffix, which Java turns into
/// `NpcHtmlMessage(0, itemId)`: an item-bound dialog the client does **not**
/// close when a button inside it is pressed, which is what lets the help book
/// page through its own "Next Page" links.
fn handle_player_help(world: &mut World, client_id: u32, command: &str) {
    // `command.substring(12)` — everything past `player_help `.
    let path = &command["player_help ".len()..];
    // Java's own traversal guard, verbatim.
    if path.is_empty() || path.contains("..") {
        return;
    }
    // `new StringTokenizer(path).nextToken()` — the first whitespace-delimited
    // token, then split on `#`.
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

/// Port of `bypasshandlers/TerritoryStatus` — the "local lord and tax rate"
/// button. 254 htm files carry it: fishermen, pet managers, warehouse keepers
/// and the `default/` folk pages.
///
/// `npc.getCastle()` is `findNearestCastle`, **not** the siege zone the NPC
/// stands in — which is why a fisherman in the middle of a town can answer at
/// all. `nearest_castle_at` is that lookup.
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

/// Port of `Npc.onBypassFeedback`: route an
/// NPC-scoped command by its first token. The caller has already verified
/// the NPC exists and is within `INTERACTION_DISTANCE`.
fn npc_bypass(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    npc_object_id: i32,
    command: &str,
) {
    // `DungeonGatekeeper.onBypassFeedback` matches its verbs by prefix.
    if crate::game_loop::seven_signs::dungeons::npc_bypass(
        world,
        client_id,
        object_id,
        npc_object_id,
        command,
    ) {
        return;
    }
    // `Fisherman.onBypassFeedback`: the fishing skill list and championship.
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
    // CT_0's `Rift` bypass handler, for any NPC.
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
    // CT_0's `Festival` bypass handler, for the festival guides and witches.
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
    // `BypassHandler` registers every handler verb lower-cased *and* lower-cases
    // the incoming one before the map lookup, so the whole `bypasshandlers/` set
    // is case-insensitive in Java — and the dist leans on it. Fold any casing
    // back onto the spelling the arms below use; verbs answered by an NPC
    // subclass override (`Teleporter`, `PetManager`,
    // `RaceManager`) are deliberately absent from the table
    // because Java matches those with a case-sensitive `startsWith`.
    let verb = canonical_handler_verb(raw_verb).unwrap_or(raw_verb);
    // Re-case the whole command too: the arms below (and the handlers they call)
    // cut their argument tail with `strip_prefix(verb)`, which would miss on a
    // differently-spelled original.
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
        // `bypasshandlers/Link.java` in its NPC-scoped form: the fisherman
        // manuals, warehouse/pet-manager info pages, craft and skill-enchant
        // help. Java routes both `Link <page>` and `npc_<id>_Link <page>` to
        // the same handler; here the NPC is the one that was clicked.
        "Link" => {
            let html_path = command.strip_prefix("Link").unwrap_or("").trim();
            handle_link(world, client_id, npc_object_id, html_path);
        }
        // `bypasshandlers/TerritoryStatus.java` — "See the local lord and tax
        // rate", on 254 of the dist's folk pages.
        "TerritoryStatus" => handle_territory_status(world, client_id, npc_object_id),
        // `bypasshandlers/Observation.java` — the Broadcasting Tower's seats.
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
        // `bypasshandlers/Loto.java` — the Lucky Lottery ticket seller dialog.
        "Loto" => crate::game_loop::activities::lottery::loto_bypass(
            world,
            client_id,
            object_id,
            npc_object_id,
            command,
        ),
        // `RaceManager` NPC — the Monster Race Track betting dialog (G26.5).
        "BuyTicket" | "ShowOdds" | "ShowInfo" | "ShowTickets" | "ShowTicket" | "CalculateWin"
        | "ViewHistory" => crate::game_loop::activities::monster_race::race_bypass(
            world,
            client_id,
            object_id,
            npc_object_id,
            command,
        ),
        // `bypasshandlers/ChatLink.java`: the follow-up dialog pages every
        // folk html walks through (`Chat 1` → `<npcId>-1.htm`). Java parses
        // the tail with `Integer.parseInt`, falling back to page 0 — and a
        // `Chat 0` on an NPC with an `ON_NPC_FIRST_TALK` listener fires that
        // quest event instead of the static page.
        // `DawnPriest.onBypassFeedback`: every `Chat` link reopens the landing page.
        "Chat" if crate::game_loop::seven_signs::priests::handles_chat(world, npc_object_id) => {
            crate::game_loop::seven_signs::priests::show_chat_window(
                world,
                client_id,
                object_id,
                npc_object_id,
            );
        }
        // `SignsPriest.onBypassFeedback`.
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
        // CT_0 `OlympiadManager.onBypassFeedback`: the Grand Olympiad
        // Manager's own links.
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
        // `bypasshandlers/PrivateWarehouse.java` / `ClanWarehouse.java`: all
        // four open with `if (!Config.ALLOW_WAREHOUSE) return false;`, which
        // refuses the *bypass* — the keeper still shows the button and the
        // click does nothing, rather than the link disappearing.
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
        // `bypasshandlers/ClanWarehouse.java`: the shared clan warehouse.
        "WithdrawC" => {
            crate::game_loop::commerce::warehouse::open_clan(world, client_id, object_id, true)
        }
        "DepositC" => {
            crate::game_loop::commerce::warehouse::open_clan(world, client_id, object_id, false)
        }
        // `bypasshandlers/Freight.java`: the account-package warehouse — the
        // withdraw half, and the cross-character send (`package_deposit` →
        // `PackageToList` → `RequestPackageSend`).
        "package_withdraw" => {
            crate::game_loop::commerce::warehouse::open_freight_withdraw(world, client_id)
        }
        "package_deposit" => {
            crate::game_loop::commerce::warehouse::open_freight_send(world, client_id)
        }
        // CT_0 `bypass/npc/Augment`: `Augment 1` = make window, `Augment 2`
        // = cancel window, read off the ninth character.
        "Augment" => {
            if let Some(arg) = command.get(8..9).and_then(|a| a.trim().parse().ok()) {
                augment::open_window(world, client_id, arg);
            }
        }
        // `Teleporter.onBypassFeedback` (G15.5): the gatekeeper verbs —
        // list windows + the actual teleport, gated on the instance class
        // like Java's subclass override.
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
        // `bypasshandlers/Buy.java`: merchants only.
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
        // `bypasshandlers/Sell.java`: merchants only — the `SellList` window.
        "Sell" if crate::game_loop::commerce::shop::is_merchant(world, npc_object_id) => {
            crate::game_loop::commerce::shop::show_sell_window(world, client_id, object_id);
        }
        // `bypasshandlers/Wear.java`: any NPC, gated on `AllowWear` — the
        // `ShopPreviewList` try-on window for the named buy list.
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
        // `bypasshandlers/SupportBlessing.java`: the Newbie Helper / Gatekeeper
        // Blessing of Protection (the `default/BlessingOfProtection.htm` button).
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
        // `bypasshandlers/Multisell.java`: the exchange windows every merchant,
        // pet manager, fisherman and Mammon html opens (`multisell <id>` full /
        // `exc_multisell <id>` inventory-only). Java parses the id off a fixed
        // offset (`substring(9)`/`substring(13)`) — the token split is the same
        // cut, and a non-numeric tail is Java's swallowed `NumberFormatException`.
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
        // `PetManager.onBypassFeedback` — the pet manager's three verbs. Its
        // `evolve.htm`/`exchange.htm` pages are already in the Link whitelist
        // above, so without these the buttons render and do nothing.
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
        // `bypasshandlers/npc/SkillList`: the trainer's "learn skills" button.
        "SkillList" => crate::game_loop::skills::trainer::skill_list_bypass(
            world,
            client_id,
            object_id,
            npc_object_id,
            command,
        ),
        // `bypasshandlers/npc/EnchantSkillList`: the "I want to enchant a skill"
        // button of the trainers and warehouse keepers who teach enchanting.
        "EnchantSkillList" => crate::game_loop::skills::enchant::show_enchant_skill_list_bypass(
            world,
            client_id,
            object_id,
            npc_object_id,
        ),
        // `handlers/bypass/npc/QuestList.java`: the client has the quest list
        // itself, the packet only opens it.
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

/// `handlers/bypass/npc/BuyShadowItem.java`: a merchant's page about the shadow
/// weapons of the player's level, with a link to buy them.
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

/// The `bypasshandlers/` verbs this module answers, in the spelling
/// [`npc_bypass`]'s match arms use. `BypassHandler.registerHandler` lower-cases
/// each `getBypassList()` entry and `getHandler` lower-cases the command, so a
/// html may spell them any way it likes — this dist does: Giran's luxury shop
/// (`30097` Galladucci / `30098` Alexandria) and six other merchant htmls emit
/// `Multisell`, and `ClanHallManager-10.html` emits `withdrawc`.
///
/// Verbs handled by an NPC `onBypassFeedback` override are *not* here: those go
/// through case-sensitive `startsWith` checks in Java, so they stay exact.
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

/// `RequestLinkHtml` (0x22) — an html `<a action="link ...">`, which serves a
/// page straight out of `data/html/` instead of running a bypass command.
///
/// An empty link is dropped and a link containing `..` is refused before it
/// can escape the html root. Then, as for a bypass, an open page must offer
/// the link and its origin object must still be within reach; the new page
/// keeps that origin.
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
