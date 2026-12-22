//! `ai/others/WyvernManager`: turns the strider of a castle or clan hall lord
//! into a wyvern. A castle's manager refuses (`wyvernmanager-dusk.html`)
//! during the seal validation while Dusk holds the Seal of Strife, unless
//! `AllowRideWyvernAlways` is set.

use crate::data::zone_data::ZoneKind;
use crate::game_loop::admin::mounts;
use crate::game_loop::clans;
use crate::game_loop::combat::pvp;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::siege::{self, treasury};
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::model::seven_signs::{Cabal, Seal};
use crate::network::server_packets::sm_ids;

pub struct WyvernManager;

const CRYSTAL_B_GRADE: i32 = 1460;
const WYVERN: i32 = 12621;
const WYVERN_FEE: i64 = 25;
const STRIDER_LEVEL: i32 = 55;
const STRIDERS: [i32; 8] = [12526, 12527, 12528, 16038, 16039, 16040, 16068, 13197];

const CONQUERABLE_HALL_RANGE: f64 = 10_000.0;
const CLAN_HALL_RANGE: f64 = 500.0;

const MANAGERS: &[i32] = &[
    35101, 35143, 35185, 35227, 35275, 35317, 35364, 35510, 35536, 35556, 35419, 35638, 35440,
    35442, 35444, 35446, 35448, 35450,
];
/// The Aden clan hall gatekeepers open the manager from their own page.
const MANAGERS_WITH_OWN_WINDOW: &[i32] = &[
    35101, 35143, 35185, 35227, 35275, 35317, 35364, 35510, 35536, 35556, 35419, 35638,
];

#[derive(Clone, Copy, PartialEq)]
enum Residence {
    Castle(i32),
    ClanHall(i32),
}

fn is_castle_manager(npc_id: i32) -> bool {
    !matches!(npc_id, 35419 | 35638 | 35440..=35450)
}

fn residence_of(ctx: &QuestCtx) -> Option<Residence> {
    if is_castle_manager(ctx.npc_id) {
        return treasury::castle_of_npc(ctx.world, ctx.npc).map(Residence::Castle);
    }
    let (kind, range) = match ctx.npc_id {
        35419 | 35638 => (ZoneKind::SiegableHall, CONQUERABLE_HALL_RANGE),
        _ => (ZoneKind::ClanHall, CLAN_HALL_RANGE),
    };
    let pos = maybe_position(ctx.world, ctx.npc)?;
    let halls = ctx
        .world
        .data
        .zone_data
        .clan_halls_near(kind, pos.x, pos.y, range);
    let is_free = |id: &i32| ctx.world.clan_halls.get(id).is_none_or(|h| h.owner_id == 0);
    // CT_0 searches the owned halls before the free ones.
    halls
        .into_iter()
        .min_by_key(|id| (is_free(id), *id))
        .map(Residence::ClanHall)
}

fn is_owner(ctx: &QuestCtx) -> bool {
    let Some(led_clan) = clans::led_clan_id(ctx.world, ctx.player) else {
        return false;
    };
    let owner = match residence_of(ctx) {
        Some(Residence::Castle(id)) => siege::owner_clan_id_opt(ctx.world, id),
        Some(Residence::ClanHall(id)) => ctx.world.clan_halls.get(&id).map(|h| h.owner_id),
        None => None,
    };
    owner == Some(led_clan)
}

fn residence_name(ctx: &QuestCtx) -> String {
    match residence_of(ctx) {
        Some(Residence::Castle(id)) => {
            let castle = ctx.world.castles.iter().find(|c| c.id == id);
            castle.map(|c| c.name.clone())
        }
        Some(Residence::ClanHall(id)) => ctx.world.clan_halls.get(&id).map(|h| h.name.clone()),
        None => None,
    }
    .unwrap_or_default()
}

/// CT_0 `isInSiege`: a castle manager asks its castle's siege, a siegable
/// hall's manager its hall's. The Aden clan halls are never besieged.
fn residence_is_under_siege(ctx: &QuestCtx) -> bool {
    match residence_of(ctx) {
        Some(Residence::Castle(id)) => ctx.world.sieges.get(&id).is_some_and(|s| s.in_progress),
        Some(Residence::ClanHall(id)) => ctx
            .world
            .hall_sieges
            .get(&id)
            .is_some_and(|s| s.is_in_siege()),
        None => false,
    }
}

