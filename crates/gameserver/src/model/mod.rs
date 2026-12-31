//! The things in the game world and their rules: players, NPCs, items, clans, castles,
//! skills and the formulas.

pub mod auto_spawn;
pub mod boat;
pub mod castle;
pub mod clan;
pub mod clan_hall;
pub mod class_names;
pub mod command_channel;
pub mod components;
pub mod cursed_weapon;
pub mod door;
pub mod enchant_bonus;
pub mod festival;
pub mod formulas;
pub mod grand_boss;
pub mod hall_siege;
pub mod html_actions;
pub mod instance;
pub mod inventory;
pub mod lottery;
pub mod manor;
pub mod matching_room;
pub mod mob_group;
pub mod monster_race;
pub mod movement;
pub mod npc;
pub mod olympiad;
pub mod party;
pub mod petition;
pub mod player_class;
pub mod punishment;
pub mod quest;
pub mod rift;
pub mod seven_signs;
pub mod shortcut;
pub mod siege;
pub mod skill;
pub mod static_object;
pub mod stats;

use crate::data::GameData;
use crate::data::admin_data::AccessLevel;

/// Client-default name/title colors for a normal (level-0) player, matching a
/// real UserInfo capture. See [`Player::name_color`].
pub const DEFAULT_NAME_COLOR: i32 = 0x00FF_FFFF;
pub const DEFAULT_TITLE_COLOR: i32 = 0x00FF_FF77;

use components::player::{Macros, Shortcuts};
use components::skills::{Buffs, Reuses, SkillBook};
use components::space::{Collision, Position, RegionCell};
use components::stats::{BaseStats, CombatStats, PlayerVitals, Speeds, StatModifiers, Vitals};
use inventory::Inventory;

pub mod equip_conditions;
pub mod max_vitals;
pub mod npc_stats;
pub mod player_buffs;
pub mod player_load;
pub mod player_stats;
pub mod stat_finalize;

/// A cast in progress. A creature casts one skill at a time.
#[derive(Debug, Clone, Default)]
pub struct CastState {
    pub skill_id: i32,
    pub skill_level: i32,
    /// The enchant level of the skill, 0 for none.
    pub skill_sub_level: i32,
    /// The target when the cast started. A new selection does not change it.
    pub target_object_id: i32,
    /// The number of this cast, see `Player.cast_seq`.
    pub seq: u64,
    /// A cast can only be interrupted before it is launched.
    pub launched: bool,
    /// Everyone the skill hits, chosen at the launch. A creature that walks
    /// into or out of the area between the launch and the hit changes nothing.
    pub affected: Vec<i32>,
    /// The caster starts attacking the target when the cast ends.
    pub attacks_after: bool,
    /// The item whose skill is cast, for example the seed that is sown.
    pub item_object_id: Option<i32>,
    /// How long the two parts of the cast take, in milliseconds. They are fixed at the
    /// start, because the client has already been told.
    pub cancel_ms: i32,
    pub cool_ms: i32,
}

/// What the player is about to do. Each intent first walks into range, then acts. `Attack`
/// goes on until the target dies or the player does something else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerIntent {
    Attack {
        target_object_id: i32,
    },
    Cast {
        skill_id: i32,
        ctrl: bool,
        shift: bool,
        target_object_id: i32,
    },
    /// `Cast` for a skill that belongs to an item, such as the Harvester.
    CastItemSkill {
        skill_id: i32,
        skill_level: i32,
        item_object_id: i32,
        target_object_id: i32,
    },
    Interact {
        target_object_id: i32,
    },
    /// The object id is the one of the item on the ground.
    PickUp {
        item_object_id: i32,
    },
}

/// A running cooldown. `SkillCoolTime` needs the level the skill was used at.
#[derive(Debug, Clone, Copy)]
pub struct SkillReuse {
    pub skill_level: i32,
    /// Absolute tick the cooldown ends at.
    pub until_tick: u64,
    /// The whole cooldown in milliseconds, not the remaining part.
    pub total_ms: i32,
}

/// A resurrection that was offered and not yet answered.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReviveRequest {
    pub reviver: i32,
    pub restore_percent: f64,
    pub hp_percent: i32,
    pub mp_percent: i32,
    pub cp_percent: i32,
    /// The offer is for the player's pet. The owner still gets the dialog.
    pub is_pet: bool,
}

