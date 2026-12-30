//! Commands about a character: information, search, renaming, party, PvP flag, and pets.
//! Most of them open a page of the admin menu.

use crate::game_loop::admin::find_online_player;
use crate::game_loop::helpers::{send_message, send_sm_bare_to_client};
use crate::game_loop::social::char_names;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::{helpers, npc};
use crate::model::components;

use crate::model::Player;

use crate::game_loop::combat::target;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// All players in the game, sorted by name.
fn online_players(world: &World) -> Vec<i32> {
    let mut ids: Vec<i32> = world.in_game_player_oids().collect();
    ids.sort_by_key(|oid| {
        world
            .objects
            .get_component::<Player>(oid)
            .map(|p| p.name.clone())
            .unwrap_or_default()
    });
    ids
}

/// HP, MP and CP for a page. Without them it shows 0.
fn panel_vitals(
    world: &World,
    target: i32,
) -> (components::stats::Vitals, components::stats::PlayerVitals) {
    let vit = world
        .objects
        .get_component::<components::stats::Vitals>(&target)
        .copied()
        .unwrap_or(components::stats::Vitals {
            max_hp: 0,
            cur_hp: 0.0,
            max_mp: 0,
            cur_mp: 0.0,
            dead: false,
        });
    let cp = world
        .objects
        .get_component::<components::stats::PlayerVitals>(&target)
        .copied()
        .unwrap_or(components::stats::PlayerVitals {
            max_cp: 0,
            cur_cp: 0.0,
        });
    (vit, cp)
}

/// `//fullfood`: fills the food bar of the selected pet. A servitor has none.
pub(super) fn admin_fullfood(world: &mut World, client_id: u32, gm_object_id: i32) {
    let pet = target::current(world, gm_object_id).filter(|oid| {
        world
            .objects
            .has_component::<components::summons::PetOf>(oid)
    });
    let Some(pet_oid) = pet else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };

    let owner = {
        let Some(p) = world
            .objects
            .get_component_mut::<components::summons::PetOf>(&pet_oid)
        else {
            send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
            return;
        };
        p.fed = p.max_fed;
        crate::game_loop::servitor::owner_of(world, pet_oid)
    };
    crate::game_loop::servitor::recalculate_pet_stats(world, pet_oid);

    // The bar is part of `PetInfo`, which only the owner gets.
    if let Some(owner_oid) = owner {
        crate::game_loop::servitor::send_pet_info(
            world,
            owner_oid,
            pet_oid,
            crate::game_loop::servitor::PetInfoKind::Default,
        );
    }
}

