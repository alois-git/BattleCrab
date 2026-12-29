//! The chat window of every village master, and the subclass menu behind `Script
//! GuildMaster Subclass <n> [a] [b]`: 0 is the menu, 1 and 4 add a subclass, 2 and 5 switch
//! the active class, and 3, 6 and 7 replace a subclass.
//!
//! A master offers only subclasses it teaches. A Human or Elf master offers its type
//! (fighter, mystic or priest) of the Human and Elf classes, any other master the classes
//! of its own race. `AltSubclassEverywhere` lifts this limit. Switching to a subclass also
//! needs a master of that class, as in aCis and C4.

use crate::game_loop::character::subclass::{self, SUBCLASS_MIN_LEVEL};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::player_class::{self, ClassType};
use crate::model::{Player, SubClass};
use crate::network::server_packets::sm_ids;

const DARK_ELF_MASTERS: [i32; 14] = [
    30195, 30290, 30297, 30358, 30462, 30474, 30699, 30862, 30910, 31285, 31324, 31334, 31974,
    32096,
];
const DWARF_MASTERS: [i32; 26] = [
    30498, 30499, 30503, 30504, 30511, 30512, 30520, 30525, 30594, 30595, 30676, 30677, 30685,
    30687, 30845, 30847, 30894, 30897, 31269, 31272, 31314, 31317, 31958, 31961, 32092, 32093,
];
const FIGHTER_MASTERS: [i32; 13] = [
    30026, 30066, 30109, 30187, 30288, 30373, 30689, 30849, 30900, 31276, 31321, 31965, 32094,
];
const MYSTIC_MASTERS: [i32; 10] = [
    30115, 30174, 30175, 30176, 30694, 30854, 31331, 31755, 31996, 32098,
];
const ORC_MASTERS: [i32; 14] = [
    30500, 30505, 30508, 30513, 30565, 30681, 30704, 30865, 30913, 31288, 31326, 31336, 31977,
    32097,
];
const PRIEST_MASTERS: [i32; 13] = [
    30031, 30037, 30070, 30120, 30154, 30191, 30289, 30857, 30905, 31279, 31328, 31968, 32095,
];

/// `GuildMaster.FIGHTER_MASTERS.contains(npc)`.
pub(crate) fn is_fighter_master(npc_id: i32) -> bool {
    FIGHTER_MASTERS.contains(&npc_id)
}

/// `GuildMaster.PRIEST_MASTERS.contains(npc)`.
pub(crate) fn is_priest_master(npc_id: i32) -> bool {
    PRIEST_MASTERS.contains(&npc_id)
}

const CLASS_CHANGE_SKILL: i32 = 5103;
const HUMAN: i32 = 0;
const ELF: i32 = 1;
const DARK_ELF: i32 = 2;

/// Overlord and Warsmith are never offered.
const NEVER_SUBCLASSED: [i32; 2] = [51, 57];
/// `SUBCLASS_SET_MAP`: a class of a set may not take another of the same set.
const SUBCLASS_SETS: [&[i32]; 5] = [
    &[6, 5, 20, 33], // Dark Avenger, Paladin, Temple Knight, Shillien Knight
    &[8, 36, 23],    // Treasure Hunter, Abyss Walker, Plains Walker
    &[9, 24, 37],    // Hawkeye, Silver Ranger, Phantom Ranger
    &[14, 28, 41],   // Warlock, Elemental Summoner, Phantom Summoner
    &[12, 27, 40],   // Sorcerer, Spellsinger, Spellhowler
];

fn masters() -> impl Iterator<Item = i32> {
    DARK_ELF_MASTERS
        .into_iter()
        .chain(DWARF_MASTERS)
        .chain(FIGHTER_MASTERS)
        .chain(MYSTIC_MASTERS)
        .chain(ORC_MASTERS)
        .chain(PRIEST_MASTERS)
}

pub struct GuildMaster {
    npcs: Vec<i32>,
}

impl GuildMaster {
    pub fn new() -> Self {
        Self {
            npcs: masters().collect(),
        }
    }
}

impl Default for GuildMaster {
    fn default() -> Self {
        Self::new()
    }
}