/// A Summon Friend request that was not yet answered.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SummonRequest {
    pub summoner_object_id: i32,
    /// Where the summoner stood when the request was sent. The player goes there even if
    /// the summoner has moved.
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubClass {
    pub class_id: i32,
    /// 1..=`MaxSubclass`; 0 is reserved for the base class.
    pub class_index: i32,
    pub level: i32,
    pub exp: i64,
    pub sp: i64,
}

/// The basics of a player: identity, class, progress and a few flags. Everything that
/// systems work on is in separate components, see `model/components`.
#[derive(Debug, Clone, bevy_ecs::component::Component)]
pub struct Player {
    pub object_id: i32,
    pub name: String,
    pub account: String,
    pub title: String,

    /// The access level from the [`AdminData`] table, 0 for a normal player. It decides
    /// which GM commands the player can use.
    pub access_level: i32,
    /// The colors of the name and the title. They come from the access level. A normal
    /// player has [`DEFAULT_NAME_COLOR`] and [`DEFAULT_TITLE_COLOR`].
    pub name_color: i32,
    pub title_color: i32,
    /// Shows the hero glow: for a hero, and for a GM if `GMHeroAura` is on.
    pub hero_aura: bool,
    /// A noble gets the noble skills, the noble teleports and Advanced Headquarters (326).
    pub is_noble: bool,
    /// Which class is active: 0 is the base class, 1 to `MaxSubclass` are the subclasses.
    /// Class, level, XP, SP and skills all belong to the active class.
    pub class_index: i32,
    /// The subclasses that are not active. The active one is in the normal fields and is
    /// written back when the player switches.
    pub subclasses: Vec<SubClass>,
    /// The *inactive* class indices' learned skills. The active index's book
    /// lives in the `SkillBook` component; a switch moves it here and takes the
    /// target's out.
    pub skills_by_index: std::collections::HashMap<i32, Vec<(i32, i32, i32)>>,
    /// The cooldowns left running on the classes not being played.
    pub reuses_by_index: std::collections::HashMap<i32, std::collections::HashMap<i32, SkillReuse>>,
    /// The colored circle around the character: 0 none, 1 blue, 2 red (`//setteam`).
    pub team: u8,
    /// The player is in the arena of an event.
    pub on_event: bool,
    /// The player has signed up for an event that has not started yet.
    pub registered_on_event: bool,
    /// The dyes of the subclasses that are not active.
    pub hennas_by_index: std::collections::HashMap<i32, Vec<(i32, i32)>>,
    /// Inactive indices' shortcut bars.
    pub shortcuts_by_index: std::collections::HashMap<i32, Vec<shortcut::Shortcut>>,
    /// The base class's progress. It is current only while a subclass is being
    /// played; otherwise use `level`, `exp` and `sp`.
    pub base_level: i32,
    pub base_exp: i64,
    pub base_sp: i64,
    /// Set when the Olympiad period ends, or with `//sethero`.
    pub is_hero: bool,
    /// How the next click on the ground moves a GM (`//instant_move`, `//teleto`).
    pub tele_mode: crate::enums::AdminTeleportType,
    /// The server has just moved the player without a loading screen. The next
    /// `ValidatePosition` still has the old position, so it must not move the player back.
    pub blink_active: bool,

    pub level: i32,
    pub class_id: i32,
    pub base_class_id: i32,
    pub race: i32,
    pub is_female: bool,

    pub exp: i64,
    pub sp: i64,
    /// Never negative. A player with karma is a player killer and has a red name. Only
    /// `combat::pvp::set_karma` may change it.
    pub karma: i32,
    pub pk_kills: i32,
    pub pvp_kills: i32,
    /// The item id of the cursed weapon the player holds, 0 for none. While it is held,
    /// karma does not go down and the weapon cannot be taken off.
    pub cursed_weapon_equipped_id: i32,
    /// The Force or Sonic charges of a warrior. They are lost ten minutes after the first
    /// charge and are not saved.
    pub charges: i32,
    /// Which expiry timer of the charges is the live one. The scheduler cannot
    /// cancel a task, so each first charge bumps this counter and schedules a
    /// task carrying the new value; a task with an older value does nothing.
    pub charges_seq: u64,
    /// The player was sent into a necropolis or catacomb and has not left it.
    pub in_seven_signs_dungeon: bool,
    /// The NCoins of the account (`//primepoints`), loaded at login.
    pub prime_points: i32,
    /// Recommendations received, and how many the player can still give.
    pub rec_have: i32,
    pub rec_left: i32,
    /// When the recommendations were last reset, in Unix milliseconds. This happens daily
    /// at 13:00.
    pub last_recom_date: i64,
    /// The time in the game before this login, see [`Self::online_seconds`].
    pub online_seconds_before_login: i64,
    pub logged_in_at_ms: i64,
    /// Whom the player has recommended since the last reset.
    pub recommended: Vec<i32>,