pub(super) fn admin_character_info(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
    self_only: bool,
) {
    // A player who is chosen by name also becomes the GM's target, because the buttons on
    // the page work with the target.
    let (target, retarget) = if self_only {
        (object_id, true)
    } else if let Some(name) = args.first() {
        match find_online_player(world, name) {
            Some(t) => (t, true),
            None => {
                send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
                return;
            }
        }
    } else {
        match target::current_player(world, object_id) {
            Some(t) => (t, false),
            None => {
                send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
                return;
            }
        }
    };
    if retarget {
        crate::game_loop::combat::target::set_target(world, client_id, object_id, Some(target));
    }
    let Some(p) = world.objects.get_component::<Player>(&target).cloned() else {
        return;
    };
    let pos = maybe_position(world, target).unwrap_or(components::space::Position {
        x: 0,
        y: 0,
        z: 0,
        heading: 0,
    });
    let (vit, cp) = panel_vitals(world, target);
    let cs = world
        .objects
        .get_component::<components::stats::CombatStats>(&target)
        .copied()
        .unwrap_or_default();
    let spd = world
        .objects
        .get_component::<components::stats::Speeds>(&target)
        .map(|s| s.run_spd)
        .unwrap_or(0.0);
    let pvp_flag = world
        .objects
        .get_component::<components::combat::PvpState>(&target)
        .map(|s| s.flag)
        .unwrap_or(0);
    let clan = if p.clan_id == 0 {
        "None".to_string()
    } else {
        p.clan_id.to_string()
    };
    // A player with an offline shop has no client.
    let (ip, hwid, protocol) = match helpers::client_for_player(world, target) {
        Some(cid) => (
            world
                .clients
                .get(&cid)
                .map(|cs| cs.addr().ip().to_string())
                .unwrap_or_else(|| "N/A".into()),
            world
                .hwids
                .get(&cid)
                .map(|h| h.mac_address.clone())
                .unwrap_or_else(|| "Unknown".into()),
            // 0 means that the client has not said its version yet.
            world
                .protocol_versions
                .get(&cid)
                .copied()
                .unwrap_or(0)
                .to_string(),
        ),
        None => {
            let detached = super::super::commerce::offline_trade::is_offline_trader(world, target);
            send_message(
                world,
                client_id,
                if detached {
                    "Client is detached."
                } else {
                    "Client is null."
                },
            );
            ("N/A".to_string(), "Unknown".to_string(), "0".to_string())
        }
    };
    // Values that the server does not know are `0` or `N/A`, and the class is shown as its
    // number.
    let r: Vec<(&str, String)> = vec![
        ("name", p.name.clone()),
        ("account", p.account.clone()),
        ("ip", ip),
        ("hwid", hwid),
        ("protocol", protocol),
        ("level", p.level.to_string()),
        ("class", p.class_id.to_string()),
        ("baseclass", p.base_class_id.to_string()),
        ("xp", p.exp.to_string()),
        ("sp", p.sp.to_string()),
        ("karma", p.karma.to_string()),
        ("pvpflag", pvp_flag.to_string()),
        ("pvpkills", p.pvp_kills.to_string()),
        ("pkkills", p.pk_kills.to_string()),
        ("clan", clan),
        ("noblesse", "false".into()),
        ("currenthp", (vit.cur_hp as i64).to_string()),
        ("maxhp", vit.max_hp.to_string()),
        ("currentmp", (vit.cur_mp as i64).to_string()),
        ("maxmp", vit.max_mp.to_string()),
        ("currentcp", (cp.cur_cp as i64).to_string()),
        ("maxcp", cp.max_cp.to_string()),
        ("patk", (cs.p_atk as i64).to_string()),
        ("pdef", (cs.p_def as i64).to_string()),
        ("matk", (cs.m_atk as i64).to_string()),
        ("mdef", (cs.m_def as i64).to_string()),
        ("patkspd", cs.p_atk_spd.to_string()),
        ("matkspd", cs.m_atk_spd.to_string()),
        ("critical", (cs.crit_hit as i64).to_string()),
        ("accuracy", cs.accuracy.to_string()),
        ("evasion", cs.evasion.to_string()),
        ("runspeed", (spd as i64).to_string()),
        ("hpregen", "0".into()),
        ("mpregen", "0".into()),
        ("cpregen", "0".into()),
        ("currentload", "0".into()),
        ("maxload", "0".into()),
        ("ai", "N/A".into()),
        ("inst", "0".into()),
        ("x", pos.x.to_string()),
        ("y", pos.y.to_string()),
        ("z", pos.z.to_string()),
        ("heading", pos.heading.to_string()),
    ];
    super::menu::show_admin_html_replace(world, client_id, "charinfo.htm", &r);
}

/// A row with a link to the character, the class id and the level.
fn char_row(name: &str, class_id: i32, level: i32) -> String {
    format!(
        "<tr><td width=80><a action=\"bypass -h admin_character_info {name}\">{name}</a></td>\
         <td width=110>{class_id}</td><td width=40>{level}</td></tr>"
    )
}

/// `//character_list <page>` and `//show_characters <page>`: all players online, 20 on a
/// page.
pub(super) fn admin_character_list(world: &mut World, client_id: u32, args: &[&str]) {
    const PER_PAGE: usize = 20;
    let page = helpers::nth_arg::<usize>(args, 0).unwrap_or(0);
    let ids = online_players(world);
    let pages = ids.len().div_ceil(PER_PAGE).max(1);
    let page = page.min(pages.saturating_sub(1));
    let players: String = ids
        .iter()
        .skip(page * PER_PAGE)
        .take(PER_PAGE)
        .filter_map(|oid| world.objects.get_component::<Player>(oid))
        .map(|p| char_row(&p.name, p.class_id, p.level))
        .collect();
    // A link for each page.
    let pager = if pages > 1 {
        (0..pages)
            .map(|i| {
                format!(
                    "<td><a action=\"bypass -h admin_show_characters {i}\">{}</a></td>",
                    i + 1
                )
            })
            .collect::<String>()
    } else {
        String::new()
    };
    let pages_block = if pager.is_empty() {
        String::new()
    } else {
        format!("<table width=280 cellspacing=0><tr>{pager}</tr></table>")
    };
    super::menu::show_admin_html_replace(
        world,
        client_id,
        "charlist.htm",
        &[("players", players), ("pages", pages_block)],
    );
}

