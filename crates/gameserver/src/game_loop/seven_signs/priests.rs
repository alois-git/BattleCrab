//! The Seven Signs priests (CT_0 `SignsPriest`, `DawnPriest`, `DuskPriest`):
//! the Priests of Dawn and Dusk Priestesses in every town, and the three
//! Mammon NPCs, which are plain `SignsPriest`s. They sign players up, take
//! seal stones, sell the record, exchange stones and Ancient Adena and teleport
//! to the hunting grounds, all through `SevenSigns <n> …` links.

use crate::data::item_data::ADENA_ID;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers;
use crate::model::Player;
use crate::model::npc::Npc;
use crate::model::seven_signs::{
    BLUE_SEAL_STONE, BLUE_STONE_POINTS, Cabal, GREEN_SEAL_STONE, GREEN_STONE_POINTS, Period,
    RED_SEAL_STONE, RED_STONE_POINTS, Seal, stone_value,
};
use crate::network::server_packets;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::world::World;

const HTML_DIR: &str = "data/html/seven_signs/";
const ANCIENT_ADENA: i32 = 5575;
const RECORD_OF_SEVEN_SIGNS: i32 = 5707;
const RECORD_PRICE_ADENA: i64 = 500;
/// The fewest Ancient Adena a winner's contribution reward can pay out.
const MIN_CONTRIBUTION_REWARD: i64 = 3;

/// The side a priest stands for. Java tests `this instanceof DawnPriest`, so
/// the Mammon NPCs answer as Dusk.
fn priest_side(world: &World, npc: i32) -> Option<Cabal> {
    let template = world.objects.get_component::<Npc>(&npc)?.template(world)?;
    match template.type_name.as_str() {
        "DawnPriest" => Some(Cabal::Dawn),
        "DuskPriest" | "SignsPriest" => Some(Cabal::Dusk),
        _ => None,
    }
}

fn is_dawn_or_dusk_priest(world: &World, npc: i32) -> bool {
    world
        .objects
        .get_component::<Npc>(&npc)
        .and_then(|n| n.template(world))
        .is_some_and(|t| matches!(t.type_name.as_str(), "DawnPriest" | "DuskPriest"))
}

/// Whether a `SevenSigns…` link on this NPC belongs to a priest.
pub(crate) fn handles(world: &World, npc: i32) -> bool {
    priest_side(world, npc).is_some()
}

/// `DawnPriest.onBypassFeedback`'s `Chat` override: any `Chat` link reopens
/// the landing page.
pub(crate) fn handles_chat(world: &World, npc: i32) -> bool {
    is_dawn_or_dusk_priest(world, npc)
}

/// `DawnPriest.showChatWindow` / `DuskPriest.showChatWindow`: the landing
/// page by the player's side, the period and the last winner. Returns false
/// for any other NPC.
pub(crate) fn show_chat_window(world: &World, client_id: u32, player: i32, npc: i32) -> bool {
    if !is_dawn_or_dusk_priest(world, npc) {
        return false;
    }
    let Some(side) = priest_side(world, npc) else {
        return false;
    };
    let state = &world.seven_signs;
    let own = side.short_name();
    let player_cabal = state.player_cabal(player);
    let winner = state.leading_cabal();
    let page = if player_cabal != Cabal::None && player_cabal != side {
        if state.is_seal_validation() {
            "3a"
        } else {
            "3b"
        }
    } else if state.is_results() {
        "5"
    } else if state.period == Period::Recruiting {
        "6"
    } else if state.is_seal_validation() {
        if winner == Cabal::None {
            "2d"
        } else if winner != side {
            "2b"
        } else if player_cabal == Cabal::None {
            "4"
        } else if winner != state.seal_owner(Seal::Gnosis) {
            "2c"
        } else {
            "2a"
        }
    } else if player_cabal == side {
        "1b"
    } else {
        "1a"
    };
    helpers::send_action_failed(world, client_id);
    send_page(
        world,
        client_id,
        player,
        npc,
        &format!("{own}_priest_{page}.htm"),
    );
    true
}

