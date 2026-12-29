//! Subclasses — `Player.addSubClass` / `Player.setActiveClass`.
//!
//! A character keeps up to `MaxSubclass` (5 here) extra classes, each with its
//! own level, exp, sp and learned skills. Slot 0 is the base class. Everything
//! the character *is* right now belongs to the active slot; switching writes
//! the current progress back into its slot and loads the target's.
//!
//! Each slot keeps its own learned skills (`character_skills.class_index`), so
//! a hand-learned skill survives a switch away and back.
//!
//! Hennas and shortcuts are per class index end to end (banked in
//! `hennas_by_index`/`shortcuts_by_index` on the switch, loaded and stored
//! per index). The village-master console carries Java's full verb set,
//! including the cancel/replace flow (cases 3/6/7 — [`modify_subclass`]'s
//! slot wipe). Adding a subclass is gated on Fate's Whisper + Mimir's Elixir
//! completion (noble exempt) behind `AltSubClassWithoutQuests` — **True on
//! this dist**, so the gate is ported but inert. Not modeled, with reasons:
//! certification skills (no `subClassSkillTree` exists anywhere in this
//! dist's data — nothing to learn or wipe), and Java's subclass-change lock
//! (`_subclassLock`), which guards against two threads swapping at once —
//! the port's single-threaded game loop cannot interleave two swaps.

use std::collections::HashMap;

use crate::game_loop::helpers::{client_for_player, send_to_client};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::position::region_cell_of;
use crate::model::components::skills::SkillBook;
use crate::model::inventory::Inventory;
use crate::model::{Player, SubClass};
use crate::network::server_packets;
use crate::world::World;

/// Why an add was refused, so callers can report it (Java returns a bare
/// `false` and the village master prints its own message).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum AddError {
    /// `getTotalSubClasses() == Config.MAX_SUBCLASS`.
    SlotsFull,
    /// The class is already held, as base or as another subclass.
    AlreadyHave,
    /// Not a real class id.
    UnknownClass,
}

/// `Player.addSubClass` — take the lowest free slot.
///
/// Java takes an explicit `classIndex` from the village-master flow and
/// refuses index 0; picking the lowest free slot here is the same outcome for
/// every caller that exists, and keeps slot ids dense.
pub(crate) fn add_subclass(
    world: &mut World,
    player_oid: i32,
    class_id: i32,
) -> Result<i32, AddError> {
    if world.data.player_templates.get(class_id).is_none() {
        return Err(AddError::UnknownClass);
    }
    let max = world.cfg.character.max_subclass;

    let (base_class, held): (i32, Vec<i32>) = {
        let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
            return Err(AddError::UnknownClass);
        };
        (
            p.base_class_id,
            p.subclasses.iter().map(|s| s.class_id).collect(),
        )
    };
    if class_id == base_class || held.contains(&class_id) {
        return Err(AddError::AlreadyHave);
    }
    if held.len() as i32 >= max {
        return Err(AddError::SlotsFull);
    }

    // Lowest free index in 1..=max.
    let used: Vec<i32> = world
        .objects
        .get_component::<Player>(&player_oid)
        .map(|p| p.subclasses.iter().map(|s| s.class_index).collect())
        .unwrap_or_default();
    let Some(index) = (1..=max).find(|i| !used.contains(i)) else {
        return Err(AddError::SlotsFull);
    };

    let exp = world
        .data
        .experience
        .exp_for_level(world.cfg.character.base_subclass_level);
    let slot = SubClass {
        class_id,
        class_index: index,
        level: world.cfg.character.base_subclass_level,
        exp,
        sp: 0,
    };
    let start_skills = start_skills_beyond(world, class_id, &HashMap::new());
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.subclasses.push(slot);
        p.skills_by_index.insert(index, start_skills.into_iter().map(|(id, level)| (id, level, 0)).collect());
    }
    crate::game_loop::helpers::set_player_var(world, player_oid, &start_skills_given_var(index), "1");
    persist_slot(world, player_oid, slot);
    Ok(index)
}

