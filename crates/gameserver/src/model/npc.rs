//! NPCs and monsters: their state, how they spawn, and whom they hate.

use crate::data::npc_data::NpcTemplate;
use crate::world::{World, region_of};

/// What a monster is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NpcIntention {
    #[default]
    Active,
    Attack,
    /// Walks to a destination and ignores everything until it arrives. A monster in fear
    /// does this, otherwise it would turn around and attack on its next tick.
    MoveTo,
}

/// What a monster remembers about one attacker.
#[derive(Debug, Clone, Copy, Default)]
pub struct AggroInfo {
    pub hate: f64,
    pub damage: f64,
    /// The first time a monster turns on somebody, the hate gets a boost.
    pub has_been_target: bool,
}

/// A skill that a monster has decided to use at its next turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuedSkill {
    pub skill_id: i32,
    pub level: i32,
    pub target: i32,
}

/// What a monster that follows the shared C4 scripts remembers of its life.
#[derive(Debug, Clone, Copy, Default)]
pub struct MonsterMemory {
    /// `None` for an NPC that a test has put together by hand.
    pub spawned_at_tick: Option<u64>,
    /// Until then a fresh monster does not pick targets by sight.
    pub calm_until_tick: Option<u64>,
    pub next_hate_decay_tick: u64,
    pub next_far_enemy_check_tick: u64,
    /// Since when it has been outside its territory, or an idle minion has been
    /// away from its leader.
    pub away_since_tick: Option<u64>,
    pub queued_skill: Option<QueuedSkill>,
    pub is_retreat_planned: bool,
    /// Backing off from an attacker. Hits do not stop that walk.
    pub is_retreating: bool,
    /// A wizard without mana fights with its weapon from then on.
    pub has_run_out_of_mana: bool,
    pub has_used_last_stand_skill: bool,
    /// When a caster looks whether its target hits back.
    pub next_target_check_tick: Option<u64>,
    pub was_hit_by_target: bool,
}

/// What a script changed in the looks of an NPC. `None` keeps the template's value.
#[derive(Debug, Clone, Copy, Default)]
pub struct NpcLooks {
    pub weapon_id: Option<i32>,
    pub collision_radius: Option<f64>,
    pub collision_height: Option<f64>,
}

/// Who gets the quest items of a monster, for the quests that pay its first attacker
/// (see `game_loop/quests/ctx_first_attacker.rs`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum KillCredit {
    #[default]
    Open,
    To(i32),
    Lost,
}

/// Quests with the same mark spoil a monster for each other. Q401 and Q403 use the
/// second one, so they do not disturb the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirstAttackerMark {
    Shared,
    WarriorAndRogue,
}

/// The basics of an NPC: who it is and where it came from. Position, HP, movement, combat
/// and hate are in separate components.
#[derive(Debug, Clone, bevy_ecs::component::Component)]
pub struct Npc {
    pub object_id: i32,
    pub npc_id: i32,
    /// Respawn bookkeeping for the death/respawn scheduler.
    pub respawn_secs: i32,
    pub respawn_random_secs: i32,
    /// Where the NPC spawned. A monster walks back there after a fight.
    pub spawn_loc: (i32, i32, i32),
    /// The spawn, group and line in `GameData.spawn_data`, so the NPC can come back after
    /// its death.
    pub spawn_ref: (usize, usize, usize),
    /// How far the monster may chase from its spawn point. 0 uses the general limit.
    pub chase_range: i32,
    /// The index in `GameData.spawn_data.spawns`. `None` for an NPC that was not placed by
    /// the spawn files.
    pub spawn_template: Option<usize>,
    /// `false` keeps the monster from walking back to its spawn point.
    pub can_return_to_spawn_point: bool,
    /// The NPC does not fight or walk on its own. Only a script moves it.
    pub core_ai_disabled: bool,
    /// Notices players who use Silent Move.
    pub see_through_silent_move: bool,
    /// A free number for scripts. It starts at 0 with every spawn.
    pub script_value: i32,
    /// Free values for scripts, by name. They are gone after a respawn.
    pub vars: std::collections::HashMap<String, i32>,
    /// A title that replaces the template's. The symbol of a skill shows the name of its
    /// caster this way.
    pub title_override: Option<String>,
    pub looks: NpcLooks,
    /// By [`FirstAttackerMark`].
    pub kill_credits: [KillCredit; 2],
    /// The chest was opened with Unlock. A chest that was only killed drops from the list
    /// of another NPC id.
    pub special_drop: bool,
    /// `false` if the chest was opened with Unlock. It then gives loot but no XP or SP.
    pub must_reward_exp_sp: bool,
    /// The clan whose crest the NPC shows, 0 for none. It needs `ShowCrestWithoutQuest` or
    /// the castle's own setting.
    pub crest_clan_id: i32,
    /// The player who spoiled this monster, 0 for none.
    pub spoiler_object_id: i32,
    /// The spoil loot that waits for Sweeper. `None` before death and after the sweep.
    pub sweep_items: Option<Vec<(i32, i64)>>,
    /// Who sowed a manor seed on this monster. Only they and their party may
    /// harvest `harvest_item` (crop id and count) from its corpse.
    pub seeder_object_id: i32,
    pub seeded: bool,
    pub harvest_item: Option<(i32, i64)>,
    /// How brightly the weapon glows. With `EnableRandomEnchantEffect` it is rolled for
    /// every spawn, otherwise it comes from the template.
    pub enchant_effect: i32,
    /// The colored circle around the NPC: 0 none, 1 blue, 2 red (`//setteam`).
    pub team: u8,
    /// Which look the client shows, such as a brazier that is lit or not
    /// (`ExChangeNpcState`). It is kept for players who come later.
    pub display_effect: i32,
    /// This monster is a champion. It is rolled again at every spawn. A champion has better
    /// stats and rewards, and takes less damage.
    pub champion: bool,
    /// Facts from the template that the AI reads every second. They are copied here to
    /// avoid looking up the template each time.
    pub attackable_ai: bool,
    pub is_guard: bool,
    pub is_defender: bool,
    pub random_animation: bool,
    pub attackable: bool,
    /// The tick when the corpse disappears, 0 if there is none. Sweeper checks how much
    /// time is left.
    pub decay_at_tick: u64,
}

