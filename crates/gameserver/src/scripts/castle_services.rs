//! The castle staff of CT_0 `ai/others`: `CastleBlacksmith`, `CastleWarehouse`,
//! `CastleMercenaryManager`, `CastleSiegeManager` and `CastleTeleporter`. The
//! gate keepers are [`crate::game_loop::npc::doorman`].

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::Player;
use crate::model::clan::{CS_MANOR_ADMIN, CS_MERCENARIES};

// ---------------------------------------------------------------------------
// Shared rights helpers
// ---------------------------------------------------------------------------

/// `npc.getCastle().getResidenceId()`.
fn castle_id(ctx: &QuestCtx) -> Option<i32> {
    let pos = ctx
        .world
        .objects
        .get_component::<crate::model::components::space::Position>(&ctx.npc)?;
    let (x, y, z) = (pos.x, pos.y, pos.z);
    ctx.world.data.zone_data.nearest_castle_at(x, y, z)
}

fn is_gm(ctx: &QuestCtx) -> bool {
    ctx.world
        .objects
        .get_component::<Player>(&ctx.player)
        .is_some_and(|p| p.is_gm(&ctx.world.data))
}

fn player_clan_id(ctx: &QuestCtx) -> i32 {
    ctx.world
        .objects
        .get_component::<Player>(&ctx.player)
        .map_or(0, |p| p.clan_id)
}

/// `npc.getCastle().getOwnerId() == player.getClanId()` (with the clanless
/// player excluded, as every Java caller does).
fn is_owning_clan(ctx: &QuestCtx) -> bool {
    let clan_id = player_clan_id(ctx);
    if clan_id == 0 {
        return false;
    }
    castle_id(ctx).and_then(|id| crate::game_loop::siege::owner_clan_id_opt(ctx.world, id))
        == Some(clan_id)
}

/// Java's `isMyLord`: the clan **leader** of the clan that owns this castle.
fn is_my_lord(ctx: &QuestCtx) -> bool {
    ctx.is_clan_leader()
        && ctx
            .world
            .objects
            .get_component::<Player>(&ctx.player)
            .and_then(|p| ctx.world.clans.get(&p.clan_id))
            .map(|c| c.castle_id)
            == castle_id(ctx)
}

/// `npc.getCastle().getSiege().isInProgress()`.
fn siege_in_progress(ctx: &QuestCtx) -> bool {
    castle_id(ctx).is_some_and(|id| ctx.world.sieges.get(&id).is_some_and(|s| s.in_progress))
}

/// The castle is under siege and has lost all its control towers.
fn towers_down(ctx: &QuestCtx) -> bool {
    castle_id(ctx).is_some_and(|id| {
        ctx.world
            .sieges
            .get(&id)
            .is_some_and(|s| s.in_progress && s.control_tower_count == 0)
    })
}

// ---------------------------------------------------------------------------
// CastleBlacksmith
// ---------------------------------------------------------------------------

pub struct CastleBlacksmith;

const BLACKSMITHS: &[i32] = &[
    35098, // Gludio
    35140, // Dion
    35182, // Giran
    35224, // Oren
    35272, // Aden
    35314, // Innadril
    35361, // Goddard
    35507, // Rune
    35553, // Schuttgart
];

impl QuestScript for CastleBlacksmith {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "CastleBlacksmith"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/CastleBlacksmith"
    }
    fn start_npcs(&self) -> &[i32] {
        BLACKSMITHS
    }
    fn talk_npcs(&self) -> &[i32] {
        BLACKSMITHS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        BLACKSMITHS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(if blacksmith_rights(ctx) {
            format!("{}-01.html", ctx.npc_id)
        } else {
            "no.html".to_string()
        })
    }

    /// Java: the single `<npcId>-02.html` page, and only with rights.
    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let page = format!("{}-02.html", ctx.npc_id);
        (event.eq_ignore_ascii_case(&page) && blacksmith_rights(ctx)).then_some(page)
    }
}

/// `hasRights`: a GM, the castle's lord, or a member with the manor right.
fn blacksmith_rights(ctx: &QuestCtx) -> bool {
    is_gm(ctx)
        || is_my_lord(ctx)
        || (is_owning_clan(ctx) && ctx.has_clan_privilege(CS_MANOR_ADMIN))
}

// ---------------------------------------------------------------------------
// CastleWarehouse
// ---------------------------------------------------------------------------

pub struct CastleWarehouse;

const WAREHOUSE_KEEPERS: &[i32] = &[
    35099, 35141, 35183, 35225, 35273, 35315, 35362, 35508, 35554,
];

/// Neither item is in CT_0's item data, and no page links to the Blood
/// Alliance account (`warehouse-04.html`).
const BLOOD_OATH: i32 = 9910;
const BLOOD_ALLIANCE: i32 = 9911;

