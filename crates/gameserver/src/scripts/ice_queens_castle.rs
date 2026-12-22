//! CT_0 `ai/areas/FrozenLabyrinth/IceQueensCastle`: the Steward of the Ice
//! Queen's Castle lets one party at a time into Freya's garden for ten
//! Silver Hemocytes each. He closes the gates, the garden fills with
//! Freya's servants, and the party has about 35 minutes to defeat Ice Fairy
//! Sirra before the garden opens again.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::components::space::Position;
use std::sync::Mutex;

const STEWARD: i32 = 32029;
const GARDEN_SCULPTURE: i32 = 32030;
const GARDENER: i32 = 22100;
const SERVANT_LEADER: i32 = 22102;
const FREYAS_DOG: i32 = 22104;
const SIRRA: i32 = 29056;
const SIRRAS_PAGE: i32 = 29057;
const ROYAL_GUARD_CAPTAIN: i32 = 29060;

const SILVER_HEMOCYTE: i32 = 8057;
const PETRIFICATION_SCROLL: i32 = 8379;

const RESIST_COLD: i32 = 4479;
const MAGIC_WEAKNESS: i32 = 4480;
const PHYSICAL_WEAKNESS: i32 = 4481;
const PAGE_WEAKNESS: i32 = 4482;

const ICE_BARRIER_1: i32 = 23140001;
const ICE_BARRIER_2: i32 = 23140002;

const GARDEN_GROUPS: [&str; 5] = [
    "schuttgart13_mb2314_01m1", // Freya's Gardener and Buffalo
    "schuttgart13_mb2314_02m1", // Freya's Servants
    "schuttgart13_mb2314_03m1", // Freya's Dog and White Bears
    "schuttgart13_mb2314_04m1", // Captain of the Ice Queen's Royal Guard
    "schuttgart13_mb2314_05m1", // Ice Fairy Sirra
];

const GARDEN_ENTRANCE: (i32, i32, i32) = (113533, -126159, -3488);
const SCULPTURE_POST: (i32, i32, i32) = (115792, -125760, -3373);
/// The other Garden Sculpture stands in Caron's Dungeon.
const CASTLE_SCULPTURE_MIN_X: i32 = 100_000;

const HEMOCYTE_COUNT: i64 = 10;
const ENTRY_RADIUS: f64 = 1000.0;
const SCREEN_MESSAGE_TOP_CENTER: i32 = 2;
const SCREEN_MESSAGE_MS: i32 = 10_000;
const WAIT_MESSAGE_MS: i32 = 100_000;

const CLOSE_GATE_DELAY_MS: u64 = 120_000;
const SEND_PARTY_DELAY_MS: u64 = 5_000;
const REMAINING_30_DELAY_MS: u64 = 300_000;
const REMAINING_20_DELAY_MS: u64 = 600_000;
const HURRY_DELAY_MS: u64 = 900_000;
const SIRRA_STAYS_MS: u64 = 2_070_000;
/// The timers the garden's opening cancels.
const RUN_TIMERS: [&str; 4] = ["REMAINING_30", "REMAINING_20", "HURRY", "SIRRA_LEAVES"];

#[derive(Default)]
struct GardenState {
    steward: i32,
    sculpture: i32,
    sirra: i32,
    leader: i32,
    member_count: usize,
}

#[derive(Default)]
pub struct IceQueensCastle {
    state: Mutex<GardenState>,
}