/// The player variable that says the subclass in this slot has had its start
/// skills.
fn start_skills_given_var(class_index: i32) -> String {
    format!("SUBCLASS_START_SKILLS_GIVEN_{class_index}")
}

/// A subclass starts with every skill of its class up to its start level, free
/// and without books (aCis `Player.addSubClass`). Returns those that are new or
/// of a higher level than in `known`.
fn start_skills_beyond(world: &World, class_id: i32, known: &HashMap<i32, i32>) -> Vec<(i32, i32)> {
    let start_level = world.cfg.character.base_subclass_level;
    world.data.skill_trees.all_available_skills(class_id, start_level, known, true, true)
}

/// Gives the start skills to subclasses made before the server did so, once per
/// subclass. Runs at character select, before the `Player` is built, so that
/// the passive skills count from the start; the skills and the variable are
/// saved together.
pub(crate) fn give_missing_start_skills(world: &World, chr: &mut crate::db::CharData) {
    use crate::model::shortcut::ShortcutType;

    for subclass in chr.subclasses.clone() {
        let given_var = start_skills_given_var(subclass.class_index);
        if chr.variables.iter().any(|(var, _)| *var == given_var) {
            continue;
        }
        let (skills, shortcuts) = if subclass.class_id == chr.class_id {
            (&mut chr.skills, &mut chr.shortcuts)
        } else {
            (
                chr.skills_by_index.entry(subclass.class_index).or_default(),
                chr.shortcuts_by_index.entry(subclass.class_index).or_default(),
            )
        };
        let known: HashMap<i32, i32> = skills.iter().map(|&(id, level, _)| (id, level)).collect();
        for (skill_id, skill_level) in start_skills_beyond(world, subclass.class_id, &known) {
            match skills.iter_mut().find(|(id, _, _)| *id == skill_id) {
                Some(learned) => learned.1 = skill_level,
                None => skills.push((skill_id, skill_level, 0)),
            }
            for shortcut in shortcuts.iter_mut().filter(|s| s.kind == ShortcutType::Skill && s.id == skill_id) {
                shortcut.level = skill_level;
            }
        }
        chr.variables.push((given_var, "1".into()));
    }
}

