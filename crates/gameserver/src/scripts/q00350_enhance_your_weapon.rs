//! Quest 350: Enhance Your Weapon.
//!
//! Soul crystals. Any of three NPCs gives a red, green or blue crystal of stage 0. Killing
//! the monsters of `LevelUpCrystalData.xml` raises its stage.
//!
//! Most of these monsters must first be hit with the Soul Crystal skill (2096) below half
//! HP. The absorb type in the data says whose crystal can grow: the killer's, that of one
//! random party member, that of each member with a 33 % chance, or that of the whole party.

use std::collections::HashMap;

use crate::data::soul_crystal_data::AbsorbType;
use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::network::server_packets::sm_ids;

const STARTING_NPCS: [i32; 3] = [30115, 30856, 30194];
const RED_SOUL_CRYSTAL0_ID: i32 = 4629;
const GREEN_SOUL_CRYSTAL0_ID: i32 = 4640;
const BLUE_SOUL_CRYSTAL0_ID: i32 = 4651;
const SOUL_CRYSTAL_SKILL: i32 = 2096;
const MIN_LEVEL: i32 = 40;

/// Whether the player has any soul crystal (item ids 4629 to 4664, stages 0 to 11 in three
/// colours).
fn check(ctx: &QuestCtx) -> bool {
    (4629..4665).any(|item| ctx.quest_items_count(item) > 0)
}

/// The one soul crystal the member carries, if their quest is started. `None` if they have
/// none or several.
fn crystal_of(ctx: &mut QuestCtx, member: i32) -> Option<i32> {
    let prev = ctx.retarget(member);
    let crystal = (ctx.has_qs() && ctx.is_started())
        .then(|| ctx.single_soul_crystal())
        .flatten();
    ctx.retarget(prev);
    crystal
}

fn has_quest_started(ctx: &mut QuestCtx, member: i32) -> bool {
    let prev = ctx.retarget(member);
    let is_started = ctx.has_qs() && ctx.is_started();
    ctx.retarget(prev);
    is_started
}

/// Lets the member's crystal absorb the soul of this monster, if it can.
fn level_crystal(ctx: &mut QuestCtx, member: i32, item: Option<i32>) {
    let Some(item) = item else {
        return;
    };
    let npc_id = ctx.npc_id;
    let (crystal, info) = {
        let data = ctx.soul_crystal_data();
        let Some(crystal) = data.crystal(item).copied() else {
            return;
        };
        (crystal, data.leveling_info(npc_id, crystal.level).copied())
    };
    let prev = ctx.retarget(member);
    match info {
        None => ctx.send_sm(sm_ids::THE_SOUL_CRYSTAL_IS_REFUSING_TO_ABSORB_A_SOUL),
        Some(info) => {
            if ctx.roll(100) <= info.chance {
                // This quest never sends the message that the crystal broke.
                ctx.take_items(item, 1);
                ctx.send_sm(sm_ids::THE_SOUL_CRYSTAL_SUCCEEDED_IN_ABSORBING_A_SOUL);
                ctx.give_items(crystal.leveled_item_id, 1);
            } else {
                ctx.send_sm(sm_ids::THE_SOUL_CRYSTAL_WAS_NOT_ABLE_TO_ABSORB_A_SOUL);
            }
        }
    }
    ctx.retarget(prev);
}