    // The clan itself is in `World.clans`. These copies are for the packets, which have no
    // access to it.
    pub clan_id: i32,
    pub clan_privs: i32,
    pub clan_leader: bool,
    /// The social rank, shown as a crown over the head. Call [`Self::set_clan_rank`] when
    /// the clan, its level or the noble or hero status changes.
    pub pledge_class: u8,
    /// Until when the player cannot create a new clan. The penalty lasts 10 days.
    pub clan_create_expiry_time: i64,
    /// Until when the player cannot join a clan after leaving one.
    pub clan_join_expiry_time: i64,
    pub create_date: String,
    /// The rank in the clan: 1 is the leader, 9 the academy.
    pub power_grade: i32,
    /// A copy for the packets, updated when the alliance changes.
    pub ally_id: i32,
    /// 1 for an attacker, 2 for a defender, 0 for everyone else.
    ///
    /// It is set for every online member of a registered clan while the siege runs, no
    /// matter where they are.
    pub siege_state: u8,
    /// The castle of that siege, so two sieges at the same time are not mixed up.
    pub siege_side: i32,
    /// The part of the clan: 0 main clan, -1 academy, 100 and 200 royal guards, 1001, 1002,
    /// 2001 and 2002 knight orders.
    pub pledge_type: i32,
    /// The level at which the player joined the academy, 0 if not a member. The clan's
    /// reputation reward for a graduate depends on it.
    pub lvl_joined_academy: i32,
    /// The object id of the other side of an academy sponsorship: the student of a sponsor,
    /// or the sponsor of a student.
    pub apprentice: i32,
    pub sponsor: i32,
    /// Copies for the packets, updated when a crest changes.
    pub clan_crest_id: i32,
    /// The large crest in the clan window.
    pub clan_crest_large_id: i32,
    pub ally_crest_id: i32,

    pub face: i32,
    pub hair_style: i32,
    pub hair_color: i32,

    /// Raised with every cast. A scheduled task of an aborted cast has an old number and
    /// does nothing.
    pub cast_seq: u64,

    /// The player chose to return after death and is revived when the client has loaded the
    /// place (`Appearing`).
    pub pending_revive: bool,
    /// The XP lost by the last death. A resurrection gives a part of it back.
    pub lost_exp_on_death: i64,
    /// A resurrection that waits for the player's answer. The owner also answers for a pet.
    pub revive_request: Option<ReviveRequest>,
    /// A Summon Friend request that waits for the player's answer.
    pub summon_request: Option<SummonRequest>,
    /// The collar that was just used. The effect that summons the pet runs after the cast
    /// and does not get the item, so it reads the collar here and clears it.
    pub pending_pet_collar: Option<i32>,
    /// The object id of the mercenary ticket that waits for the player's answer.
    pub pending_mercenary_ticket: Option<i32>,
    /// The player was teleported and the client has not yet answered with `Appearing`.
    pub teleporting: bool,
    /// The character, the account or the IP address is jailed. It is not saved, but looked
    /// up again at login.
    pub jailed: bool,
    /// The player sits. This is set as soon as the player starts to sit down, but cleared
    /// only when standing up is finished, 2.5 seconds later.
    pub sitting: bool,
    /// The player sells buffs. Other players see it as a package store.
    pub selling_buffs: bool,
    /// The `(skill id, price)` lines of the buff store. They are not saved.
    pub sell_buff_list: Vec<(i32, i64)>,
    /// The GM who last answered the player's petition. The player's rating is saved for
    /// this GM.
    pub last_petition_gm_name: Option<String>,
    /// The GMs who read this player's chat (`//snoop`).
    pub snoop_listeners: Vec<i32>,
    /// The players whose chat this GM reads.
    pub snooped: Vec<i32>,
    /// Whether `/gmlist` hides this GM from normal players. It is set at login.
    pub gm_hidden: bool,
    /// The quest zone the client last selected (`ExSendSelectedQuestZoneID`), -1 for none.
    /// Quest teleports use it. It is not saved.
    pub quest_zone_id: i32,

