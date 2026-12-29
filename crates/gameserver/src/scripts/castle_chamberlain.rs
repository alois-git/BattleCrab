//! CT_0 `ai/others/CastleChamberlain`: the castle owner's console. Report, tax
//! rate, vault, gates, reinforced doors and traps, rented castle functions,
//! banishing, siege clans, manor, items and the lord's crown.
//!
//! The server obeys only links it has sent. On top of that, the commands
//! whose arguments decide a price, a door, a level or a destination are
//! looked up on the page that offers them (`is_offered`); for the teleport
//! and buff lists that page follows the function's current level, so a page
//! left open after the level dropped is refused.

use crate::data::item_data::ADENA_ID;
use crate::game_loop::helpers::{format_amount, player_var, set_player_var};
use crate::game_loop::manor::{castle_owner_clan_id, chamberlain_castle_id};
use crate::game_loop::npc::doors::set_door_by_id;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::seven_signs::castles;
use crate::game_loop::siege::treasury::{
    LORDS_CROWN, add_to_treasury_no_tax, banish_foreigners, castle_function, door_upgrade_ratio,
    next_tax_percent, remove_castle_function, seed_income, set_door_upgrade, set_next_tax_percent,
    set_trap_upgrade, tax_percent, tax_revenue, trap_upgrade_level, treasury,
    update_castle_function,
};
use crate::model::Player;
use crate::model::castle::{
    FUNC_RESTORE_EXP, FUNC_RESTORE_HP, FUNC_RESTORE_MP, FUNC_SUPPORT, FUNC_TELEPORT,
};
use crate::model::clan::{
    CS_DISMISS, CS_MANAGE_SIEGE, CS_MANOR_ADMIN, CS_OPEN_DOOR, CS_SET_FUNCTIONS, CS_TAXES,
    CS_USE_FUNCTIONS,
};
use crate::model::seven_signs::{Cabal, Seal};
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;

/// Java `BUFFS` — the buffer function's 28-entry cast list, indexed by the
/// `cast_buff <index>` bypass off `castlebuff-05/08.html`.
const BUFFS: [(i32, i32); 28] = [
    (4342, 2), // Wind Walk
    (4343, 3), // Decrease Weight
    (4344, 3), // Shield
    (4346, 4), // Mental Shield
    (4345, 3), // Might
    (4347, 2), // Bless the Body
    (4349, 1), // Magic Barrier
    (4350, 1), // Resist Shock
    (4348, 2), // Bless the Soul
    (4351, 2), // Concentration
    (4352, 1), // Berserker Spirit
    (4353, 2), // Bless Shield
    (4358, 1), // Guidance
    (4354, 1), // Vampiric Rage
    (4347, 6), // Bless the Body
    (4349, 2), // Magic Barrier
    (4350, 4), // Resist Shock
    (4348, 6), // Bless the Soul
    (4351, 6), // Concentration
    (4352, 2), // Berserker Spirit
    (4353, 6), // Bless Shield
    (4358, 3), // Guidance
    (4354, 4), // Vampiric Rage
    (4355, 1), // Acumen
    (4356, 1), // Empower
    (4357, 1), // Haste
    (4359, 1), // Focus
    (4360, 1), // Death Whisper
];

pub struct CastleChamberlain;

const CHAMBERLAIN_IDS: &[i32] = &[
    35100, // Gludio
    35142, // Dion
    35184, // Giran
    35226, // Oren
    35274, // Aden
    35316, // Innadril
    35363, // Goddard
    35509, // Rune
    35555, // Schuttgart
];

/// Pages a link may ask for by file name.
const STATIC_PAGES: &[&str] = &[
    "chamberlain-01.html",
    "manor-help-01.html",
    "manor-help-02.html",
    "manor-help-03.html",
    "manor-help-04.html",
    "manor-help-05.html",
];

