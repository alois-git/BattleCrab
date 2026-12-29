//! Premium accounts: `//premium_menu` and the commands `//premium_add1`, `add2`, `add3`,
//! `info` and `remove <account>`. The account does not have to be online. The end dates are
//! in `World.premium` and in the table `account_premium`.

use crate::game_loop::helpers::send_npc_html;
use crate::world::World;

use super::send_message;

pub(crate) fn premium_system_enabled(world: &World) -> bool {
    world.cfg.premium.enabled
}

/// Whether the player's account has premium now. A change by a GM works at once.
pub(crate) fn has_premium_status(world: &World, object_id: i32) -> bool {
    if !premium_system_enabled(world) {
        return false;
    }
    let Some(p) = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
    else {
        return false;
    };
    get_premium_expiration(world, &p.account) > commons::util::now_millis()
}

pub(crate) const DAY_MILLIS: i64 = 86_400_000;

/// A month counts as 30 days.
const MONTH_MILLIS: i64 = 30 * DAY_MILLIS;

/// The account that is meant: the one that was typed, or that of the target.
fn account_arg(world: &World, client_id: u32, object_id: i32, args: &[&str]) -> Option<String> {
    if let Some(&typed) = args.first() {
        return Some(typed.to_string());
    }
    let target = crate::game_loop::combat::target::current(world, object_id)?;
    world
        .objects
        .get_component::<crate::model::Player>(&target)
        .map(|p| p.account.clone())
        .or_else(|| {
            send_message(world, client_id, "Please enter a valid account name.");
            None
        })
}

/// Runs a `//premium_*` command and shows the page again.
pub(super) fn admin_premium(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    command: &str,
    args: &[&str],
) {
    match command {
        "admin_premium_add1" => add_premium(world, client_id, object_id, 1, args),
        "admin_premium_add2" => add_premium(world, client_id, object_id, 2, args),
        "admin_premium_add3" => add_premium(world, client_id, object_id, 3, args),
        "admin_premium_info" => view_premium(world, client_id, object_id, args),
        "admin_premium_remove" => remove_premium(world, client_id, object_id, args),
        // Everything else only shows the page.
        _ => {}
    }
    super::menu::show_admin_html(world, client_id, "premium_menu.htm");
}

/// Gives the account this many months of premium.
fn add_premium(world: &mut World, client_id: u32, object_id: i32, months: i64, args: &[&str]) {
    let Some(account) = account_arg(world, client_id, object_id, args) else {
        return;
    };
    let account = account.as_str();
    if !premium_system_enabled(world) {
        send_message(world, client_id, "Premium system is disabled.");
        return;
    }
    let enddate = add_premium_time(world, account, months * MONTH_MILLIS);
    send_message(
        world,
        client_id,
        &format!(
            "Account {account} will now have premium status until {}.",
            format_datetime(enddate)
        ),
    );
    // Only one character of the account starts to collect PC Cafe points, even if several
    // are online.
    let online = world.clients.values().find_map(|cs| match cs {
        crate::session::ClientSession::InGame(s) => {
            let oid = s.player_object_id();
            world
                .objects
                .get_component::<crate::model::Player>(&oid)
                .filter(|p| p.account == account)
                .map(|_| oid)
        }
        _ => None,
    });
    if let Some(oid) = online {
        super::super::character::pc_cafe::run(world, oid);
    }
}

fn view_premium(world: &World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(account) = account_arg(world, client_id, object_id, args) else {
        return;
    };
    let account = account.as_str();
    if !premium_system_enabled(world) {
        send_message(world, client_id, "Premium system is disabled.");
        return;
    }
    let expiration = get_premium_expiration(world, account);
    if expiration > 0 {
        send_message(
            world,
            client_id,
            &format!(
                "Account {account} has premium status until {}.",
                format_datetime(expiration)
            ),
        );
    } else {
        send_message(
            world,
            client_id,
            &format!("Account {account} has no premium status."),
        );
    }
}

fn remove_premium(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(account) = account_arg(world, client_id, object_id, args) else {
        return;
    };
    let account = account.as_str();
    if !premium_system_enabled(world) {
        send_message(world, client_id, "Premium system is disabled.");
        return;
    }
    if get_premium_expiration(world, account) > 0 {
        let key = account.to_lowercase();
        world.premium.remove(&key);
        let _ = world
            .db
            .send(crate::db::DbCommand::DeletePremium { account_name: key });
        send_message(
            world,
            client_id,
            &format!("Account {account} has no longer premium status."),
        );
    } else {
        send_message(
            world,
            client_id,
            &format!("Account {account} has no premium status."),
        );
    }
}