/// `//find_character <name>`: players whose name contains the text, at most 20.
///
/// The "Find" button of the main menu sends the text of its box. If the box is empty, the
/// selected player is taken, see [`super::quick_box_player_name`].
pub(super) fn admin_find_character(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let Some(needle) = super::quick_box_player_name(world, object_id, args) else {
        send_message(world, client_id, "Usage: //find_character <character_name>");
        admin_character_list(world, client_id, &[]);
        return;
    };
    let ids = online_players(world);
    let mut rows = String::new();
    let mut found = 0;
    for p in ids
        .iter()
        .filter_map(|oid| world.objects.get_component::<Player>(oid))
    {
        if p.name.to_lowercase().contains(&needle) {
            rows.push_str(&char_row(&p.name, p.class_id, p.level));
            found += 1;
            if found > 20 {
                break;
            }
        }
    }
    super::menu::show_admin_html_replace(
        world,
        client_id,
        "charfind.htm",
        &[
            ("results", rows),
            ("number", found.to_string()),
            ("end", String::new()),
        ],
    );
}

/// `//find_account <name>`: the online characters on the account of this player.
pub(super) fn admin_find_account(world: &mut World, client_id: u32, args: &[&str]) {
    let Some(name) = args.first() else {
        send_message(world, client_id, "Usage: //find_account <player_name>");
        return;
    };
    let Some(target) = find_online_player(world, name) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    let Some(account) = world
        .objects
        .get_component::<Player>(&target)
        .map(|p| p.account.clone())
    else {
        return;
    };
    send_message(
        world,
        client_id,
        &format!("=== Account '{account}' (online) ==="),
    );
    for oid in online_players(world) {
        if let Some(p) = world.objects.get_component::<Player>(&oid)
            && p.account == account
        {
            send_message(world, client_id, &format!("  {} (Lv {})", p.name, p.level));
        }
    }
}

/// `//edit_character`: opens the page for changing the selected player.
pub(super) fn admin_edit_character(world: &mut World, client_id: u32, object_id: i32) {
    let Some(target) = target::current_player(world, object_id) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    let Some(p) = world.objects.get_component::<Player>(&target).cloned() else {
        return;
    };
    let (vit, cp) = panel_vitals(world, target);
    let percent = if vit.max_hp > 0 {
        (vit.cur_hp / vit.max_hp as f64 * 100.0) as i64
    } else {
        0
    };
    let r: Vec<(&str, String)> = vec![
        ("name", p.name.clone()),
        ("access", p.access_level.to_string()),
        ("class", p.class_id.to_string()),
        ("currenthp", (vit.cur_hp as i64).to_string()),
        ("maxhp", vit.max_hp.to_string()),
        ("currentmp", (vit.cur_mp as i64).to_string()),
        ("maxmp", vit.max_mp.to_string()),
        ("currentcp", (cp.cur_cp as i64).to_string()),
        ("maxcp", cp.max_cp.to_string()),
        ("currentload", "0".into()),
        ("maxload", "0".into()),
        ("percent", percent.to_string()),
        ("karma", p.karma.to_string()),
        ("pvpkills", p.pvp_kills.to_string()),
        ("pkkills", p.pk_kills.to_string()),
        ("noblesse", "false".into()),
    ];
    super::menu::show_admin_html_replace(world, client_id, "charedit.htm", &r);
}

/// `//changename <newname>`: renames the selected player.
pub(super) fn admin_changename(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(new_name) = args.first().map(|s| s.to_string()) else {
        send_message(world, client_id, "Usage: //changename <new_name>");
        return;
    };
    let Some(target) = target::current_player(world, object_id) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    if char_names::char_id_by_name(world, &new_name).is_some() {
        send_message(
            world,
            client_id,
            &format!("Warning, player {new_name} already exists"),
        );
        return;
    }
    let old_name = helpers::player_name_or_empty(world, target);
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.name = new_name.clone();
    }
    char_names::on_character_deleted(world, &old_name);
    char_names::on_character_created(world, &new_name, target);
    for clan in world.clans.values_mut() {
        if let Some(member) = clan.members.iter_mut().find(|m| m.char_id == target) {
            member.name = new_name.clone();
        }
    }
    let _ = world.db.send(crate::db::DbCommand::RenameCharacter {
        char_id: target,
        name: new_name.clone(),
    });
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
    super::visibility::update_region(world, target);
    send_message(world, client_id, &format!("Changed name to {new_name}"));
}