/// `SignsPriest.onBypassFeedback` for `SevenSignsDesc <n>` and
/// `SevenSigns <n> …`. The argument positions follow Java's fixed
/// `substring` offsets, so the links in the dist's pages parse the same way.
pub(crate) fn npc_bypass(world: &mut World, client_id: u32, player: i32, npc: i32, command: &str) {
    let Some(side) = priest_side(world, npc) else {
        return;
    };
    if let Some(tail) = command.strip_prefix("SevenSignsDesc") {
        if let Some(value) = java_substring(tail, 1, tail.len()).and_then(parse_int) {
            send_page(world, client_id, player, npc, &format!("desc_{value}.htm"));
        }
        return;
    }
    let Some(value) = parse_value(command) else {
        return;
    };
    let cabal = parse_cabal(command);
    let priest = Priest {
        side,
        npc,
        client_id,
        player,
    };
    match value {
        2 => buy_record(world, &priest, value),
        33 => ask_to_join(world, &priest, value, cabal),
        34 => ask_about_fee(world, &priest),
        3 | 8 => priest.page(world, value, Some(cabal_page_name(cabal))),
        4 => join(world, &priest, command, cabal),
        5 => {
            let joined = world.seven_signs.player_cabal(player) != Cabal::None;
            priest.side_page(world, value, if joined { "" } else { "_no" });
        }
        21 => contribute_counted(world, &priest, command),
        6 => contribute(world, &priest, command, value),
        7 => exchange_ancient_adena(world, &priest, command),
        9 => collect_contribution_reward(world, &priest),
        11 => teleport_to_hunting_ground(world, &priest, command),
        16 => priest.side_page(world, value, ""),
        17 => offer_stone_exchange(world, &priest, command),
        18 => exchange_stones(world, &priest, command),
        19 => {
            let Some(seal) = java_substring(command, 16, command.len()).and_then(parse_int) else {
                return;
            };
            let seal_name = Seal::from_id(seal).map_or("", short_seal_name);
            let suffix = format!("{seal_name}_{}", cabal_page_name(cabal));
            priest.page(world, value, Some(&suffix));
        }
        20 => show_seal_status(world, &priest),
        _ => priest.page(world, value, None),
    }
}

/// The NPC and player of one link, and the priest's side.
struct Priest {
    side: Cabal,
    npc: i32,
    client_id: u32,
    player: i32,
}

impl Priest {
    /// Java `showChatWindow(player, value, suffix, false)`: `signs_<value>.htm`
    /// or `signs_<value>_<suffix>.htm`.
    fn page(&self, world: &World, value: i32, suffix: Option<&str>) {
        let file = match suffix {
            Some(suffix) => format!("signs_{value}_{suffix}.htm"),
            None => format!("signs_{value}.htm"),
        };
        send_page(world, self.client_id, self.player, self.npc, &file);
    }

    /// `signs_<value>_dawn<suffix>.htm` or the Dusk one, by the priest's side.
    fn side_page(&self, world: &World, value: i32, suffix: &str) {
        let suffix = format!("{}{suffix}", self.side_name());
        self.page(world, value, Some(&suffix));
    }

    fn file(&self, world: &World, file: &str) {
        send_page(world, self.client_id, self.player, self.npc, file);
    }

    fn side_name(&self) -> &'static str {
        if self.side == Cabal::Dawn {
            "dawn"
        } else {
            "dusk"
        }
    }

    fn landing_page(&self, world: &mut World) {
        if !show_chat_window(world, self.client_id, self.player, self.npc) {
            crate::game_loop::combat::target::show_chat_window(world, self.client_id, self.npc, 0);
        }
    }
}

/// `SevenSigns 2`: buy a Record of Seven Signs for 500 adena.
fn buy_record(world: &mut World, priest: &Priest, value: i32) {
    let player = priest.player;
    if !crate::game_loop::stats::weight::validate_capacity(world, player, 1) {
        send_sm(world, player, sm_ids::YOUR_INVENTORY_IS_FULL, &[]);
        return;
    }
    if !reduce_adena(world, priest.client_id, player, RECORD_PRICE_ADENA) {
        send_sm(world, player, sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA, &[]);
        return;
    }
    give_silently(world, player, RECORD_OF_SEVEN_SIGNS, 1);
    send_sm(
        world,
        player,
        sm_ids::YOU_HAVE_EARNED_S1,
        &[SmParam::ItemName(RECORD_OF_SEVEN_SIGNS)],
    );
    priest.side_page(world, value, "");
}

