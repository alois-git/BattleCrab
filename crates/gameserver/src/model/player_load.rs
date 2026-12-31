//! Builds a player from the database rows and puts it into the world.

use super::SavedPoints;
use super::components::stats::BaseStats;
use crate::data::GameData;
use crate::data::player_template::PlayerTemplate;
use crate::db::CharData;

use crate::game_loop;

use super::components::combat::{AttackState, TargetRef};
use super::components::player::{Macros, Shortcuts};
use super::components::skills::{Buffs, Reuses, SkillBook};
use super::components::space::{ClientPos, Collision, Position, RegionCell};
use super::components::stats::{CombatStats, PlayerVitals, Speeds, StatModifiers, Vitals};
use super::equip_conditions::conditioned_passive_buffs;
use super::inventory::{self, Inventory};
use super::max_vitals::{calc_max_cp, calc_max_hp, calc_max_mp, hp_percent_of};
use super::{DEFAULT_NAME_COLOR, DEFAULT_TITLE_COLOR, Player, PlayerData, SkillReuse};
use super::{components, shortcut};

/// Checks whether the character may have its saved skills (`SkillCheckEnable`).
///
/// Returns the skills to keep and those that are not allowed. The second list is filled
/// even if `SkillCheckRemove` is off, so the login can report them. A GM who may skip skill
/// conditions is only checked if `SkillCheckGM` is on.
fn check_restored_skills(
    data: &GameData,
    c: &CharData,
    cond_overrides: u64,
    skills: SkillBook,
) -> (SkillBook, Vec<(i32, i32)>) {
    if !data.skill_check.enable {
        return (skills, Vec::new());
    }
    // `canOverrideCond(PlayerCondOverride.SKILL_CONDITIONS)`.
    let overrides_skill_conditions =
        cond_overrides & (1u64 << crate::game_loop::admin::SKILL_CONDITIONS_ORDINAL) != 0;
    if overrides_skill_conditions && !data.skill_check.gm {
        return (skills, Vec::new());
    }
    let is_gm = data.admin.is_gm(
        data.admin
            .effective_access_level(c.access_level, data.default_access_level),
    );
    let race = crate::enums::Race::from_ordinal(c.race);
    let mut illegal: Vec<(i32, i32)> = Vec::new();
    let mut kept = SkillBook::default();
    for (&id, &level) in &skills.0 {
        // Some skills are learned outside the class trees. The game data marks them as
        // excluded from this check.
        let excluded = data
            .skill_data
            .get(id, level)
            .is_some_and(|s| s.excluded_from_check);
        let max_level = data.skill_data.max_level(id);
        if excluded
            || data
                .skill_trees
                .is_skill_allowed(c.class_id, race, is_gm, id, level, max_level)
        {
            kept.0.insert(id, level);
            continue;
        }
        illegal.push((id, level));
    }
    illegal.sort_unstable();
    // Without `SkillCheckRemove`, the skills are only reported and not removed.
    if data.skill_check.remove {
        (kept, illegal)
    } else {
        (skills, illegal)
    }
}

impl PlayerData {
    /// Restores the running cooldowns. They also go on while the character is offline, so
    /// expired ones are left out.
    pub fn restore_reuses(&mut self, c: &CharData, now_tick: u64, now_wallclock_ms: i64) {
        for r in &c.skill_reuses {
            let remaining_ms = r.systime_ms - now_wallclock_ms;
            if remaining_ms <= 0 {
                continue;
            }
            self.reuses.0.insert(
                r.reuse_key,
                SkillReuse {
                    skill_level: r.skill_level,
                    until_tick: now_tick + crate::scheduler::ms_to_ticks(remaining_ms),
                    total_ms: r.reuse_delay,
                },
            );
        }
    }

    /// Keeps the saved buffs until the character is in the world. Their remaining time does
    /// not go down while the character is offline.
    pub fn restore_buffs(&mut self, c: &CharData) {
        self.pending_buffs = c.skill_buffs.clone();
    }