impl QuestScript for CastleChamberlain {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "CastleChamberlain"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/CastleChamberlain"
    }
    fn start_npcs(&self) -> &[i32] {
        CHAMBERLAIN_IDS
    }
    fn talk_npcs(&self) -> &[i32] {
        CHAMBERLAIN_IDS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        CHAMBERLAIN_IDS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        // Java `onFirstTalk`: the owner console, or the "not your castle" page.
        Some(
            if is_owner(ctx) {
                "chamberlain-01.html"
            } else {
                "chamberlain-04.html"
            }
            .to_string(),
        )
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if STATIC_PAGES.contains(&event) {
            return Some(event.to_string());
        }
        let mut tokens = event.split_whitespace();
        match tokens.next().unwrap_or("") {
            "manor" => manor(ctx),
            "manage_tax" => manage_tax(ctx),
            "set_tax" => set_tax(ctx, number_or_zero(&mut tokens)?),
            "manage_vault" => vault_page(ctx),
            "deposit" => deposit(ctx, number_or_zero(&mut tokens)?),
            "withdraw" => withdraw(ctx, number_or_zero(&mut tokens)?),
            "siege_functions" => siege_functions(ctx),
            "receive_report" => receive_report(ctx),
            "manage_functions" => manage_functions(ctx),
            "banish_foreigner_show" => banish_show(ctx),
            "banish_foreigner" => banish(ctx),
            "doors" => doors_page(ctx),
            "operate_door" => operate_door(ctx, event),
            "manage_doors" => manage_doors(ctx, event),
            "upgrade_doors" => upgrade_doors(ctx, event),
            "upgrade_doors_confirm" => upgrade_doors_confirm(ctx, event),
            "manage_trap" => manage_trap(ctx, &mut tokens),
            "upgrade_trap" => upgrade_trap(ctx, &mut tokens),
            "upgrade_trap_confirm" => upgrade_trap_confirm(ctx, &mut tokens),
            "additional_functions" => Some(
                if set_func_access(ctx) {
                    "castletdecomanage.html"
                } else {
                    "chamberlain-21.html"
                }
                .to_string(),
            ),
            "recovery" => recovery_page(ctx),
            "other" => other_page(ctx),
            "HP" => func_confirm(ctx, FUNC_RESTORE_HP, number(&mut tokens)?),
            "MP" => func_confirm(ctx, FUNC_RESTORE_MP, number(&mut tokens)?),
            "XP" => func_confirm(ctx, FUNC_RESTORE_EXP, number(&mut tokens)?),
            "TP" => func_confirm(ctx, FUNC_TELEPORT, number(&mut tokens)?),
            "BF" => func_confirm(ctx, FUNC_SUPPORT, number(&mut tokens)?),
            "set_func" => set_func(ctx, &mut tokens),
            "functions" => functions_page(ctx),
            "teleport" => teleport(ctx),
            "goto" => goto_teleport(ctx, &mut tokens),
            "buffer" => buffer_page(ctx),
            "cast_buff" => cast_buff(ctx, &mut tokens),
            "list_siege_clans" => list_siege_clans(ctx),
            "products" => products(ctx),
            "buy" => buy(ctx, &mut tokens),
            "give_crown" => give_crown(ctx),
            "manors_cert" => manors_cert(ctx, false),
            "manors_cert_confirm" => manors_cert(ctx, true),
            _ => None,
        }
    }
}

/// An amount typed in a page's edit box; an empty box is 0.
fn number_or_zero<'a>(tokens: &mut impl Iterator<Item = &'a str>) -> Option<i64> {
    tokens.next().map_or(Some(0), |t| t.parse().ok())
}

fn number<'a>(tokens: &mut impl Iterator<Item = &'a str>) -> Option<i32> {
    tokens.next()?.parse().ok()
}

/// Whether `page` has a link that sends `command`.
fn is_offered(ctx: &QuestCtx, page: &str, command: &str) -> bool {
    ctx.get_htm(page)
        .contains(&format!("CastleChamberlain {command}\""))
}

/// `manage_tax`: the form for a member with vault rights, a note for the rest of
/// the owning clan.
fn manage_tax(ctx: &mut QuestCtx) -> Option<String> {
    let page = if vault_access(ctx) {
        if siege_in_progress(ctx) {
            return Some("chamberlain-08.html".to_string());
        }
        "castlesettaxrate.html"
    } else if is_owner(ctx) {
        "chamberlain-03.html"
    } else {
        return Some("chamberlain-21.html".to_string());
    };
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    let current = tax_percent(ctx.world, castle_id);
    let next = next_tax_percent(ctx.world, castle_id);
    Some(
        ctx.get_htm(page)
            .replace("%tax_rate%", &current.to_string())
            .replace("%next_tax_rate%", &next.to_string())
            .replace("%tax_limit%", &tax_limit_percent(ctx).to_string()),
    )
}

/// CT_0 `getTaxLimit`.
fn tax_limit_percent(ctx: &QuestCtx) -> i64 {
    i64::from(castles::tax_limit_percent(castles::strife_owner(ctx.world)))
}

/// `set_tax`. CT_0 also accepts a negative rate from a forged packet, which
/// would sell below cost and drain the vault; it is ignored here.
fn set_tax(ctx: &mut QuestCtx, tax: i64) -> Option<String> {
    if !vault_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    if siege_in_progress(ctx) {
        return Some("chamberlain-08.html".to_string());
    }
    if tax < 0 {
        return None;
    }
    let tax_limit = tax_limit_percent(ctx);
    if tax > tax_limit {
        return Some(
            ctx.get_htm("castletoohightaxrate.html")
                .replace("%tax_limit%", &tax_limit.to_string()),
        );
    }
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    set_next_tax_percent(ctx.world, castle_id, tax as i32);
    Some(
        ctx.get_htm("castleaftersettaxrate.html")
            .replace("%next_tax_rate%", &tax.to_string()),
    )
}

/// `manage_vault`: the treasury, and what will be added to it at midnight.
fn vault_page(ctx: &mut QuestCtx) -> Option<String> {
    if !vault_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    let tax_revenue = tax_revenue(ctx.world, castle_id);
    let seed_income = seed_income(ctx.world, castle_id);
    Some(
        ctx.get_htm("castlemanagevault.html")
            .replace("%tax_income%", &format_amount(castle_treasury(ctx)))
            .replace("%tax_income_reserved%", &format_amount(tax_revenue))
            .replace("%seed_income%", &format_amount(seed_income)),
    )
}