/// Java's pass-through pages.
const WAREHOUSE_PAGES: &[&str] = &[
    "warehouse-01.html",
    "warehouse-02.html",
    "warehouse-03.html",
];

impl QuestScript for CastleWarehouse {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "CastleWarehouse"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/CastleWarehouse"
    }
    fn start_npcs(&self) -> &[i32] {
        WAREHOUSE_KEEPERS
    }
    fn talk_npcs(&self) -> &[i32] {
        WAREHOUSE_KEEPERS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        WAREHOUSE_KEEPERS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some("warehouse-01.html".to_string())
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if WAREHOUSE_PAGES.contains(&event) {
            return Some(event.to_string());
        }
        let my_lord = is_my_lord(ctx);
        match event {
            // The Blood Alliance page shows the clan's unclaimed count.
            "warehouse-04.html" => Some(if my_lord {
                ctx.get_htm("warehouse-04.html")
                    .replace("%blood%", &blood_alliance_count(ctx).to_string())
            } else {
                "warehouse-no.html".to_string()
            }),
            // Claim the Blood Alliances the clan earned defending its castle.
            "Receive" => Some(if !my_lord {
                "warehouse-no.html".to_string()
            } else {
                let count = blood_alliance_count(ctx);
                if count == 0 {
                    "warehouse-05.html".to_string()
                } else {
                    ctx.give_items(BLOOD_ALLIANCE, count as i64);
                    set_blood_alliance_count(ctx, 0);
                    "warehouse-06.html".to_string()
                }
            }),
            // One Blood Alliance → 30 Blood Oaths.
            "Exchange" => Some(if !my_lord {
                "warehouse-no.html".to_string()
            } else if ctx.quest_items_count(BLOOD_ALLIANCE) == 0 {
                "warehouse-08.html".to_string()
            } else {
                ctx.take_items(BLOOD_ALLIANCE, 1);
                ctx.give_items(BLOOD_OATH, 30);
                "warehouse-07.html".to_string()
            }),
            _ => None,
        }
    }
}

/// `player.getClan().getBloodAllianceCount()`.
fn blood_alliance_count(ctx: &QuestCtx) -> i32 {
    let clan_id = player_clan_id(ctx);
    ctx.world
        .clans
        .get(&clan_id)
        .map_or(0, |c| c.blood_alliance_count)
}

/// `Clan.resetBloodAllianceCount()` — mirrors `siege::increase_blood_alliance`
/// on the way down: update the live clan and write the column through.
fn set_blood_alliance_count(ctx: &mut QuestCtx, value: i32) {
    let clan_id = player_clan_id(ctx);
    let Some(clan) = ctx.world.clans.get_mut(&clan_id) else {
        return;
    };
    clan.blood_alliance_count = value;
    let _ = ctx
        .world
        .db
        .send(crate::db::DbCommand::UpdateClanBloodAlliance {
            clan_id,
            count: value,
        });
}

// ---------------------------------------------------------------------------
// CastleMercenaryManager
// ---------------------------------------------------------------------------

pub struct CastleMercenaryManager;

const MERCENARY_MANAGERS: &[i32] = &[
    35102, 35144, 35186, 35228, 35276, 35318, 35365, 35511, 35557,
];

impl QuestScript for CastleMercenaryManager {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "CastleMercenaryManager"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/CastleMercenaryManager"
    }
    fn start_npcs(&self) -> &[i32] {
        MERCENARY_MANAGERS
    }
    fn talk_npcs(&self) -> &[i32] {
        MERCENARY_MANAGERS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        MERCENARY_MANAGERS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(mercenary_main(ctx))
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !mercenary_rights(ctx) {
            return Some("mercmanager-no.html".to_string());
        }
        let mut words = event.split_whitespace();
        match words.next().unwrap_or("") {
            // CT_0 has pages of their own for Aden and Rune, but looks for the
            // names "aden" and "rune" while the castles are "Aden" and "Rune",
            // so every castle gets this one.
            "limit" => {
                let name = castle_id(ctx)
                    .and_then(|id| ctx.world.castle(id))
                    .map(|c| c.name.clone())
                    .unwrap_or_default();
                Some(
                    ctx.get_htm("mercmanager-limit.html")
                        .replace("%feud_name%", &name),
                )
            }
            "buy" if !ctx.world.seven_signs.is_seal_validation() => {
                Some("mercmanager-ssq.html".to_string())
            }
            "buy" => {
                let list = words.next()?;
                let list_id = format!("{}{list}", ctx.npc_id).parse().ok()?;
                crate::game_loop::commerce::shop::show_buy_window_taxed(
                    ctx.world,
                    ctx.client_id,
                    ctx.player,
                    ctx.npc,
                    list_id,
                    false,
                );
                None
            }
            "main" => Some(mercenary_main(ctx)),
            "mercmanager-01.html" => Some("mercmanager-01.html".to_string()),
            _ => None,
        }
    }
}