/// `//set_pvp_flag`: switches the PvP flag of the target on or off.
pub(super) fn admin_set_pvp_flag(world: &mut World, client_id: u32, object_id: i32) {
    let Some(target) = target::current_player(world, object_id) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    let cur = world
        .objects
        .get_component::<components::combat::PvpState>(&target)
        .map_or(0, |s| s.flag);
    let next = (cur as i32 - 1).unsigned_abs() as u8;
    crate::game_loop::combat::pvp::update_pvp_flag(world, target, next);
}

/// `//partyinfo [name]`: shows the party of the player.
pub(super) fn admin_partyinfo(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let target = match args.first().and_then(|n| find_online_player(world, n)) {
        Some(t) => t,
        None => match target::current_player(world, object_id) {
            Some(t) => t,
            None => {
                send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
                return;
            }
        },
    };
    let target_name = helpers::player_name_or_empty(world, target);
    let Some(components::social::PartyRef(pid)) = world
        .objects
        .get_component::<components::social::PartyRef>(&target)
        .copied()
    else {
        super::menu::show_admin_html_replace(
            world,
            client_id,
            "partyinfo.htm",
            &[("player", target_name), ("party", String::new())],
        );
        return;
    };
    let members = world
        .parties
        .get(&pid)
        .map(|p| p.members.clone())
        .unwrap_or_default();
    let mut rows = String::new();
    for oid in members {
        if let Some(p) = world.objects.get_component::<Player>(&oid) {
            rows.push_str(&format!(
                "<tr><td><table width=270 border=0 cellpadding=2><tr><td width=30 align=right>{}</td>\
                 <td width=130><a action=\"bypass -h admin_character_info {}\">{}</a></td>\
                 <td width=110 align=right>{}</td></tr></table></td></tr>",
                p.level, p.name, p.name, p.class_id
            ));
        }
    }
    super::menu::show_admin_html_replace(
        world,
        client_id,
        "partyinfo.htm",
        &[("player", target_name), ("party", rows)],
    );
}

/// `//setparam <stat> <value>` and `//unsetparam <stat>`: fixes one of the target's combat
/// stats to a value, or frees it again. It does not work for `maxHp` and `maxMp`.
pub(super) fn admin_setparam(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
    set: bool,
) {
    let Some(stat) = args.first().and_then(|s| stat_from_name(s)) else {
        send_message(
            world,
            client_id,
            if set {
                "Syntax: //setparam <stat> <value>"
            } else {
                "Syntax: //unsetparam <stat>"
            },
        );
        if !args.is_empty() {
            send_message(world, client_id, "Couldn't find such stat!");
        }
        return;
    };
    let target = target::current(world, object_id)
        .filter(|oid| {
            world
                .objects
                .has_component::<components::stats::StatModifiers>(oid)
        })
        .unwrap_or(object_id);
    if set {
        let Some(value) = helpers::nth_arg::<f64>(args, 1) else {
            send_message(world, client_id, "Syntax: //setparam <stat> <value>");
            return;
        };
        if let Some(m) = world
            .objects
            .get_component_mut::<components::stats::StatModifiers>(&target)
        {
            m.fixed.insert(stat, value);
        }
        send_message(
            world,
            client_id,
            &format!("Fixed stat {} set to {value}.", args[0]),
        );
    } else {
        if let Some(m) = world
            .objects
            .get_component_mut::<components::stats::StatModifiers>(&target)
        {
            m.fixed.remove(&stat);
        }
        send_message(
            world,
            client_id,
            &format!("Fixed stat {} has been removed.", args[0]),
        );
    }
    helpers::recalculate_player_stats_and_vitals(world, target);
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
}