/// `Player.setActiveClass` — swap to `class_index` (0 = base class).
///
/// Order matters and mirrors Java: bank the *current* slot's progress first
/// (Java calls `store()` before touching `_classIndex`, "to avoid skill
/// effects rollover"), then load the target, then rebuild the skill list.
pub(crate) fn set_active_class(world: &mut World, player_oid: i32, class_index: i32) -> bool {
    let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
        return false;
    };
    if p.class_index == class_index {
        return false;
    }
    // The target must exist: 0 is always the base class, anything else must be
    // a held slot.
    let target: Option<SubClass> = if class_index == 0 {
        None
    } else {
        match p.subclasses.iter().find(|s| s.class_index == class_index) {
            Some(s) => Some(*s),
            None => return false,
        }
    };
    let (base_class, cur_index, cur_class, cur_level, cur_exp, cur_sp) = (
        p.base_class_id,
        p.class_index,
        p.class_id,
        p.level,
        p.exp,
        p.sp,
    );

    // A cast in flight would land against the old class's stats.
    crate::game_loop::skills::cast::stop_casting(world, player_oid);

    let vitals_before = crate::game_loop::helpers::vitals_pair(world, player_oid)
        .map(|(vitals, pvitals)| (vitals.cur_hp, vitals.cur_mp, pvitals.cur_cp));
    drop_old_class_effects(world, player_oid);

    // 1. Bank the outgoing slot.
    if cur_index == 0 {
        // Stashed in `base_level`, `base_exp` and `base_sp` below.
    } else {
        let banked = SubClass {
            class_id: cur_class,
            class_index: cur_index,
            level: cur_level,
            exp: cur_exp,
            sp: cur_sp,
        };
        if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid)
            && let Some(slot) = p.subclasses.iter_mut().find(|s| s.class_index == cur_index)
        {
            *slot = banked;
        }
        persist_slot(world, player_oid, banked);
    }

    // 2. Load the incoming slot.
    let (new_class, new_level, new_exp, new_sp) = match target {
        Some(s) => (s.class_id, s.level, s.exp, s.sp),
        None => {
            // Back to base: its progress is whatever the base row holds, which
            // is tracked separately from the subclass slots.
            let base = world
                .objects
                .get_component::<Player>(&player_oid)
                .map(|p| (p.base_level, p.base_exp, p.base_sp))
                .unwrap_or((1, 0, 0));
            (base_class, base.0, base.1, base.2)
        }
    };
    if cur_index == 0 {
        // Leaving the base class — stash its progress so returning restores it.
        if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
            p.base_level = cur_level;
            p.base_exp = cur_exp;
            p.base_sp = cur_sp;
        }
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.class_index = class_index;
        p.class_id = new_class;
        p.level = new_level;
        p.exp = new_exp;
        p.sp = new_sp;
    }
    // `setLearningClass(getPlayerClass())`.
    crate::game_loop::skills::trainer::reset_learning_class(world, player_oid);

    // 3. Swap the skill books. Java `removeSkill`s everything, then
    //    `restoreSkills()` (the DB rows for the new index) + `rewardSkills()`
    //    (the class's auto-granted tree on top). The port mirrors that: bank
    //    the outgoing book, restore the incoming one if the slot has been
    //    played before, and let `set_level` below add the auto-granted tree.
    let outgoing_enchants = world
        .objects
        .get_component::<crate::model::components::skills::SkillEnchants>(&player_oid)
        .map(|e| e.0.clone())
        .unwrap_or_default();
    let outgoing: Vec<(i32, i32, i32)> = world
        .objects
        .get_component::<SkillBook>(&player_oid)
        .map(|b| {
            b.0.iter()
                .filter(|(id, _)| {
                    !world.data.skill_trees.is_hero_or_noble_skill(**id)
                        && !world.data.is_skill_from_gear(**id)
                })
                .map(|(id, lvl)| (*id, *lvl, outgoing_enchants.get(id).copied().unwrap_or(0)))
                .collect()
        })
        .unwrap_or_default();
    let incoming = {
        let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) else {
            return false;
        };
        p.skills_by_index.insert(cur_index, outgoing);
        p.skills_by_index.get(&class_index).cloned()
    };
    let incoming = incoming.unwrap_or_default();
    let status_skills = hero_and_noble_skills(world, player_oid);
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&player_oid) {
        book.0.clear();
        book.0.extend(status_skills);
        // A slot played before restores exactly what it knew — including
        // *manually learned* skills, which re-deriving the tree would lose.
        for &(id, lvl, _) in &incoming {
            book.0.insert(id, lvl);
        }
    }
    // Enchant sub-levels ride the same banked rows.
    if let Some(ench) = world
        .objects
        .get_component_mut::<crate::model::components::skills::SkillEnchants>(&player_oid)
    {
        ench.0.clear();
        for &(id, _, sub) in &incoming {
            if sub > 0 {
                ench.0.insert(id, sub);
            }
        }
    }

    // 3b. Hennas and shortcuts are per class index too (Java clears `_henna`
    //     and calls `restoreHenna()` + `restoreShortcuts()` inside the same
    //     switch). Bank the outgoing set, take the incoming one.
    let outgoing_henna: Vec<(i32, i32)> = world
        .objects
        .get_component::<crate::model::components::skills::HennaSlots>(&player_oid)
        .map(|h| {
            h.0.iter()
                .enumerate()
                .filter_map(|(i, d)| d.map(|dye| (i as i32 + 1, dye)))
                .collect()
        })
        .unwrap_or_default();
    let outgoing_shortcuts: Vec<crate::model::shortcut::Shortcut> = world
        .objects
        .get_component::<crate::model::components::player::Shortcuts>(&player_oid)
        .map(|s| s.0.values().cloned().collect())
        .unwrap_or_default();
    let (incoming_henna, incoming_shortcuts) = {
        let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) else {
            return false;
        };
        p.hennas_by_index.insert(cur_index, outgoing_henna);
        p.shortcuts_by_index.insert(cur_index, outgoing_shortcuts);
        (
            p.hennas_by_index
                .get(&class_index)
                .cloned()
                .unwrap_or_default(),
            p.shortcuts_by_index
                .get(&class_index)
                .cloned()
                .unwrap_or_default(),
        )
    };
    let mut slots = [None; 3];
    for (slot, dye) in incoming_henna {
        if (1..=3).contains(&slot) {
            slots[(slot - 1) as usize] = Some(dye);
        }
    }
    if let Some(h) = world
        .objects
        .get_component_mut::<crate::model::components::skills::HennaSlots>(&player_oid)
    {
        h.0 = slots;
    }
    if let Some(sc) = world
        .objects
        .get_component_mut::<crate::model::components::player::Shortcuts>(&player_oid)
    {
        sc.0.clear();
        for s in incoming_shortcuts {
            sc.0.insert(s.slot + s.page * 12, s);
        }
    }
    // Henna dyes fold into `BaseStats`, so the swap has to re-fold them.
    // `apply_henna_change` also pushes `HennaInfo`, which is exactly what
    // Java's `setActiveClass` does (`restoreHenna(); sendPacket(HennaInfo)`).
    if let Some(cid) = crate::game_loop::helpers::client_for_player(world, player_oid) {
        super::henna::apply_henna_change(world, cid, player_oid);
    }

    // 3c. Cooldowns stay with the class that started them, so leaving a class and
    //     coming back does not reset them.
    switch_cooldowns(world, player_oid, cur_index, class_index);

    // 4. Rebuild stats and top up the auto-granted tree for the new class.
    //    `set_level` is the same path `//setclass` uses: recompute HP/MP/stats,
    //    grant the class's reachable skills, and push the status/UserInfo/
    //    SkillList refresh.
    crate::game_loop::death::set_level(world, player_oid, new_level);
    // `set_level` normalises exp to the level floor; restore the slot's own.
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.exp = new_exp;
        p.sp = new_sp;
        // `setExpBeforeDeath(0)`: a resurrection must not give the new class
        // the exp the old one lost.
        p.lost_exp_on_death = 0;
    }
    rebuild_new_class_bonuses(world, player_oid, vitals_before);
    crate::game_loop::quests::abandon_quest(world, player_oid, "Q00422_RepentYourSins");
    send_class_switch_packets(world, player_oid);
    crate::game_loop::quests::notify_profession_change(world, player_oid);
    true
}