/// `SevenSigns 33 <side>`: "I want to participate".
fn ask_to_join(world: &mut World, priest: &Priest, value: i32, cabal: Cabal) {
    let player = priest.player;
    if world.seven_signs.player_cabal(player) != Cabal::None {
        priest.side_page(world, value, "_member");
        return;
    }
    let class_level = class_level(world, player);
    if class_level == 0 {
        priest.side_page(world, value, "_firstclass");
        return;
    }
    let cfg = &world.cfg.feature;
    let owns_castle = clan_castle(world, player) > 0;
    if cabal == Cabal::Dusk && cfg.seven_signs_castle_for_dusk {
        if owns_castle {
            priest.file(world, "signs_33_dusk_no.htm");
            return;
        }
    } else if cabal == Cabal::Dawn
        && cfg.seven_signs_castle_for_dawn
        && class_level >= 2
        && !owns_castle
    {
        priest.file(world, "signs_33_dawn_fee.htm");
        return;
    }
    priest.side_page(world, value, "");
}

/// `SevenSigns 34`: can the player pay the Dawn fee.
fn ask_about_fee(world: &mut World, priest: &Priest) {
    let player = priest.player;
    let cfg = &world.cfg.feature;
    let can_pay = class_level(world, player) > 0
        && (inventory::adena(world, player) >= cfg.seven_signs_join_dawn_fee
            || inventory::count_of(world, player, cfg.seven_signs_manors_agreement_id) > 0);
    let file = if can_pay {
        "signs_33_dawn.htm"
    } else {
        "signs_33_dawn_no.htm"
    };
    priest.file(world, file);
}

/// `SevenSigns 4 <side> <seal>`: join the priest's side and vote for a seal.
fn join(world: &mut World, priest: &Priest, command: &str, cabal: Cabal) {
    let player = priest.player;
    let Some(seal_id) = java_substring(command, 15, command.len()).and_then(parse_int) else {
        return;
    };
    let class_level = class_level(world, player);
    if class_level == 0 {
        priest.side_page(world, 33, "_firstclass");
        return;
    }
    let Some(seal) = Seal::from_id(seal_id) else {
        return;
    };
    if cabal != priest.side {
        return;
    }
    if !world.seven_signs.is_competition() {
        priest.landing_page(world);
        return;
    }
    if world.seven_signs.player_cabal(player) != Cabal::None {
        priest.side_page(world, 33, "_member");
        return;
    }
    if inventory_at_80_percent(world, player) {
        send_sm(
            world,
            player,
            sm_ids::PROGRESS_IN_A_QUEST_IS_POSSIBLE_ONLY_WHEN_YOUR_INVENTORY_S_WEIGHT_AND_VOLUME_ARE_LESS_THAN_80_PERCENT_OF_CAPACITY,
            &[],
        );
        return;
    }
    let leftover_reward = world
        .seven_signs
        .players
        .get(&player)
        .map_or(0, |p| p.ancient_adena_amount);
    if cabal == world.seven_signs.previous_winner && leftover_reward > 0 {
        let reward = world
            .seven_signs
            .take_ancient_adena_reward(player)
            .unwrap_or(0);
        save_after_change(world, player);
        give_ancient_adena(world, player, reward);
    }
    let owns_castle = clan_castle(world, player) > 0;
    let cfg = world.cfg.feature.clone();
    if cabal == Cabal::Dusk && cfg.seven_signs_castle_for_dusk && owns_castle {
        priest.file(world, "signs_33_dusk_no.htm");
        return;
    }
    if cfg.seven_signs_castle_for_dawn && cabal == Cabal::Dawn && class_level >= 2 {
        let paid = owns_castle
            || destroy_items(
                world,
                priest.client_id,
                player,
                cfg.seven_signs_manors_agreement_id,
                1,
                true,
            )
            || reduce_adena(
                world,
                priest.client_id,
                player,
                cfg.seven_signs_join_dawn_fee,
            );
        if !paid {
            priest.file(world, "signs_33_dawn_fee.htm");
            return;
        }
    }
    if world.seven_signs.sign_up(player, cabal, seal) {
        super::insert_player(world, player);
    }
    if !world.cfg.feature.seven_signs_lazy_update {
        super::save_status(world);
    }
    let joined = if cabal == Cabal::Dawn {
        sm_ids::YOU_WILL_PARTICIPATE_IN_THE_SEVEN_SIGNS_AS_A_MEMBER_OF_THE_LORDS_OF_DAWN
    } else {
        sm_ids::YOU_WILL_PARTICIPATE_IN_THE_SEVEN_SIGNS_AS_A_MEMBER_OF_THE_REVOLUTIONARIES_OF_DUSK
    };
    send_sm(world, player, joined, &[]);
    let chosen = match seal {
        Seal::Avarice => {
            sm_ids::YOU_VE_CHOSEN_TO_FIGHT_FOR_THE_SEAL_OF_AVARICE_DURING_THIS_QUEST_EVENT_PERIOD
        }
        Seal::Gnosis => {
            sm_ids::YOU_VE_CHOSEN_TO_FIGHT_FOR_THE_SEAL_OF_GNOSIS_DURING_THIS_QUEST_EVENT_PERIOD
        }
        Seal::Strife => {
            sm_ids::YOU_VE_CHOSEN_TO_FIGHT_FOR_THE_SEAL_OF_STRIFE_DURING_THIS_QUEST_EVENT_PERIOD
        }
    };
    send_sm(world, player, chosen, &[]);
    priest.page(world, 4, Some(cabal_page_name(cabal)));
}