/// Lets the crystals of the killer or the party absorb the monster's soul.
fn level_soul_crystals(ctx: &mut QuestCtx) {
    let npc_id = ctx.npc_id;
    let killer = ctx.player;
    let party = ctx.party_members();
    let party_leveling = ctx
        .soul_crystal_data()
        .npc_levels(npc_id)
        .is_some_and(|levels| {
            levels
                .values()
                .any(|info| info.absorb_type != AbsorbType::LastHit)
        });
    let candidates: Vec<i32> = match (&party, party_leveling) {
        (Some(members), true) => members
            .iter()
            .copied()
            .filter(|&m| ctx.within_party_range_of_player(m))
            .collect(),
        _ => vec![killer],
    };
    let mut crystals: HashMap<i32, i32> = HashMap::new();
    let mut max_level = 0;
    for member in candidates {
        let Some(item) = crystal_of(ctx, member) else {
            continue;
        };
        crystals.insert(member, item);
        let data = ctx.soul_crystal_data();
        if let Some(crystal) = data.crystal(item)
            && crystal.level > max_level
            && data.leveling_info(npc_id, crystal.level).is_some()
        {
            max_level = crystal.level;
        }
    }
    if crystals.is_empty() {
        return;
    }
    let Some(level_info) = ctx
        .soul_crystal_data()
        .leveling_info(npc_id, max_level)
        .copied()
    else {
        return;
    };
    if level_info.skill_needed && (!ctx.npc_is_absorbed() || !ctx.killer_absorbed_below_half()) {
        ctx.reset_absorbers();
        return;
    }
    if let Some(chance) = level_info.kill_chance_per_mille
        && ctx.roll(1000) >= chance
    {
        return;
    }
    match level_info.absorb_type {
        AbsorbType::PartyOneRandom => match &party {
            Some(members) => {
                let with_quest: Vec<i32> = members
                    .iter()
                    .copied()
                    .filter(|&m| has_quest_started(ctx, m))
                    .collect();
                if !with_quest.is_empty() {
                    let lucky = with_quest[ctx.roll(with_quest.len() as i32) as usize];
                    level_crystal(ctx, lucky, crystals.get(&lucky).copied());
                }
            }
            None => level_crystal(ctx, killer, crystals.get(&killer).copied()),
        },
        AbsorbType::PartyRandom => match &party {
            Some(members) => {
                let mut members = members.clone();
                while !members.is_empty() && ctx.roll(100) < 33 {
                    let lucky = members.remove(ctx.roll(members.len() as i32) as usize);
                    level_crystal(ctx, lucky, crystals.get(&lucky).copied());
                }
            }
            None => {
                if ctx.roll(100) < 33 {
                    level_crystal(ctx, killer, crystals.get(&killer).copied());
                }
            }
        },
        AbsorbType::FullParty => {
            for member in party.unwrap_or_else(|| vec![killer]) {
                level_crystal(ctx, member, crystals.get(&member).copied());
            }
        }
        AbsorbType::LastHit => level_crystal(ctx, killer, crystals.get(&killer).copied()),
    }
    ctx.reset_absorbers();
}

pub struct Q00350EnhanceYourWeapon {
    /// The monsters of `LevelUpCrystalData.xml`, read at boot.
    leveling_npc_ids: Vec<i32>,
}

impl Q00350EnhanceYourWeapon {
    pub fn new(leveling_npc_ids: Vec<i32>) -> Self {
        Self { leveling_npc_ids }
    }
}

impl QuestScript for Q00350EnhanceYourWeapon {
    fn id(&self) -> i32 {
        350
    }

    fn name(&self) -> &'static str {
        "Q00350_EnhanceYourWeapon"
    }

    fn description(&self) -> &'static str {
        "Enhance Your Weapon"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00350_EnhanceYourWeapon"
    }

    fn start_npcs(&self) -> &[i32] {
        &STARTING_NPCS
    }

    fn talk_npcs(&self) -> &[i32] {
        &STARTING_NPCS
    }

    fn kill_npcs(&self) -> &[i32] {
        &self.leveling_npc_ids
    }

    fn skill_see_npcs(&self) -> &[i32] {
        &self.leveling_npc_ids
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let has_qs = ctx.has_qs();
        let started = has_qs && ctx.is_started();
        let crystal = if event.ends_with("-09.htm") {
            Some(RED_SOUL_CRYSTAL0_ID)
        } else if event.ends_with("-10.htm") {
            Some(GREEN_SOUL_CRYSTAL0_ID)
        } else if event.ends_with("-11.htm") {
            Some(BLUE_SOUL_CRYSTAL0_ID)
        } else {
            None
        };
        if event.ends_with("-04.htm") {
            if has_qs && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                ctx.start_quest();
            }
        } else if let Some(crystal) = crystal {
            if started && !check(ctx) {
                ctx.give_items(crystal, 1);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
            }
        } else if event.eq_ignore_ascii_case("exit.htm") && started {
            ctx.exit_quest(true, true);
            let name = ctx.npc_name();
            return Some(ctx.get_htm("exit.htm").replace("%npcname%", &name));
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let npc_id = ctx.npc_id;
        let htmltext = if ctx.is_created() {
            if ctx.player_level() < MIN_LEVEL {
                format!("{npc_id}-lvl.htm")
            } else {
                format!("{npc_id}-01.htm")
            }
        } else if check(ctx) {
            format!("{npc_id}-03.htm")
        } else if !ctx.has_at_least_one_quest_item(&[
            RED_SOUL_CRYSTAL0_ID,
            GREEN_SOUL_CRYSTAL0_ID,
            BLUE_SOUL_CRYSTAL0_ID,
        ]) {
            format!("{npc_id}-21.htm")
        } else {
            ctx.no_quest_html()
        };
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if ctx.soul_crystal_data().npc_levels(ctx.npc_id).is_some() {
            level_soul_crystals(ctx);
        }
    }

    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        if skill_id != SOUL_CRYSTAL_SKILL
            || ctx.soul_crystal_data().npc_levels(ctx.npc_id).is_none()
        {
            return;
        }
        ctx.add_absorber();
    }
}