/// The player's held subclasses as `(class index, class id, level)`, by index.
fn held_subclasses(ctx: &QuestCtx) -> Vec<(i32, i32, i32)> {
    let mut subs: Vec<(i32, i32, i32)> = ctx
        .world
        .objects
        .get_component::<Player>(&ctx.player)
        .map(|p| {
            // The slot of the class being played is only written on a switch.
            let level_of = |s: &SubClass| {
                if s.class_index == p.class_index {
                    p.level
                } else {
                    s.level
                }
            };
            p.subclasses
                .iter()
                .map(|s| (s.class_index, s.class_id, level_of(s)))
                .collect()
        })
        .unwrap_or_default();
    subs.sort_unstable();
    subs
}

fn player_field<T>(ctx: &QuestCtx, f: impl Fn(&Player) -> T) -> Option<T> {
    ctx.world
        .objects
        .get_component::<Player>(&ctx.player)
        .map(f)
}

fn class_name(ctx: &QuestCtx, class_id: i32) -> String {
    ctx.world.data.class_list.class_name(class_id)
}

/// The second classes that a character may take as a subclass, whatever he already has.
/// Empty before his second class change. As in aCis.
fn subclasses_for_base(ctx: &QuestCtx, base_class: i32) -> Vec<i32> {
    let base = second_occupation_of(base_class);
    let categories = &ctx.world.data.categories;
    if !categories.contains("THIRD_CLASS_GROUP", base) {
        return Vec::new();
    }
    let race = ctx.player_race();
    let similar = SUBCLASS_SETS
        .iter()
        .find(|set| set.contains(&base))
        .copied()
        .unwrap_or(&[]);
    let mut subs: Vec<i32> = categories
        .ids("THIRD_CLASS_GROUP")
        .into_iter()
        .filter(|&c| !NEVER_SUBCLASSED.contains(&c) && c != base)
        .filter(|&c| {
            let r = player_class::race(c);
            !(race == ELF && r == Some(DARK_ELF) || race == DARK_ELF && r == Some(ELF))
        })
        .filter(|c| !similar.contains(c))
        .collect();
    subs.sort_unstable();
    subs
}

/// A third occupation (Duelist) counts as its second one (Gladiator).
fn second_occupation_of(class_id: i32) -> i32 {
    if player_class::level(class_id) > 2 {
        player_class::parent(class_id).unwrap_or(class_id)
    } else {
        class_id
    }
}

fn teach_type(npc_id: i32) -> ClassType {
    if PRIEST_MASTERS.contains(&npc_id) {
        ClassType::Priest
    } else if MYSTIC_MASTERS.contains(&npc_id) {
        ClassType::Mystic
    } else {
        ClassType::Fighter
    }
}

/// Whether this master teaches the class. As in aCis.
fn is_taught_here(ctx: &QuestCtx, class_id: i32) -> bool {
    if ctx.world.cfg.character.alt_game_subclass_everywhere {
        return true;
    }
    let class_race = player_class::race(class_id);
    match ctx.npc_race() {
        Some(HUMAN | ELF) => {
            matches!(class_race, Some(HUMAN | ELF))
                && player_class::is_of_type(class_id, teach_type(ctx.npc_id))
        }
        master_race => master_race.is_some() && class_race == master_race,
    }
}

/// The subclasses this master may add for the player.
fn available_subclasses(ctx: &QuestCtx) -> Vec<i32> {
    let Some(base) = player_field(ctx, |p| p.base_class_id) else {
        return Vec::new();
    };
    let held = held_subclasses(ctx);
    let mut subs = subclasses_for_base(ctx, base);
    subs.retain(|&sub| {
        is_taught_here(ctx, sub)
            && !held
                .iter()
                .any(|&(_, id, _)| player_class::equals_or_child_of(id, sub))
    });
    subs
}

/// Nobles need no quests. Others must have completed Fate's Whisper and Mimir's Elixir.
fn quests_done(ctx: &QuestCtx) -> bool {
    ctx.is_noble()
        || (ctx.other_quest_completed("Q00234_FatesWhisper")
            && ctx.other_quest_completed("Q00235_MimirsElixir"))
}

fn page(ctx: &QuestCtx, file: &str) -> String {
    ctx.get_htm(file)
}