    /// The shots that are charged, as bits of [`ShotType`]. The next attack or cast uses
    /// them.
    pub charged_shots: u8,
    /// The shots that are used automatically (`RequestAutoSoulShot`). They are not saved.
    pub auto_shots: Vec<i32>,

    /// 0 none, 1 strider, 2 wyvern, 3 great wolf.
    pub mount_type: u8,
    /// The NPC id of the mount, 0 for none. The packets add 1,000,000 to it.
    pub mount_npc_id: i32,
    /// The level of the ridden pet, or the player's level on a wyvern. The mount is slower
    /// if it is 10 or more levels above the rider.
    pub mount_level: i32,
    /// The food of the mount. It goes down every 10 seconds, and at 0 the player has to
    /// dismount.
    pub mount_feed: i32,
    /// The collar of the ridden pet, so its food can be saved when the player dismounts. 0
    /// for a wyvern or a mount from a GM.
    pub mount_collar_object_id: i32,
    /// A `CharInfo` is already scheduled. Further changes within 50 ms go out with it.
    pub char_info_pending: bool,

    /// Refuses all trade requests (`//tradeoff`).
    pub trade_refusal: bool,
    /// The checks a GM may skip, one bit each (`//exceptions`).
    pub cond_overrides: u64,

    /// The kind of private store: 0 none, 1 sell, 3 buy, and others. The lines of the store
    /// are in the `PrivateStore` component.
    pub store_type: u8,

    /// Until this tick, monsters do not attack the player. 0 means no protection. The
    /// player's first action ends it, see
    /// [`crate::config::character::CharacterConfig::player_spawn_protection`].
    pub spawn_protect_end_tick: u64,

    /// Until this tick, monsters do not notice the player, who has just stood up
    /// from a fake death.
    pub stood_up_from_fake_death_until_tick: u64,
}

/// The kinds of shots that can be charged. Each is one bit in [`Player::charged_shots`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShotType {
    Soulshots = 0,
    Spiritshots = 1,
    BlessedSpiritshots = 3,
    /// Doubles the damage of Pumping and Reeling.
    FishSoulshots = 4,
}

impl ShotType {
    pub fn mask(self) -> u8 {
        1 << (self as u8)
    }
}

/// Baron.
const NOBLE_SOCIAL_RANK: u8 = 5;
/// Marquis.
const HERO_SOCIAL_RANK: u8 = 8;

impl Player {
    /// The total time in the game, this login included.
    pub fn online_seconds(&self) -> i64 {
        let this_login_ms = (commons::util::now_millis() - self.logged_in_at_ms).max(0);
        self.online_seconds_before_login + this_login_ms / 1000
    }

    /// The clan id that other players see. While the player holds a cursed weapon, the
    /// clan, the alliance and their crests are hidden.
    pub fn visible_clan_id(&self) -> i32 {
        if self.cursed_weapon_equipped_id != 0 {
            0
        } else {
            self.clan_id
        }
    }

    pub fn visible_clan_crest_id(&self) -> i32 {
        if self.cursed_weapon_equipped_id != 0 {
            0
        } else {
            self.clan_crest_id
        }
    }

    pub fn visible_clan_crest_large_id(&self) -> i32 {
        if self.cursed_weapon_equipped_id != 0 {
            0
        } else {
            self.clan_crest_large_id
        }
    }

    pub fn visible_ally_id(&self) -> i32 {
        if self.cursed_weapon_equipped_id != 0 {
            0
        } else {
            self.ally_id
        }
    }

    pub fn visible_ally_crest_id(&self) -> i32 {
        if self.cursed_weapon_equipped_id != 0 {
            0
        } else {
            self.ally_crest_id
        }
    }

    pub fn is_gm(&self, data: &GameData) -> bool {
        data.admin.is_gm(self.access_level)
    }