/// The stat that belongs to a name in the command.
fn stat_from_name(name: &str) -> Option<crate::model::stats::Stat> {
    use crate::model::stats::Stat;
    Some(match name {
        "pAtk" => Stat::PhysicalAttack,
        "pDef" => Stat::PhysicalDefence,
        "mAtk" => Stat::MagicalAttack,
        "mDef" => Stat::MagicalDefence,
        "pAtkSpd" => Stat::PhysicalAttackSpeed,
        "mAtkSpd" => Stat::MagicAttackSpeed,
        "rCrit" => Stat::CriticalRate,
        "mCritRate" => Stat::MagicCriticalRate,
        "accCombat" => Stat::AccuracyCombat,
        "accMagic" => Stat::AccuracyMagic,
        "rEvas" => Stat::EvasionRate,
        "mEvas" => Stat::MagicEvasionRate,
        "runSpd" => Stat::RunSpeed,
        "walkSpd" => Stat::WalkSpeed,
        _ => return None,
    })
}

/// `//remove_clan_penalty create|join <name>`: ends the time in which an online player
/// cannot create a clan. For `join` it only answers that this is not stored.
pub(super) fn admin_remove_clan_penalty(world: &mut World, client_id: u32, args: &[&str]) {
    let [kind, name] = args else {
        send_message(
            world,
            client_id,
            "Usage: //remove_clan_penalty join|create charname",
        );
        return;
    };
    let is_create = kind.eq_ignore_ascii_case("create");
    if !is_create {
        send_message(
            world,
            client_id,
            "The clan join penalty is not tracked in this build.",
        );
        return;
    }
    let Some(target) = find_online_player(world, name) else {
        send_message(world, client_id, &format!("Player '{name}' is not online."));
        return;
    };
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.clan_create_expiry_time = 0;
    }
    send_message(
        world,
        client_id,
        &format!("Clan penalty successfully removed to character: {name}"),
    );
}

/// `//rec <n>`: sets how many recommendations the target has.
pub(super) fn admin_rec(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(val) = helpers::nth_arg::<i32>(args, 0) else {
        send_message(world, client_id, "Usage: //rec number");
        return;
    };
    let Some(target) = target::current_player(world, object_id) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    // Limited to 0 to 255.
    let val = crate::game_loop::character::reco::clamp_reco(val);
    let name = world
        .objects
        .get_component_mut::<Player>(&target)
        .map(|p| {
            p.rec_have = val;
            p.name.clone()
        })
        .unwrap_or_default();
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
    if let Some(cid) = helpers::client_for_player(world, target) {
        send_message(
            world,
            cid,
            &format!("A GM changed your Recommend points to {val}"),
        );
    }
    send_message(
        world,
        client_id,
        &format!("{name}'s Recommend changed to {val}"),
    );
}

/// The targeted summon and its owner.
fn targeted_summon(world: &World, object_id: i32) -> Option<(i32, i32)> {
    let target = target::current(world, object_id)?;
    let owner = crate::game_loop::servitor::owner_of(world, target)?;
    Some((target, owner))
}

/// `//unsummon`: sends the selected pet or servitor away.
pub(super) fn admin_unsummon(world: &mut World, client_id: u32, object_id: i32) {
    let Some((_, owner)) = targeted_summon(world, object_id) else {
        send_message(world, client_id, "Usable only with Pets/Summons");
        return;
    };
    // A pet is stored first.
    crate::game_loop::servitor::sync_pet_row(world, owner);
    crate::game_loop::servitor::unsummon_servitor(world, owner);
}

/// `//summon_info`: shows the data of the selected pet or servitor.
pub(super) fn admin_summon_info(world: &mut World, client_id: u32, object_id: i32) {
    let Some((summon_oid, owner)) = targeted_summon(world, object_id) else {
        send_message(world, client_id, "Invalid target.");
        return;
    };
    let npc = world
        .objects
        .get_component::<crate::model::npc::Npc>(&summon_oid);
    let (name, npc_level) = npc
        .and_then(|n| n.template(world))
        .map(|t| (t.name.clone(), t.level))
        .unwrap_or_default();
    let pet = world
        .objects
        .get_component::<components::summons::PetOf>(&summon_oid)
        .copied();
    let (cur_hp, max_hp, cur_mp, max_mp) = world
        .objects
        .get_component::<components::stats::Vitals>(&summon_oid)
        .map_or((0, 0, 0, 0), |v| {
            (v.cur_hp as i32, v.max_hp, v.cur_mp as i32, v.max_mp)
        });
    let owner_name = helpers::player_name_or_empty(world, owner);
    let (level, exp) = pet.map_or((npc_level, 0), |p| (p.level, p.exp));
    let (class, inv, food) = if let Some(p) = pet {
        (
            "Pet",
            format!(" <a action=\"bypass admin_show_pet_inv {owner}\">view</a>"),
            format!("{}/{}", p.fed, p.max_fed),
        )
    } else {
        ("Servitor", "none".to_string(), "N/A".to_string())
    };
    super::menu::show_admin_html_replace(
        world,
        client_id,
        "petinfo.htm",
        &[
            ("name", name),
            ("level", level.to_string()),
            ("exp", exp.to_string()),
            (
                "owner",
                format!(
                    " <a action=\"bypass -h admin_character_info {owner_name}\">{owner_name}</a>"
                ),
            ),
            ("class", class.to_string()),
            ("ai", "N/A".to_string()),
            ("hp", format!("{cur_hp}/{max_hp}")),
            ("mp", format!("{cur_mp}/{max_mp}")),
            // The karma is that of the owner.
            (
                "karma",
                world
                    .objects
                    .get_component::<crate::model::Player>(&owner)
                    .map_or(0, |p| p.karma)
                    .to_string(),
            ),
            ("race", "N/A".to_string()),
            ("inv", inv),
            // The weight that a pet carries is not known.
            ("food", food),
            ("load", "N/A".to_string()),
        ],
    );
}

