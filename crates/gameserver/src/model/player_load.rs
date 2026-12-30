//! Builds a player from the database rows and puts it into the world.

use crate::data::GameData;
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
        let cond_overrides = if data.admin.is_gm(access_level) {
            crate::game_loop::admin::all_exceptions_mask()
        } else {
            0
        };
        let t = data
            .player_templates
            .get_or_base(c.class_id, c.base_class_id)
            .cloned()
            .unwrap_or_default();

        // Split stored items by location: warehouse / freight rows go to their
        // own containers, everything else (inventory + paperdoll) to inventory.
        let (wh_rows, rest): (Vec<_>, Vec<_>) =
            c.items.iter().cloned().partition(|r| r.loc == "WAREHOUSE");
        let (freight_rows, rest): (Vec<_>, Vec<_>) =
            rest.into_iter().partition(|r| r.loc == "FREIGHT");
        // The items of the pet are saved under the player's id, so they come with the
        // player's own.
        let (pet_rows, inv_rows): (Vec<_>, Vec<_>) = rest
            .into_iter()
            .partition(|r| r.loc == "PET" || r.loc == "PET_EQUIP");
        let warehouse = inventory::Warehouse::from_rows(&wh_rows);
        let freight = inventory::Freight::from_rows(&freight_rows);
        let pet_inventory = inventory::PetInventory::from_rows(&pet_rows);

        // The equipment must come first, because the stats below need it.
        let inventory = Inventory::from_rows(&inv_rows);
        // No buffs are active yet. The maximum values are computed again when they are.
        let no_mods = StatModifiers::default();
        let max_hp = calc_max_hp(data, &t, c.level, &no_mods);
        let max_mp = calc_max_mp(data, &t, c.level, Some(&inventory), &no_mods);
        let max_cp = calc_max_cp(data, &t, c.level, &no_mods);

        // Dyes change the base stats themselves, so everything computed from them is right.
        let mut henna_slots = [None; 3];
        for &(slot, dye_id) in &c.hennas {
            if (1..=3).contains(&slot) {
                henna_slots[(slot - 1) as usize] = Some(dye_id);
            }
        }
        let henna = components::skills::HennaSlots(henna_slots);
        let hs = data.hennas.stat_sums(&henna_slots);
        // A complete armor set also raises the base stats.
        let sets = game_loop::items::armor_sets::set_stat_sums_for(&data.armor_sets, &inventory);
        let base_stats = crate::model::stat_finalize::compose_base_stats_from(&t, &hs, &sets);
        let mut vitals = Vitals {
            max_hp: max_hp as i32,
            cur_hp: c.cur_hp.min(max_hp),
            max_mp: max_mp as i32,
            cur_mp: c.cur_mp.min(max_mp),
            dead: c.cur_hp < 0.5,
        };
        let mut player_vitals = PlayerVitals {
            max_cp: max_cp as i32,
            cur_cp: c.cur_cp.min(max_cp),
        };
        let mut speeds = Speeds {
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
        };
        // Men and women have different collision sizes.
        let (radius, height) = t.collision(c.sex != 0);
        let collision = Collision { radius, height };
        // A normal player keeps the default colors of the client.
        let access = data.admin.access_level(c.access_level);
        let (name_color, title_color) = if c.access_level != 0 {
            (access.name_color, access.title_color)
        } else {
            (DEFAULT_NAME_COLOR, DEFAULT_TITLE_COLOR)
        };
        // A GM also shows the hero glow if `GMHeroAura` is on.
        let hero_aura = access.is_gm && data.gm.hero_aura;
        let p = Player {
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
            pccafe_points: c.pccafe_points,
            in_seven_signs_dungeon: c.in_seven_signs_dungeon,
            prime_points: c.prime_points,
            // `reco::check_on_enter_world` resets these if a new day has started.
            rec_have: c.rec_have,
            rec_left: c.rec_left,
            last_recom_date: c.last_recom_date,
            online_seconds_before_login: c.online_seconds,
            logged_in_at_ms: commons::util::now_millis(),
            recommended: c.recommended.clone(),
            pc_cafe_seq: 0,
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
            cond_overrides: if data.admin.is_gm(c.access_level) {
                crate::game_loop::admin::all_exceptions_mask()
            } else {
                0
            },
            store_type: 0,
            spawn_protect_end_tick: 0,
            stood_up_from_fake_death_until_tick: 0,
        };
        // Filled in by `recalculate_stats` (incl. atk_range/random_dmg, which it
        // sets from the equipped weapon or the class template).
        let mut combat = CombatStats::default();
        let mut mods = StatModifiers::default();
        let mut buffs = Buffs::default();
        p.recalculate_stats(
            data,
            &base_stats,
            &mods,
            &inventory,
            &mut speeds,
            &mut combat,
        );
        // The passive skills count from the start, so the first `UserInfo` is already
        // right.
        let skills = SkillBook(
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
        let (skills, illegal_skills) = check_restored_skills(data, c, cond_overrides, skills);

        // Skills from the equipped items, such as a complete armor set.
        let mut skills = skills;
        for (id, level) in
            game_loop::items::armor_sets::granted_skills_for(&data.armor_sets, &inventory)
        {
            skills.0.insert(id, level);
        }
        for (id, level) in
            game_loop::items::item_skills::skills_from_worn_items(data, &skills, &inventory)
        {
            skills.0.insert(id, level);
        }
        // The noble skills come from the noble status and are not saved.
        if c.noble {
            for &(id, level) in data.skill_trees.noble_skills() {
                skills.0.insert(id, level);
            }
        }

        // The enchant levels are saved in the same rows.
        let skill_enchants = components::skills::SkillEnchants(
            c.skills
                .iter()
                .filter(|&&(_, _, sub)| sub > 0)
                .map(|&(id, _, sub)| (id, sub))
                .collect(),
        );
        // Each recipe goes into the dwarven or the common book. Unknown ones are dropped.
        let mut recipe_book = components::commerce::RecipeBook::default();
        for &list_id in &c.recipe_book {
            match data.recipes.get(list_id) {
                Some(r) if r.is_dwarven => recipe_book.dwarven.push(list_id),
                Some(_) => recipe_book.common.push(list_id),
                None => {}
            }
        }
        // Final Frenzy (290) and Final Fortress (291) depend on the HP. The saved HP is
        // used, so a character below 30 % has the bonus right after login.
        for buff in conditioned_passive_buffs(
            data,
            &skills,
            &skill_enchants,
            &inventory,
            hp_percent_of(vitals.cur_hp, vitals.max_hp),
        ) {
            p.apply_buff(
                data,
                &base_stats,
                &mut mods,
                &inventory,
                &mut buffs,
                &mut speeds,
                &mut combat,
                buff,
            );
        }
        // Passive skills can raise the maximum HP, MP and CP, so these are computed again.
        vitals.max_hp = calc_max_hp(data, &t, c.level, &mods) as i32;
        vitals.max_mp = calc_max_mp(data, &t, c.level, Some(&inventory), &mods) as i32;
        player_vitals.max_cp = calc_max_cp(data, &t, c.level, &mods) as i32;
        vitals.cur_hp = vitals.cur_hp.min(vitals.max_hp as f64);
        vitals.cur_mp = vitals.cur_mp.min(vitals.max_mp as f64);
        player_vitals.cur_cp = player_vitals.cur_cp.min(player_vitals.max_cp as f64);

        // Item shortcuts are dropped if the item is gone. The next save also removes their
        // rows.
        let shortcuts = c
            .shortcuts
            .iter()
            .filter(|sc| {
                sc.kind != shortcut::ShortcutType::Item
                    || c.items.iter().any(|i| i.object_id == sc.id)
            })
            .map(|sc| {
                let mut sc = *sc;
                if sc.kind == shortcut::ShortcutType::Item {
                    let is_etc = c
                        .items
                        .iter()
                        .find(|i| i.object_id == sc.id)
                        .and_then(|i| data.item_data.get(i.item_id))
                        .is_some_and(|t| t.kind == crate::data::item_data::kinds::ItemKind::Etc);
                    if is_etc {
                        sc.shared_reuse_group = 0;
                    }
                }
                sc
            })
            .collect();

        PlayerData {
            player: p,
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
            speeds,
            collision,
            combat,
            buffs,
            stat_modifiers: mods,
            inventory,
            warehouse,
            freight,
            skills,
            skill_enchants,
            henna,
            recipe_book,
            variables: components::player::PlayerVariables(c.variables.iter().cloned().collect()),
            pets: components::summons::PlayerPets(
                c.pets
                    .iter()
                    .map(|p| (p.collar_object_id, p.clone()))
                    .collect(),
            ),
            summons: components::summons::PlayerSummons(c.summons.clone()),
            pet_inventory,
            shortcuts: Shortcuts::from_list(shortcuts),
            macros: Macros::from_list(c.macros.clone()),
            friends: components::social::Friends(c.friends.clone()),
            quests: components::social::Quests(c.quests.clone()),
            // Filled by the select path via `restore_reuses` (needs the game
            // tick); empty here keeps the many test callers unchanged.
            reuses: Reuses::default(),
            pending_buffs: Vec::new(),
            illegal_skills,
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