/// What the AI of an NPC remembers.
#[derive(Debug, Clone, Copy, bevy_ecs::component::Component)]
pub struct NpcAi {
    /// Active scan vs. attack loop.
    pub intention: NpcIntention,
    /// Starts at -10 and goes up by one per second. The monster attacks nobody on its own
    /// until it reaches 0.
    pub global_aggro: i32,
    /// The tick at which the monster gives up if it has neither hit nor been hit.
    pub attack_timeout_tick: u64,
    /// The tick of the next idle animation. `None` until the first one is planned.
    pub next_animation_tick: Option<u64>,
    /// The tick of the last animation. There are at least 6 seconds between two of them.
    pub last_social_tick: u64,
    /// Raised with every cast. A scheduled task of an aborted cast has an old number and
    /// does nothing, see [`crate::game_loop::skills::cast::live_cast`].
    pub cast_seq: u64,
    /// How many seconds have passed since a grand boss last chose a random target.
    pub chaos_time: i32,
    /// When a raid minion may next choose a random target, in `World::now_millis` time. 0
    /// until the first check.
    pub next_chaos_millis: i64,
    /// How many searches in a row found no way to the target.
    pub failed_path_searches: u32,
    pub memory: MonsterMemory,
}

impl NpcAi {
    pub fn is_retreating(&self) -> bool {
        self.intention == NpcIntention::MoveTo && self.memory.is_retreating
    }
}

impl Default for NpcAi {
    fn default() -> Self {
        // A new monster does not attack on its own for about 10 seconds.
        Self {
            intention: NpcIntention::Active,
            global_aggro: -10,
            attack_timeout_tick: 0,
            next_animation_tick: None,
            last_social_tick: 0,
            cast_seq: 0,
            chaos_time: 0,
            next_chaos_millis: 0,
            failed_path_searches: 0,
            memory: MonsterMemory::default(),
        }
    }
}

/// The players who used a Soul Crystal on this monster, and its HP at that moment. The
/// crystal can only level up if the monster had at most half of its HP.
#[derive(Debug, Clone, Default, bevy_ecs::component::Component)]
pub struct Absorbers(pub std::collections::HashMap<i32, f64>);

/// Whom the monster hates, by object id.
#[derive(Debug, Clone, Default, bevy_ecs::component::Component)]
pub struct AggroList(pub std::collections::HashMap<i32, AggroInfo>);

impl AggroList {
    /// The attacker the monster hates most. The callers check that the monster is alive.
    pub fn most_hated(&self) -> Option<i32> {
        self.0
            .iter()
            .filter(|(_, info)| info.hate > 0.0)
            .max_by(|a, b| {
                a.1.hate
                    .partial_cmp(&b.1.hate)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(&id, _)| id)
    }
}

/// Borrowed view of an NPC's component set for packet builders (the NPC
/// counterpart of `PlayerView`).
pub struct NpcView<'a> {
    pub npc: &'a Npc,
    pub pos: &'a crate::model::components::space::Position,
    pub vitals: &'a crate::model::components::stats::Vitals,
    pub speeds: &'a crate::model::components::stats::Speeds,
}