/// Java `case "deposit"`: `0 < amount < MAX_ADENA`, the player must hold it,
/// and it lands in the treasury untaxed. Java always returns the main page —
/// including when the amount was out of range or unaffordable (the "not enough
/// adena" system message is the only feedback).
fn deposit(ctx: &mut QuestCtx, amount: i64) -> Option<String> {
    if !vault_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    if amount > 0 && amount < ctx.world.cfg.character.max_adena {
        if ctx.take_exactly(ADENA_ID, amount) {
            if let Some(castle_id) = chamberlain_castle_id(ctx.npc_id) {
                add_to_treasury_no_tax(ctx.world, castle_id, amount);
            }
        } else {
            crate::game_loop::helpers::send_sm_bare_to_client(
                ctx.world,
                ctx.client_id,
                sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA,
            );
        }
    }
    Some("chamberlain-01.html".to_string())
}

fn withdraw(ctx: &mut QuestCtx, amount: i64) -> Option<String> {
    if !vault_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    if amount > 0 && add_to_treasury_no_tax(ctx.world, castle_id, -amount) {
        ctx.give_adena(amount, false);
        return Some("chamberlain-01.html".to_string());
    }
    Some(
        ctx.get_htm("castlenotenoughbalance.html")
            .replace("%tax_income%", &format_amount(castle_treasury(ctx)))
            .replace("%withdraw_amount%", &format_amount(amount)),
    )
}

/// Java's shared vault gate: `isOwner(player, npc) && hasClanPrivilege(CS_TAXES)`.
fn vault_access(ctx: &QuestCtx) -> bool {
    is_owner(ctx) && ctx.has_clan_privilege(CS_TAXES)
}

/// This chamberlain's castle vault balance.
fn castle_treasury(ctx: &QuestCtx) -> i64 {
    chamberlain_castle_id(ctx.npc_id).map_or(0, |id| treasury(ctx.world, id))
}

/// Java `case "manor"`: gated on `Config.ALLOW_MANOR`; an authorized owner sees
/// `manor.html`, anyone else `chamberlain-21.html`; when the manor is disabled
/// the player just gets the "deactivated" chat line.
fn manor(ctx: &mut QuestCtx) -> Option<String> {
    if !ctx.world.cfg.general.allow_manor {
        crate::game_loop::helpers::send_sm_to_client(
            ctx.world,
            ctx.client_id,
            sm_ids::S1_2,
            &[SmParam::Text("Manor system is deactivated.".to_string())],
        );
        return None;
    }
    Some(
        if is_owner(ctx) && ctx.has_clan_privilege(CS_MANOR_ADMIN) {
            "manor.html"
        } else {
            "chamberlain-21.html"
        }
        .to_string(),
    )
}

// ---------------------------------------------------------------------------
// Reports, banish, doors
// ---------------------------------------------------------------------------

fn siege_functions(ctx: &mut QuestCtx) -> Option<String> {
    Some(
        if !set_func_access(ctx) {
            "chamberlain-21.html"
        } else if siege_in_progress(ctx) {
            "chamberlain-08.html"
        } else {
            "chamberlain-12.html"
        }
        .to_string(),
    )
}