/// Takes off everything the class being left contributed: augment bonuses, the
/// servitor, Force charges, buffs, toggles, cubics and passive skills.
fn drop_old_class_effects(world: &mut World, player_oid: i32) {
    use crate::game_loop::skills::effects;
    use crate::model::skill::target::OperateType;

    let equipped = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .map(|inv| inv.equipped_object_ids())
        .unwrap_or_default();
    for item_oid in equipped {
        crate::game_loop::stats::options::remove_item_options(world, player_oid, item_oid);
    }
    if let Some(servitor_oid) = crate::game_loop::servitor::servitor_of(world, player_oid) {
        crate::game_loop::servitor::unsummon_summon(world, player_oid, servitor_oid);
    }
    effects::clear_charges(world, player_oid);
    effects::expire_buffs_where(world, player_oid, |world, buff| {
        !buff.passive
            && world
                .data
                .skill_data
                .get(buff.skill_id, buff.skill_level)
                .is_none_or(|s| !s.stay_after_death || s.operate_type == OperateType::Toggle)
    });
    crate::game_loop::skills::cubic::remove_all_cubics(world, player_oid);

    // Passives must go while the old skill book is still in place. Once the book
    // is swapped, nothing links their bonuses to a skill the player knows, and
    // they would stay on for good.
    let known: Vec<i32> = world
        .objects
        .get_component::<SkillBook>(&player_oid)
        .map(|book| book.0.keys().copied().collect())
        .unwrap_or_default();
    let class_passives = effects::buffs_snapshot(world, player_oid, |buff| {
        (buff.passive && known.contains(&buff.skill_id)).then_some(buff.skill_id)
    });
    crate::game_loop::stats::context::with_stat_ctx(world, player_oid, |ctx| {
        for &skill_id in &class_passives {
            ctx.remove(skill_id);
        }
    });
}