    fn compute_stats_with_passive_skills(&mut self, data: &GameData) {
        self.player.recalculate_stats(
            data,
            &self.base_stats,
            &self.stat_modifiers,
            &self.inventory,
            &mut self.speeds,
            &mut self.combat,
        );
        // Final Frenzy (290) and Final Fortress (291) depend on the HP. The saved HP is
        // used, so a character below 30 % has the bonus right after login.
        let passive_buffs = conditioned_passive_buffs(
            data,
            &self.skills,
            &self.skill_enchants,
            &self.inventory,
            hp_percent_of(self.vitals.cur_hp, self.vitals.max_hp),
        );
        for buff in passive_buffs {
            self.player.apply_buff(
                data,
                &self.base_stats,
                &mut self.stat_modifiers,
                &self.inventory,
                &mut self.buffs,
                &mut self.speeds,
                &mut self.combat,
                buff,
            );
        }
    }

    fn set_max_vitals(&mut self, max: &MaxVitals) {
        let (vitals, player_vitals) = (&mut self.vitals, &mut self.player_vitals);
        vitals.max_hp = max.hp as i32;
        vitals.max_mp = max.mp as i32;
        player_vitals.max_cp = max.cp as i32;
        vitals.cur_hp = vitals.cur_hp.min(vitals.max_hp as f64);
        vitals.cur_mp = vitals.cur_mp.min(vitals.max_mp as f64);
        player_vitals.cur_cp = player_vitals.cur_cp.min(player_vitals.max_cp as f64);
    }

    /// Puts the player into the world, and also into `World.player_regions`. Without that
    /// entry the player would get no broadcast.
    pub fn spawn_into(self, world: &mut crate::world::World) {
        let object_id = self.player.object_id;
        let region = self.region.0;
        world.objects.spawn(
            self.player.object_id,
            (
                self.player,
                (
                    self.position,
                    self.region,
                    self.vitals,
                    self.player_vitals,
                    self.base_stats,
                    self.speeds,
                    self.collision,
                    self.combat,
                ),
                (
                    self.inventory,
                    self.skills,
                    self.shortcuts,
                    self.macros,
                    self.friends,
                    self.quests,
                    AttackState::default(),
                    TargetRef::default(),
                    ClientPos::default(),
                    self.buffs,
                    self.stat_modifiers,
                    self.reuses,
                    components::space::ZoneFlags::default(),
                    components::stats::ExpertisePenalty::default(),
                    components::combat::PvpState::default(),
                ),
                (
                    self.warehouse,
                    self.freight,
                    components::skills::ClanSkills::default(),
                    components::skills::OptionSkills::default(),
                    components::skills::OptionTriggers::default(),
                    components::skills::OptionBaseStats::default(),
                    self.skill_enchants,
                    self.henna,
                    self.recipe_book,
                    self.variables,
                    self.pets,
                    self.pet_inventory,
                    self.summons,
                ),
            ),
        );
        world.index_player(object_id, region);
    }
}

impl Player {
    /// Builds a player from the saved character. The maximum HP, MP and CP are computed
    /// again, and the saved values are limited to them.
    pub fn from_char(data: &GameData, c: &CharData) -> PlayerData {
        // `DefaultAccessLevel` can raise a normal character. Everything below must use the
        // raised level.
        let access_level = data
            .admin
            .effective_access_level(c.access_level, data.default_access_level);
        let t = data
            .player_templates
            .get_or_base(c.class_id, c.base_class_id)
            .cloned()
            .unwrap_or_default();

        // The equipment must come first, because the stats below need it.
        let StoredItems {
            inventory,
            warehouse,
            freight,
            pet_inventory,
        } = StoredItems::from_rows(&c.items);
        // Dyes change the base stats themselves, so everything computed from them is right.
        let henna = henna_slots(c);
        let hs = data.hennas.stat_sums(&henna.0);
        // A complete armor set also raises the base stats.
        let sets = game_loop::items::armor_sets::set_stat_sums_for(&data.armor_sets, &inventory);
        // No buffs are active yet. The maximum values are computed again when they are.
        let no_mods = StatModifiers::default();
        let base_stats = crate::model::stat_finalize::compose_base_stats_from(&t, &hs, &sets);
        let max_vitals = MaxVitals::new(data, &t, &base_stats, c.level, &inventory, &no_mods);
        let (vitals, player_vitals) = saved_vitals(c, &max_vitals);
        let (skills, illegal_skills) = restored_skills(data, c, access_level, &inventory);
        // Men and women have different collision sizes.
        let (radius, height) = t.collision(c.sex != 0);

        let mut restored = PlayerData {
            player: Self::from_row(data, c, access_level),
            position: Position {
                x: c.x,
                y: c.y,
                z: c.z,
                heading: 0,
            },
            region: RegionCell(crate::world::region_of(c.x, c.y)),
            vitals,
            player_vitals,
            base_stats,
            speeds: base_speeds(&t),
            collision: Collision { radius, height },
            // Filled in by `recalculate_stats` (incl. atk_range/random_dmg, which it
            // sets from the equipped weapon or the class template).
            combat: CombatStats::default(),
            buffs: Buffs::default(),
            stat_modifiers: no_mods,
            inventory,
            warehouse,
            freight,
            skills,
            skill_enchants: skill_enchants(c),
            henna,
            recipe_book: known_recipes(data, c),
            variables: components::player::PlayerVariables(c.variables.iter().cloned().collect()),
            pets: components::summons::PlayerPets(
                c.pets
                    .iter()
                    .map(|p| (p.collar_object_id, p.clone()))
                    .collect(),
            ),
            summons: components::summons::PlayerSummons(c.summons.clone()),
            pet_inventory,
            shortcuts: Shortcuts::from_list(usable_shortcuts(data, c)),
            macros: Macros::from_list(c.macros.clone()),
            friends: components::social::Friends(c.friends.clone()),
            quests: components::social::Quests(c.quests.clone()),
            // Filled by the select path via `restore_reuses` (needs the game
            // tick); empty here keeps the many test callers unchanged.
            reuses: Reuses::default(),
            pending_buffs: Vec::new(),
            illegal_skills,
            saved_points: SavedPoints {
                hp: c.cur_hp,
                mp: c.cur_mp,
                cp: c.cur_cp,
            },
        };
        restored.compute_stats_with_passive_skills(data);
        // Passive skills can raise the maximum HP, MP and CP, so these are computed again.
        let max_vitals = MaxVitals::new(
            data,
            &t,
            &base_stats,
            c.level,
            &restored.inventory,
            &restored.stat_modifiers,
        );
        restored.set_max_vitals(&max_vitals);
        restored
    }