/// Stone counts a contribution takes, capped by what the player may still
/// earn.
struct StoneCounts {
    blue: i32,
    green: i32,
    red: i32,
}

/// `SevenSigns 21 <stone id> <count>`: turn in a chosen number of one colour.
fn contribute_counted(world: &mut World, priest: &Priest, command: &str) {
    let player = priest.player;
    let Some(stone_id) = java_substring(command, 14, 18).and_then(parse_int) else {
        return;
    };
    let score = contribution_score(world, player);
    let Some(count) = java_substring(command, 19, command.len()).and_then(|s| parse_int(s.trim()))
    else {
        priest.side_page(world, 6, "_failure");
        return;
    };
    let room = world.cfg.feature.seven_signs_max_player_contribution as i64 - score;
    let fit = |points: i64| count.min((room / points) as i32);
    let mut stones = StoneCounts {
        blue: 0,
        green: 0,
        red: 0,
    };
    match stone_id {
        BLUE_SEAL_STONE => stones.blue = fit(BLUE_STONE_POINTS),
        GREEN_SEAL_STONE => stones.green = fit(GREEN_STONE_POINTS),
        RED_SEAL_STONE => stones.red = fit(RED_STONE_POINTS),
        _ => {}
    }
    let found = take_stones(world, priest, &stones);
    if count > 0 && stones.blue + stones.green + stones.red <= 0 {
        send_sm(
            world,
            player,
            sm_ids::CONTRIBUTION_LEVEL_HAS_EXCEEDED_THE_LIMIT_YOU_MAY_NOT_CONTINUE,
            &[],
        );
    } else if !found {
        priest.side_page(world, 6, "_low_stones");
    } else {
        credit_stones(world, priest, &stones);
    }
}