/// The skills that come from the character's status rather than its class. Noble
/// skills work on every class, hero skills only on the base class.
fn hero_and_noble_skills(world: &World, player_oid: i32) -> Vec<(i32, i32)> {
    let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
        return Vec::new();
    };
    let mut skills = Vec::new();
    if p.is_noble {
        skills.extend_from_slice(world.data.skill_trees.noble_skills());
    }
    if p.is_hero && p.class_index == 0 {
        skills.extend_from_slice(world.data.skill_trees.hero_skills());
    }
    skills
}

/// Banks the cooldowns of the class being left and brings back those of the new
/// one. Hero and noble skills belong to the character, so their cooldowns carry
/// over to the new class (CT_0 `isCharacterWideSkill`).
fn switch_cooldowns(world: &mut World, player_oid: i32, old_index: i32, new_index: i32) {
    use crate::model::components::skills::Reuses;

    let trees = &world.data.skill_trees;
    let character_wide_keys: Vec<i32> = trees
        .hero_skills()
        .iter()
        .chain(trees.noble_skills())
        .map(|&(id, level)| {
            world
                .data
                .skill_data
                .get(id, level)
                .map_or(id, |s| s.reuse_key())
        })
        .collect();
    let Some(outgoing) = world
        .objects
        .get_component_mut::<Reuses>(&player_oid)
        .map(|reuses| std::mem::take(&mut reuses.0))
    else {
        return;
    };
    let (carried, banked): (HashMap<_, _>, HashMap<_, _>) = outgoing
        .into_iter()
        .partition(|(key, _)| character_wide_keys.contains(key));
    let mut incoming = world
        .objects
        .get_component_mut::<Player>(&player_oid)
        .and_then(|p| {
            p.reuses_by_index.insert(old_index, banked);
            p.reuses_by_index.remove(&new_index)
        })
        .unwrap_or_default();
    incoming.extend(carried);
    if let Some(reuses) = world.objects.get_component_mut::<Reuses>(&player_oid) {
        reuses.0 = incoming;
    }
}

/// Applies the new class's passives, gear bonuses and penalties, then gives the
/// player back the HP, MP and CP they had, limited to the new maximums.
fn rebuild_new_class_bonuses(
    world: &mut World,
    player_oid: i32,
    vitals_before: Option<(f64, f64, f64)>,
) {
    use crate::model::components::stats::{PlayerVitals, Vitals};

    crate::game_loop::items::armor_sets::recompute_armor_set_skills(world, player_oid);
    crate::game_loop::items::item_skills::recompute_item_skills(world, player_oid);
    crate::game_loop::stats::options::apply_equipped_item_options(world, player_oid);
    crate::game_loop::skills::expertise::refresh_expertise_penalty(world, player_oid);
    crate::game_loop::stats::weight::refresh_weight_penalty(world, player_oid);
    crate::game_loop::stats::passive_skills::recompute_conditioned_passives(world, player_oid);

    // The steps above lower the current values each time a maximum is lower than
    // it will finally be, so the saved values go back in before the last one.
    if let Some((hp, mp, cp)) = vitals_before {
        if let Some(vitals) = world.objects.get_component_mut::<Vitals>(&player_oid) {
            vitals.cur_hp = hp;
            vitals.cur_mp = mp;
        }
        if let Some(pvitals) = world.objects.get_component_mut::<PlayerVitals>(&player_oid) {
            pvitals.cur_cp = cp;
        }
    }
    crate::game_loop::skills::effects::recompute_max_vitals(world, player_oid);
    crate::game_loop::stats::passive_skills::refresh_on_hp_change(world, player_oid);
}