    /// The player as saved. What is not saved starts with its default value.
    fn from_row(data: &GameData, c: &CharData, access_level: i32) -> Player {
        // A normal player keeps the default colors of the client.
        let access = data.admin.access_level(access_level);
        let (name_color, title_color) = if access_level != 0 {
            (access.name_color, access.title_color)
        } else {
            (DEFAULT_NAME_COLOR, DEFAULT_TITLE_COLOR)
        };
        // A GM also shows the hero glow if `GMHeroAura` is on.
        let hero_aura = access.is_gm && data.gm.hero_aura;
        Player {
            object_id: c.object_id,
            name: c.name.clone(),
            account: c.account_name.clone(),
            title: String::new(),
            access_level,
            name_color,
            title_color,
            hero_aura,
            is_noble: c.noble,
            class_index: c
                .subclasses
                .iter()
                .find(|s| s.class_id == c.class_id)
                .map(|s| s.class_index)
                .unwrap_or(0),
            subclasses: c.subclasses.clone(),
            skills_by_index: c.skills_by_index.clone(),
            reuses_by_index: Default::default(),
            team: 0,
            on_event: false,
            registered_on_event: false,
            hennas_by_index: c.hennas_by_index.clone(),
            shortcuts_by_index: c.shortcuts_by_index.clone(),
            base_level: c.base_level,
            base_exp: c.base_exp,
            base_sp: c.base_sp,
            is_hero: false,
            tele_mode: crate::enums::AdminTeleportType::Normal,
            blink_active: false,
            level: c.level,
            class_id: c.class_id,
            base_class_id: c.base_class_id,
            race: c.race,
            is_female: c.sex != 0,
            exp: c.exp,
            sp: c.sp,
            karma: c.karma,
            pk_kills: c.pk_kills,
            pvp_kills: c.pvp_kills,
            // `cursed_weapon::on_enter_world` sets this again for a player who logged out
            // with a cursed weapon.
            cursed_weapon_equipped_id: 0,
            charges: 0,
            charges_seq: 0,
            in_seven_signs_dungeon: c.in_seven_signs_dungeon,
            prime_points: c.prime_points,
            // `reco::check_on_enter_world` resets these if a new day has started.
            rec_have: c.rec_have,
            rec_left: c.rec_left,
            last_recom_date: c.last_recom_date,
            online_seconds_before_login: c.online_seconds,
            logged_in_at_ms: commons::util::now_millis(),
            recommended: c.recommended.clone(),
            clan_id: c.clan_id,
            clan_privs: c.clan_privs,
            clan_leader: false, // fixed up at enter-world from World.clans
            pledge_class: 0,    // recomputed with clan_leader from World.clans
            clan_create_expiry_time: c.clan_create_expiry_time,
            clan_join_expiry_time: c.clan_join_expiry_time,
            create_date: c.create_date.clone(),
            power_grade: c.power_grade,
            ally_id: 0, // synced from the clan at enter-world
            siege_state: 0,
            siege_side: 0,
            pledge_type: c.pledge_type,
            lvl_joined_academy: c.lvl_joined_academy,
            apprentice: c.apprentice,
            sponsor: c.sponsor,
            clan_crest_id: 0, // synced from the clan at enter-world
            clan_crest_large_id: 0,
            ally_crest_id: 0, // synced from the clan at enter-world
            face: c.face,
            hair_style: c.hair_style,
            hair_color: c.hair_color,
            cast_seq: 0,
            pending_revive: false,
            lost_exp_on_death: c.lost_exp_on_death,
            revive_request: None,
            summon_request: None,
            pending_pet_collar: None,
            pending_mercenary_ticket: None,
            teleporting: false,
            jailed: false,
            sitting: false,
            selling_buffs: false,
            sell_buff_list: Vec::new(),
            last_petition_gm_name: None,
            snoop_listeners: Vec::new(),
            snooped: Vec::new(),
            gm_hidden: false,
            quest_zone_id: -1,
            charged_shots: 0,
            auto_shots: Vec::new(),
            mount_type: 0,
            mount_npc_id: 0,
            mount_level: 0,
            mount_feed: 0,
            mount_collar_object_id: 0,
            char_info_pending: false,
            trade_refusal: false,
            // A GM may skip all checks until `//set_exception` changes it.
            cond_overrides: if data.admin.is_gm(access_level) {
                crate::game_loop::admin::all_exceptions_mask()
            } else {
                0
            },
            store_type: 0,
            spawn_protect_end_tick: 0,
            stood_up_from_fake_death_until_tick: 0,
        }
    }