/// `//summon_setlvl <n>`: sets the level of the selected pet through its XP.
pub(super) fn admin_summon_setlvl(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let Some(level) = helpers::nth_arg::<i32>(args, 0) else {
        send_message(world, client_id, "Usage: //summon_setlvl level");
        return;
    };
    let Some((pet_oid, owner)) = targeted_summon(world, object_id).filter(|(oid, _)| {
        world
            .objects
            .has_component::<components::summons::PetOf>(oid)
    }) else {
        send_message(world, client_id, "Usable only with Pets");
        return;
    };
    let npc_id = npc::npc_id_of(world, pet_oid).unwrap_or(0);
    let Some((exp, max_fed)) = world.data.pet_data.get(npc_id).and_then(|t| {
        t.level_row(level)
            .map(|_| (t.exp_for_level(level), t.max_meal(level)))
    }) else {
        send_message(world, client_id, "That species has no such level.");
        return;
    };
    if let Some(p) = world
        .objects
        .get_component_mut::<components::summons::PetOf>(&pet_oid)
    {
        p.level = level;
        p.exp = exp;
        p.max_fed = max_fed;
        p.fed = p.fed.min(max_fed);
    }
    crate::game_loop::servitor::recalculate_pet_stats(world, pet_oid);
    crate::game_loop::servitor::sync_collar_enchant(world, owner, pet_oid);
    send_message(world, client_id, &format!("Pet level set to {level}."));
}

/// `//show_pet_inv [ownerObjectId]`: shows the inventory of the selected pet, or of the pet
/// of that player.
pub(super) fn admin_show_pet_inv(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    // The argument is the object id of the owner.
    let pet_oid = helpers::nth_arg::<i32>(args, 0)
        .and_then(|owner| crate::game_loop::servitor::servitor_of(world, owner))
        .filter(|oid| {
            world
                .objects
                .has_component::<components::summons::PetOf>(oid)
        })
        .or_else(|| {
            targeted_summon(world, object_id)
                .map(|(oid, _)| oid)
                .filter(|oid| {
                    world
                        .objects
                        .has_component::<components::summons::PetOf>(oid)
                })
        });
    let Some(pet_oid) = pet_oid else {
        send_message(world, client_id, "Usable only with Pets");
        return;
    };
    let name = npc::npc_name_or_empty(world, pet_oid);
    let limit = world.cfg.npc.inventory_maximum_pet as i32;
    let Some(inv) = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&pet_oid)
    else {
        send_message(world, client_id, "This pet carries no inventory.");
        return;
    };
    let pkt = crate::network::enter_world::gm_view_item_list(&name, inv, &world.data, limit);
    helpers::send_to_client(world, client_id, pkt);
}

fn quest_target(world: &World, object_id: i32, args: &[&str]) -> Option<i32> {
    args.first()
        .and_then(|name| find_online_player(world, name))
        .or_else(|| target::current_player(world, object_id))
        .or(Some(object_id).filter(|oid| world.objects.has_component::<Player>(oid)))
}