fn send_class_switch_packets(world: &mut World, player_oid: i32) {
    use crate::model::components::player::Shortcuts;
    use crate::model::components::skills::Reuses;

    super::player_info::broadcast_user_info(world, player_oid);
    broadcast::broadcast_including_self(
        world,
        player_oid,
        &server_packets::social_action(player_oid, server_packets::SOCIAL_ACTION_LEVEL_UP),
    );
    crate::game_loop::party::notify_party_all(world, player_oid);
    let Some(client_id) = client_for_player(world, player_oid) else {
        return;
    };
    crate::game_loop::helpers::send_etc_status_update(world, client_id, player_oid);
    crate::game_loop::admin::refresh_skill_list(world, player_oid);
    if let Some(shortcuts) = world.objects.get_component::<Shortcuts>(&player_oid) {
        send_to_client(world, client_id, server_packets::shortcut_init(shortcuts));
    }
    if let Some(reuses) = world.objects.get_component::<Reuses>(&player_oid) {
        send_to_client(
            world,
            client_id,
            server_packets::skill_cool_time(reuses, world.tick),
        );
    }
    if let Some(view) = crate::model::PlayerView::of_world(world, player_oid) {
        let packet = crate::network::enter_world::ex_storage_max_count(
            view.p.race,
            view.p.is_gm(&world.data),
            &world.cfg.character,
            view.mods,
        );
        send_to_client(world, client_id, packet);
    }
}

fn persist_slot(world: &World, player_oid: i32, slot: SubClass) {
    let _ = world.db.send(crate::db::DbCommand::StoreSubClass {
        char_id: player_oid,
        class_id: slot.class_id,
        class_index: slot.class_index,
        level: slot.level,
        exp: slot.exp,
        sp: slot.sp,
    });
}

// ---------------------------------------------------------------------------
// The village-master flow (`VillageMaster.onBypassFeedback`'s `Subclass` verb).

/// Java's hard-coded minimum for taking a subclass.
pub(crate) const SUBCLASS_MIN_LEVEL: i32 = 75;

/// `Player.modifySubClass` + `GuildMaster` case 7: wipe the slot — its
/// subclass row, banked skills, hennas and shortcuts, in memory and in the DB
/// — then add the new class into the freed index and switch to it. Returns
/// `false` (after reverting to the base class, as Java does) when the
/// replacement could not be added; **the old subclass is gone either way**,
/// which is Java's own documented behaviour ("the information about this
/// subclass will be removed from the subclass list even if false!").
pub(crate) fn modify_subclass(
    world: &mut World,
    player_oid: i32,
    class_index: i32,
    new_class_id: i32,
) -> bool {
    if !world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.subclasses.iter().any(|s| s.class_index == class_index))
    {
        return false;
    }
    // Modifying the slot you stand on: step back to base first (Java relies
    // on the post-wipe `setActiveClass` for this; the port keeps the active
    // state coherent throughout instead).
    if world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.class_index == class_index)
        && !set_active_class(world, player_oid, 0)
    {
        return false;
    }
    // Java case 7 stops every effect of the old class before the switch.
    crate::game_loop::olympiad::strip_buffs(world, player_oid);

    // The wipe: memory first, then the DB rows.
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.subclasses.retain(|s| s.class_index != class_index);
        p.skills_by_index.remove(&class_index);
        p.reuses_by_index.remove(&class_index);
        p.hennas_by_index.remove(&class_index);
        p.shortcuts_by_index.remove(&class_index);
    }
    let _ = world.db.send(crate::db::DbCommand::WipeSubclassSlot {
        char_id: player_oid,
        class_index,
    });

    // The replacement lands in the freed index (`add_subclass` picks the
    // lowest free slot). Failure reverts to base, per Java.
    match add_subclass(world, player_oid, new_class_id) {
        Ok(index) => set_active_class(world, player_oid, index),
        Err(_) => {
            set_active_class(world, player_oid, 0);
            false
        }
    }
}

