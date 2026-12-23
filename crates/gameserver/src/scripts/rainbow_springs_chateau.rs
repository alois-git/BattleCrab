//! CT_0 `conquerablehalls/RainbowSpringsChateau`: the messenger who takes the
//! War Decrees, the coordinator who sends the clans into the arenas, and the
//! yetis who trade spelled words for Hot Spring items. The game itself is
//! `game_loop/hall_siege/rainbow_springs.rs`.

use crate::game_loop::hall_siege::{self, rainbow_springs as rs};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::hall_siege::RAINBOW_SPRINGS;

/// A clan needs level 3 and five members to register.
const MIN_CLAN_LEVEL: i32 = 3;
/// The registering clan and the party sent into an arena need five members.
const MIN_MEMBERS: usize = 5;

const FIRST_TALK: [i32; 6] = [
    rs::MESSENGER,
    rs::CARETAKER,
    rs::YETIS[0],
    rs::YETIS[1],
    rs::YETIS[2],
    rs::YETIS[3],
];
const KILLS: [i32; 7] = [
    rs::GOURDS[0],
    rs::GOURDS[1],
    rs::GOURDS[2],
    rs::GOURDS[3],
    rs::CHEST,
    rs::CHEST_MIMIC_B,
    rs::TREASURE_BOX,
];
const SPAWNS: [i32; 5] = [
    rs::GOURDS[0],
    rs::GOURDS[1],
    rs::GOURDS[2],
    rs::GOURDS[3],
    rs::ENRAGED_YETI,
];

pub struct RainbowSpringsChateau;

fn siege<'a>(ctx: &'a QuestCtx) -> Option<&'a crate::model::hall_siege::HallSiege> {
    ctx.world.hall_sieges.get(&RAINBOW_SPRINGS)
}

fn clan_of(ctx: &QuestCtx) -> i32 {
    crate::game_loop::clans::clan_of_or_zero(ctx.world, ctx.player)
}

/// The clan owns a castle, or a clan hall other than `allowed_hall`.
fn owns_residence(ctx: &QuestCtx, clan_id: i32, allowed_hall: i32) -> bool {
    let castle = ctx.world.clans.get(&clan_id).map_or(0, |c| c.castle_id);
    let hideout = crate::game_loop::clans::clan_extras(ctx.world, clan_id).hideout_id;
    castle > 0 || (hideout > 0 && hideout != allowed_hall)
}

/// `Java Date` as `HH:mm dd.MM.yyyy`, in UTC.
fn simple_date(ms: i64) -> String {
    let (y, mo, d, h, mi, _) = commons::util::civil_from_millis(ms);
    format!("{h:02}:{mi:02} {d:02}.{mo:02}.{y:04}")
}

impl RainbowSpringsChateau {
    fn messenger_event(ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let clan_id = clan_of(ctx);
        let leader = ctx.is_clan_leader();
        let registering = siege(ctx).is_some_and(|s| s.is_registering());
        let page = match event {
            "Register" => {
                let (level, members) = ctx
                    .world
                    .clans
                    .get(&clan_id)
                    .map_or((0, 0), |c| (c.level, c.members.len()));
                let attackers = siege(ctx).map_or(0, |s| s.attackers.len());
                if !leader {
                    "35604-07.htm"
                } else if owns_residence(ctx, clan_id, 0) {
                    "35604-09.htm"
                } else if !registering {
                    "35604-11.htm"
                } else if rs::has_decrees(ctx.world, clan_id) {
                    "35604-10.htm"
                } else if attackers >= rs::MAX_CLANS {
                    "35604-18.htm"
                } else if level < MIN_CLAN_LEVEL || members < MIN_MEMBERS {
                    "35604-08.htm"
                } else {
                    let count = ctx.quest_items_count(rs::WAR_DECREES);
                    if count <= 0 {
                        "35604-05.htm"
                    } else {
                        ctx.take_items(rs::WAR_DECREES, count);
                        rs::register_with_decrees(ctx.world, clan_id, count);
                        "35604-06.htm"
                    }
                }
            }
            "Cancel" => {
                // CT_0 shows the "you need five members" page to a member who
                // is not the leader.
                if !leader {
                    "35604-08.htm"
                } else if !rs::has_decrees(ctx.world, clan_id) {
                    "35604-12.htm"
                } else if !registering {
                    "35604-13.htm"
                } else {
                    rs::cancel_registration(ctx.world, clan_id);
                    "35604-17.htm"
                }
            }
            "Unregister" => {
                let waiting = siege(ctx).is_some_and(|s| s.is_waiting_battle());
                if !leader {
                    "35604-07.htm"
                } else if registering {
                    match rs::take_back_decrees(ctx.world, clan_id) {
                        Some(count) => {
                            ctx.give_items(rs::WAR_DECREES, count / 2);
                            "35604-14.htm"
                        }
                        None => "35604-16.htm",
                    }
                } else if waiting {
                    rs::leave_game(ctx.world, clan_id);
                    "35604-16.htm"
                } else {
                    return Some(event.to_string());
                }
            }
            _ => return Some(event.to_string()),
        };
        Some(page.to_string())
    }