/// `SevenSigns 6 <type>`: the contribution page for one colour (1–3), or turn
/// in every stone that fits (4).
fn contribute(world: &mut World, priest: &Priest, command: &str, value: i32) {
    let player = priest.player;
    let Some(stone_type) = java_substring(command, 13, command.len()).and_then(parse_int) else {
        return;
    };
    let held = |id| inventory::count_of(world, player, id) as i32;
    let (blue_held, green_held, red_held) = (
        held(BLUE_SEAL_STONE),
        held(GREEN_SEAL_STONE),
        held(RED_SEAL_STONE),
    );
    let score = contribution_score(world, player);
    let max = world.cfg.feature.seven_signs_max_player_contribution as i64;
    if score >= max {
        send_sm(
            world,
            player,
            sm_ids::CONTRIBUTION_LEVEL_HAS_EXCEEDED_THE_LIMIT_YOU_MAY_NOT_CONTINUE,
            &[],
        );
        return;
    }
    let (colour, stone_id, held_count) = match stone_type {
        1 => ("Blue", BLUE_SEAL_STONE, blue_held),
        2 => ("Green", GREEN_SEAL_STONE, green_held),
        3 => ("Red", RED_SEAL_STONE, red_held),
        4 => {
            // Fill the room left with red first, then green, then blue.
            let mut room = max - score;
            let mut fit = |held: i32, points: i64| {
                let count = ((room / points) as i32).min(held);
                room -= i64::from(count) * points;
                count
            };
            let red = fit(red_held, RED_STONE_POINTS);
            let green = fit(green_held, GREEN_STONE_POINTS);
            let blue = fit(blue_held, BLUE_STONE_POINTS);
            let stones = StoneCounts { blue, green, red };
            let found = take_stones(world, priest, &stones);
            if !found && red_held + green_held + blue_held > 0 {
                send_sm(
                    world,
                    player,
                    sm_ids::CONTRIBUTION_LEVEL_HAS_EXCEEDED_THE_LIMIT_YOU_MAY_NOT_CONTINUE,
                    &[],
                );
            } else if !found {
                priest.side_page(world, value, "_no_stones");
            } else {
                credit_stones(world, priest, &stones);
            }
            return;
        }
        // Java throws building the page with no colour.
        _ => return,
    };
    let file = format!("signs_6_{}_contribute.htm", priest.side_name());
    let Some(html) = read_page(world, player, &file) else {
        return;
    };
    let html = html
        .replace("%contribStoneColor%", colour)
        .replace("%stoneColor%", &colour.to_lowercase())
        .replace("%stoneCount%", &held_count.to_string())
        .replace("%stoneItemId%", &stone_id.to_string())
        .replace("%objectId%", &priest.npc.to_string());
    send_html(world, priest.client_id, priest.npc, &html);
}

/// Destroy the stones of a contribution, red first, with a message for each
/// colour taken. Returns whether any was taken.
fn take_stones(world: &mut World, priest: &Priest, stones: &StoneCounts) -> bool {
    let mut found = false;
    for (stone_id, count) in [
        (RED_SEAL_STONE, stones.red),
        (GREEN_SEAL_STONE, stones.green),
        (BLUE_SEAL_STONE, stones.blue),
    ] {
        if count > 0
            && destroy_items(
                world,
                priest.client_id,
                priest.player,
                stone_id,
                count.into(),
                false,
            )
        {
            found = true;
            send_sm(
                world,
                priest.player,
                sm_ids::S2_S1_HAS_DISAPPEARED,
                &[SmParam::ItemName(stone_id), SmParam::Int(count)],
            );
        }
    }
    found
}

/// Record taken stones on the player's side and show the thanks page.
fn credit_stones(world: &mut World, priest: &Priest, stones: &StoneCounts) {
    let player = priest.player;
    let max = world.cfg.feature.seven_signs_max_player_contribution as i64;
    // A player who never signed up has no row: Java throws here, after the
    // stones are gone.
    let Some(points) = world.seven_signs.add_stone_contribution(
        player,
        stones.blue,
        stones.green,
        stones.red,
        max,
    ) else {
        return;
    };
    save_after_change(world, player);
    send_sm(
        world,
        player,
        sm_ids::YOUR_CONTRIBUTION_SCORE_IS_INCREASED_BY_S1,
        &[SmParam::Int(points as i32)],
    );
    priest.side_page(world, 6, "");
}

/// `SevenSigns 7 <amount>`: the Mammon black marketeer pays one adena for each
/// Ancient Adena.
fn exchange_ancient_adena(world: &mut World, priest: &Priest, command: &str) {
    let player = priest.player;
    let amount = java_substring(command, 13, command.len()).and_then(|s| parse_int(s.trim()));
    let Some(amount) = amount.filter(|&a| a >= 1) else {
        priest.file(world, "blkmrkt_3.htm");
        return;
    };
    let amount = i64::from(amount);
    if inventory::count_of(world, player, ANCIENT_ADENA) < amount {
        priest.file(world, "blkmrkt_4.htm");
        return;
    }
    destroy_items(world, priest.client_id, player, ANCIENT_ADENA, amount, true);
    inventory::give_item_with_earned_message(world, priest.client_id, player, ADENA_ID, amount);
    priest.file(world, "blkmrkt_5.htm");
}