// ---------------------------------------------------------------------------
// Occupation change (`Player.setClassId`).

/// Java's class-change visual (`broadcastPacket(new MagicSkillUse(this, 5103,
/// 1, 0, 0))`) — the flash everyone nearby sees when a character advances.
const CLASS_CHANGE_EFFECT_SKILL: i32 = 5103;

/// `Player.setClassId` — advance (or set) the character's occupation.
///
/// **Which class id moves depends on the active slot**, and getting this wrong
/// corrupts the character: on a subclass, Java updates *that slot's* class id
/// (`getSubClasses().get(_classIndex).setClassId(id)`) and leaves the base
/// class alone. Only on the base slot does `_baseClass` follow.
///
/// Returns `false` for an unknown class id.
pub(crate) fn set_class_id(world: &mut World, player_oid: i32, class_id: i32) -> bool {
    if world.data.player_templates.get(class_id).is_none() {
        return false;
    }
    let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
        return false;
    };
    let (index, level) = (p.class_index, p.level);

    // Java `Player.setClassId` opens with the academy block — **before** the
    // class changes, so the graduate is still an academy member when the clan
    // is paid. `THIRD_CLASS_GROUP` is CategoryData's name for the *2nd*-transfer
    // classes (the base class is the first group).
    if world
        .data
        .categories
        .contains("THIRD_CLASS_GROUP", class_id)
    {
        crate::game_loop::clans::academy::graduate(world, player_oid);
    }

    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.class_id = class_id;
        if index == 0 {
            // Base slot: the character's identity really does change.
            p.base_class_id = class_id;
        } else if let Some(slot) = p.subclasses.iter_mut().find(|s| s.class_index == index) {
            // Subclass slot: only that slot advances — the base class is
            // untouched. Overwriting it here would silently rewrite what the
            // character *is*.
            slot.class_id = class_id;
        }
    }
    // Persist the slot's new class so the change survives a restart.
    if index != 0
        && let Some(slot) = world
            .objects
            .get_component::<Player>(&player_oid)
            .and_then(|p| {
                p.subclasses
                    .iter()
                    .find(|s| s.class_index == index)
                    .copied()
            })
    {
        persist_slot(world, player_oid, slot);
    }

    // Java `setClassId`'s "Remove class permitted hennas" — a dye the new class
    // may not wear comes off, before the recompute below folds the remaining
    // dyes' bonuses back into `BaseStats`.
    super::henna::drop_hennas_the_class_cannot_wear(world, player_oid);

    // `rewardSkills()` + the stat recompute + status/UserInfo/SkillList refresh.
    // `set_level` also runs `check_player_skills`, which is Java's *only* skill
    // pruning here: `checkPlayerSkills` downgrades a skill whose level now
    // outranks the character, and does nothing at all to a skill the new class
    // cannot learn. (An admin marker used to claim Java removed those — it
    // does not; `rewardSkills` only ever adds.)
    crate::game_loop::death::set_level(world, player_oid, level);
    super::player_info::broadcast_user_info(world, player_oid);

    // The class-change flash, to everyone nearby including the player.
    if let Some(pos) = maybe_position(world, player_oid)
        && let Some(region) = region_cell_of(world, player_oid)
    {
        broadcast::broadcast_near_region(
            world,
            region,
            &crate::network::server_packets::magic_skill_use_raw(
                (player_oid, pos.x, pos.y, pos.z),
                (player_oid, pos.x, pos.y, pos.z),
                CLASS_CHANGE_EFFECT_SKILL,
                1,
                0,
            ),
        );
    }
    if crate::game_loop::helpers::class_level(world, class_id) == 3 {
        crate::game_loop::helpers::send_sm_bare_to_player(
            world,
            player_oid,
            server_packets::sm_ids::CONGRATULATIONS_YOU_VE_COMPLETED_THE_THIRD_CLASS_TRANSFER_QUEST,
        );
    }
    crate::game_loop::quests::notify_profession_change(world, player_oid);
    true
}