/// `//charquestmenu <player> …`: shows and changes the quests of a player.
///
/// - Without more: the menu.
/// - `0`, `1`, `2` or `3`: the quests that are created, started or completed, or all of
///   them.
/// - The name of a quest, which always contains a `_`: the page where a GM can change its
///   state and variables.
pub(super) fn admin_charquestmenu(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let Some(target) = quest_target(world, object_id, args) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    let name = helpers::player_name_or_empty(world, target);
    // The player's name can be left out, and then the argument moves forward.
    let mode = if args
        .first()
        .is_some_and(|a| find_online_player(world, a).is_some())
    {
        args.get(1)
    } else {
        args.first()
    };
    let html = match mode.copied() {
        None => quest_first_menu(&name, target),
        Some("0") => quest_state_list(
            world,
            target,
            &name,
            Some(crate::model::quest::state::CREATED),
        ),
        Some("1") => quest_state_list(
            world,
            target,
            &name,
            Some(crate::model::quest::state::STARTED),
        ),
        Some("2") => quest_state_list(
            world,
            target,
            &name,
            Some(crate::model::quest::state::COMPLETED),
        ),
        Some("3") => quest_state_list(world, target, &name, None),
        Some(quest) => quest_editor(world, target, &name, quest),
    };
    super::menu::send_admin_html_content(world, client_id, &html);
}

/// The first page.
fn quest_first_menu(name: &str, target: i32) -> String {
    let button = |label: &str, arg: &str| {
        format!(
            "<tr><td><button value=\"{label}\" action=\"bypass -h admin_charquestmenu {name} {arg}\" \
             width=85 height=21 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td></tr>"
        )
    };
    format!(
        "<html><body>\
         <table width=270>\
         <tr><td width=45><button value=\"Main\" action=\"bypass admin_admin\" width=45 height=21 \
         back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td>\
         <td width=180><center>Player: {name}</center></td>\
         <td width=45><button value=\"Back\" action=\"bypass admin_admin6\" width=45 height=21 \
         back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td></tr></table>\
         Quest Menu for <font color=\"LEVEL\">{name}</font> (ID:{target})<br><center>\
         <table width=250>{created}{started}{completed}{all}\
         <tr><td><br><br>Manual Edit by Quest number:<br></td></tr>\
         <tr><td><edit var=\"qn\" width=50 height=15><br>\
         <button value=\"Edit\" action=\"bypass -h admin_charquestmenu {name} $qn custom\" width=50 \
         height=21 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td></tr>\
         </table></center></body></html>",
        created = button("CREATED", "0"),
        started = button("STARTED", "1"),
        completed = button("COMPLETED", "2"),
        all = button("All", "3"),
    )
}

/// The quests in one state, or all of them, each with a link to its own page.
fn quest_state_list(world: &World, target: i32, name: &str, state: Option<u8>) -> String {
    let mut rows = String::new();
    if let Some(q) = world
        .objects
        .get_component::<components::social::Quests>(&target)
    {
        let mut entries: Vec<_> =
            q.0.iter()
                .filter(|(_, st)| state.is_none_or(|want| st.state == want))
                .collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        for (quest, _) in entries {
            rows.push_str(&format!(
                "<tr><td><a action=\"bypass -h admin_charquestmenu {name} {quest}\">{quest}</a></td></tr>"
            ));
        }
    }
    let header = match state {
        None => format!(
            "<table width=250><tr><td>Full Quest List for <font color=\"LEVEL\">{name}</font> \
             (ID:{target})</td></tr>"
        ),
        Some(s) => format!(
            "Character: <font color=\"LEVEL\">{name}</font><br>Quests with state: \
             <font color=\"LEVEL\">{}</font><br><table width=250>",
            crate::model::quest::state::name(s)
        ),
    };
    format!("<html><body>{header}{rows}</table></body></html>")
}