    fn caretaker_event(ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if event != "GoToArena" {
            return Some(event.to_string());
        }
        let clan_id = clan_of(ctx);
        let party = ctx.party_members();
        let page = if clan_id == 0 {
            "35603-07.htm"
        } else if !ctx.is_clan_leader() {
            "35603-02.htm"
        } else if party.is_none() {
            "35603-03.htm"
        } else if party.as_ref().and_then(|m| m.first()) != Some(&ctx.player) {
            "35603-04.htm"
        } else {
            let members = party.unwrap_or_default();
            let outsider = members
                .iter()
                .any(|&m| crate::game_loop::clans::clan_of_or_zero(ctx.world, m) != clan_id);
            let level = ctx.world.clans.get(&clan_id).map_or(0, |c| c.level);
            if outsider {
                "35603-05.htm"
            } else if members.len() < MIN_MEMBERS {
                "35603-06.htm"
            } else if owns_residence(ctx, clan_id, RAINBOW_SPRINGS) {
                "35603-08.htm"
            } else if level < ctx.world.cfg.conquerable_hall_siege.min_clan_level {
                "35603-09.htm"
            } else if let Some(arena) = rs::arena_of(ctx.world, clan_id) {
                let leader = ctx.player;
                rs::port_to_arena(ctx.world, leader, arena);
                return None;
            } else {
                "35603-10.htm"
            }
        };
        Some(page.to_string())
    }

    /// `getItem`: the letters of the word called are traded for a Hot Spring
    /// item. Before the first word nothing is shown at all.
    fn get_item(ctx: &mut QuestCtx) -> Option<String> {
        rs::current_word(ctx.world)?;
        let has = rs::letters_checked(ctx.world)
            .iter()
            .all(|&(item, count)| ctx.quest_items_count(item) >= count);
        if !has {
            return Some("35596-02.htm".to_string());
        }
        let letters = rs::current_word(ctx.world).map_or(&[][..], |w| w.letters);
        for &(item, count) in letters {
            ctx.take_items(item, count);
        }
        let reward = rs::word_reward(ctx.world);
        ctx.give_items(reward, 1);
        Some("35596-04.htm".to_string())
    }

    /// `seeItem`: the word to spell.
    fn see_item(ctx: &QuestCtx) -> Option<String> {
        let word = rs::current_word(ctx.world).map_or("Undecided", |w| w.name);
        Some(ctx.get_htm("35596-05.htm").replace("%word%", word))
    }
}

impl QuestScript for RainbowSpringsChateau {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "RainbowSpringsChateau"
    }
    fn html_dir(&self) -> &'static str {
        "conquerablehalls/RainbowSpringsChateau"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &FIRST_TALK
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &FIRST_TALK
    }
    fn kill_npcs(&self) -> &[i32] {
        &KILLS
    }
    fn spawn_npcs(&self) -> &[i32] {
        &SPAWNS
    }
    fn skill_see_npcs(&self) -> &[i32] {
        &rs::YETIS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        match ctx.npc_id {
            rs::MESSENGER => {
                let owner = hall_siege::owner_of(ctx.world, RAINBOW_SPRINGS);
                let next = siege(ctx).map_or(0, |s| s.next_siege_ms);
                let page = if owner > 0 {
                    "35604-01.htm"
                } else {
                    "35604-00.htm"
                };
                let mut html = ctx.get_htm(page).replace("%nextSiege%", &simple_date(next));
                if owner > 0 {
                    let name = ctx
                        .world
                        .clans
                        .get(&owner)
                        .map_or_else(String::new, |c| c.name.clone());
                    html = html.replace("%owner%", &name);
                }
                Some(html)
            }
            rs::CARETAKER => {
                let open = siege(ctx).is_some_and(|s| !s.is_in_siege() && s.is_waiting_battle());
                Some(if open { "35603-01.htm" } else { "35603-00.htm" }.to_string())
            }
            npc_id => {
                let arena = rs::arena_of(ctx.world, clan_of(ctx));
                let own = arena.is_some_and(|a| rs::YETIS[a] == npc_id);
                Some(if own { "35596-01.htm" } else { "35596-06.htm" }.to_string())
            }
        }
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let reply = match ctx.npc_id {
            rs::MESSENGER => Self::messenger_event(ctx, event),
            rs::CARETAKER => Self::caretaker_event(ctx, event),
            _ => Some(event.to_string()),
        };
        // The yetis' events answer at any of the script's NPCs.
        if event.starts_with("getItem") {
            return Self::get_item(ctx);
        }
        if event.starts_with("seeItem") {
            return Self::see_item(ctx);
        }
        reply
    }

    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        if !ctx.skill_see_targeted() {
            return;
        }
        let (caster, yeti) = (ctx.player, ctx.npc);
        rs::on_item_used(ctx.world, caster, yeti, skill_id);
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let (killer, npc, npc_id) = (ctx.player, ctx.npc, ctx.npc_id);
        rs::on_kill(ctx.world, killer, npc, npc_id);
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        if ctx.npc_id == rs::ENRAGED_YETI {
            crate::game_loop::npc::say::npc_shout_text(
                ctx.world,
                ctx.npc,
                "Oooh! Who poured nectar on my head while I was sleeping?",
            );
        }
        if rs::GOURDS.contains(&ctx.npc_id) {
            let npc = ctx.npc;
            ctx.disable_core_ai(npc, true);
            ctx.world
                .objects
                .add_components(&npc, crate::model::components::combat::Immobilized);
        }
    }
}
