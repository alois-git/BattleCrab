//! The manager inside a clan hall works for the owner's clan: doors, outsiders,
//! the clan warehouse, and the functions of the hall.

use super::{Talk, date_and_time, is_besieged};
use crate::game_loop::clans::hall_function::{self, active_function, function_level, price_of};
use crate::game_loop::clans::hall_ownership::{banish_others, open_close_hall_doors};
use crate::game_loop::clans::{clan_of_or_zero, has_clan_privilege};
use crate::game_loop::commerce::{shop, warehouse};
use crate::game_loop::helpers::{is_dead, send_sm_bare_to_client, spend_mp};
use crate::game_loop::npc::{npc_template, support_magic, teleporter};
use crate::game_loop::skills::abnormal::has_buff;
use crate::game_loop::skills::skill_by_id;
use crate::model::clan::{
    CH_DISMISS, CH_OPEN_DOOR, CH_OTHER_RIGHTS, CH_SET_FUNCTIONS, CL_VIEW_WAREHOUSE,
};
use crate::model::clan_hall::{ClanHallType, HallFunction};
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::network::server_packets::sm_ids;
use crate::world::World;

const FARTHEST_SUPPORT_DISTANCE: f64 = 6000.0;
const FARTHEST_SUPPORT_HEIGHT: i32 = 500;

/// Buy list ids are the manager's npc id plus this for each stage.
const BUY_LIST_STAGE_STEP: i32 = 100_000;

/// The manager's own buff that raises its MP. Level 1 of support magic has the
/// skill after this one, and so on.
const SKILL_BEFORE_SUPPORT_MANA_BUFFS: i32 = 4366;

/// How a function is named in the commands and pages of the manager.
struct FunctionText {
    function: HallFunction,
    /// The page of the manager that lists the function.
    menu: &'static str,
    /// The word in the commands: `edit_hp`, `hp_cancel`, `hp`.
    word: &'static str,
    /// The placeholders in that page: current state, period, offered levels.
    placeholders: [&'static str; 3],
    name: &'static str,
    /// `%level%` stands for the chosen level.
    usage: &'static str,
}

const FUNCTION_TEXTS: [FunctionText; 8] = [
    FunctionText {
        function: HallFunction::HpRecovery,
        menu: "recovery",
        word: "hp",
        placeholders: ["%hp_recovery%", "%hp_period%", "%change_hp%"],
        name: "Fireplace (HP Recovery Device)",
        usage: "Provides additional HP recovery for clan members in the clan hall.<font color=\"00FFFF\">%level%</font>",
    },
    FunctionText {
        function: HallFunction::MpRecovery,
        menu: "recovery",
        word: "mp",
        placeholders: ["%mp_recovery%", "%mp_period%", "%change_mp%"],
        name: "Carpet (MP Recovery)",
        usage: "Provides additional MP recovery for clan members in the clan hall.<font color=\"00FFFF\">%level%</font>",
    },
    FunctionText {
        function: HallFunction::ExpRecovery,
        menu: "recovery",
        word: "exp",
        placeholders: ["%exp_recovery%", "%exp_period%", "%change_exp%"],
        name: "Chandelier (EXP Recovery Device)",
        usage: "Restores the Exp of any clan member who is resurrected in the clan hall.<font color=\"00FFFF\">%level%</font>",
    },
    FunctionText {
        function: HallFunction::Teleport,
        menu: "other",
        word: "tele",
        placeholders: ["%tele%", "%tele_period%", "%change_tele%"],
        name: "Mirror (Teleportation Device)",
        usage: "Teleports clan members in a clan hall to the target <font color=\"00FFFF\">%level%</font> staging area",
    },
    FunctionText {
        function: HallFunction::SupportMagic,
        menu: "other",
        word: "support",
        placeholders: ["%support%", "%support_period%", "%change_support%"],
        name: "Insignia (Supplementary Magic)",
        usage: "Enables the use of supplementary magic.",
    },
    FunctionText {
        function: HallFunction::ItemCreation,
        menu: "other",
        word: "item",
        placeholders: ["%item%", "%item_period%", "%change_item%"],
        name: "Magic Equipment (Item Production Facilities)",
        usage: "Allow the purchase of special items at fixed intervals.",
    },
    FunctionText {
        function: HallFunction::Curtains,
        menu: "deco",
        word: "curtains",
        placeholders: ["%curtain%", "%curtain_period%", "%change_curtain%"],
        name: "Curtains (Decoration)",
        usage: "These curtains can be used to decorate the clan hall.",
    },
    FunctionText {
        function: HallFunction::Fixtures,
        menu: "deco",
        word: "fixtures",
        placeholders: ["%fixture%", "%fixture_period%", "%change_fixture%"],
        name: "Front Platform (Decoration)",
        usage: "Used to decorate the clan hall.",
    },
];

impl FunctionText {
    /// `40%` for the recovery functions, `Stage 2` for the others.
    fn level_name(&self, level: i32) -> String {
        match self.function.percent(level) {
            0 => format!("Stage {}", self.function.stage(level)),
            percent => format!("{percent}%"),
        }
    }