/// `receive_report` (`chamberlain-02.html`): the lord's overview page.
fn receive_report(ctx: &mut QuestCtx) -> Option<String> {
    if !is_my_lord(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    if siege_in_progress(ctx) {
        return Some("chamberlain-07.html".to_string());
    }
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    let clan_id = castle_owner_clan_id(ctx.world, castle_id)?;
    let (clan_name, leader_name) = ctx
        .world
        .clans
        .get(&clan_id)
        .map(|c| (c.name.clone(), c.leader_name().to_string()))
        .unwrap_or_default();
    Some(
        ctx.get_htm("chamberlain-02.html")
            .replace("%clanleadername%", &leader_name)
            .replace("%clanname%", &clan_name)
            .replace("%castlename%", &castle_name(ctx))
            .replace("%ss_event%", castles::period_name(ctx.world))
            .replace(
                "%ss_avarice%",
                castles::owner_name(ctx.world, Seal::Avarice),
            )
            .replace("%ss_gnosis%", castles::owner_name(ctx.world, Seal::Gnosis))
            .replace("%ss_strife%", castles::owner_name(ctx.world, Seal::Strife)),
    )
}

fn manage_functions(ctx: &mut QuestCtx) -> Option<String> {
    Some(
        if !is_owner(ctx) {
            "chamberlain-21.html"
        } else if siege_in_progress(ctx) {
            "chamberlain-08.html"
        } else {
            "chamberlain-23.html"
        }
        .to_string(),
    )
}

fn banish_show(ctx: &mut QuestCtx) -> Option<String> {
    Some(
        if !is_owner(ctx) || !ctx.has_clan_privilege(CS_DISMISS) {
            "chamberlain-21.html"
        } else if siege_in_progress(ctx) {
            "chamberlain-08.html"
        } else {
            "chamberlain-10.html"
        }
        .to_string(),
    )
}

fn banish(ctx: &mut QuestCtx) -> Option<String> {
    if !(is_owner(ctx) && ctx.has_clan_privilege(CS_DISMISS)) {
        return Some("chamberlain-21.html".to_string());
    }
    if siege_in_progress(ctx) {
        return Some("chamberlain-08.html".to_string());
    }
    if let Some(castle_id) = chamberlain_castle_id(ctx.npc_id) {
        banish_foreigners(ctx.world, castle_id);
    }
    Some("chamberlain-11.html".to_string())
}

fn doors_page(ctx: &mut QuestCtx) -> Option<String> {
    Some(if !is_owner(ctx) || !ctx.has_clan_privilege(CS_OPEN_DOOR) {
        "chamberlain-21.html".to_string()
    } else if siege_in_progress(ctx) {
        "chamberlain-08.html".to_string()
    } else {
        format!("{}-d.html", ctx.npc_id)
    })
}

/// `operate_door <1|0> <door id>…`. A GM of another clan gets the page, but
/// `Castle.openCloseDoor` moves nothing for them.
fn operate_door(ctx: &mut QuestCtx, event: &str) -> Option<String> {
    if !is_owner(ctx) || !ctx.has_clan_privilege(CS_OPEN_DOOR) {
        return Some("chamberlain-21.html".to_string());
    }
    if siege_in_progress(ctx) {
        return Some("chamberlain-08.html".to_string());
    }
    if !is_offered(ctx, &format!("{}-d.html", ctx.npc_id), event) {
        return None;
    }
    let mut args = event.split_whitespace().skip(1);
    let open = number(&mut args)? == 1;
    if is_in_owning_clan(ctx) {
        for door_id in args.filter_map(|t| t.parse().ok()) {
            set_door_by_id(ctx.world, door_id, open);
        }
    }
    let page = if open {
        "chamberlain-05.html"
    } else {
        "chamberlain-06.html"
    };
    Some(page.to_string())
}

// ---------------------------------------------------------------------------
// Door / trap upgrades
// ---------------------------------------------------------------------------

/// `manage_doors`: the doors to choose from; `manage_doors <type> <door id>…`:
/// how much to reinforce them.
fn manage_doors(ctx: &mut QuestCtx, event: &str) -> Option<String> {
    if !set_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let rest: Vec<&str> = event.split_whitespace().skip(1).collect();
    if rest.is_empty() {
        return Some(format!("{}-du.html", ctx.npc_id));
    }
    Some(
        ctx.get_htm("chamberlain-13.html")
            .replace("%type%", rest[0])
            .replace("%doors%", &format!(" {}", rest[1..].join(" "))),
    )
}

/// `upgrade_doors <type> <level> <doors…>` — the price-confirm page.
fn upgrade_doors(ctx: &mut QuestCtx, event: &str) -> Option<String> {
    if !set_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let rest: Vec<&str> = event.split_whitespace().skip(1).collect();
    let ty = rest.first()?.parse::<i32>().ok()?;
    let level = rest.get(1)?.parse::<i32>().ok()?;
    Some(
        ctx.get_htm("chamberlain-14.html")
            .replace(
                "%gate_price%",
                &door_upgrade_price(ctx, ty, level).unwrap_or(0).to_string(),
            )
            .replace("%event%", &rest.join(" ")),
    )
}

/// `upgrade_doors_confirm <type> <level> <door id> [door id]` — pay and apply.
fn upgrade_doors_confirm(ctx: &mut QuestCtx, event: &str) -> Option<String> {
    if !set_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    if siege_in_progress(ctx) {
        return Some("chamberlain-08.html".to_string());
    }
    let mut args = event.split_whitespace().skip(1);
    let ty = number(&mut args)?;
    let level = number(&mut args)?;
    let doors: Vec<i32> = args.map(|t| t.parse()).collect::<Result<_, _>>().ok()?;
    let price = door_upgrade_price(ctx, ty, level)?;
    let door_ids: Vec<String> = doors.iter().map(i32::to_string).collect();
    let choice = format!("manage_doors {ty} {}", door_ids.join(" "));
    if !is_offered(ctx, &format!("{}-du.html", ctx.npc_id), &choice) {
        return None;
    }
    let current = door_upgrade_ratio(ctx.world, *doors.first()?);
    if current >= level {
        return Some(
            ctx.get_htm("chamberlain-15.html")
                .replace("%doorlevel%", &current.to_string()),
        );
    }
    if !ctx.take_exactly(ADENA_ID, price) {
        return Some("chamberlain-09.html".to_string());
    }
    for door_id in doors {
        set_door_upgrade(ctx.world, door_id, level);
    }
    Some("chamberlain-16.html".to_string())
}

fn door_upgrade_price(ctx: &QuestCtx, ty: i32, level: i32) -> Option<i64> {
    let slot = match level {
        2 => 0,
        3 => 1,
        5 => 2,
        _ => return None,
    };
    let row = usize::try_from(ty - 1).ok()?;
    let prices = ctx.world.cfg.feature.door_upgrade_price.get(row)?;
    Some(castles::upgrade_price(ctx.world, prices[slot]))
}

/// `manage_trap [index]` — the pick page (Aden's differs), or the `-tu` menu.
fn manage_trap<'a>(
    ctx: &mut QuestCtx,
    tokens: &mut impl Iterator<Item = &'a str>,
) -> Option<String> {
    if !set_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    match tokens.next() {
        Some(index) => {
            let file = if castle_name(ctx).eq_ignore_ascii_case("aden") {
                "chamberlain-17a.html"
            } else {
                "chamberlain-17.html"
            };
            Some(ctx.get_htm(file).replace("%trapIndex%", index))
        }
        None => Some(format!("{}-tu.html", ctx.npc_id)),
    }
}