/// `SevenSigns 9`: a winner collects the Ancient Adena their stones earned.
fn collect_contribution_reward(world: &mut World, priest: &Priest) {
    let player = priest.player;
    let state = &world.seven_signs;
    if !state.is_seal_validation() || state.player_cabal(player) != state.leading_cabal() {
        return;
    }
    // Java throws for a player with no row (a tie, and never signed up).
    let Some(reward) = world.seven_signs.take_ancient_adena_reward(player) else {
        return;
    };
    save_after_change(world, player);
    if reward < MIN_CONTRIBUTION_REWARD {
        priest.side_page(world, 9, "_b");
        return;
    }
    give_ancient_adena(world, player, reward);
    priest.side_page(world, 9, "_a");
}

/// `SevenSigns 11 <x> <y> <z> <cost>`: teleport for Ancient Adena. Like CT_0
/// it trusts the coordinates and the price in the link.
fn teleport_to_hunting_ground(world: &mut World, priest: &Priest, command: &str) {
    let Some(tail) = java_substring(command, 14, command.len()) else {
        return;
    };
    let numbers: Vec<i32> = tail.split_whitespace().map_while(parse_int).collect();
    let [x, y, z, cost, ..] = numbers[..] else {
        return;
    };
    if cost > 0
        && !destroy_items(
            world,
            priest.client_id,
            priest.player,
            ANCIENT_ADENA,
            cost.into(),
            true,
        )
    {
        send_sm(
            world,
            priest.player,
            sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA,
            &[],
        );
        return;
    }
    crate::game_loop::combat::death::restart::teleport_player(world, priest.player, x, y, z);
}

/// Whether a player may exchange stones here: a member of the priest's side,
/// which won, during the seal validation.
fn can_exchange_stones(world: &World, priest: &Priest) -> bool {
    let state = &world.seven_signs;
    state.is_seal_validation()
        && state.player_cabal(priest.player) == priest.side
        && state.leading_cabal() == priest.side
}

/// `SevenSigns 17 <type>`: the exchange page for one colour (1–3), or exchange
/// every stone carried (4).
fn offer_stone_exchange(world: &mut World, priest: &Priest, command: &str) {
    if !can_exchange_stones(world, priest) {
        priest.landing_page(world);
        return;
    }
    let player = priest.player;
    let Some(stone_type) = java_substring(command, 14, command.len()).and_then(parse_int) else {
        return;
    };
    let (colour, stone_id, points) = match stone_type {
        1 => ("blue", BLUE_SEAL_STONE, BLUE_STONE_POINTS),
        2 => ("green", GREEN_SEAL_STONE, GREEN_STONE_POINTS),
        3 => ("red", RED_SEAL_STONE, RED_STONE_POINTS),
        4 => {
            let held = |id| inventory::count_of(world, player, id);
            let (blue, green, red) = (
                held(BLUE_SEAL_STONE),
                held(GREEN_SEAL_STONE),
                held(RED_SEAL_STONE),
            );
            let reward = stone_value(blue, green, red);
            if reward == 0 {
                priest.side_page(world, 18, "_no_stones");
                return;
            }
            for (stone_id, count) in [
                (BLUE_SEAL_STONE, blue),
                (GREEN_SEAL_STONE, green),
                (RED_SEAL_STONE, red),
            ] {
                if count > 0 {
                    destroy_items(world, priest.client_id, player, stone_id, count, true);
                }
            }
            give_ancient_adena(world, player, reward);
            priest.side_page(world, 18, "");
            return;
        }
        // Java throws building the page with no colour.
        _ => return,
    };
    let held = inventory::count_of(world, player, stone_id);
    let file = format!("signs_17_{}.htm", priest.side_name());
    let Some(html) = read_page(world, player, &file) else {
        return;
    };
    let html = html
        .replace("%stoneColor%", colour)
        .replace("%stoneValue%", &points.to_string())
        .replace("%stoneCount%", &held.to_string())
        .replace("%stoneItemId%", &stone_id.to_string())
        .replace("%objectId%", &priest.npc.to_string());
    send_html(world, priest.client_id, priest.npc, &html);
}