/// When the premium of an account ends, or 0.
fn get_premium_expiration(world: &World, account: &str) -> i64 {
    world
        .premium
        .get(&account.to_lowercase())
        .copied()
        .unwrap_or(0)
}

/// Adds premium time and stores it. It starts now or at the end of the time that is left.
/// Returns the new end.
pub(crate) fn add_premium_time(world: &mut World, account: &str, duration_millis: i64) -> i64 {
    let key = account.to_lowercase();
    let now = commons::util::now_millis();
    let new_end = now.max(get_premium_expiration(world, account)) + duration_millis;
    world.premium.insert(key.clone(), new_end);
    let _ = world.db.send(crate::db::DbCommand::StorePremium {
        account_name: key,
        enddate: new_end,
    });
    new_end
}

/// `dd.MM.yyyy HH:mm` on the server's clock.
pub(crate) fn format_datetime(millis: i64) -> String {
    let (year, month, day, hour, minute, _) =
        commons::util::civil_from_millis(crate::game_loop::time::wall_clock(millis));
    format!("{day:02}.{month:02}.{year:04} {hour:02}:{minute:02}")
}

/// `.premium`: shows a player the state of the account. Without premium the page says what
/// it would give, with premium which rates apply and until when. The rates are the normal
/// ones multiplied by those of premium.
pub(crate) fn show_premium_panel(world: &World, client_id: u32, object_id: i32) {
    let Some(player) = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
    else {
        return;
    };
    let end_date = get_premium_expiration(world, &player.account);
    let r = &world.cfg.rates;
    let p = &world.cfg.premium;
    // 1.0 is shown as "x1.0".
    let row = |label: &str, value: f64| {
        format!("<tr><td>{label}: <font color=\"LEVEL\"> x{value}<br1></font></td></tr>")
    };
    let premium_rows = format!(
        "{}{}{}{}{}{}",
        row("Rate XP", r.rate_xp * p.rate_xp),
        row("Rate SP", r.rate_sp * p.rate_sp),
        row(
            "Drop Chance",
            r.death_drop_chance_multiplier * p.rate_drop_chance
        ),
        row(
            "Drop Amount",
            r.death_drop_amount_multiplier * p.rate_drop_amount
        ),
        row(
            "Spoil Chance",
            r.spoil_drop_chance_multiplier * p.rate_spoil_chance
        ),
        row(
            "Spoil Amount",
            r.spoil_drop_amount_multiplier * p.rate_spoil_amount
        ),
    );
    const RULES: &str = concat!(
        "<tr><td> <font color=\"70FFCA\">1. Premium benefits CAN NOT BE TRANSFERED.<br1></font></td></tr>",
        "<tr><td> <font color=\"70FFCA\">2. Premium does not effect party members.<br1></font></td></tr>",
        "<tr><td> <font color=\"70FFCA\">3. Premium benefits effect ALL characters in same account.</font></td></tr>",
    );
    let html = if end_date == 0 {
        format!(
            "<html><body><title>Account Details</title><center><table>\
             <tr><td><center>Account Status: <font color=\"LEVEL\">Normal<br></font></td></tr>\
             {}{}{}{}{}{}\
             <tr><td><center>Premium Info &amp; Rules<br></td></tr>\
             {premium_rows}{RULES}</table></center></body></html>",
            row("Rate XP", r.rate_xp),
            row("Rate SP", r.rate_sp),
            row("Drop Chance", r.death_drop_chance_multiplier),
            row("Drop Amount", r.death_drop_amount_multiplier),
            row("Spoil Chance", r.spoil_drop_chance_multiplier),
            row("Spoil Amount", r.spoil_drop_amount_multiplier),
        )
    } else {
        format!(
            "<html><body><title>Premium Account Details</title><center><table>\
             <tr><td><center>Account Status: <font color=\"LEVEL\">Premium<br></font></td></tr>\
             {premium_rows}\
             <tr><td>Expires: <font color=\"00A5FF\">{}</font></td></tr>\
             <tr><td>Current Date: <font color=\"70FFCA\">{}<br><br></font></td></tr>\
             <tr><td><center>Premium Info &amp; Rules<br></center></td></tr>\
             {RULES}\
             <tr><td><center>Thank you for supporting our server.</td></tr>\
             </table></center></body></html>",
            format_datetime(end_date),
            format_datetime(commons::util::now_millis()),
        )
    };
    send_npc_html(world, client_id, 5, &html);
}

#[cfg(test)]
mod tests {
    use super::format_datetime;

    #[test]
    fn formats_known_timestamps() {
        assert_eq!(format_datetime(0), "01.01.1970 00:00");
        assert_eq!(format_datetime(1_609_459_200_000), "01.01.2021 00:00");
        assert_eq!(format_datetime(1_614_606_300_000), "01.03.2021 13:45");
    }
}