    pub fn access_level_def<'a>(&self, data: &'a GameData) -> &'a AccessLevel {
        data.admin.access_level(self.access_level)
    }

    pub fn is_charged_shot(&self, shot: ShotType) -> bool {
        (self.charged_shots & shot.mask()) != 0
    }

    /// Returns whether the shot was not charged before.
    pub fn charge_shot(&mut self, shot: ShotType) -> bool {
        let was = self.is_charged_shot(shot);
        self.charged_shots |= shot.mask();
        !was
    }

    /// Returns whether the shot was charged before.
    pub fn uncharge_shot(&mut self, shot: ShotType) -> bool {
        let was = self.is_charged_shot(shot);
        self.charged_shots &= !shot.mask();
        was
    }

    pub fn is_mounted(&self) -> bool {
        self.mount_type != 0
    }

    pub fn can_override_cond(&self, ordinal: u8) -> bool {
        self.cond_overrides & (1u64 << ordinal) != 0
    }

    /// The rank nobles and heroes have at least, also without a clan.
    pub fn minimum_social_rank(&self) -> u8 {
        if self.is_hero {
            HERO_SOCIAL_RANK
        } else if self.is_noble {
            NOBLE_SOCIAL_RANK
        } else {
            0
        }
    }

    /// Sets the social rank from the rank in the clan (0 without a clan).
    pub fn set_clan_rank(&mut self, clan_rank: u8) {
        self.pledge_class = clan_rank.max(self.minimum_social_rank());
    }

    /// Only a wyvern flies.
    pub fn is_flying(&self) -> bool {
        self.mount_type == 2
    }
}

/// The current HP, MP and CP of a saved character.
#[derive(Debug, Clone, Copy)]
pub struct SavedPoints {
    pub hp: f64,
    pub mp: f64,
    pub cp: f64,
}

/// All components of a player who is not in the world yet. It is built from the database at
/// character selection, and `EnterWorld` spawns it.
#[derive(Debug, Clone)]
pub struct PlayerData {
    pub player: Player,
    pub position: Position,
    pub region: RegionCell,
    pub vitals: Vitals,
    pub player_vitals: PlayerVitals,
    pub base_stats: BaseStats,
    pub speeds: Speeds,
    pub collision: Collision,
    pub combat: CombatStats,
    /// Active buffs/debuffs. At character load this holds only the restored
    /// armor-conditioned passives (`conditioned_passive_buffs`); timed buffs
    /// aren't persisted yet.
    pub buffs: Buffs,
    /// The stat changes of all active buffs and passive skills.
    pub stat_modifiers: StatModifiers,
    pub inventory: Inventory,
    pub warehouse: inventory::Warehouse,
    pub freight: inventory::Freight,
    pub skills: SkillBook,
    /// The enchant level of each enchanted skill, by skill id.
    pub skill_enchants: components::skills::SkillEnchants,
    /// Worn henna dyes (`character_hennas`); their stat bonus is already folded
    /// into `base_stats`.
    pub henna: components::skills::HennaSlots,
    /// Registered crafting recipes (`character_recipebook`), split by book.
    pub recipe_book: components::commerce::RecipeBook,
    /// The `character_variables` rows.
    pub variables: components::player::PlayerVariables,
    /// The saved pets, by the object id of their collar.
    pub pets: components::summons::PlayerPets,
    /// The servitor that was out at logout (`character_summons`).
    pub summons: components::summons::PlayerSummons,
    pub pet_inventory: inventory::PetInventory,
    pub shortcuts: Shortcuts,
    pub macros: Macros,
    pub friends: components::social::Friends,
    pub quests: components::social::Quests,
    /// Live skill-reuse cooldowns. Empty out of `from_char`; the real select
    /// path fills it from the DB via [`PlayerData::restore_reuses`].
    pub reuses: Reuses,
    /// The saved buffs. A buff can only be put on a character in the world, so
    /// `skills::effects::restore_persisted_buffs` applies them after the spawn.
    pub pending_buffs: Vec<crate::db::SkillBuffRow>,
    /// Saved skills that the character is not entitled to (`SkillCheckEnable`). The login
    /// reports them. They are only removed if `SkillCheckRemove` is on, but they are listed
    /// here in any case.
    pub illegal_skills: Vec<(i32, i32)>,
    /// The HP, MP and CP at the logout. They are set last, because buffs and passive skills
    /// raise the maximum.
    pub saved_points: SavedPoints,
}