/// Whether the player leads the clan that owns the castle whose battlefield the
/// manager stands on.
fn is_lord_of_this_battlefield(ctx: &QuestCtx) -> bool {
    maybe_position(ctx.world, ctx.npc)
        .and_then(|p| ctx.world.data.zone_data.siege_castle_at(p.x, p.y, p.z))
        .is_some_and(|castle_id| siege::is_castle_lord(ctx.world, ctx.player, castle_id))
}

fn main_page(ctx: &QuestCtx) -> String {
    if !is_owner(ctx) {
        "wyvernmanager-02.html".to_string()
    } else if dusk_forbids_wyverns(ctx) {
        "wyvernmanager-dusk.html".to_string()
    } else {
        page(ctx, "wyvernmanager-01.html").replace("%residence_name%", &residence_name(ctx))
    }
}

fn dusk_forbids_wyverns(ctx: &QuestCtx) -> bool {
    let state = &ctx.world.seven_signs;
    !ctx.world.cfg.feature.allow_ride_wyvern_always
        && is_castle_manager(ctx.npc_id)
        && state.is_seal_validation()
        && state.seal_owner(Seal::Strife) == Cabal::Dusk
}

fn page(ctx: &QuestCtx, file: &str) -> String {
    ctx.get_htm(file)
        .replace("%wyvern_fee%", &WYVERN_FEE.to_string())
        .replace("%strider_level%", &STRIDER_LEVEL.to_string())
}

fn ride_wyvern(ctx: &mut QuestCtx) -> Option<String> {
    let config = &ctx.world.cfg.feature;
    if !config.allow_ride_wyvern_always
        && !config.allow_ride_wyvern_during_siege
        && clans::led_clan_id(ctx.world, ctx.player).is_some()
        && (pvp::is_in_siege(ctx.world, ctx.player) || residence_is_under_siege(ctx))
        && !is_lord_of_this_battlefield(ctx)
    {
        ctx.send_message("You cannot summon a wyvern during a siege.");
        return None;
    }
    if dusk_forbids_wyverns(ctx) {
        return Some("wyvernmanager-dusk.html".to_string());
    }

    let (mount_type, rides_grown_strider) = ctx
        .world
        .objects
        .get_component::<Player>(&ctx.player)
        .map(|p| {
            let is_grown = p.mount_level >= STRIDER_LEVEL && STRIDERS.contains(&p.mount_npc_id);
            (p.mount_type, p.is_mounted() && is_grown)
        })
        .unwrap_or_default();
    if !rides_grown_strider {
        if mount_type != mounts::STRIDER {
            ctx.send_sm(sm_ids::YOU_MAY_ONLY_RIDE_A_WYVERN_WHILE_YOU_RE_RIDING_A_STRIDER);
        }
        return Some(page(ctx, "wyvernmanager-05.html"));
    }
    if !is_owner(ctx) || ctx.quest_items_count(CRYSTAL_B_GRADE) < WYVERN_FEE {
        return Some(page(ctx, "wyvernmanager-06.html"));
    }
    ctx.take_items(CRYSTAL_B_GRADE, WYVERN_FEE);
    mounts::dismount(ctx.world, ctx.player);
    mounts::mount_player(ctx.world, ctx.player, WYVERN, mounts::WYVERN);
    Some("wyvernmanager-04.html".to_string())
}

impl QuestScript for WyvernManager {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "WyvernManager"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/WyvernManager"
    }
    fn start_npcs(&self) -> &[i32] {
        MANAGERS
    }
    fn talk_npcs(&self) -> &[i32] {
        MANAGERS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        MANAGERS_WITH_OWN_WINDOW
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(main_page(ctx))
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        match event {
            "Return" => Some(main_page(ctx)),
            "Help" if is_castle_manager(ctx.npc_id) => Some(page(ctx, "wyvernmanager-03.html")),
            "Help" => Some(page(ctx, "wyvernmanager-03b.html")),
            "RideWyvern" => ride_wyvern(ctx),
            _ => None,
        }
    }
}