/// `SevenSigns 18 <stone id> <count>`: exchange stones of one colour for
/// Ancient Adena.
fn exchange_stones(world: &mut World, priest: &Priest, command: &str) {
    if !can_exchange_stones(world, priest) {
        priest.landing_page(world);
        return;
    }
    let player = priest.player;
    let Some(stone_id) = java_substring(command, 14, 18).and_then(parse_int) else {
        return;
    };
    let Some(count) = java_substring(command, 19, command.len()).and_then(|s| parse_int(s.trim()))
    else {
        priest.side_page(world, 18, "_failed");
        return;
    };
    let held = inventory::count_of(world, player, stone_id);
    if held == 0 {
        priest.side_page(world, 18, "_no_stones");
        return;
    }
    let count = i64::from(count);
    if count > held || count <= 0 {
        priest.side_page(world, 18, "_low_stones");
        return;
    }
    let reward = match stone_id {
        BLUE_SEAL_STONE => stone_value(count, 0, 0),
        GREEN_SEAL_STONE => stone_value(0, count, 0),
        RED_SEAL_STONE => stone_value(0, 0, count),
        _ => 0,
    };
    if destroy_items(world, priest.client_id, player, stone_id, count, true) {
        give_ancient_adena(world, player, reward);
        priest.side_page(world, 18, "");
    }
}

/// `SevenSigns 20`: who holds each seal, written by the priest itself.
fn show_seal_status(world: &mut World, priest: &Priest) {
    let mut html = if priest.side == Cabal::Dawn {
        String::from(
            "<html><body>Priest of Dawn:<br><font color=\"LEVEL\">[ Seal Status ]</font><br>",
        )
    } else {
        String::from(
            "<html><body>Dusk Priestess:<br><font color=\"LEVEL\">[ Status of the Seals ]</font><br>",
        )
    };
    for seal in Seal::ALL {
        let owner = world.seven_signs.seal_owner(seal);
        let holder = if owner == Cabal::None {
            "Nothingness"
        } else {
            owner.name()
        };
        html.push_str(&format!("[{}: {holder}]<br>", seal.name()));
    }
    html.push_str(&format!(
        "<a action=\"bypass -h npc_{}_Chat 0\">Go back.</a></body></html>",
        priest.npc
    ));
    send_html(world, priest.client_id, priest.npc, &html);
}

// --- parsing ---------------------------------------------------------------

/// Java `String.substring(begin, end)`, `None` where Java would throw.
fn java_substring(text: &str, begin: usize, end: usize) -> Option<&str> {
    if begin > end || end > text.len() {
        return None;
    }
    text.get(begin..end)
}

/// Java `Integer.parseInt`, which rejects surrounding spaces.
fn parse_int(text: &str) -> Option<i32> {
    text.parse().ok()
}

/// The page number: one or two digits after `SevenSigns `.
fn parse_value(command: &str) -> Option<i32> {
    let end = if command.len() > 12 { 13 } else { 12 };
    java_substring(command, 11, end).and_then(|s| parse_int(s.trim()))
}

/// The side argument: at offset 14, else 13, else the second word. Java logs
/// a warning and goes on with no side when all three fail.
fn parse_cabal(command: &str) -> Cabal {
    if command.len() <= 13 {
        return Cabal::None;
    }
    let at =
        |begin: usize| java_substring(command, begin, begin + 1).and_then(|s| parse_int(s.trim()));
    let id = at(14)
        .or_else(|| at(13))
        .or_else(|| command.split_whitespace().nth(1).and_then(parse_int));
    id.map_or(Cabal::None, Cabal::from_id)
}

/// Java `getCabalShortName` as a page name, where no side reads "No Cabal".
fn cabal_page_name(cabal: Cabal) -> &'static str {
    match cabal {
        Cabal::None => "No Cabal",
        side => side.short_name(),
    }
}

/// Java `getSealName(seal, true)`.
fn short_seal_name(seal: Seal) -> &'static str {
    match seal {
        Seal::Avarice => "Avarice",
        Seal::Gnosis => "Gnosis",
        Seal::Strife => "Strife",
    }
}

// --- player helpers --------------------------------------------------------

fn class_level(world: &World, player: i32) -> i32 {
    let class_id = world
        .objects
        .get_component::<Player>(&player)
        .map_or(0, |p| p.class_id);
    helpers::class_level(world, class_id)
}

fn clan_castle(world: &World, player: i32) -> i32 {
    let clan_id = world
        .objects
        .get_component::<Player>(&player)
        .map_or(0, |p| p.clan_id);
    world.clans.get(&clan_id).map_or(0, |c| c.castle_id)
}