/// `upgrade_trap <index> <level>` — the price-confirm page.
fn upgrade_trap<'a>(
    ctx: &mut QuestCtx,
    tokens: &mut impl Iterator<Item = &'a str>,
) -> Option<String> {
    if !set_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let index = tokens.next()?;
    let level = tokens.next()?.parse::<i32>().ok()?;
    Some(
        ctx.get_htm("chamberlain-18.html")
            .replace("%trapIndex%", index)
            .replace("%level%", &level.to_string())
            .replace(
                "%dmgzone_price%",
                &trap_price(ctx, level).unwrap_or(0).to_string(),
            ),
    )
}

fn upgrade_trap_confirm<'a>(
    ctx: &mut QuestCtx,
    tokens: &mut impl Iterator<Item = &'a str>,
) -> Option<String> {
    if !set_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    if siege_in_progress(ctx) {
        return Some("chamberlain-08.html".to_string());
    }
    let index = number(tokens)?;
    let level = number(tokens)?;
    let price = trap_price(ctx, level)?;
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    let choice = format!("manage_trap {index}");
    if !is_offered(ctx, &format!("{}-tu.html", ctx.npc_id), &choice) {
        return None;
    }
    let current = trap_upgrade_level(ctx.world, castle_id, index);
    if current >= level {
        return Some(
            ctx.get_htm("chamberlain-19.html")
                .replace("%dmglevel%", &current.to_string()),
        );
    }
    if !ctx.take_exactly(ADENA_ID, price) {
        return Some("chamberlain-09.html".to_string());
    }
    set_trap_upgrade(ctx.world, castle_id, index, level);
    Some("chamberlain-20.html".to_string())
}

fn trap_price(ctx: &QuestCtx, level: i32) -> Option<i64> {
    let slot = usize::try_from(level - 1).ok()?;
    let prices = &ctx.world.cfg.feature.trap_upgrade_price;
    let price = prices.get(slot).copied()?;
    Some(castles::upgrade_price(ctx.world, price))
}

// ---------------------------------------------------------------------------
// Castle functions: the recovery/other pages, confirm, set, use
// ---------------------------------------------------------------------------

/// The per-function fee for a level (Java `getFunctionFee`).
fn function_fee(ctx: &QuestCtx, func: i32, level: i32) -> i64 {
    let f = &ctx.world.cfg.feature;
    match func {
        FUNC_RESTORE_EXP => f.cs_expreg_fee[usize::from(level != 45)],
        FUNC_RESTORE_HP => f.cs_hpreg_fee[usize::from(level != 300)],
        FUNC_RESTORE_MP => f.cs_mpreg_fee[usize::from(level != 40)],
        FUNC_SUPPORT => f.cs_support_fee[usize::from(level != 5)],
        FUNC_TELEPORT => f.cs_tele_fee[usize::from(level != 1)],
        _ => 0,
    }
}

/// The per-function rental period (Java `getFunctionRatio`), in ms.
fn function_ratio(ctx: &QuestCtx, func: i32) -> i64 {
    let f = &ctx.world.cfg.feature;
    match func {
        FUNC_RESTORE_EXP => f.cs_expreg_fee_ratio,
        FUNC_RESTORE_HP => f.cs_hpreg_fee_ratio,
        FUNC_RESTORE_MP => f.cs_mpreg_fee_ratio,
        FUNC_SUPPORT => f.cs_support_fee_ratio,
        FUNC_TELEPORT => f.cs_tele_fee_ratio,
        _ => 0,
    }
}

/// Java `funcReplace`: fill one function's Depth/Cost/Expire/Reset slots on
/// the recovery/other pages.
fn func_replace(ctx: &QuestCtx, html: String, func: i32, tag: &str) -> String {
    let castle_id = chamberlain_castle_id(ctx.npc_id).unwrap_or(0);
    match castle_function(ctx.world, castle_id, func) {
        None => html
            .replace(&format!("%{tag}Depth%"), "<fstring>4</fstring>")
            .replace(&format!("%{tag}Cost%"), "")
            .replace(&format!("%{tag}Expire%"), "<fstring>4</fstring>")
            .replace(&format!("%{tag}Reset%"), ""),
        Some(f) => {
            let fstring = if func == FUNC_SUPPORT || func == FUNC_TELEPORT {
                "9"
            } else {
                "10"
            };
            let (day, month, year) = commons::util::date_parts(f.end_time);
            html.replace(
                &format!("%{tag}Depth%"),
                &format!("<fstring p1=\"{}\">{fstring}</fstring>", f.level),
            )
            .replace(
                &format!("%{tag}Cost%"),
                &format!(
                    "<fstring p1=\"{}\" p2=\"{}\">6</fstring>",
                    f.lease,
                    f.rate_ms / 86_400_000
                ),
            )
            .replace(
                &format!("%{tag}Expire%"),
                &format!("<fstring p1=\"{day}\" p2=\"{month}\" p3=\"{year}\">5</fstring>"),
            )
            .replace(
                &format!("%{tag}Reset%"),
                &format!(
                    "[<a action=\"bypass -h Script CastleChamberlain {tag} 0\">Deactivate</a>]"
                ),
            )
        }
    }
}