impl<'a> NpcView<'a> {
    pub fn of(objects: &'a crate::store::EntityStore, object_id: i32) -> Option<Self> {
        Some(Self {
            npc: objects.get_component::<Npc>(&object_id)?,
            pos: objects.get_component::<crate::model::components::space::Position>(&object_id)?,
            vitals: objects.get_component::<crate::model::components::stats::Vitals>(&object_id)?,
            speeds: objects.get_component::<crate::model::components::stats::Speeds>(&object_id)?,
        })
    }
}

pub type NpcExtra = (
    crate::model::components::space::Position,
    crate::model::components::space::RegionCell,
    crate::model::components::stats::Vitals,
    crate::model::components::stats::Speeds,
    crate::model::components::space::Collision,
    crate::model::components::combat::AttackState,
    NpcAi,
    AggroList,
    crate::model::components::skills::Buffs,
);

impl Npc {
    pub fn template<'a>(&self, world: &'a World) -> Option<&'a NpcTemplate> {
        world.data.npc_data.get(self.npc_id)
    }

    // In tests these facts come from the template on every read, because tests change
    // templates after the spawn.

    /// Runs the `AttackableAI` subtree: monster or town guard.
    pub fn attackable_ai(&self, world: &World) -> bool {
        if cfg!(test) {
            self.template(world)
                .is_some_and(|t| t.is_monster() || t.is_guard())
        } else {
            self.attackable_ai
        }
    }

    /// A town guard, who hunts player killers.
    pub fn is_guard(&self, world: &World) -> bool {
        if cfg!(test) {
            self.template(world).is_some_and(|t| t.is_guard())
        } else {
            self.is_guard
        }
    }

    /// Stationed siege guard (`"Defender"` type).
    pub fn is_defender(&self, world: &World) -> bool {
        if cfg!(test) {
            self.template(world)
                .is_some_and(|t| t.type_name == "Defender")
        } else {
            self.is_defender
        }
    }

    /// Template `randomAnimation` flag (idle social animations).
    pub fn random_animation(&self, world: &World) -> bool {
        if cfg!(test) {
            self.template(world).is_some_and(|t| t.random_animation)
        } else {
            self.random_animation
        }
    }

    /// Template `attackable` flag (picks the monster vs. NPC animation bounds).
    pub fn attackable(&self, world: &World) -> bool {
        if cfg!(test) {
            self.template(world).is_some_and(|t| t.attackable)
        } else {
            self.attackable
        }
    }

    /// An NPC for tests, as if it had just spawned, with its components.
    #[doc(hidden)]
    pub fn for_test(
        object_id: i32,
        npc_id: i32,
        x: i32,
        y: i32,
        z: i32,
        max_hp: i32,
        max_mp: i32,
    ) -> (Self, NpcExtra) {
        use crate::model::components::combat::AttackState;
        use crate::model::components::space::{Collision, Position, RegionCell};
        use crate::model::components::stats::{Speeds, Vitals};
        let npc = Self {
            object_id,
            npc_id,
            respawn_secs: 0,
            respawn_random_secs: 0,
            spawn_loc: (x, y, z),
            spawn_ref: (0, 0, 0),
            chase_range: 0,
            spawn_template: None,
            can_return_to_spawn_point: true,
            core_ai_disabled: false,
            see_through_silent_move: false,
            script_value: 0,
            vars: std::collections::HashMap::new(),
            title_override: None,
            looks: NpcLooks::default(),
            kill_credits: Default::default(),
            special_drop: false,
            must_reward_exp_sp: true,
            spoiler_object_id: 0,
            decay_at_tick: 0,
            crest_clan_id: 0,
            sweep_items: None,
            seeder_object_id: 0,
            seeded: false,
            harvest_item: None,
            enchant_effect: 0,
            team: 0,
            display_effect: 0,
            champion: false,
            // These ids have no template of their own. `tests::add_test_npc` sets the right
            // values.
            attackable_ai: false,
            is_guard: false,
            is_defender: false,
            random_animation: false,
            attackable: false,
        };
        let extra = (
            Position {
                x,
                y,
                z,
                heading: 0,
            },
            RegionCell(region_of(x, y)),
            Vitals::hp_full(max_hp, max_mp),
            // Default-template speeds (run 120/walk 60), like spawn_one.
            Speeds {
                run_spd: 120.0,
                walk_spd: 60.0,
                swim_run_spd: 0.0,
                swim_walk_spd: 0.0,
                move_multiplier: 1.0,
                base_run_spd: 120.0,
                base_walk_spd: 60.0,
                base_swim_run_spd: 0.0,
                base_swim_walk_spd: 0.0,
                running: false,
                swimming: false,
                swamp_multiplier: 1.0,
            },
            Collision {
                radius: 8.0,
                height: 15.0,
            },
            AttackState::default(),
            NpcAi::default(),
            AggroList::default(),
            crate::model::components::skills::Buffs::default(),
        );
        (npc, extra)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::dist;
    use crate::game_loop::npc::{FIRST_NPC_OBJECT_ID, spawn_all};

    /// Checks with the real game data that every spawn places an NPC.
    #[test]
    fn spawns_real_dist_content() {
        let (link_tx, _link_rx) = tokio::sync::mpsc::unbounded_channel();
        let (db_tx, _db_rx) = tokio::sync::mpsc::unbounded_channel();
        let data = dist::game_data_owned();
        let mut world = World::new(link_tx, 7, 3, 0, data, db_tx);

        let placed = spawn_all(&mut world);
        assert_eq!(placed, world.objects.count::<Npc>());
        assert!(placed > 20_000, "expected >20k placed NPCs, got {placed}");

        // Giran.xml: <npc id="30878" x="47984" y="186832" z="-3445" heading="42000"/>.
        let mut candidates: Vec<i32> = Vec::new();
        world.objects.for_each_mut::<&Npc>(|n| {
            if n.npc_id == 30878 {
                candidates.push(n.object_id);
            }
        });
        let giran_guide_id = candidates
            .into_iter()
            .find(|oid| {
                world
                    .objects
                    .get_component::<crate::model::components::space::Position>(oid)
                    .is_some_and(|p| p.x == 47984)
            })
            .expect("Giran npc 30878 at retail coords");
        let pos = world
            .objects
            .get_component::<crate::model::components::space::Position>(&giran_guide_id)
            .unwrap();
        assert_eq!((pos.y, pos.z, pos.heading), (186832, -3445, 42000));
        let region = world
            .objects
            .get_component::<crate::model::components::space::RegionCell>(&giran_guide_id)
            .unwrap();
        assert_eq!(region.0, region_of(47984, 186832));

        // Region index covers every NPC exactly once.
        let indexed: usize = world.npc_regions.values().map(Vec::len).sum();
        assert_eq!(indexed, placed);
        for (region, ids) in &world.npc_regions {
            for id in ids {
                let cell = world
                    .objects
                    .get_component::<crate::model::components::space::RegionCell>(id)
                    .unwrap();
                assert_eq!(cell.0, *region);
            }
        }

        // Monsters got distinct object ids starting at the NPC base.
        let mut ids: Vec<i32> = Vec::new();
        world
            .objects
            .for_each_mut::<&Npc>(|n| ids.push(n.object_id));
        assert!(ids.iter().all(|&id| id >= FIRST_NPC_OBJECT_ID));
    }

    /// A Spiked Stakato (level 74). Its stats include its passive skills and the bonuses of
    /// its base stats, not only the values of the template.
    #[test]
    fn stakato_22109_finalized_stats_match_java() {
        let data = dist::game_data_owned();
        let t = data
            .npc_data
            .get(22109)
            .expect("22109 Male Spiked Stakato in datapack");
        let (combat, _speeds, max_hp, max_mp) = crate::model::npc_stats::npc_finalized_stats(
            &data,
            t,
            &crate::model::components::skills::Buffs::default(),
            crate::model::npc_stats::NpcStatMods::default(),
        );
        // HP: 4× (skill 4408) × (2632 base × 1.58 CON bonus).
        assert_eq!(max_hp as i32, 16635, "max HP");
        // MP: 1475 base × 1.11 (MEN 10, `stats/statBonus.xml`).
        assert_eq!(max_mp as i32, 1637, "max MP");
        // p.atk: 773.8 base × 1.2 STR × 1.63 levelMod × 1.33 (skill 4410). The
        // live client can read higher when the pack applies Clan Might etc.
        assert_eq!(combat.p_atk as i32, 2013, "p.atk (unbuffed base)");
        // 528.4 base × 0.81² (INT) × 1.63² (level)
        assert_eq!(combat.m_atk as i32, 921, "m.atk (INT² · levelMod²)");
        // p.def: 314.7 base × 1.63 × 1.33 (4412) × 1.15 (4414 Heavy Armor Type).
        assert_eq!(combat.p_def as i32, 784, "p.def");
        // m.def: 230.3 base × 1.11 MEN × 1.63 levelMod.
        assert_eq!(combat.m_def as i32, 416, "m.def");
        // atk-spd: 253 base × 1.1 DEX bonus.
        assert_eq!(combat.p_atk_spd, 278, "p.atk speed (DEX bonus)");
        // accuracy: sqrt(30)·6 + 74 + (74-69) + 4.75 of the template, rounded.
        assert_eq!(combat.accuracy, 117, "accuracy (level tier)");
        // evasion: [sqrt(30)·6 + 74 + (74-69)+2 NPC tier] − 10 (4414 Heavy Armor
        // Type) = 103.9, rounded. Distinct tier from accuracy.
        assert_eq!(
            combat.evasion, 104,
            "evasion (NPC tier + EvasionRate skills)"
        );
    }
}