/// The page of one quest.
fn quest_editor(world: &World, target: i32, name: &str, quest: &str) -> String {
    let st = world
        .objects
        .get_component::<components::social::Quests>(&target)
        .and_then(|q| q.0.get(quest).cloned());
    let state = st.as_ref().map_or("CREATED".to_string(), |s| {
        crate::model::quest::state::name(s.state).to_uppercase()
    });
    let mut rows = String::new();
    if let Some(st) = &st {
        let mut vars: Vec<_> = st.vars.iter().collect();
        vars.sort_by(|a, b| a.0.cmp(b.0));
        for (var, value) in vars {
            rows.push_str(&format!(
                "<tr><td>{var}</td><td>{value}</td>\
                 <td><edit var=\"var{var}\" width=80 height=15></td>\
                 <td><button value=\"Set\" action=\"bypass -h admin_setcharquest {name} {quest} {var} $var{var}\" \
                 width=30 height=15 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td>\
                 <td><button value=\"Del\" action=\"bypass -h admin_setcharquest {name} {quest} {var} delete\" \
                 width=30 height=15 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td></tr>"
            ));
        }
    }
    format!(
        "<html><body>\
         Character: <font color=\"LEVEL\">{name}</font><br>\
         Quest: <font color=\"LEVEL\">{quest}</font><br>\
         State: <font color=\"LEVEL\">{state}</font><br><br>\
         <center><table width=250>\
         <tr><td>Var</td><td>Value</td><td>New Value</td><td>&nbsp;</td></tr>{rows}</table>\
         <br><br><table width=250>\
         <tr><td>Repeatable quest:</td><td>Unrepeatable quest:</td></tr>\
         <tr><td><button value=\"Quest Complete\" action=\"bypass -h admin_setcharquest {name} {quest} state COMPLETED 1\" \
         width=120 height=21 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td>\
         <td><button value=\"Quest Complete\" action=\"bypass -h admin_setcharquest {name} {quest} state COMPLETED 0\" \
         width=120 height=21 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td></tr></table>\
         <br><br><font color=\"ff0000\">Delete Quest from DB:</font><br>\
         <button value=\"Quest Delete\" action=\"bypass -h admin_setcharquest {name} {quest} state DELETE\" \
         width=120 height=21 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\">\
         </center></body></html>"
    )
}

/// `//setcharquest <player> <quest> <var> <value>`: sets a variable of a quest. The
/// variable `state` sets the state (`CREATED`, `STARTED`, `COMPLETED`), and the value
/// `DELETE` removes the quest.
pub(super) fn admin_setcharquest(world: &mut World, client_id: u32, args: &[&str]) {
    let (Some(&name), Some(&quest), Some(&var), Some(&value)) =
        (args.first(), args.get(1), args.get(2), args.get(3))
    else {
        send_message(
            world,
            client_id,
            "Usage: //setcharquest <player> <quest> <var> <value>",
        );
        return;
    };
    let Some(target) = find_online_player(world, name) else {
        send_message(world, client_id, &format!("Player '{name}' is not online."));
        return;
    };
    let Some(quests) = world
        .objects
        .get_component_mut::<components::social::Quests>(&target)
    else {
        return;
    };
    if var == "state" && value.eq_ignore_ascii_case("DELETE") {
        quests.0.remove(quest);
        refresh_quest_journal(world, target, quest);
        send_message(world, client_id, &format!("Quest {quest} state removed."));
        return;
    }
    let st = quests.0.entry(quest.to_string()).or_default();
    if var == "state" {
        st.state = match value.to_ascii_uppercase().as_str() {
            "CREATED" => crate::model::quest::state::CREATED,
            "STARTED" => crate::model::quest::state::STARTED,
            "COMPLETED" => crate::model::quest::state::COMPLETED,
            _ => {
                send_message(
                    world,
                    client_id,
                    "State must be CREATED, STARTED, COMPLETED or DELETE.",
                );
                return;
            }
        };
    } else {
        st.vars.insert(var.to_string(), value.to_string());
    }
    refresh_quest_journal(world, target, quest);
    send_message(
        world,
        client_id,
        &format!("Quest {quest}: {var} = {value} set on {name}."),
    );
}

/// Sends the quest list to the player, whose window would otherwise show the old step until
/// the next login.
fn refresh_quest_journal(world: &mut World, target: i32, quest: &str) {
    let Some(target_cid) = helpers::client_for_player(world, target) else {
        return;
    };
    let Some(quests) = world
        .objects
        .get_component::<components::social::Quests>(&target)
    else {
        return;
    };
    let list = crate::network::enter_world::quest_list(quests, &world.quests);
    // There is no mark for a quest without a number or before its first step.
    let cond = quests.0.get(quest).map(|qs| qs.cond()).unwrap_or(0);
    let mark = world
        .quests
        .quest_id(quest)
        .filter(|&id| id > 0 && cond > 0)
        .map(crate::network::server_packets::ex_show_quest_mark);
    helpers::send_to_client(world, target_cid, list);
    if let Some(mark) = mark {
        helpers::send_to_client(world, target_cid, mark);
    }
}