fn recovery_page(ctx: &mut QuestCtx) -> Option<String> {
    if !set_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let mut html = ctx.get_htm("castledeco-AR01.html");
    html = func_replace(ctx, html, FUNC_RESTORE_HP, "HP");
    html = func_replace(ctx, html, FUNC_RESTORE_MP, "MP");
    html = func_replace(ctx, html, FUNC_RESTORE_EXP, "XP");
    Some(html)
}

fn other_page(ctx: &mut QuestCtx) -> Option<String> {
    if !set_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let mut html = ctx.get_htm("castledeco-AE01.html");
    html = func_replace(ctx, html, FUNC_TELEPORT, "TP");
    html = func_replace(ctx, html, FUNC_SUPPORT, "BF");
    Some(html)
}

/// The levels of a function on sale, by the link that offers them.
fn is_level_on_sale(ctx: &QuestCtx, func: i32, level: i32) -> bool {
    let (page, tag) = match func {
        FUNC_RESTORE_HP => ("castledeco-AR01.html", "HP"),
        FUNC_RESTORE_MP => ("castledeco-AR01.html", "MP"),
        FUNC_RESTORE_EXP => ("castledeco-AR01.html", "XP"),
        FUNC_TELEPORT => ("castledeco-AE01.html", "TP"),
        FUNC_SUPPORT => ("castledeco-AE01.html", "BF"),
        _ => return false,
    };
    is_offered(ctx, page, &format!("{tag} {level}"))
}

/// Java `funcConfirmHtml`: the reset page for level 0, the already-set page
/// for the current level, else the fee-confirm page.
fn func_confirm(ctx: &mut QuestCtx, func: i32, level: i32) -> Option<String> {
    if !set_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    let fstring = if func == FUNC_TELEPORT { "9" } else { "10" };
    if level == 0 {
        return Some(
            ctx.get_htm("castleresetdeco.html")
                .replace("%AgitDecoSubmit%", &func.to_string()),
        );
    }
    if !is_level_on_sale(ctx, func, level) {
        return None;
    }
    if castle_function(ctx.world, castle_id, func).is_some_and(|f| f.level == level) {
        return Some(ctx.get_htm("castledecoalreadyset.html").replace(
            "%AgitDecoEffect%",
            &format!("<fstring p1=\"{level}\">{fstring}</fstring>"),
        ));
    }
    Some(
        ctx.get_htm(&format!("castledeco-0{func}.html"))
            .replace(
                "%AgitDecoCost%",
                &format!(
                    "<fstring p1=\"{}\" p2=\"{}\">6</fstring>",
                    function_fee(ctx, func, level),
                    function_ratio(ctx, func) / 86_400_000
                ),
            )
            .replace(
                "%AgitDecoEffect%",
                &format!("<fstring p1=\"{level}\">{fstring}</fstring>"),
            )
            .replace("%AgitDecoSubmit%", &format!("{func} {level}")),
    )
}

/// `set_func <func> <level>` — deactivate (0) or buy, paying from the buyer's
/// inventory (Java `updateFunctions`).
fn set_func<'a>(ctx: &mut QuestCtx, tokens: &mut impl Iterator<Item = &'a str>) -> Option<String> {
    if !set_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let func = number(tokens)?;
    let level = number(tokens)?;
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    if level == 0 {
        remove_castle_function(ctx.world, castle_id, func);
        return None;
    }
    if !is_level_on_sale(ctx, func, level) {
        return None;
    }
    let lease = function_fee(ctx, func, level);
    if !ctx.take_exactly(ADENA_ID, lease) {
        return Some("chamberlain-09.html".to_string());
    }
    let ratio = function_ratio(ctx, func);
    update_castle_function(ctx.world, castle_id, func, level, lease, ratio);
    None
}

/// `functions` (`castledecofunction.html`) — the CS_USE view of the levels.
fn functions_page(ctx: &mut QuestCtx) -> Option<String> {
    if !use_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    let depth = |func: i32| {
        castle_function(ctx.world, castle_id, func)
            .map(|f| f.level.to_string())
            .unwrap_or_else(|| "0".to_string())
    };
    Some(
        ctx.get_htm("castledecofunction.html")
            .replace("%HPDepth%", &depth(FUNC_RESTORE_HP))
            .replace("%MPDepth%", &depth(FUNC_RESTORE_MP))
            .replace("%XPDepth%", &depth(FUNC_RESTORE_EXP)),
    )
}

/// `teleport` — the destinations of the rented level (`<npc id>-t<level>.html`).
fn teleport(ctx: &mut QuestCtx) -> Option<String> {
    if !use_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    Some(match castle_function(ctx.world, castle_id, FUNC_TELEPORT) {
        Some(func) => format!("{}-t{}.html", ctx.npc_id, func.level),
        None => "castlefuncdisabled.html".to_string(),
    })
}