    /// The item shortcuts whose item is gone. The character selection deletes their rows.
    pub fn stale_item_shortcuts(c: &CharData) -> Vec<(i32, i32)> {
        c.shortcuts
            .iter()
            .filter(|sc| {
                sc.kind == shortcut::ShortcutType::Item
                    && !c.items.iter().any(|i| i.object_id == sc.id)
            })
            .map(|sc| (sc.slot, sc.page))
            .collect()
    }
}

struct StoredItems {
    inventory: Inventory,
    warehouse: inventory::Warehouse,
    freight: inventory::Freight,
    pet_inventory: inventory::PetInventory,
}

impl StoredItems {
    /// Splits the items by their saved location. The items of the pet are saved under the
    /// player's id, so they come with the player's own.
    fn from_rows(rows: &[crate::db::ItemRow]) -> Self {
        let mut inventory = Vec::new();
        let mut warehouse = Vec::new();
        let mut freight = Vec::new();
        let mut pet = Vec::new();
        for row in rows.iter().cloned() {
            match row.loc.as_str() {
                "WAREHOUSE" => warehouse.push(row),
                "FREIGHT" => freight.push(row),
                "PET" | "PET_EQUIP" => pet.push(row),
                _ => inventory.push(row),
            }
        }
        Self {
            inventory: Inventory::from_rows(&inventory),
            warehouse: inventory::Warehouse::from_rows(&warehouse),
            freight: inventory::Freight::from_rows(&freight),
            pet_inventory: inventory::PetInventory::from_rows(&pet),
        }
    }
}

fn henna_slots(c: &CharData) -> components::skills::HennaSlots {
    let mut slots = [None; 3];
    for &(slot, dye_id) in &c.hennas {
        if (1..=3).contains(&slot) {
            slots[(slot - 1) as usize] = Some(dye_id);
        }
    }
    components::skills::HennaSlots(slots)
}

fn base_speeds(t: &PlayerTemplate) -> Speeds {
    Speeds {
        run_spd: t.base_run_spd as f64,
        walk_spd: t.base_walk_spd as f64,
        swim_run_spd: t.base_swim_run_spd as f64,
        swim_walk_spd: t.base_swim_walk_spd as f64,
        move_multiplier: 1.0,
        base_run_spd: t.base_run_spd as f64,
        base_walk_spd: t.base_walk_spd as f64,
        base_swim_run_spd: t.base_swim_run_spd as f64,
        base_swim_walk_spd: t.base_swim_walk_spd as f64,
        running: true,
        swimming: false,
        swamp_multiplier: 1.0,
    }
}