    /// The text of the link that offers the level.
    fn link_name(&self, level: i32) -> String {
        self.level_name(level).replace("Stage", "Level")
    }
}

pub(super) fn show_first_page(world: &World, talk: Talk) {
    let page = match hall_of_players_clan(world, talk) {
        None => "clanHallManager/chamberlain-no.htm",
        Some(hall_id) if is_besieged(world, hall_id) => "clanHallManager/chamberlain-busy.htm",
        Some(_) => "clanHallManager/chamberlain.htm",
    };
    talk.show_page(world, page, &[]);
}

/// The manager's hall, if the player's clan owns it.
fn hall_of_players_clan(world: &World, talk: Talk) -> Option<i32> {
    let hall_id = talk.hall_id(world)?;
    let owner_id = world.clan_halls.get(&hall_id)?.owner_id;
    (owner_id != 0 && clan_of_or_zero(world, talk.player) == owner_id).then_some(hall_id)
}

fn is_conquerable(world: &World, hall_id: i32) -> bool {
    let hall = world.clan_halls.get(&hall_id);
    hall.is_some_and(|h| h.hall_type == ClanHallType::Siegeable)
}

pub(super) fn run_command(world: &mut World, talk: Talk, command: &str) -> bool {
    let words: Vec<&str> = command.split_whitespace().collect();
    let Some((&verb, arguments)) = words.split_first() else {
        return false;
    };
    let needed_right = match verb {
        "banish_foreigner" => CH_DISMISS,
        "door" => CH_OPEN_DOOR,
        "manage_vault" => CL_VIEW_WAREHOUSE,
        "functions" | "teleport" | "support" | "support_back" => CH_OTHER_RIGHTS,
        "manage" => CH_SET_FUNCTIONS,
        "list_back" | "Chat" | "WithdrawC" | "DepositC" => 0,
        _ => return false,
    };
    let Some(hall_id) = hall_of_players_clan(world, talk) else {
        show_first_page(world, talk);
        return true;
    };
    if needed_right != 0 && !has_clan_privilege(world, talk.player, needed_right) {
        talk.show_page(world, "clanHallManager/not_authorized.htm", &[]);
        return true;
    }
    match verb {
        "banish_foreigner" => expel_outsiders(world, talk, hall_id, arguments),
        "door" => move_doors(world, talk, hall_id, arguments),
        "manage_vault" => show_vault(world, talk, hall_id),
        "WithdrawC" => open_warehouse(world, talk, true),
        "DepositC" => open_warehouse(world, talk, false),
        "functions" => use_function(world, talk, hall_id, arguments),
        "teleport" => teleport(world, talk, hall_id, arguments),
        "support" => cast_support(world, talk, hall_id, arguments),
        "support_back" => show_support(world, talk, hall_id),
        "manage" => manage(world, talk, hall_id, arguments),
        _ => show_first_page(world, talk),
    }
    true
}

fn expel_outsiders(world: &mut World, talk: Talk, hall_id: i32, arguments: &[&str]) {
    if is_besieged(world, hall_id) {
        return show_first_page(world, talk);
    }
    match arguments {
        ["banish"] => {
            banish_others(world, hall_id);
            talk.show_page(world, "clanHallManager/banish.htm", &[]);
        }
        _ => talk.show_page(world, "clanHallManager/banish-list.htm", &[]),
    }
}

fn move_doors(world: &mut World, talk: Talk, hall_id: i32, arguments: &[&str]) {
    if is_besieged(world, hall_id) {
        return show_first_page(world, talk);
    }
    let page = match arguments {
        ["open"] => {
            open_close_hall_doors(world, hall_id, true);
            "clanHallManager/door-open.htm"
        }
        ["close"] => {
            open_close_hall_doors(world, hall_id, false);
            "clanHallManager/door-close.htm"
        }
        _ => "clanHallManager/door.htm",
    };
    talk.show_page(world, page, &[]);
}

fn show_vault(world: &World, talk: Talk, hall_id: i32) {
    let Some(hall) = world.clan_halls.get(&hall_id) else {
        return;
    };
    let page = if hall.is_auctionable() {
        "clanHallManager/vault.htm"
    } else {
        "clanHallManager/vault-chs.htm"
    };
    let values = [
        ("%rent%", hall.lease.to_string()),
        ("%date%", date_and_time(hall.paid_until)),
    ];
    talk.show_page(world, page, &values);
}

fn open_warehouse(world: &mut World, talk: Talk, withdraw: bool) {
    let clan = world.clans.get(&clan_of_or_zero(world, talk.player));
    let refusal = if clan.is_none_or(|c| c.level == 0) {
        Some(sm_ids::ONLY_CLANS_OF_CLAN_LEVEL_1_OR_HIGHER_CAN_USE_A_CLAN_WAREHOUSE)
    } else if withdraw && !has_clan_privilege(world, talk.player, CL_VIEW_WAREHOUSE) {
        Some(sm_ids::YOU_DO_NOT_HAVE_THE_RIGHT_TO_USE_THE_CLAN_WAREHOUSE)
    } else {
        None
    };
    match refusal {
        Some(message) => send_sm_bare_to_client(world, talk.client_id, message),
        None => warehouse::open_clan(world, talk.client_id, talk.player, withdraw),
    }
}

fn use_function(world: &mut World, talk: Talk, hall_id: i32, arguments: &[&str]) {
    match arguments.first() {
        Some(&"tele") => show_teleports(world, talk, hall_id),
        Some(&"item_creation") => show_item_shop(world, talk, hall_id),
        Some(&"support") => show_support(world, talk, hall_id),
        _ => show_functions(world, talk, hall_id),
    }
}

fn show_functions(world: &World, talk: Talk, hall_id: i32) {
    let percent = |function| hall_function::recovery_percent(world, hall_id, function).to_string();
    let npc_id = npc_template(world, talk.npc).map_or(0, |t| t.id);
    let values = [
        ("%npcId%", npc_id.to_string()),
        ("%hp_regen%", percent(HallFunction::HpRecovery)),
        ("%mp_regen%", percent(HallFunction::MpRecovery)),
        ("%xp_regen%", percent(HallFunction::ExpRecovery)),
    ];
    talk.show_page(world, "clanHallManager/functions.htm", &values);
}

/// The stage of a function, or the page that says that the hall does not have it.
fn stage_or_refusal(
    world: &World,
    talk: Talk,
    hall_id: i32,
    function: HallFunction,
) -> Option<i32> {
    let stage = function.stage(function_level(world, hall_id, function));
    if stage == 0 {
        talk.show_page(world, "clanHallManager/chamberlain-nac.htm", &[]);
        return None;
    }
    Some(stage)
}

fn show_teleports(world: &mut World, talk: Talk, hall_id: i32) {
    if let Some(stage) = stage_or_refusal(world, talk, hall_id, HallFunction::Teleport) {
        let link = format!("npc_{}_teleport", talk.npc);
        let list = format!("tel{stage}");
        teleporter::show_teleport_list(world, talk.client_id, talk.player, talk.npc, &list, &link);
    }
}

fn teleport(world: &mut World, talk: Talk, hall_id: i32, arguments: &[&str]) {
    let Some(stage) = stage_or_refusal(world, talk, hall_id, HallFunction::Teleport) else {
        return;
    };
    let paid_list = format!("tel{stage}");
    if let [list, place] = arguments
        && *list == paid_list
    {
        let place = place.parse().ok();
        teleporter::do_teleport(world, talk.client_id, talk.player, talk.npc, list, place);
    }
}

fn show_item_shop(world: &mut World, talk: Talk, hall_id: i32) {
    if let Some(stage) = stage_or_refusal(world, talk, hall_id, HallFunction::ItemCreation) {
        let npc_id = npc_template(world, talk.npc).map_or(0, |t| t.id);
        let list_id = npc_id + stage * BUY_LIST_STAGE_STEP;
        shop::show_buy_window(world, talk.client_id, talk.player, talk.npc, list_id);
    }
}

fn mana_of(world: &World, npc: i32) -> f64 {
    let vitals = world.objects.get_component::<Vitals>(&npc);
    vitals.map_or(0.0, |v| v.cur_mp)
}

fn mana_value(world: &World, npc: i32) -> [(&'static str, String); 1] {
    [("%mp%", (mana_of(world, npc) as i32).to_string())]
}

fn show_support(world: &mut World, talk: Talk, hall_id: i32) {
    if let Some(stage) = stage_or_refusal(world, talk, hall_id, HallFunction::SupportMagic) {
        raise_managers_mana(world, talk.npc, stage);
        let page = format!("clanHallManager/support{stage}.htm");
        talk.show_page(world, &page, &mana_value(world, talk.npc));
    }
}

fn raise_managers_mana(world: &mut World, npc: i32, stage: i32) {
    let skill_id = SKILL_BEFORE_SUPPORT_MANA_BUFFS + stage;
    if !has_buff(world, npc, skill_id) {
        support_magic::cast_from_npc(world, npc, npc, (skill_id, 1));
    }
}

fn cast_support(world: &mut World, talk: Talk, hall_id: i32, arguments: &[&str]) {
    let Some(stage) = stage_or_refusal(world, talk, hall_id, HallFunction::SupportMagic) else {
        return;
    };
    let &[skill_id, skill_level] = arguments else {
        return;
    };
    let page = talk.read_page(world, &format!("clanHallManager/support{stage}.htm"));
    let is_offered = page.contains(&format!("_support {skill_id} {skill_level}\""));
    let (Ok(skill_id), Ok(skill_level)) = (skill_id.parse(), skill_level.parse()) else {
        return;
    };
    let skill = skill_by_id(world, skill_id, skill_level).filter(|_| is_offered);
    let Some(mana_cost) = skill.map(|s| f64::from(s.mp_consume + s.mp_initial_consume)) else {
        return;
    };
    let page = if can_reach(world, talk) && mana_of(world, talk.npc) > mana_cost {
        spend_mp(world, talk.npc, mana_cost);
        support_magic::cast_from_npc(world, talk.npc, talk.player, (skill_id, skill_level));
        "clanHallManager/support-done.htm"
    } else {
        "clanHallManager/support-no_mana.htm"
    };
    talk.show_page(world, page, &mana_value(world, talk.npc));
}

fn can_reach(world: &World, talk: Talk) -> bool {
    let position = |object_id| world.objects.get_component::<Position>(&object_id);
    let (Some(npc), Some(player)) = (position(talk.npc), position(talk.player)) else {
        return false;
    };
    let height = npc.z - player.z;
    let (dx, dy) = (f64::from(npc.x - player.x), f64::from(npc.y - player.y));
    let distance = (dx * dx + dy * dy + f64::from(height).powi(2)).sqrt();
    !is_dead(world, talk.player)
        && distance <= FARTHEST_SUPPORT_DISTANCE
        && height.abs() <= FARTHEST_SUPPORT_HEIGHT
}

/// `manage`, `manage recovery`, `manage recovery edit_hp 2`, `manage recovery hp 2`
/// and `manage recovery hp_cancel`.
fn manage(world: &mut World, talk: Talk, hall_id: i32, arguments: &[&str]) {
    let Some((&menu, choice)) = arguments.split_first() else {
        let page = if is_conquerable(world, hall_id) {
            "clanHallManager/manage_siegable.htm"
        } else {
            "clanHallManager/manage.htm"
        };
        return talk.show_page(world, page, &[]);
    };
    let Some((&verb, level)) = choice.split_first() else {
        return show_menu(world, talk, hall_id, menu);
    };
    let level: Option<i32> = level.first().and_then(|word| word.parse().ok());
    let mut texts = FUNCTION_TEXTS.iter().filter(|text| text.menu == menu);
    let Some(text) = texts.find(|text| {
        verb == text.word
            || verb.strip_prefix("edit_") == Some(text.word)
            || verb.strip_suffix("_cancel") == Some(text.word)
    }) else {
        return;
    };
    if verb.ends_with("_cancel") {
        let command = format!("{menu} {} 0", text.word);
        talk.show_page(
            world,
            "clanHallManager/functions-cancel.htm",
            &[("%apply%", command)],
        );
    } else if verb.starts_with("edit_") {
        ask_to_order(world, talk, hall_id, text, level.unwrap_or(0));
    } else if level == Some(0) {
        hall_function::remove_function(world, hall_id, text.function);
        talk.show_page(world, "clanHallManager/functions-cancel_confirmed.htm", &[]);
    } else {
        order_function(world, talk, hall_id, text, level.unwrap_or(0));
    }
}

fn is_offered(world: &World, hall_id: i32, function: HallFunction, level: i32) -> bool {
    let hall = world.clan_halls.get(&hall_id);
    hall.is_some_and(|hall| function.offered_levels(hall).contains(&level))
}

fn ask_to_order(world: &World, talk: Talk, hall_id: i32, text: &FunctionText, level: i32) {
    let price = price_of(world, text.function, level);
    let Some(price) = price.filter(|_| is_offered(world, hall_id, text.function, level)) else {
        return;
    };
    let cost = format!(
        "{}</font> Adena / {} day(s)</font>)",
        price.adena, price.days
    );
    let values = [
        ("%name%", text.name.to_string()),
        ("%cost%", cost),
        (
            "%use%",
            text.usage.replace("%level%", &text.level_name(level)),
        ),
        ("%apply%", format!("{} {} {level}", text.menu, text.word)),
    ];
    talk.show_page(world, "clanHallManager/functions-apply.htm", &values);
}

fn order_function(world: &mut World, talk: Talk, hall_id: i32, text: &FunctionText, level: i32) {
    if !is_offered(world, hall_id, text.function, level) {
        return;
    }
    if function_level(world, hall_id, text.function) == level {
        let values = [("%val%", text.level_name(level))];
        return talk.show_page(world, "clanHallManager/functions-used.htm", &values);
    }
    let order = (text.function, level);
    let page = if hall_function::buy_function(world, talk.client_id, talk.player, hall_id, order) {
        "clanHallManager/functions-apply_confirmed.htm"
    } else {
        "clanHallManager/low_adena.htm"
    };
    talk.show_page(world, page, &[]);
}

fn show_menu(world: &World, talk: Talk, hall_id: i32, menu: &str) {
    let page = match menu {
        "recovery" => "clanHallManager/edit_recovery.htm",
        "other" => "clanHallManager/edit_other.htm",
        "deco" if !is_conquerable(world, hall_id) => "clanHallManager/deco.htm",
        _ => return,
    };
    let texts = FUNCTION_TEXTS.iter().filter(|text| text.menu == menu);
    let values: Vec<(&str, String)> = texts
        .flat_map(|text| {
            let [state, period, levels] = text.placeholders;
            let (state_text, period_text) = describe_state(world, hall_id, text);
            [
                (state, state_text),
                (period, period_text),
                (levels, level_links(world, hall_id, text)),
            ]
        })
        .collect();
    talk.show_page(world, page, &values);
}

/// The level with its price, and the date of the next fee.
fn describe_state(world: &World, hall_id: i32, text: &FunctionText) -> (String, String) {
    let active = active_function(world, hall_id, text.function);
    let price = active.and_then(|f| price_of(world, text.function, f.level));
    let (Some(active), Some(price)) = (active, price) else {
        return ("none".to_string(), "none".to_string());
    };
    let state = format!(
        "{}</font> (<font color=\"FFAABB\">{}</font> Adena / {} day(s))",
        text.level_name(active.level),
        price.adena,
        price.days,
    );
    let period = format!("Next fee at {}", date_and_time(active.expiration));
    (state, period)
}

fn level_links(world: &World, hall_id: i32, text: &FunctionText) -> String {
    let link = |verb: &str, name: &str| {
        let action = format!("bypass -h npc_%objectId%_manage {} {verb}", text.menu);
        format!("[<a action=\"{action}\">{name}</a>]")
    };
    let mut links = String::new();
    if active_function(world, hall_id, text.function).is_some() {
        links += &link(&format!("{}_cancel", text.word), "Remove");
    }
    let hall = world.clan_halls.get(&hall_id);
    for level in hall.map_or(&[][..], |hall| text.function.offered_levels(hall)) {
        let verb = format!("edit_{} {level}", text.word);
        links += &link(&verb, &text.link_name(*level));
    }
    links
}