/// `goto <level digit><location digit>`, a link of the rented level's page.
fn goto_teleport<'a>(
    ctx: &mut QuestCtx,
    tokens: &mut impl Iterator<Item = &'a str>,
) -> Option<String> {
    if !use_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    let Some(func) = castle_function(ctx.world, castle_id, FUNC_TELEPORT) else {
        return Some("castlefuncdisabled.html".to_string());
    };
    let choice = tokens.next()?;
    let page = format!("{}-t{}.html", ctx.npc_id, func.level);
    let location = choice.strip_prefix(&func.level.to_string())?.parse().ok()?;
    if is_offered(ctx, &page, &format!("goto {choice}")) {
        let (client_id, player, npc) = (ctx.client_id, ctx.player, ctx.npc);
        crate::game_loop::npc::teleporter::do_teleport(
            ctx.world,
            client_id,
            player,
            npc,
            "OTHER",
            Some(location),
        );
    }
    None
}

/// `buffer` (`castlebuff-05/08.html`) — the rented buff menu, with the NPC's
/// remaining MP.
fn buffer_page(ctx: &mut QuestCtx) -> Option<String> {
    if !use_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    let Some(func) = castle_function(ctx.world, castle_id, FUNC_SUPPORT) else {
        return Some("castlefuncdisabled.html".to_string());
    };
    Some(
        ctx.get_htm(&format!("castlebuff-0{}.html", func.level))
            .replace("%MPLeft%", &(npc_mp(ctx) as i32).to_string()),
    )
}

/// `cast_buff <index>` — the chamberlain casts off the `BUFFS` table, gated
/// on its own MP (Java `getMpConsume() < npc.getCurrentMp()`).
fn cast_buff<'a>(ctx: &mut QuestCtx, tokens: &mut impl Iterator<Item = &'a str>) -> Option<String> {
    if !use_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    let Some(func) = castle_function(ctx.world, castle_id, FUNC_SUPPORT) else {
        return Some("castlefuncdisabled.html".to_string());
    };
    let index = tokens.next()?.parse::<usize>().ok()?;
    let page = format!("castlebuff-0{}.html", func.level);
    if !is_offered(ctx, &page, &format!("cast_buff {index}")) {
        return None;
    }
    let &(skill_id, skill_lvl) = BUFFS.get(index)?;
    let cost = ctx
        .world
        .data
        .skill_data
        .get(skill_id, skill_lvl)
        .map(|sk| f64::from(sk.mp_consume + sk.mp_initial_consume))
        .unwrap_or(0.0);
    let file = if cost < npc_mp(ctx) {
        let (npc, player) = (ctx.npc, ctx.player);
        crate::game_loop::npc::support_magic::cast_from_npc(
            ctx.world,
            npc,
            player,
            (skill_id, skill_lvl),
        );
        crate::game_loop::helpers::spend_mp(ctx.world, npc, cost);
        "castleafterbuff.html"
    } else {
        "castlenotenoughmp.html"
    };
    Some(
        ctx.get_htm(file)
            .replace("%MPLeft%", &(npc_mp(ctx) as i32).to_string()),
    )
}

fn npc_mp(ctx: &QuestCtx) -> f64 {
    ctx.world
        .objects
        .get_component::<crate::model::components::stats::Vitals>(&ctx.npc)
        .map(|v| v.cur_mp)
        .unwrap_or(0.0)
}

// ---------------------------------------------------------------------------
// Siege list, products, crown, Dawn tickets
// ---------------------------------------------------------------------------

fn list_siege_clans(ctx: &mut QuestCtx) -> Option<String> {
    if !(is_owner(ctx) && ctx.has_clan_privilege(CS_MANAGE_SIEGE)) {
        return Some("chamberlain-21.html".to_string());
    }
    let castle_id = chamberlain_castle_id(ctx.npc_id)?;
    let (client_id, player) = (ctx.client_id, ctx.player);
    crate::game_loop::siege::list_register_clan(ctx.world, client_id, player, castle_id);
    None
}

fn products(ctx: &mut QuestCtx) -> Option<String> {
    if !use_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    Some(
        ctx.get_htm("chamberlain-22.html")
            .replace("%npcId%", &ctx.npc_id.to_string()),
    )
}

/// `buy <listId>` — the chamberlain's merchant window.
fn buy<'a>(ctx: &mut QuestCtx, tokens: &mut impl Iterator<Item = &'a str>) -> Option<String> {
    if !use_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    let list_id = number(tokens)?;
    if list_id.to_string() != format!("{}1", ctx.npc_id) {
        return None;
    }
    let (client_id, player, npc) = (ctx.client_id, ctx.player, ctx.npc);
    crate::game_loop::commerce::shop::show_buy_window(ctx.world, client_id, player, npc, list_id);
    None
}