struct MaxVitals {
    hp: f64,
    mp: f64,
    cp: f64,
}

impl MaxVitals {
    fn new(
        data: &GameData,
        t: &PlayerTemplate,
        base_stats: &BaseStats,
        level: i32,
        inventory: &Inventory,
        mods: &StatModifiers,
    ) -> Self {
        Self {
            hp: calc_max_hp(data, t, base_stats, level, mods),
            mp: calc_max_mp(data, t, base_stats, level, Some(inventory), mods),
            cp: calc_max_cp(data, t, base_stats, level, mods),
        }
    }
}

/// The saved HP, MP and CP, limited to the maximum values.
fn saved_vitals(c: &CharData, max: &MaxVitals) -> (Vitals, PlayerVitals) {
    let vitals = Vitals {
        max_hp: max.hp as i32,
        cur_hp: c.cur_hp.min(max.hp),
        max_mp: max.mp as i32,
        cur_mp: c.cur_mp.min(max.mp),
        dead: c.cur_hp < 0.5,
    };
    let player_vitals = PlayerVitals {
        max_cp: max.cp as i32,
        cur_cp: c.cur_cp.min(max.cp),
    };
    (vitals, player_vitals)
}

/// The passive skills count from the start, so the first `UserInfo` is already right. The
/// second list has the saved skills that the character may not have.
fn restored_skills(
    data: &GameData,
    c: &CharData,
    access_level: i32,
    inventory: &Inventory,
) -> (SkillBook, Vec<(i32, i32)>) {
    let cond_overrides = if data.admin.is_gm(access_level) {
        crate::game_loop::admin::all_exceptions_mask()
    } else {
        0
    };
    let saved = SkillBook(
        c.skills
            .iter()
            // Skills from an armor set are not kept here. The equipped set gives them
            // again below.
            .filter(|&&(id, _, _)| !data.is_skill_from_gear(id))
            .map(|&(id, lvl, _)| (id, lvl))
            .collect(),
    );
    // Only saved skills are checked. Skills from armor sets or the noble status are in
    // no class tree and would be removed, so they are added after this.
    let (mut skills, illegal_skills) = check_restored_skills(data, c, cond_overrides, saved);

    skills
        .0
        .extend(game_loop::items::armor_sets::granted_skills_for(
            &data.armor_sets,
            inventory,
        ));
    let from_worn_items =
        game_loop::items::item_skills::skills_from_worn_items(data, &skills, inventory);
    skills.0.extend(from_worn_items);
    // The noble skills come from the noble status and are not saved.
    if c.noble {
        skills
            .0
            .extend(data.skill_trees.noble_skills().iter().copied());
    }
    (skills, illegal_skills)
}

/// The enchant levels are saved in the same rows as the skills.
fn skill_enchants(c: &CharData) -> components::skills::SkillEnchants {
    components::skills::SkillEnchants(
        c.skills
            .iter()
            .filter(|&&(_, _, sub)| sub > 0)
            .map(|&(id, _, sub)| (id, sub))
            .collect(),
    )
}

/// Each recipe goes into the dwarven or the common book. Unknown ones are dropped.
fn known_recipes(data: &GameData, c: &CharData) -> components::commerce::RecipeBook {
    let mut recipe_book = components::commerce::RecipeBook::default();
    for &list_id in &c.recipe_book {
        match data.recipes.get(list_id) {
            Some(r) if r.is_dwarven => recipe_book.dwarven.push(list_id),
            Some(_) => recipe_book.common.push(list_id),
            None => {}
        }
    }
    recipe_book
}

/// Item shortcuts are dropped if the item is gone. The next save also removes their rows.
fn usable_shortcuts(data: &GameData, c: &CharData) -> Vec<shortcut::Shortcut> {
    let mut usable = Vec::new();
    for &saved in &c.shortcuts {
        let mut shortcut = saved;
        if shortcut.kind == shortcut::ShortcutType::Item {
            let Some(item) = c.items.iter().find(|i| i.object_id == shortcut.id) else {
                continue;
            };
            let is_etc = data
                .item_data
                .get(item.item_id)
                .is_some_and(|t| t.kind == crate::data::item_data::kinds::ItemKind::Etc);
            if is_etc {
                shortcut.shared_reuse_group = 0;
            }
        }
        usable.push(shortcut);
    }
    usable
}