impl IceQueensCastle {
    fn state(&self) -> std::sync::MutexGuard<'_, GardenState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl QuestScript for IceQueensCastle {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "IceQueensCastle"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/FrozenLabyrinth/IceQueensCastle"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[STEWARD]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[STEWARD]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &[GARDEN_SCULPTURE, SIRRA]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            GARDENER,
            SERVANT_LEADER,
            FREYAS_DOG,
            ROYAL_GUARD_CAPTAIN,
            SIRRA,
        ]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        match event {
            "enter" => self.try_enter(ctx),
            _ if event.starts_with("32029") => Some(event.into()),
            _ => None,
        }
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        match name {
            "CLOSE_GATE" => self.close_garden(ctx),
            "SEND_PARTY" => self.send_party(ctx),
            "ANNOUNCE_WAIT" => self.show_to_party(
                ctx,
                "Steward: Please restore the Queen's former appearance!",
            ),
            "REMAINING_30" => {
                self.show_to_party(ctx, "30 minute(s) are remaining.");
                ctx.start_script_timer("REMAINING_20", REMAINING_20_DELAY_MS, 0, 0, false);
            }
            "REMAINING_20" => {
                self.show_to_party(ctx, "20 minute(s) are remaining.");
                ctx.start_script_timer("HURRY", HURRY_DELAY_MS, 0, 0, false);
            }
            "HURRY" => self.show_to_party(ctx, "Steward: Waste no time!  Please hurry!"),
            "SIRRA_LEAVES" => {
                self.show_to_party(ctx, "Steward: Was it indeed too much to ask...");
                self.open_garden(ctx);
            }
            _ => {}
        }
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let leader = {
            let mut state = self.state();
            state.steward = ctx.npc;
            state.leader
        };
        if leader == 0 {
            return Some("32029.html".into());
        }
        let page = if party_leader(ctx, ctx.player) == Some(leader) {
            "32029-party.html"
        } else {
            "32029-01.html"
        };
        Some(page.into())
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        if ctx.npc_id == SIRRA {
            self.state().sirra = ctx.npc;
            ctx.start_script_timer("SIRRA_LEAVES", SIRRA_STAYS_MS, 0, 0, false);
        } else if position_of(ctx, ctx.npc).is_some_and(|(x, _, _)| x > CASTLE_SCULPTURE_MIN_X) {
            self.state().sculpture = ctx.npc;
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        match ctx.npc_id {
            GARDENER => {
                // The Garden Sculpture lends the party its resistance to the
                // cold of the garden.
                let (leader, sculpture) = {
                    let state = self.state();
                    (state.leader, state.sculpture)
                };
                if sculpture != 0
                    && let Some(members) = party_of(ctx, leader)
                {
                    for member in members {
                        ctx.apply_skill_effects(sculpture, member, RESIST_COLD, 1);
                    }
                }
            }
            SERVANT_LEADER => self.weaken_sirra(ctx, MAGIC_WEAKNESS),
            FREYAS_DOG => self.weaken_sirra(ctx, PHYSICAL_WEAKNESS),
            ROYAL_GUARD_CAPTAIN => {
                // The mystics guarding Sirra lose the strength the Captain
                // lent them.
                let sirra = self.state().sirra;
                if sirra != 0 {
                    for minion in ctx.live_minions(sirra) {
                        if crate::game_loop::npc::npc_id_of(ctx.world, minion) == Some(SIRRAS_PAGE)
                        {
                            ctx.apply_skill_effects(sirra, minion, PAGE_WEAKNESS, 1);
                        }
                    }
                }
            }
            SIRRA => {
                self.state().sirra = 0;
                ctx.cancel_script_timer("SIRRA_LEAVES", 0, 0);
                self.show_to_party(ctx, "Freya: Heathens! Feel my chill!");
                self.open_garden(ctx);
            }
            _ => {}
        }
    }
}

impl IceQueensCastle {
    fn try_enter(&self, ctx: &mut QuestCtx) -> Option<String> {
        let leader = {
            let mut state = self.state();
            state.steward = ctx.npc;
            state.leader
        };
        if leader != 0 {
            return Some("32029-01.html".into());
        }
        let Some(members) = party_of(ctx, ctx.player) else {
            return Some("32029-06.html".into());
        };
        if party_leader(ctx, ctx.player) != Some(ctx.player) {
            return Some("32029-02.html".into());
        }
        if let Some(&short) = members
            .iter()
            .find(|&&member| item_count(ctx, member, SILVER_HEMOCYTE) < HEMOCYTE_COUNT)
        {
            let name = ctx
                .world
                .objects
                .get_component::<crate::model::Player>(&short)
                .map(|p| p.name.clone())
                .unwrap_or_default();
            return Some(ctx.get_htm("32029-03.html").replace("%name%", &name));
        }
        let overloaded = crate::game_loop::stats::weight::current_penalty(ctx.world, ctx.player)
            >= 3
            || !crate::game_loop::stats::weight::is_inventory_under_80(ctx.world, ctx.player);
        if overloaded {
            ctx.send_sm(crate::network::server_packets::sm_ids::PROGRESS_IN_A_QUEST_IS_POSSIBLE_ONLY_WHEN_YOUR_INVENTORY_S_WEIGHT_AND_VOLUME_ARE_LESS_THAN_80_PERCENT_OF_CAPACITY);
            return None;
        }
        let (player, client_id) = (ctx.player, ctx.client_id);
        for &member in &members {
            ctx.player = member;
            ctx.client_id =
                crate::game_loop::helpers::client_for_player(ctx.world, member).unwrap_or(0);
            ctx.take_items(SILVER_HEMOCYTE, HEMOCYTE_COUNT);
        }
        (ctx.player, ctx.client_id) = (player, client_id);
        ctx.give_items(PETRIFICATION_SCROLL, 3);
        {
            let mut state = self.state();
            state.leader = player;
            state.member_count = members.len();
        }
        self.show_to_party_for(ctx, "Steward: Please wait a moment.", WAIT_MESSAGE_MS);
        crate::game_loop::npc::say::npc_shout_text(
            ctx.world,
            ctx.npc,
            "Attention please! The gates will be closing shortly. All visitors to the Queen's Castle should leave immediately.",
        );
        ctx.start_script_timer("CLOSE_GATE", CLOSE_GATE_DELAY_MS, 0, 0, false);
        Some("32029-05.html".into())
    }