/// `give_crown` — the Lord's Crown, once, with the presentation page.
fn give_crown(ctx: &mut QuestCtx) -> Option<String> {
    if siege_in_progress(ctx) {
        return Some("chamberlain-08.html".to_string());
    }
    if !is_my_lord(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    if ctx.quest_items_count(LORDS_CROWN) > 0 {
        return Some("chamberlain-24.html".to_string());
    }
    let name = ctx
        .world
        .objects
        .get_component::<Player>(&ctx.player)
        .map(|p| p.name.clone())
        .unwrap_or_default();
    let html = ctx
        .get_htm("chamberlain-25.html")
        .replace("%owner_name%", &name)
        .replace("%feud_name%", &castle_name(ctx));
    ctx.give_items(LORDS_CROWN, 1);
    Some(html)
}

/// How many bundles of certificates a character bought, with the Seven Signs cycle
/// in which it did, as in "12:3".
const CERTIFICATE_BUNDLES_VAR: &str = "CERTIFICATE_BUNDLES";

fn certificate_bundles_bought(ctx: &QuestCtx) -> i32 {
    player_var(ctx.world, ctx.player, CERTIFICATE_BUNDLES_VAR)
        .and_then(|saved| saved.split_once(':'))
        .filter(|(cycle, _)| *cycle == ctx.world.seven_signs.current_cycle.to_string())
        .and_then(|(_, bundles)| bundles.parse().ok())
        .unwrap_or(0)
}

/// `manors_cert` / `manors_cert_confirm`: during the competition, a member of the
/// owning clan who is on the side of Dawn buys Lord of the Manor's Certificates.
/// Each character has a limit for each Seven Signs cycle.
fn manors_cert(ctx: &mut QuestCtx, confirmed: bool) -> Option<String> {
    if !use_func_access(ctx) {
        return Some("chamberlain-21.html".to_string());
    }
    if siege_in_progress(ctx) {
        return Some("chamberlain-08.html".to_string());
    }
    let state = &ctx.world.seven_signs;
    if state.player_cabal(ctx.player) != Cabal::Dawn || !state.is_competition() {
        return Some("ssq_notdawnorevent.html".to_string());
    }
    let cycle = state.current_cycle;
    let feature = &ctx.world.cfg.feature;
    let (quantity, bundle, price) = (
        feature.seven_signs_dawn_ticket_quantity,
        feature.seven_signs_dawn_ticket_bundle,
        feature.seven_signs_dawn_ticket_price,
    );
    let certificate = feature.seven_signs_manors_agreement_id;
    let mut bundles_bought = certificate_bundles_bought(ctx);
    if bundles_bought >= quantity / bundle {
        return Some("ssq_notenoughticket.html".to_string());
    }
    if confirmed {
        if !ctx.take_exactly(ADENA_ID, price * i64::from(bundle)) {
            return Some("chamberlain-09.html".to_string());
        }
        ctx.give_items(certificate, i64::from(bundle));
        bundles_bought += 1;
        let saved = format!("{cycle}:{bundles_bought}");
        set_player_var(ctx.world, ctx.player, CERTIFICATE_BUNDLES_VAR, saved);
    }
    Some(
        ctx.get_htm("ssq_selldawnticket.html")
            .replace(
                "%DawnTicketLeft%",
                &(quantity - bundles_bought * bundle).to_string(),
            )
            .replace("%DawnTicketBundle%", &bundle.to_string())
            .replace("%DawnTicketPrice%", &price.to_string()),
    )
}

// ---------------------------------------------------------------------------
// Shared gates
// ---------------------------------------------------------------------------

/// Java `isMyLord`: the clan *leader* whose clan owns this castle.
fn is_my_lord(ctx: &QuestCtx) -> bool {
    let Some(p) = ctx.world.objects.get_component::<Player>(&ctx.player) else {
        return false;
    };
    let Some(castle_id) = chamberlain_castle_id(ctx.npc_id) else {
        return false;
    };
    ctx.world
        .clans
        .get(&p.clan_id)
        .is_some_and(|c| c.leader_id == ctx.player && c.castle_id == castle_id)
}

fn set_func_access(ctx: &QuestCtx) -> bool {
    is_owner(ctx) && ctx.has_clan_privilege(CS_SET_FUNCTIONS)
}

fn use_func_access(ctx: &QuestCtx) -> bool {
    is_owner(ctx) && ctx.has_clan_privilege(CS_USE_FUNCTIONS)
}

fn siege_in_progress(ctx: &QuestCtx) -> bool {
    chamberlain_castle_id(ctx.npc_id)
        .and_then(|id| ctx.world.sieges.get(&id))
        .is_some_and(|s| s.in_progress)
}

fn castle_name(ctx: &QuestCtx) -> String {
    chamberlain_castle_id(ctx.npc_id)
        .and_then(|id| ctx.world.castle(id))
        .map(|c| c.name.clone())
        .unwrap_or_default()
}

/// CT_0 `isOwner`: a GM, or a member of the clan that owns the castle.
fn is_owner(ctx: &QuestCtx) -> bool {
    let is_gm = ctx
        .world
        .objects
        .get_component::<Player>(&ctx.player)
        .is_some_and(|p| p.is_gm(&ctx.world.data));
    is_gm || is_in_owning_clan(ctx)
}

fn is_in_owning_clan(ctx: &QuestCtx) -> bool {
    let clan_id = ctx
        .world
        .objects
        .get_component::<Player>(&ctx.player)
        .map_or(0, |p| p.clan_id);
    let owner = chamberlain_castle_id(ctx.npc_id)
        .and_then(|castle_id| castle_owner_clan_id(ctx.world, castle_id));
    clan_id != 0 && owner == Some(clan_id)
}