fn mercenary_rights(ctx: &QuestCtx) -> bool {
    is_gm(ctx) || (is_owning_clan(ctx) && ctx.has_clan_privilege(CS_MERCENARIES))
}

fn mercenary_main(ctx: &mut QuestCtx) -> String {
    use crate::model::seven_signs::{Cabal, Seal};
    let page = if !mercenary_rights(ctx) {
        "mercmanager-no.html"
    } else if siege_in_progress(ctx) {
        "mercmanager-siege.html"
    } else {
        match ctx.world.seven_signs.seal_owner(Seal::Strife) {
            Cabal::Dusk => "mercmanager-dusk.html",
            Cabal::Dawn => "mercmanager-dawn.html",
            Cabal::None => "mercmanager.html",
        }
    };
    page.to_string()
}

// ---------------------------------------------------------------------------
// CastleSiegeManager
// ---------------------------------------------------------------------------

pub struct CastleSiegeManager;

const SIEGE_MANAGERS: &[i32] = &[
    35104, 35146, 35188, 35232, 35278, 35320, 35367, 35513, 35559, //
    35639, // Fortress of the Dead
    35420, // Devastated Castle
];

/// CT_0 `Npc.getConquerableHall()`: the siegable hall within 10 000 of the NPC.
fn conquerable_hall(ctx: &QuestCtx) -> Option<i32> {
    let pos = ctx
        .world
        .objects
        .get_component::<crate::model::components::space::Position>(&ctx.npc)?;
    crate::game_loop::hall_siege::nearby_hall(ctx.world, pos.x, pos.y, 10_000.0)
}

impl QuestScript for CastleSiegeManager {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "CastleSiegeManager"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/CastleSiegeManager"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        SIEGE_MANAGERS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        // The managers of Devastated Castle and Fortress of the Dead are
        // castle managers too: the owner test reads the nearest castle's.
        let hall = conquerable_hall(ctx);
        let in_siege = hall
            .and_then(|id| ctx.world.hall_sieges.get(&id))
            .is_some_and(|s| s.is_in_siege())
            || siege_in_progress(ctx);
        // The owner's leader gets the console; everyone else gets the siege
        // notice, or — outside a siege — the registration window itself.
        if ctx.is_clan_leader() && is_owning_clan(ctx) {
            return Some(
                if in_siege {
                    "CastleSiegeManager.html"
                } else {
                    "CastleSiegeManager-01.html"
                }
                .to_string(),
            );
        }
        if in_siege {
            return Some("CastleSiegeManager-02.html".to_string());
        }
        if let Some(hall_id) = hall {
            crate::game_loop::hall_siege::send_siege_info(ctx.world, ctx.client_id, ctx.player, hall_id);
            return None;
        }
        if let Some(id) = castle_id(ctx) {
            crate::game_loop::siege::list_register_clan(ctx.world, ctx.client_id, ctx.player, id);
        }
        None
    }
}

// ---------------------------------------------------------------------------
// CastleTeleporter
// ---------------------------------------------------------------------------

pub struct CastleTeleporter;

const MASS_GATEKEEPERS: &[i32] = &[
    35095, 35137, 35179, 35221, 35266, 35311, 35355, 35502, 35547,
];

const TELEPORT_DELAY_MS: u64 = 30_000;
const TELEPORT_DELAY_WITHOUT_TOWERS_MS: u64 = 480_000;

impl QuestScript for CastleTeleporter {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "CastleTeleporter"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/CastleTeleporter"
    }
    fn start_npcs(&self) -> &[i32] {
        MASS_GATEKEEPERS
    }
    fn talk_npcs(&self) -> &[i32] {
        MASS_GATEKEEPERS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        MASS_GATEKEEPERS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// The script value is 1 while a teleport is on its way.
    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let page = if ctx.npc_script_value() != 0 {
            "teleporter-03.html"
        } else if towers_down(ctx) {
            "teleporter-02.html"
        } else {
            "teleporter-01.html"
        };
        Some(page.to_string())
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !event.eq_ignore_ascii_case("TELEPORT_START") {
            return None;
        }
        if ctx.npc_script_value() == 0 {
            let delay_ms = if towers_down(ctx) {
                TELEPORT_DELAY_WITHOUT_TOWERS_MS
            } else {
                TELEPORT_DELAY_MS
            };
            crate::game_loop::npc::area::arm_castle_mass_teleport(ctx.world, ctx.npc, delay_ms);
            ctx.set_npc_script_value(1);
        }
        Some("teleporter-03.html".to_string())
    }
}