fn contribution_score(world: &World, player: i32) -> i64 {
    world
        .seven_signs
        .players
        .get(&player)
        .map_or(0, |p| p.contribution_score)
}

/// Java's join check: 80% of the inventory slots, or of the weight limit.
fn inventory_at_80_percent(world: &World, player: i32) -> bool {
    use crate::game_loop::stats::weight;
    use crate::model::inventory::Inventory;
    let Some(inventory) = world.objects.get_component::<Inventory>(&player) else {
        return false;
    };
    let slots_used = inventory.items().len() as f64;
    let load = weight::total_load(inventory, &world.data) as f64;
    slots_used >= f64::from(weight::inventory_limit(world, player)) * 0.8
        || load >= f64::from(weight::max_load(world, player)) * 0.8
}

/// Saves a player's row after a change, unless the lazy update defers it to
/// the next player store.
fn save_after_change(world: &mut World, player: i32) {
    if !world.cfg.feature.seven_signs_lazy_update {
        super::save_player(world, player);
        super::save_status(world);
    }
}

fn send_sm(world: &World, player: i32, message: i16, params: &[SmParam]) {
    helpers::send_sm_to_player(world, player, message, params);
}

/// Java `Player.destroyItemByItemId`: all or nothing, with the "has
/// disappeared" message when `announce` is set.
fn destroy_items(
    world: &mut World,
    client_id: u32,
    player: i32,
    item_id: i32,
    count: i64,
    announce: bool,
) -> bool {
    if count <= 0 || inventory::count_of(world, player, item_id) < count {
        return false;
    }
    if !inventory::take_items(world, client_id, player, item_id, count) {
        return false;
    }
    if announce {
        if count > 1 {
            send_sm(
                world,
                player,
                sm_ids::S2_S1_HAS_DISAPPEARED,
                &[SmParam::ItemName(item_id), SmParam::Long(count)],
            );
        } else {
            send_sm(
                world,
                player,
                sm_ids::S1_HAS_DISAPPEARED,
                &[SmParam::ItemName(item_id)],
            );
        }
    }
    true
}

/// Java `Player.reduceAdena(…, true)`.
fn reduce_adena(world: &mut World, client_id: u32, player: i32, count: i64) -> bool {
    if count <= 0 {
        return true;
    }
    if inventory::adena(world, player) < count {
        return false;
    }
    inventory::take_items(world, client_id, player, ADENA_ID, count);
    send_sm(
        world,
        player,
        sm_ids::S1_ADENA_DISAPPEARED,
        &[SmParam::Long(count)],
    );
    true
}

/// Java `Player.addAncientAdena(…, true)`.
fn give_ancient_adena(world: &mut World, player: i32, count: i64) {
    if count > 0 {
        give_silently(world, player, ANCIENT_ADENA, count);
        send_sm(
            world,
            player,
            sm_ids::YOU_HAVE_EARNED_S2_S1_S,
            &[SmParam::ItemName(ANCIENT_ADENA), SmParam::Int(count as i32)],
        );
    }
}

/// Java `Inventory.addItem`: the item and its inventory update, no message.
fn give_silently(world: &mut World, player: i32, item_id: i32, count: i64) {
    if let Some(changes) = inventory::add_inventory_item_changes(world, player, item_id, count) {
        inventory::send_inventory_update(world, player, changes);
    }
}

fn read_page(world: &World, player: i32, file: &str) -> Option<String> {
    crate::data::htm_cache::read_htm_for(
        world,
        player,
        format!("{}{HTML_DIR}{file}", world.data.root),
    )
}

/// Java `Npc.showChatWindow(player, filename)`.
fn send_page(world: &World, client_id: u32, player: i32, npc: i32, file: &str) {
    let html = read_page(world, player, file)
        .unwrap_or_else(|| {
            format!("<html><body>My Text is missing:<br>{HTML_DIR}{file}</body></html>")
        })
        .replace("%objectId%", &npc.to_string());
    send_html(world, client_id, npc, &html);
}

fn send_html(world: &World, client_id: u32, npc: i32, html: &str) {
    helpers::send_to_client(
        world,
        client_id,
        server_packets::npc_html_message(npc, html),
    );
}