/// All components of a player, borrowed for the packets. Use [`Self::of_world`] for a
/// player in the world and `PlayerData::view` before the spawn.
pub struct PlayerView<'a> {
    pub p: &'a Player,
    pub pos: &'a Position,
    pub vitals: &'a Vitals,
    pub pvitals: &'a PlayerVitals,
    pub base: &'a BaseStats,
    pub speeds: &'a Speeds,
    pub collision: &'a Collision,
    pub combat: &'a CombatStats,
    pub inventory: &'a Inventory,
    /// Runtime PvP flag (0/1/2) for the SOCIAL block; 0 pre-spawn.
    pub pvp_flag: u8,
    pub in_matching_room: bool,
    /// Passive-skill stat modifiers, for storage-capacity finalizers
    /// (`Stat::InventoryNormal`/`StoragePrivate`/`TradeSell`/`TradeBuy`) that
    /// packet builders need but that don't have their own finalized field.
    pub mods: &'a StatModifiers,
    pub skills: &'a SkillBook,
    /// The level of the cursed weapon the player holds, 0 for none.
    pub cursed_weapon_level: u8,
    /// The player is in water. [`Self::of`] cannot know this and always says `false`.
    pub in_water: bool,
}

impl<'a> PlayerView<'a> {
    pub fn of(objects: &'a crate::store::EntityStore, object_id: i32) -> Option<Self> {
        Some(Self {
            p: objects.get_component::<Player>(&object_id)?,
            pos: objects.get_component::<Position>(&object_id)?,
            vitals: objects.get_component::<Vitals>(&object_id)?,
            pvitals: objects.get_component::<PlayerVitals>(&object_id)?,
            base: objects.get_component::<BaseStats>(&object_id)?,
            speeds: objects.get_component::<Speeds>(&object_id)?,
            collision: objects.get_component::<Collision>(&object_id)?,
            combat: objects.get_component::<CombatStats>(&object_id)?,
            inventory: objects.get_component::<Inventory>(&object_id)?,
            pvp_flag: objects
                .get_component::<components::combat::PvpState>(&object_id)
                .map_or(0, |s| s.flag),
            in_matching_room: objects
                .has_component::<components::social::InMatchingRoom>(&object_id),
            // Zones live on `World`; `of_world` fills this in.
            in_water: false,
            mods: objects.get_component::<StatModifiers>(&object_id)?,
            skills: objects.get_component::<SkillBook>(&object_id)?,
            cursed_weapon_level: 0,
        })
    }

    /// Like [`Self::of`], but also fills in what only the world knows: the level of the
    /// cursed weapon and whether the player is in water.
    pub fn of_world(world: &'a crate::world::World, object_id: i32) -> Option<Self> {
        let mut v = Self::of(&world.objects, object_id)?;
        let equipped = v.p.cursed_weapon_equipped_id;
        if equipped != 0 {
            v.cursed_weapon_level = world
                .cursed_weapons
                .iter()
                .find(|c| c.item_id == equipped)
                .map(|c| c.level() as u8)
                .unwrap_or(0);
        }
        v.in_water = crate::game_loop::space::position::is_in_water(world, object_id);
        Some(v)
    }
}

impl PlayerData {
    pub fn view(&self) -> PlayerView<'_> {
        PlayerView {
            p: &self.player,
            pos: &self.position,
            vitals: &self.vitals,
            pvitals: &self.player_vitals,
            base: &self.base_stats,
            speeds: &self.speeds,
            collision: &self.collision,
            combat: &self.combat,
            inventory: &self.inventory,
            pvp_flag: 0,
            in_matching_room: false,
            // No world yet at bundle-build time; the enter-world UserInfo goes
            // through `of_world`.
            in_water: false,
            mods: &self.stat_modifiers,
            skills: &self.skills,
            cursed_weapon_level: 0,
        }
    }
}

impl Player {
    /// Fraction of the way through the current level (for XP-bar display).
    pub fn exp_percent(&self, data: &GameData) -> f64 {
        let base = data.experience.exp_for_level(self.level);
        let next = data.experience.exp_for_level(self.level + 1);
        if next - base <= 0 {
            0.0
        } else {
            (self.exp - base) as f64 / (next - base) as f64
        }
    }
}