fn flood_ok(ctx: &mut QuestCtx) -> bool {
    crate::game_loop::client::flood::gate(
        ctx.world,
        ctx.client_id,
        crate::config::flood_protector::FloodAction::Subclass,
    )
}

fn subclass_command(ctx: &mut QuestCtx, command: &str) -> Option<String> {
    let player = ctx.player;
    let casting = ctx
        .world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&player);
    if casting || crate::game_loop::skills::abnormal::all_skills_disabled(ctx.world, player) {
        ctx.send_sm(sm_ids::SUB_CLASSES_MAY_NOT_BE_CREATED_OR_CHANGED_WHILE_A_SKILL_IS_IN_USE);
        return None;
    }
    if ctx.world.olympiad.is_registered(player) {
        crate::game_loop::olympiad::unregister(ctx.world, player);
    }
    if ctx.has_summon() {
        return Some(page(ctx, "SubClass_NoSummon.htm"));
    }
    if !crate::game_loop::stats::weight::is_inventory_under_90(ctx.world, player) {
        ctx.send_sm(sm_ids::A_SUB_CLASS_CANNOT_BE_CREATED_OR_CHANGED_BECAUSE_YOU_HAVE_EXCEEDED_YOUR_INVENTORY_LIMIT);
        return None;
    }
    if crate::game_loop::stats::weight::current_penalty(ctx.world, player) >= 3 {
        ctx.send_sm(
            sm_ids::A_SUB_CLASS_CANNOT_BE_CREATED_OR_CHANGED_WHILE_YOU_ARE_OVER_YOUR_WEIGHT_LIMIT,
        );
        return None;
    }
    let mut args = command.split_whitespace().skip(1);
    let choice: i32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let param_one: i32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let param_two: i32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let max_subclass = ctx.world.cfg.character.max_subclass;
    let held = held_subclasses(ctx);
    let html = match choice {
        0 => page(ctx, "SubClass.htm"),
        1 => {
            if held.len() as i32 >= max_subclass {
                page(ctx, "SubClass_Fail.htm")
            } else {
                match available_subclasses(ctx) {
                    subs if !subs.is_empty() => {
                        let list: String = subs
                            .iter()
                            .map(|&c| {
                                let name = class_name(ctx, c);
                                format!("<a action=\"bypass Script GuildMaster Subclass 4 {c}\" msg=\"1268;{name}\">{name}</a><br>")
                            })
                            .collect();
                        page(ctx, "SubClass_Add.htm").replace("%list%", &list)
                    }
                    _ => {
                        ctx.send_message("There are no sub classes available at this time.");
                        return None;
                    }
                }
            }
        }
        2 => {
            if held.is_empty() {
                page(ctx, "SubClass_ChangeNo.htm")
            } else {
                let base = player_field(ctx, |p| p.base_class_id).unwrap_or(0);
                let list: String = std::iter::once((0, base))
                    .chain(held.iter().map(|&(index, id, _)| (index, id)))
                    .filter(|&(_, id)| is_taught_here(ctx, id))
                    .map(|(index, id)| {
                        format!("<a action=\"bypass -h Script GuildMaster Subclass 5 {index}\">{}</a><br>", class_name(ctx, id))
                    })
                    .collect();
                if list.is_empty() {
                    page(ctx, "SubClass_ChangeNotFound.htm")
                } else {
                    page(ctx, "SubClass_Change.htm").replace("%list%", &list)
                }
            }
        }
        3 => {
            if held.is_empty() {
                page(ctx, "SubClass_ModifyEmpty.htm")
            } else if held.len() > 3 {
                let list: String = held
                    .iter()
                    .enumerate()
                    .map(|(i, &(index, id, _))| {
                        format!(
                            "Sub-class {}<br><a action=\"bypass -h Script GuildMaster Subclass 6 {index}\">{}</a><br>",
                            i + 1,
                            class_name(ctx, id)
                        )
                    })
                    .collect();
                page(ctx, "SubClass_ModifyCustom.htm").replace("%list%", &list)
            } else {
                let mut html = page(ctx, "SubClass_Modify.htm");
                for slot in 1..=3 {
                    let placeholder = format!("%sub{slot}%");
                    match held.iter().find(|&&(index, _, _)| index == slot) {
                        Some(&(_, id, _)) => html = html.replace(&placeholder, &class_name(ctx, id)),
                        None => {
                            html = html.replace(
                                &format!("<a action=\"bypass Script GuildMaster Subclass 6 {slot}\">{placeholder}</a><br>"),
                                "",
                            )
                        }
                    }
                }
                html
            }
        }
        4 => {
            if !flood_ok(ctx) {
                return None;
            }
            let mut allow =
                held.len() < max_subclass as usize && ctx.player_level() >= SUBCLASS_MIN_LEVEL;
            if allow && held.iter().any(|&(_, _, level)| level < SUBCLASS_MIN_LEVEL) {
                allow = false;
            }
            if allow && !ctx.world.cfg.character.alt_sub_class_without_quests {
                allow = quests_done(ctx);
            }
            if allow && available_subclasses(ctx).contains(&param_one) {
                let Ok(index) = subclass::add_subclass(ctx.world, player, param_one) else {
                    return None;
                };
                subclass::set_active_class(ctx.world, player, index);
                ctx.send_sm(sm_ids::THE_NEW_SUB_CLASS_HAS_BEEN_ADDED);
                page(ctx, "SubClass_AddOk.htm")
            } else {
                page(ctx, "SubClass_Fail.htm")
            }
        }
        5 => {
            if !flood_ok(ctx) {
                return None;
            }
            if player_field(ctx, |p| p.class_index) == Some(param_one) {
                page(ctx, "SubClass_Current.htm")
            } else {
                let target_class = if param_one == 0 {
                    player_field(ctx, |p| p.base_class_id)
                } else {
                    held.iter()
                        .find(|&&(index, _, _)| index == param_one)
                        .map(|&(_, id, _)| id)
                };
                if !target_class.is_some_and(|id| is_taught_here(ctx, id))
                    || !subclass::set_active_class(ctx.world, player, param_one)
                {
                    return None;
                }
                ctx.send_sm(sm_ids::THE_TRANSFER_OF_SUB_CLASS_HAS_BEEN_COMPLETED);
                ctx.broadcast_npc_self_cast(player, CLASS_CHANGE_SKILL, 1, 0);
                return None;
            }
        }
        6 => {
            if param_one < 1 || param_one > max_subclass {
                return None;
            }
            let subs = match available_subclasses(ctx) {
                subs if !subs.is_empty() => subs,
                _ => {
                    ctx.send_message("There are no sub classes available at this time.");
                    return None;
                }
            };
            let list: String = subs
                .iter()
                .map(|&c| {
                    format!(
                        "<a action=\"bypass Script GuildMaster Subclass 7 {param_one} {c}\" msg=\"1445;\">{}</a><br>",
                        class_name(ctx, c)
                    )
                })
                .collect();
            let file = match param_one {
                1..=3 => format!("SubClass_ModifyChoice{param_one}.htm"),
                _ => "SubClass_ModifyChoice.htm".to_string(),
            };
            page(ctx, &file).replace("%list%", &list)
        }
        7 => {
            if !flood_ok(ctx) || !available_subclasses(ctx).contains(&param_two) {
                return None;
            }
            if subclass::modify_subclass(ctx.world, player, param_one, param_two) {
                ctx.send_sm(sm_ids::THE_NEW_SUB_CLASS_HAS_BEEN_ADDED);
                ctx.broadcast_npc_self_cast(player, CLASS_CHANGE_SKILL, 1, 0);
                page(ctx, "SubClass_ModifyOk.htm").replace("%name%", &class_name(ctx, param_two))
            } else {
                subclass::set_active_class(ctx.world, player, 0);
                ctx.send_message(
                    "The sub class could not be added, you have been reverted to your base class.",
                );
                return None;
            }
        }
        _ => return None,
    };
    Some(html)
}

impl QuestScript for GuildMaster {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "GuildMaster"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/VillageMaster/GuildMaster"
    }
    fn start_npcs(&self) -> &[i32] {
        &self.npcs
    }
    fn talk_npcs(&self) -> &[i32] {
        &self.npcs
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &self.npcs
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(format!("{}.htm", ctx.npc_id))
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if event.starts_with("Subclass") {
            return subclass_command(ctx, event);
        }
        event.ends_with(".htm").then(|| event.to_string())
    }
}