    fn close_garden(&self, ctx: &mut QuestCtx) {
        let sculpture = self.state().sculpture;
        if sculpture != 0 {
            let (x, y, z) = SCULPTURE_POST;
            ctx.npc_teleport(sculpture, x, y, z);
        }
        crate::game_loop::npc::doors::set_door_by_id(ctx.world, ICE_BARRIER_1, false);
        crate::game_loop::npc::doors::set_door_by_id(ctx.world, ICE_BARRIER_2, false);
        for group in GARDEN_GROUPS {
            crate::game_loop::npc::spawn_scripts::spawn_group_named(ctx.world, group);
        }
        ctx.start_script_timer("ANNOUNCE_WAIT", SEND_PARTY_DELAY_MS, 0, 0, false);
        ctx.start_script_timer("SEND_PARTY", SEND_PARTY_DELAY_MS, 0, 0, false);
    }

    fn send_party(&self, ctx: &mut QuestCtx) {
        let (leader, member_count, steward) = {
            let state = self.state();
            (state.leader, state.member_count, state.steward)
        };
        let Some(members) = party_of(ctx, leader) else {
            return;
        };
        if members.len() > member_count {
            crate::game_loop::npc::say::npc_shout_text(
                ctx.world,
                steward,
                "Are you trying to deceive me?  I'm disappointed.",
            );
            self.open_garden(ctx);
            return;
        }
        let Some((sx, sy, sz)) = position_of(ctx, steward) else {
            return;
        };
        let (x, y, z) = GARDEN_ENTRANCE;
        for member in members {
            if crate::geo::distance::within_3d_xyz(ctx.world, member, sx, sy, sz, ENTRY_RADIUS) {
                crate::game_loop::combat::death::teleport_player(ctx.world, member, x, y, z);
            }
        }
        ctx.start_script_timer("REMAINING_30", REMAINING_30_DELAY_MS, 0, 0, false);
    }

    fn open_garden(&self, ctx: &mut QuestCtx) {
        for timer in RUN_TIMERS {
            ctx.cancel_script_timer(timer, 0, 0);
        }
        for group in GARDEN_GROUPS {
            crate::game_loop::npc::spawn_scripts::despawn_group_named(ctx.world, group);
        }
        crate::game_loop::npc::doors::set_door_by_id(ctx.world, ICE_BARRIER_1, true);
        crate::game_loop::npc::doors::set_door_by_id(ctx.world, ICE_BARRIER_2, true);
        let mut state = self.state();
        state.sirra = 0;
        state.leader = 0;
        state.member_count = 0;
    }

    /// Sirra casts one of her own weaknesses on herself.
    fn weaken_sirra(&self, ctx: &mut QuestCtx, skill_id: i32) {
        let sirra = self.state().sirra;
        if sirra != 0 {
            ctx.apply_skill_effects(sirra, sirra, skill_id, 1);
        }
    }

    fn show_to_party(&self, ctx: &mut QuestCtx, text: &str) {
        self.show_to_party_for(ctx, text, SCREEN_MESSAGE_MS);
    }

    fn show_to_party_for(&self, ctx: &mut QuestCtx, text: &str, time_ms: i32) {
        let leader = self.state().leader;
        let Some(members) = party_of(ctx, leader) else {
            return;
        };
        let packet = crate::network::server_packets::ex_show_screen_message(
            text,
            SCREEN_MESSAGE_TOP_CENTER,
            time_ms,
        );
        for member in members {
            if let Some(client_id) = crate::game_loop::helpers::client_for_player(ctx.world, member)
            {
                crate::game_loop::helpers::send_to_client(ctx.world, client_id, packet.clone());
            }
        }
    }
}

fn party_of(ctx: &QuestCtx, player: i32) -> Option<Vec<i32>> {
    if player == 0 {
        return None;
    }
    ctx.party_members_of(player)
}

fn party_leader(ctx: &QuestCtx, player: i32) -> Option<i32> {
    party_of(ctx, player).and_then(|members| members.first().copied())
}

fn item_count(ctx: &QuestCtx, player: i32, item_id: i32) -> i64 {
    ctx.world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&player)
        .map_or(0, |inv| inv.count_of(item_id))
}

fn position_of(ctx: &QuestCtx, oid: i32) -> Option<(i32, i32, i32)> {
    ctx.world
        .objects
        .get_component::<Position>(&oid)
        .map(|pos| (pos.x, pos.y, pos.z))
}
