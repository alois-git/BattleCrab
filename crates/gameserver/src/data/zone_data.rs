//! The zones of the world (`data/zones/*.xml`): areas with a rule or an effect of their
//! own, such as towns, sieges, water or lava.
//!
//! To find the zones at a point quickly, the map is divided into squares of 32768 units,
//! the size of one map tile. Each square lists the zones that touch it, and only those are
//! checked.

use quick_xml::events::Event;
use tracing::info;

use super::spawn_data::Territory;
use crate::data::xml;
use crate::data::xml::{attr_i32, attr_str};

/// The zone squares have the size of a map tile and not of the smaller squares used for
/// visibility (`World::REGION_SHIFT`).
const ZONE_SHIFT: i32 = 15;

/// The kinds of zones that the server knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ZoneKind {
    Peace,
    Water,
    NoRestart,
    /// A player on a wyvern cannot get off here.
    NoLanding,
    /// An arena: players can attack each other freely and are not flagged for it.
    Pvp,
    /// One of the 22 Olympiad stadiums. It is also a PvP zone in which nobody can restart,
    /// land a wyvern or summon a friend. Only fighters, observers and GMs may stay in it.
    OlympiadStadium,
    /// The battlefield of a castle, or of a clan hall won in a siege. It only counts while
    /// the siege in [`Zone::castle_id`] is running.
    Siege,
    /// Casts skills on the players inside from time to time, such as the poison in the Sea
    /// of Spores or the buffs at the Hot Springs. See [`Zone::effect`].
    Effect,
    /// Takes HP or MP from everyone inside from time to time, such as lava. The traps of a
    /// castle only work during its siege.
    Damage,
    /// Slows players down.
    Swamp,
    /// An area that only a script uses, by its id.
    Script,
    /// Where players can fish.
    Fishing,
    /// The inside of a clan hall. Its owners recover faster here, and others can be thrown
    /// out.
    ClanHall,
    /// `SiegableHallZone`: one of the six clan halls won in a siege.
    SiegableHall,
    /// The Monster Race Track. Everyone inside gets the packets of the race.
    DerbyTrack,
    /// The prison for players that a GM has jailed. A jailed player who leaves it is
    /// brought back.
    Jail,
    /// Where an attacking clan may place its headquarters during a siege.
    /// [`Zone::castle_id`] is the castle.
    Hq,
    /// The area whose shops pay taxes to a castle, which is in [`Zone::castle_id`].
    Tax,
    /// `TownZone`: a town. [`Zone::castle_id`] is the castle that taxes it.
    Town,
    /// The part of a castle that the mass gatekeeper empties. Everyone inside is moved to
    /// one of its `<spawn>` points.
    ResidenceTeleport,
    /// The parts of Bandit Stronghold and Wild Beast Reserve that a teleporter empties.
    /// Everyone inside is moved to one of its `<spawn>` points. [`Zone::clan_hall_id`] is
    /// the hall.
    HallTeleport,
    /// The grounds of a castle. The water of a moat is not treated like the open sea here:
    /// moving still uses geodata and pathfinding.
    Castle,
    /// A zone that forbids certain things, such as dropping items. [`Zone::condition`] says
    /// what.
    Condition,
    /// The mother trees, such as the one in the Elven Village. HP and MP recover faster
    /// here.
    MotherTree,
    /// A festival hall, the Dimensional Rift or the Four Sepulchers: a player who dies here
    /// drops no items, nobody can be summoned, and everyone outside the own party is an enemy.
    SevenSigns,
    /// Nobody can open a private store, a manufacture store or a buff shop here.
    NoStore,
    /// Summon Friend and similar skills do not work into or out of this area.
    NoSummonFriend,
    /// Where a player on a wyvern is low enough to end the transformation.
    /// [`ZoneKind::NoLanding`] is about getting off the wyvern instead.
    Landing,
}

impl ZoneKind {
    /// Bit in a [`ZoneData::mask_at`] / `ZoneFlags` membership mask.
    pub fn bit(self) -> u8 {
        match self {
            ZoneKind::Peace => 1,
            ZoneKind::Water => 2,
            ZoneKind::NoRestart => 4,
            ZoneKind::Pvp => 8,
            ZoneKind::OlympiadStadium => ZoneKind::Pvp.bit() | ZoneKind::NoRestart.bit(),
            ZoneKind::Siege => 16,
            // Nothing reads this bit at the moment.
            ZoneKind::Effect => 32,
            ZoneKind::Damage => 64,
            // Scripts look these zones up by id, so they need no bit.
            ZoneKind::Script => 0,
            // Slows the movement.
            ZoneKind::Swamp => 128,
            // Looked up when needed, so it has no bit.
            ZoneKind::Fishing => 0,
            // This zone is looked up when needed and has no bit.
            ZoneKind::NoLanding => 0,
            // These zones are looked up when needed and have no bit. All eight bits of the
            // mask are taken.
            ZoneKind::MotherTree
            | ZoneKind::SevenSigns
            | ZoneKind::NoStore
            | ZoneKind::NoSummonFriend
            | ZoneKind::Landing => 0,
            // Queried by geometry (`clan_hall_at`), no membership bit.
            ZoneKind::ClanHall => 0,
            ZoneKind::SiegableHall => 0,
            // Queried by geometry (`zones_at`), no membership bit (u8 mask full).
            ZoneKind::DerbyTrack => 0,
            // Queried by geometry (`jail_zone_at`), no membership bit (mask full).
            ZoneKind::Jail => 0,
            // Queried by geometry (`residence_teleport_zone`), no bit (mask full).
            ZoneKind::ResidenceTeleport => 0,
            // Queried by geometry (`hall_teleport_zone`), no bit (mask full).
            ZoneKind::HallTeleport => 0,
            // Queried by geometry (`hq_castle_at`), no membership bit (mask full).
            ZoneKind::Hq => 0,
            ZoneKind::Town => 0,
            // Queried by geometry (`tax_castle_at`), no bit (mask full).
            ZoneKind::Tax => 0,
            // Queried by geometry (`in_castle_zone`), no bit (mask full).
            ZoneKind::Castle => 0,
            // Queried by geometry (`no_item_drop_at`), no bit (mask full).
            ZoneKind::Condition => 0,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Zone {
    /// The id from the file, by which scripts find the zone: 12012 is Queen Ant's lair. 0
    /// if the file has none.
    pub id: i32,
    pub name: String,
    pub kind: ZoneKind,
    pub territory: Territory,
    /// `<stat name="castleId">` for `SiegeZone`s; 0 otherwise.
    pub castle_id: i32,
    /// `<stat name="clanHallId">` for `ClanHallZone`s; 0 otherwise.
    pub clan_hall_id: i32,
    /// The number of the town, for a town zone. Otherwise 0.
    pub town_id: i32,
    /// `EffectZone` parameters; `None` for every other kind.
    pub effect: Option<EffectZoneParams>,
    /// `DamageZone` parameters; `None` for every other kind.
    pub damage: Option<DamageZoneParams>,
    /// `SwampZone` move-speed multiplier; `None` for every other kind.
    pub swamp: Option<SwampZoneParams>,
    /// `ConditionZone` flags; `None` for every other kind.
    pub condition: Option<ConditionZoneParams>,
    /// `MotherTreeZone` parameters; `None` for every other kind.
    pub mother_tree: Option<MotherTreeParams>,
    /// `NoRestartZone` parameters; `None` for every other kind.
    pub no_restart: Option<NoRestartParams>,
}

/// When a player who logged out in this zone may log in again at the same place. In all
/// other cases the player wakes up in town. With `server_start_grace_seconds` 0 the player
/// always does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct NoRestartParams {
    /// `restartTime`: for this long after a server start, everyone may come back once.
    pub server_start_grace_seconds: u32,
    /// `restartAllowedTime`: how long after the logout the player may come back.
    pub return_timeout_seconds: u32,
}

/// The faster recovery at a mother tree, and the messages for entering and leaving it.
/// `affectedRace` in the file is ignored, so all races recover faster.
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct MotherTreeParams {
    pub hp_regen_bonus: i32,
    pub mp_regen_bonus: i32,
    /// `enterMsgId` / `leaveMsgId`; 0 when the zone declares none.
    pub enter_msg_id: i32,
    pub leave_msg_id: i32,
}

/// What a [`ZoneKind::Condition`] zone forbids. If the file says nothing, it forbids
/// nothing.
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct ConditionZoneParams {
    /// Items cannot be dropped here.
    pub no_item_drop: bool,
    /// Not used, because Interlude has no bookmarks.
    pub no_bookmark: bool,
}

/// The values of a damage zone. `damageHPPerSec` is 200 unless the file has another value.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DamageZoneParams {
    pub hp_per_tick: i32,
    pub mp_per_tick: i32,
    /// The time in ms before the first tick.
    pub initial_delay: i32,
    /// The time in ms between two ticks. The default is 5000.
    pub reuse: i32,
    pub enabled: bool,
    /// The castle that the trap belongs to. It only works during that castle's siege, and
    /// never against the defenders.
    pub castle_id: i32,
}

/// The factor for the speed. The default is 0.5.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SwampZoneParams {
    pub move_bonus: f64,
    pub enabled: bool,
    pub castle_id: i32,
    /// `eventId`: the client emitter (`OnEventTrigger`) switched on while a
    /// player is slowed by the zone, 0 for none. The castle traps carry one.
    pub event_id: i32,
}

/// The values of an effect zone. By default it always works (chance 100), without a delay
/// and every 30 seconds.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EffectZoneParams {
    /// The skills and their levels (`id-lvl;id-lvl;`). All are cast together.
    pub skills: Vec<(i32, i32)>,
    /// The chance for each creature each time. It is rolled once for all skills.
    pub chance: i32,
    /// `initialDelay` (ms) before the zone's first tick.
    pub initial_delay: i32,
    /// `reuse` (ms) between ticks.
    pub reuse: i32,
    /// Whether the zone works from the start. Otherwise something must turn it on, such as
    /// a siege.
    pub enabled: bool,
    /// Whether the zone casts on players. A zone for `Npc` only casts on nobody, because
    /// the skills only ever work on players.
    pub casts_on_players: bool,
    /// Whether a creature loses the zone's effects when it leaves.
    pub remove_effects_on_exit: bool,
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct ZoneData {
    pub zones: Vec<Zone>,
    /// The zones in each square of the map, as indexes into `zones`.
    grid: std::collections::HashMap<(i32, i32), Vec<u32>>,
    /// Where the players in a castle are moved to by the mass gatekeeper, by castle id.
    residence_teleport_spawns: std::collections::HashMap<i32, Vec<(i32, i32, i32)>>,
    /// By hall id and `residenceZoneId`: the index of the zone in `zones`, and its
    /// `<spawn>` points.
    hall_teleports: std::collections::HashMap<(i32, i32), (usize, Vec<(i32, i32, i32)>)>,
}

impl ZoneData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let mut zones = Vec::new();
        let mut residence_teleport_spawns = std::collections::HashMap::new();
        let mut hall_teleports = std::collections::HashMap::new();
        for (file, kind) in [
            ("peace.xml", ZoneKind::Peace),
            ("water.xml", ZoneKind::Water),
            ("custom_water.xml", ZoneKind::Water),
            ("fishing.xml", ZoneKind::Fishing),
            ("no_restart.xml", ZoneKind::NoRestart),
            // Where the rider of a wyvern cannot dismount.
            ("no_landing.xml", ZoneKind::NoLanding),
            // The arenas.
            ("pvp.xml", ZoneKind::Pvp),
            ("ctf_event_zone.xml", ZoneKind::Pvp),
            // The battlefields of the castles. `castleId` says which castle.
            ("castle_siege.xml", ZoneKind::Siege),
            // Files with several kinds of zones. The parser reads the `type` of each zone,
            // and the kind here is only used if there is none.
            ("effect.xml", ZoneKind::Effect),
            ("devil_isle.xml", ZoneKind::Effect),
            ("zone.xml", ZoneKind::Effect),
            // Zones that only scripts use. They must be loaded, or `by_id` cannot find
            // them.
            ("custom_script.xml", ZoneKind::Script),
            // The lairs of the grand bosses.
            ("custom_boss.xml", ZoneKind::Script),
            ("dummy.xml", ZoneKind::Script),
            ("damage.xml", ZoneKind::Damage),
            ("castle_trap.xml", ZoneKind::Damage),
            ("swamp.xml", ZoneKind::Swamp),
            // The clan halls. `clanHallId` says which hall.
            ("clan_hall.xml", ZoneKind::ClanHall),
            // The prison.
            ("gm_room.xml", ZoneKind::Jail),
            // The part of each castle that the mass gatekeeper empties.
            ("castle_teleport.xml", ZoneKind::ResidenceTeleport),
            // The land of each castle, where shops pay their tax to it (`domainId`).
            ("tax.xml", ZoneKind::Tax),
            // The towns; `taxById` names the castle that taxes them.
            ("custom_town.xml", ZoneKind::Town),
            // Where an attacking clan may place its headquarters.
            ("castle_hq.xml", ZoneKind::Hq),
            // The grounds of each castle. Its `<spawn>` points are not used.
            ("castle_hall.xml", ZoneKind::Castle),
            // Where items cannot be dropped, such as on some bridges. `no_bookmark.xml` is
            // not loaded, because Interlude has no bookmarks.
            ("no_drop_item.xml", ZoneKind::Condition),
            // The catacombs and necropolises: their mother trees, peace zones and zones
            // where nobody can restart.
            ("ssq.xml", ZoneKind::MotherTree),
            ("seven_signs_area.xml", ZoneKind::SevenSigns),
            // The areas where new characters arrive.
            ("start_peace.xml", ZoneKind::Peace),
            ("elven_mother_tree.xml", ZoneKind::MotherTree),
            ("custom_no_store.xml", ZoneKind::NoStore),
            ("no_summon_friend.xml", ZoneKind::NoSummonFriend),
            // The 22 Olympiad stadiums.
            ("olympiad_stadium.xml", ZoneKind::OlympiadStadium),
            // The battlefields and headquarters of the clan halls won in a siege.
            ("clan_hall_siege.xml", ZoneKind::Siege),
            ("clan_hall_hq.xml", ZoneKind::Hq),
            // The restart territories of the flag-war halls.
            ("clanhall_teleport.xml", ZoneKind::HallTeleport),
        ] {
            let before = zones.len();
            parse_file(
                &format!("{file_path}data/zones/{file}"),
                kind,
                &mut zones,
                &mut residence_teleport_spawns,
                &mut hall_teleports,
            );
            // Only keep the script zones of these files. They also contain other kinds. A
            // siege zone without a castle, for example, would let players die there without
            // losing XP.
            if kind == ZoneKind::Script {
                let kept: Vec<Zone> = zones
                    .split_off(before)
                    .into_iter()
                    .filter(|z| z.kind == ZoneKind::Script)
                    .collect();
                zones.extend(kept);
            }
        }
        let mut data = Self {
            zones,
            grid: Default::default(),
            residence_teleport_spawns,
            hall_teleports,
        };
        data.build_grid();
        let effects = data
            .zones
            .iter()
            .filter(|z| z.kind == ZoneKind::Effect)
            .count();
        info!(
            "ZoneData: Loaded {} zones ({effects} effect).",
            data.zones.len()
        );
        data
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Test/synthetic hook: register a zone directly and re-index.
    pub fn insert(&mut self, zone: Zone) {
        self.zones.push(zone);
        self.build_grid();
    }

    /// Every zone goes into each square it touches.
    fn build_grid(&mut self) {
        self.grid.clear();
        for (i, zone) in self.zones.iter().enumerate() {
            let (x1, x2, y1, y2) = zone.territory.bounds();
            for cx in (x1 >> ZONE_SHIFT)..=(x2 >> ZONE_SHIFT) {
                for cy in (y1 >> ZONE_SHIFT)..=(y2 >> ZONE_SHIFT) {
                    self.grid.entry((cx, cy)).or_default().push(i as u32);
                }
            }
        }
    }

    /// All zones that contain the point.
    pub fn zones_at(&self, x: i32, y: i32, z: i32) -> impl Iterator<Item = &Zone> {
        self.grid
            .get(&(x >> ZONE_SHIFT, y >> ZONE_SHIFT))
            .into_iter()
            .flatten()
            .map(|&i| &self.zones[i as usize])
            .filter(move |zn| {
                z >= zn.territory.min_z && z <= zn.territory.max_z && zn.territory.contains_2d(x, y)
            })
    }

    /// All zones that contain the point, whatever its height.
    pub fn zones_at_2d(&self, x: i32, y: i32) -> impl Iterator<Item = &Zone> {
        self.grid
            .get(&(x >> ZONE_SHIFT, y >> ZONE_SHIFT))
            .into_iter()
            .flatten()
            .map(|&i| &self.zones[i as usize])
            .filter(move |zn| zn.territory.contains_2d(x, y))
    }

    /// Indices (into [`Self::zones`]) of every zone containing the point.
    /// The effect-zone tick needs the index, not just the zone, so it can key
    /// each zone's own reuse timer.
    pub fn zone_indices_at(&self, x: i32, y: i32, z: i32) -> impl Iterator<Item = usize> + '_ {
        self.grid
            .get(&(x >> ZONE_SHIFT, y >> ZONE_SHIFT))
            .into_iter()
            .flatten()
            .map(|&i| i as usize)
            .filter(move |&i| {
                let zn = &self.zones[i];
                z >= zn.territory.min_z && z <= zn.territory.max_z && zn.territory.contains_2d(x, y)
            })
    }

    /// The bits of all kinds of zones at a point. `revalidate_zones` compares them with the
    /// last ones.
    pub fn mask_at(&self, x: i32, y: i32, z: i32) -> u8 {
        self.zones_at(x, y, z).fold(0, |m, zn| m | zn.kind.bit())
    }

    /// The castle whose battlefield covers the point.
    pub fn siege_castle_at(&self, x: i32, y: i32, z: i32) -> Option<i32> {
        self.zones_at(x, y, z)
            .find(|zn| zn.kind == ZoneKind::Siege && zn.castle_id > 0)
            .map(|zn| zn.castle_id)
    }

    /// The clan hall whose battlefield covers the point.
    pub fn siege_hall_at(&self, x: i32, y: i32, z: i32) -> Option<i32> {
        self.zones_at(x, y, z)
            .find(|zn| zn.kind == ZoneKind::Siege && zn.castle_id == 0 && zn.clan_hall_id > 0)
            .map(|zn| zn.clan_hall_id)
    }

    /// A siegable hall's battlefield zone.
    pub fn hall_siege_zone(&self, hall_id: i32) -> Option<&Zone> {
        self.zones.iter().find(|zn| {
            zn.kind == ZoneKind::Siege && zn.castle_id == 0 && zn.clan_hall_id == hall_id
        })
    }

    /// A siegable hall's residence zone (`SiegableHallZone` in `clan_hall.xml`).
    pub fn siegable_hall_zone(&self, hall_id: i32) -> Option<&Zone> {
        self.zones
            .iter()
            .find(|zn| zn.kind == ZoneKind::SiegableHall && zn.clan_hall_id == hall_id)
    }

    /// The castle whose battlefield covers the point, or else the nearest one. The distance
    /// ignores the height and goes to the nearest corner of the battlefield. NPCs use this
    /// to find their castle.
    ///
    /// Battlefields without a castle are skipped.
    pub fn nearest_castle_at(&self, x: i32, y: i32, z: i32) -> Option<i32> {
        if let Some(id) = self.siege_castle_at(x, y, z) {
            return Some(id);
        }
        self.zones
            .iter()
            .filter(|zn| zn.kind == ZoneKind::Siege && zn.castle_id > 0)
            .min_by(|a, b| {
                a.territory
                    .distance_to_zone_2d(x, y)
                    .total_cmp(&b.territory.distance_to_zone_2d(x, y))
            })
            .map(|zn| zn.castle_id)
    }

    /// The part of the castle that the mass gatekeeper empties.
    pub fn residence_teleport_zone(&self, castle_id: i32) -> Option<&Zone> {
        self.zones
            .iter()
            .find(|zn| zn.kind == ZoneKind::ResidenceTeleport && zn.castle_id == castle_id)
    }

    /// A flag-war hall's `ResidenceHallTeleportZone` number `index` and its
    /// `<spawn>` points.
    pub fn hall_teleport_zone(
        &self,
        hall_id: i32,
        index: i32,
    ) -> Option<(&Zone, &[(i32, i32, i32)])> {
        let (zone, spawns) = self.hall_teleports.get(&(hall_id, index))?;
        Some((self.zones.get(*zone)?, spawns.as_slice()))
    }

    /// Where the players are moved to. The caller chooses one at random.
    pub fn residence_teleport_spawns(&self, castle_id: i32) -> &[(i32, i32, i32)] {
        self.residence_teleport_spawns
            .get(&castle_id)
            .map_or(&[][..], |v| v.as_slice())
    }

    /// The clan hall that contains the point.
    pub fn clan_hall_at(&self, x: i32, y: i32, z: i32) -> Option<i32> {
        self.zones_at(x, y, z)
            .find(|zn| zn.kind == ZoneKind::ClanHall)
            .map(|zn| zn.clan_hall_id)
    }

    /// The clan halls of this kind that are closer than `range`.
    pub fn clan_halls_near(&self, kind: ZoneKind, x: i32, y: i32, range: f64) -> Vec<i32> {
        self.zones
            .iter()
            .filter(|zn| zn.kind == kind && zn.territory.distance_to_zone_2d(x, y) < range)
            .map(|zn| zn.clan_hall_id)
            .collect()
    }

    /// Whether the point is on the grounds of a castle. A moat there still slows players
    /// down, but geodata and pathfinding stay on.
    pub fn in_castle_zone(&self, x: i32, y: i32, z: i32) -> bool {
        self.zones_at(x, y, z).any(|zn| zn.kind == ZoneKind::Castle)
    }

    /// The castle whose grounds contain the point.
    pub fn castle_zone_at(&self, x: i32, y: i32, z: i32) -> Option<i32> {
        self.zones_at(x, y, z)
            .find(|zn| zn.kind == ZoneKind::Castle && zn.castle_id > 0)
            .map(|zn| zn.castle_id)
    }

    /// Whether a player on a wyvern cannot get off here.
    pub fn in_no_landing_zone(&self, x: i32, y: i32, z: i32) -> bool {
        self.zones_at(x, y, z)
            .any(|zn| matches!(zn.kind, ZoneKind::NoLanding | ZoneKind::OlympiadStadium))
    }

    /// Whether the point is in the prison.
    pub fn in_jail_zone(&self, x: i32, y: i32, z: i32) -> bool {
        self.zones_at(x, y, z).any(|zn| zn.kind == ZoneKind::Jail)
    }

    /// The town at this point.
    pub fn town_at(&self, x: i32, y: i32, z: i32) -> Option<&Zone> {
        self.zones_at(x, y, z).find(|zn| zn.kind == ZoneKind::Town)
    }

    /// The castle that taxes the shops at this point. Most of the map has none.
    pub fn tax_castle_at(&self, x: i32, y: i32, z: i32) -> Option<i32> {
        self.zones_at(x, y, z)
            .find(|zn| zn.kind == ZoneKind::Tax)
            .map(|zn| zn.castle_id)
    }

    /// The mother tree that covers the point.
    pub fn mother_tree_at(&self, x: i32, y: i32, z: i32) -> Option<&MotherTreeParams> {
        self.zones_at(x, y, z)
            .find(|zn| zn.kind == ZoneKind::MotherTree)
            .and_then(|zn| zn.mother_tree.as_ref())
    }

    /// Whether no store can be opened here.
    pub fn in_no_store_zone(&self, x: i32, y: i32, z: i32) -> bool {
        self.zones_at(x, y, z)
            .any(|zn| zn.kind == ZoneKind::NoStore)
    }

    /// Whether `(x, y, z)` is inside an Olympiad stadium.
    pub fn in_olympiad_stadium(&self, x: i32, y: i32, z: i32) -> bool {
        self.zones_at(x, y, z)
            .any(|zn| zn.kind == ZoneKind::OlympiadStadium)
    }

    /// Whether nobody can be summoned from or to this point.
    pub fn in_no_summon_friend_zone(&self, x: i32, y: i32, z: i32) -> bool {
        self.zones_at(x, y, z).any(|zn| {
            matches!(
                zn.kind,
                ZoneKind::NoSummonFriend | ZoneKind::OlympiadStadium | ZoneKind::SevenSigns
            )
        })
    }

    pub fn in_seven_signs_zone(&self, x: i32, y: i32, z: i32) -> bool {
        self.zones_at(x, y, z)
            .any(|zn| zn.kind == ZoneKind::SevenSigns)
    }

    /// Whether a player on a wyvern can end the transformation here.
    pub fn in_landing_zone(&self, x: i32, y: i32, z: i32) -> bool {
        self.zones_at(x, y, z)
            .any(|zn| zn.kind == ZoneKind::Landing)
    }

    /// Whether a clan can place its headquarters here, in a siege of a castle or a clan
    /// hall.
    pub fn in_hq_zone(&self, x: i32, y: i32, z: i32) -> bool {
        self.zones_at(x, y, z).any(|zn| zn.kind == ZoneKind::Hq)
    }

    pub fn hq_castle_at(&self, x: i32, y: i32, z: i32) -> Option<i32> {
        self.zones_at(x, y, z)
            .find(|zn| zn.kind == ZoneKind::Hq)
            .map(|zn| zn.castle_id)
    }

    /// Whether items cannot be dropped here.
    pub fn no_item_drop_at(&self, x: i32, y: i32, z: i32) -> bool {
        self.zones_at(x, y, z)
            .any(|zn| zn.condition.is_some_and(|c| c.no_item_drop))
    }
}

/// The kind for a `type` in the file, or `None` if the server does not know it.
fn kind_from_type(ty: &str) -> Option<ZoneKind> {
    Some(match ty {
        "PeaceZone" => ZoneKind::Peace,
        "NoLandingZone" => ZoneKind::NoLanding,
        "WaterZone" => ZoneKind::Water,
        "FishingZone" => ZoneKind::Fishing,
        "NoRestartZone" => ZoneKind::NoRestart,
        "ArenaZone" => ZoneKind::Pvp,
        "OlympiadStadiumZone" => ZoneKind::OlympiadStadium,
        "SiegeZone" => ZoneKind::Siege,
        "EffectZone" => ZoneKind::Effect,
        "DamageZone" => ZoneKind::Damage,
        "SwampZone" => ZoneKind::Swamp,
        // Zones that only scripts use, by id.
        "ScriptZone" => ZoneKind::Script,
        // The lairs of the grand bosses are plain areas for their scripts. Rules about who
        // may enter or is thrown out are not applied.
        "BossZone" => ZoneKind::Script,
        "ClanHallZone" => ZoneKind::ClanHall,
        "SiegableHallZone" => ZoneKind::SiegableHall,
        "DerbyTrackZone" => ZoneKind::DerbyTrack,
        "JailZone" => ZoneKind::Jail,
        "ResidenceTeleportZone" => ZoneKind::ResidenceTeleport,
        "ResidenceHallTeleportZone" => ZoneKind::HallTeleport,
        "CastleZone" => ZoneKind::Castle,
        "TaxZone" => ZoneKind::Tax,
        "TownZone" => ZoneKind::Town,
        "HqZone" => ZoneKind::Hq,
        "ConditionZone" => ZoneKind::Condition,
        "MotherTreeZone" => ZoneKind::MotherTree,
        "SevenSignsZone" => ZoneKind::SevenSigns,
        "NoStoreZone" => ZoneKind::NoStore,
        "NoSummonFriendZone" => ZoneKind::NoSummonFriend,
        "LandingZone" => ZoneKind::Landing,
        _ => return None,
    })
}

/// Reads `4150-7;4148-1;` as `[(4150, 7), (4148, 1)]`.
fn parse_skill_id_lvl(raw: &str) -> Vec<(i32, i32)> {
    raw.split(';')
        .filter_map(|pair| {
            let (id, lvl) = pair.trim().split_once('-')?;
            Some((id.trim().parse().ok()?, lvl.trim().parse().ok()?))
        })
        .collect()
}

/// `default_kind` is the filename-derived fallback for files that predate
/// per-zone `type=` parsing; a zone's own `type=` attribute always wins.
fn parse_file(
    path: &str,
    kind: ZoneKind,
    out: &mut Vec<Zone>,
    spawns_out: &mut std::collections::HashMap<i32, Vec<(i32, i32, i32)>>,
    hall_teleports_out: &mut std::collections::HashMap<(i32, i32), (usize, Vec<(i32, i32, i32)>)>,
) {
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };

    struct Pending {
        id: i32,
        name: String,
        shape: String,
        min_z: i32,
        max_z: i32,
        rad: Option<i32>,
        xs: Vec<i32>,
        ys: Vec<i32>,
        castle_id: i32,
        clan_hall_id: i32,
        town_id: i32,
        residence_zone_id: i32,
        kind: ZoneKind,
        skills: Vec<(i32, i32)>,
        chance: i32,
        initial_delay: i32,
        reuse: i32,
        enabled: bool,
        casts_on_players: bool,
        remove_effects_on_exit: bool,
        dmg_hp: i32,
        dmg_mp: i32,
        move_bonus: f64,
        event_id: i32,
        spawns: Vec<(i32, i32, i32)>,
        no_item_drop: bool,
        no_bookmark: bool,
        hp_regen_bonus: i32,
        mp_regen_bonus: i32,
        enter_msg_id: i32,
        leave_msg_id: i32,
        no_restart: NoRestartParams,
    }
    let mut cur: Option<Pending> = None;

    for event in xml::events(&content) {
        let e = match event {
            Event::Start(e) | Event::Empty(e) => e,
            Event::End(e) => {
                if e.name().as_ref() == "zone"
                    && let Some(p) = cur.take()
                    && let Some(form) =
                        super::spawn_data::build_zone_form(&p.shape, p.xs, p.ys, p.rad)
                {
                    let effect = (p.kind == ZoneKind::Effect).then_some(EffectZoneParams {
                        skills: p.skills,
                        chance: p.chance,
                        initial_delay: p.initial_delay,
                        reuse: p.reuse,
                        enabled: p.enabled,
                        casts_on_players: p.casts_on_players,
                        remove_effects_on_exit: p.remove_effects_on_exit,
                    });
                    let damage = (p.kind == ZoneKind::Damage).then_some(DamageZoneParams {
                        hp_per_tick: p.dmg_hp,
                        mp_per_tick: p.dmg_mp,
                        initial_delay: p.initial_delay,
                        // The default is 5000 ms here and not the 30000 ms of an effect
                        // zone.
                        reuse: if p.reuse == 30_000 { 5_000 } else { p.reuse },
                        enabled: p.enabled,
                        castle_id: p.castle_id,
                    });
                    let swamp = (p.kind == ZoneKind::Swamp).then_some(SwampZoneParams {
                        move_bonus: p.move_bonus,
                        enabled: p.enabled,
                        castle_id: p.castle_id,
                        event_id: p.event_id,
                    });
                    let condition =
                        (p.kind == ZoneKind::Condition).then_some(ConditionZoneParams {
                            no_item_drop: p.no_item_drop,
                            no_bookmark: p.no_bookmark,
                        });
                    let mother_tree =
                        (p.kind == ZoneKind::MotherTree).then_some(MotherTreeParams {
                            hp_regen_bonus: p.hp_regen_bonus,
                            mp_regen_bonus: p.mp_regen_bonus,
                            enter_msg_id: p.enter_msg_id,
                            leave_msg_id: p.leave_msg_id,
                        });
                    if p.kind == ZoneKind::ResidenceTeleport && p.castle_id > 0 {
                        spawns_out.insert(p.castle_id, p.spawns.clone());
                    }
                    if p.kind == ZoneKind::HallTeleport && p.clan_hall_id > 0 {
                        hall_teleports_out.insert(
                            (p.clan_hall_id, p.residence_zone_id),
                            (out.len(), p.spawns.clone()),
                        );
                    }
                    out.push(Zone {
                        id: p.id,
                        name: p.name,
                        kind: p.kind,
                        territory: Territory {
                            form,
                            min_z: p.min_z,
                            max_z: p.max_z,
                        },
                        castle_id: p.castle_id,
                        clan_hall_id: p.clan_hall_id,
                        town_id: p.town_id,
                        effect,
                        damage,
                        swamp,
                        condition,
                        mother_tree,
                        no_restart: (p.kind == ZoneKind::NoRestart).then_some(p.no_restart),
                    });
                }
                continue;
            }
            _ => continue,
        };
        match e.name().as_ref() {
            "zone" => {
                cur = Some(Pending {
                    id: attr_i32(&e, "id").unwrap_or(0),
                    name: attr_str(&e, "name").unwrap_or_default(),
                    shape: attr_str(&e, "shape").unwrap_or_else(|| "NPoly".to_string()),
                    min_z: attr_i32(&e, "minZ").unwrap_or(i32::MIN),
                    max_z: attr_i32(&e, "maxZ").unwrap_or(i32::MAX),
                    rad: attr_i32(&e, "rad"),
                    xs: Vec::new(),
                    ys: Vec::new(),
                    castle_id: 0,
                    clan_hall_id: 0,
                    town_id: 0,
                    residence_zone_id: 0,
                    // A zone's own `type=` wins; the filename mapping is the
                    // fallback for the single-type files.
                    kind: attr_str(&e, "type")
                        .as_deref()
                        .and_then(kind_from_type)
                        .unwrap_or(kind),
                    skills: Vec::new(),
                    chance: 100,
                    initial_delay: 0,
                    reuse: 30_000,
                    enabled: true,
                    casts_on_players: true,
                    remove_effects_on_exit: false,
                    dmg_hp: 200,
                    dmg_mp: 0,
                    move_bonus: 0.5,
                    event_id: 0,
                    spawns: Vec::new(),
                    no_item_drop: false,
                    no_bookmark: false,
                    hp_regen_bonus: 0,
                    mp_regen_bonus: 0,
                    enter_msg_id: 0,
                    leave_msg_id: 0,
                    no_restart: NoRestartParams::default(),
                });
                // Skip a zone of an unknown kind.
                if let Some(ty) = attr_str(&e, "type")
                    && kind_from_type(&ty).is_none()
                {
                    cur = None;
                }
            }
            // Where the players of the zone are moved to.
            "spawn" => {
                if let Some(p) = cur.as_mut() {
                    p.spawns.push((
                        attr_i32(&e, "X").or_else(|| attr_i32(&e, "x")).unwrap_or(0),
                        attr_i32(&e, "Y").or_else(|| attr_i32(&e, "y")).unwrap_or(0),
                        attr_i32(&e, "Z").or_else(|| attr_i32(&e, "z")).unwrap_or(0),
                    ));
                }
            }
            // Zone files write `X` and `Y`, and the spawn files write `x` and `y`.
            "node" => {
                if let Some(p) = cur.as_mut() {
                    p.xs.push(attr_i32(&e, "X").or_else(|| attr_i32(&e, "x")).unwrap_or(0));
                    p.ys.push(attr_i32(&e, "Y").or_else(|| attr_i32(&e, "y")).unwrap_or(0));
                }
            }
            // `SiegeZone`s carry `<stat name="castleId" val="N"/>`; other zone
            // stats are still skipped (see module docs).
            "stat" => {
                let (Some(p), Some(name)) = (cur.as_mut(), attr_str(&e, "name")) else {
                    continue;
                };
                let val = attr_str(&e, "val").unwrap_or_default();
                match name.as_str() {
                    "castleId" => p.castle_id = val.parse().unwrap_or(0),
                    // `ResidenceTeleportZone` names its castle `residenceId`.
                    "residenceId" if p.kind == ZoneKind::ResidenceTeleport => {
                        p.castle_id = val.parse().unwrap_or(0);
                    }
                    "residenceId" if p.kind == ZoneKind::HallTeleport => {
                        p.clan_hall_id = val.parse().unwrap_or(0);
                    }
                    "residenceZoneId" => p.residence_zone_id = val.parse().unwrap_or(0),
                    // A tax zone calls its castle `domainId`.
                    "domainId" if p.kind == ZoneKind::Tax => {
                        p.castle_id = val.parse().unwrap_or(0);
                    }
                    "taxById" => p.castle_id = val.parse().unwrap_or(0),
                    "clanHallId" => p.clan_hall_id = val.parse().unwrap_or(0),
                    "townId" => p.town_id = val.parse().unwrap_or(0),
                    "skillIdLvl" => p.skills = parse_skill_id_lvl(&val),
                    "chance" => p.chance = val.parse().unwrap_or(p.chance),
                    "initialDelay" => p.initial_delay = val.parse().unwrap_or(p.initial_delay),
                    "reuse" => p.reuse = val.parse().unwrap_or(p.reuse),
                    "default_enabled" => p.enabled = val == "true",
                    "targetClass" => p.casts_on_players = val != "Npc",
                    "removeEffectsOnExit" => p.remove_effects_on_exit = val == "true",
                    "damageHPPerSec" => p.dmg_hp = val.parse().unwrap_or(p.dmg_hp),
                    "damageMPPerSec" => p.dmg_mp = val.parse().unwrap_or(p.dmg_mp),
                    "HpRegenBonus" => p.hp_regen_bonus = val.parse().unwrap_or(0),
                    "MpRegenBonus" => p.mp_regen_bonus = val.parse().unwrap_or(0),
                    "enterMsgId" => p.enter_msg_id = val.parse().unwrap_or(0),
                    "leaveMsgId" => p.leave_msg_id = val.parse().unwrap_or(0),
                    "restartTime" => {
                        p.no_restart.server_start_grace_seconds = val.parse().unwrap_or(0);
                    }
                    "restartAllowedTime" => {
                        p.no_restart.return_timeout_seconds = val.parse().unwrap_or(0);
                    }
                    "move_bonus" => p.move_bonus = val.parse().unwrap_or(p.move_bonus),
                    "eventId" => p.event_id = val.parse().unwrap_or(0),
                    // Upper and lower case do not matter here.
                    "NoItemDrop" => p.no_item_drop = val.eq_ignore_ascii_case("true"),
                    "NoBookmark" => p.no_bookmark = val.eq_ignore_ascii_case("true"),
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::spawn_data::ZoneForm;

    #[test]
    fn loads_real_dist_files() {
        let data = ZoneData::load_from(crate::data::DIST_GAME);
        // All zones in the loaded files, without those of unknown kinds.
        assert_eq!(data.zones.len(), 1353);
        let count = |k: ZoneKind| data.zones.iter().filter(|z| z.kind == k).count();
        assert_eq!(count(ZoneKind::HallTeleport), 12);
        assert_eq!(count(ZoneKind::MotherTree), 16);
        assert_eq!(count(ZoneKind::SevenSigns), 41);
        assert_eq!(count(ZoneKind::NoStore), 28);
        assert_eq!(count(ZoneKind::NoSummonFriend), 28);
        assert_eq!(count(ZoneKind::Landing), 0, "ships no landing.xml");
        assert_eq!(count(ZoneKind::Condition), 7, "no_drop_item.xml");
        // Every zone in that file declares the flag, and nothing else does.
        assert!(
            data.zones
                .iter()
                .filter(|z| z.kind == ZoneKind::Condition)
                .all(|z| z.condition.is_some_and(|c| c.no_item_drop)),
            "every ConditionZone loaded carries NoItemDrop"
        );
        // Steel Citadel's bascule bridge (the first zone in the file) refuses
        // drops; the sea outside it does not.
        assert!(data.no_item_drop_at(19000, 244100, 11400));
        assert!(!data.no_item_drop_at(-280000, 180000, -4000));
        assert_eq!(
            count(ZoneKind::Castle),
            9,
            "castle_hall.xml — one per castle"
        );
        // Gludio's courtyard is inside its `CastleZone`; open sea is not.
        assert!(data.in_castle_zone(-18000, 110000, -1800));
        assert!(!data.in_castle_zone(-280000, 180000, -4000));
        assert_eq!(count(ZoneKind::Tax), 121, "tax.xml");
        // Every tax zone names a castle (1..=9) through `domainId`.
        assert!(
            data.zones
                .iter()
                .filter(|z| z.kind == ZoneKind::Tax)
                .all(|z| (1..=9).contains(&z.castle_id)),
            "every TaxZone carries a castle id"
        );
        // Gludio's town center is inside gludio's tax territory (domainId 1).
        assert_eq!(data.tax_castle_at(-14000, 123000, -3100), Some(1));
        // The middle of the ocean is in none.
        assert_eq!(data.tax_castle_at(-280000, 180000, -4000), None);
        assert_eq!(count(ZoneKind::DerbyTrack), 8, "zone.xml derby track");
        assert_eq!(count(ZoneKind::Jail), 3, "gm_room.xml jail zones");
        assert_eq!(
            count(ZoneKind::ResidenceTeleport),
            9,
            "castle_teleport.xml — one per castle"
        );
        // The point where jailed players arrive is inside the prison. The point where they
        // are released is not.
        assert!(data.in_jail_zone(-114356, -249645, -2984));
        assert!(!data.in_jail_zone(17836, 170178, -3507));
        assert_eq!(count(ZoneKind::NoLanding), 7, "no_landing.xml");
        // Nobody can get off a wyvern in Valakas' lair, but it works at the second point.
        assert!(data.in_no_landing_zone(210000, -115000, 0));
        assert!(!data.in_no_landing_zone(-14000, 123000, -3100));
        assert_eq!(count(ZoneKind::ClanHall), 43, "clan_hall.xml");
        assert_eq!(count(ZoneKind::SiegableHall), 6, "clan_hall.xml");
        // The wyvern managers Hephaeston (Devastated Castle) and Valens
        // (Fortress of the Dead) at their spawn points.
        let siegable_near = |x, y| data.clan_halls_near(ZoneKind::SiegableHall, x, y, 10_000.0);
        assert_eq!(siegable_near(177408, -17904), [34]);
        assert_eq!(siegable_near(56755, -26505), [64]);
        // Daniel, the gatekeeper of an Aden clan hall.
        assert_eq!(
            data.clan_halls_near(ZoneKind::ClanHall, 149494, 23219, 500.0),
            [36]
        );
        assert_eq!(count(ZoneKind::Script), 40, "script + boss zones");
        // Queen Ant's lair.
        assert!(
            data.zones
                .iter()
                .any(|z| z.id == 12012 && z.kind == ZoneKind::Script)
        );
        assert_eq!(count(ZoneKind::Peace), 124);
        assert_eq!(count(ZoneKind::Water), 440);
        assert_eq!(count(ZoneKind::Fishing), 43, "fishing.xml");
        assert_eq!(count(ZoneKind::NoRestart), 69);
        assert_eq!(count(ZoneKind::Pvp), 8);
        assert_eq!(count(ZoneKind::OlympiadStadium), 22);
        assert_eq!(count(ZoneKind::Siege), 15);
        assert_eq!(data.siege_hall_at(177408, -17904, -2200), Some(34));
        assert_eq!(data.siege_castle_at(177408, -17904, -2200), None);
        assert!(
            data.in_hq_zone(178000, -13500, -2200),
            "Devastated Castle HQ"
        );
        assert_eq!(count(ZoneKind::Effect), 153);
        assert_eq!(count(ZoneKind::Damage), 36);
        assert_eq!(count(ZoneKind::Swamp), 26);

        // Talking Island town center sits in talking_island_town_peace_zone1
        // (NPoly, z band [-3966, -3466]).
        let mask = data.mask_at(-84300, 243000, -3700);
        assert_eq!(mask & ZoneKind::Peace.bit(), ZoneKind::Peace.bit());
        // Same x/y far outside the z band: not in the zone.
        assert_eq!(data.mask_at(-84300, 243000, 0), 0);

        // A point inside water cuboid 11_23_water1 ([-294912..-262144] ×
        // [163839..196607], z [-4779, -3779]).
        let mask = data.mask_at(-280000, 180000, -4000);
        assert_eq!(mask & ZoneKind::Water.bit(), ZoneKind::Water.bit());

        // Zaken's deck is a no-restart NPoly.
        let mask = data.mask_at(54000, 217000, -3000);
        assert_eq!(mask & ZoneKind::NoRestart.bit(), ZoneKind::NoRestart.bit());

        // gludin_pvp ArenaZone (NPoly, z band [-3752, -352]).
        let mask = data.mask_at(-88000, 142000, -1000);
        assert_eq!(mask & ZoneKind::Pvp.bit(), ZoneKind::Pvp.bit());
    }

    #[test]
    fn grid_and_mask_on_synthetic_zone() {
        let mut data = ZoneData::empty();
        data.insert(Zone {
            id: 0,
            name: "test_peace".into(),
            kind: ZoneKind::Peace,
            territory: Territory {
                form: ZoneForm::Cuboid {
                    x1: 0,
                    x2: 1000,
                    y1: 0,
                    y2: 1000,
                },
                min_z: -100,
                max_z: 100,
            },
            castle_id: 0,
            clan_hall_id: 0,
            town_id: 0,
            effect: None,
            damage: None,
            swamp: None,
            condition: None,
            mother_tree: None,
            no_restart: None,
        });
        assert_eq!(data.mask_at(500, 500, 0), ZoneKind::Peace.bit());
        assert_eq!(data.mask_at(1500, 500, 0), 0);
        assert_eq!(data.mask_at(500, 500, 200), 0);
    }
}

#[cfg(test)]
mod effect_zone_tests {
    use super::*;

    const DIST: &str = crate::data::DIST_GAME;

    #[test]
    fn parses_effect_zones_from_dist() {
        let data = ZoneData::load_from(DIST);
        let effects: Vec<&Zone> = data
            .zones
            .iter()
            .filter(|z| z.kind == ZoneKind::Effect)
            .collect();
        let with_skills = effects
            .iter()
            .filter(|z| !z.effect.as_ref().unwrap().skills.is_empty())
            .count();
        let npc_only = effects
            .iter()
            .filter(|z| !z.effect.as_ref().unwrap().casts_on_players)
            .count();
        println!(
            "EFFECT ZONES={} with_skills={with_skills} npc_targeted={npc_only}",
            effects.len()
        );
        assert_eq!(effects.len(), 153, "expected CT_0's 153 EffectZones");
        // These zones cast on nobody.
        assert_eq!(
            npc_only, 26,
            "expected 26 targetClass=Npc zones (which cast on nobody)"
        );

        // Blazing Swamp: fire damage-over-time, 50% chance.
        let fire = effects
            .iter()
            .find(|z| z.name == "fireswamp_1")
            .expect("fireswamp_1 must load");
        let p = fire.effect.as_ref().unwrap();
        assert_eq!(p.skills, vec![(4150, 1)], "s_area_fire1");
        assert_eq!(p.chance, 50);
    }

    /// In files with several kinds of zones, those of an unknown kind are skipped.
    #[test]
    fn mixed_files_only_yield_ported_kinds() {
        let data = ZoneData::load_from(DIST);
        for z in &data.zones {
            assert!(
                matches!(
                    z.kind,
                    ZoneKind::Script
                        | ZoneKind::Peace
                        | ZoneKind::Water
                        | ZoneKind::OlympiadStadium
                        | ZoneKind::NoRestart
                        | ZoneKind::NoLanding
                        | ZoneKind::MotherTree
                        | ZoneKind::SevenSigns
                        | ZoneKind::NoStore
                        | ZoneKind::NoSummonFriend
                        | ZoneKind::Landing
                        | ZoneKind::Hq
                        | ZoneKind::Pvp
                        | ZoneKind::Siege
                        | ZoneKind::Town
                        | ZoneKind::Effect
                        | ZoneKind::Damage
                        | ZoneKind::Swamp
                        | ZoneKind::Fishing
                        | ZoneKind::ClanHall
                        | ZoneKind::SiegableHall
                        | ZoneKind::DerbyTrack
                        | ZoneKind::Jail
                        | ZoneKind::ResidenceTeleport
                        | ZoneKind::HallTeleport
                        | ZoneKind::Tax
                        | ZoneKind::Castle
                        | ZoneKind::Condition
                ),
                "zone {} has an unported kind",
                z.name
            );
            if z.kind == ZoneKind::Effect {
                assert!(
                    z.effect.is_some(),
                    "effect zone {} must carry params",
                    z.name
                );
            }
        }
    }
}

impl ZoneData {
    /// The zone with this id. Scripts use it to find their areas, such as 12012 for Queen
    /// Ant's lair.
    pub fn by_id(&self, id: i32) -> Option<&Zone> {
        self.zones.iter().find(|z| z.id == id)
    }
}

impl Zone {
    /// Whether the zone is registered in the `ZoneManager` region (one map
    /// tile) that holds `(x, y)`.
    pub fn touches_tile_of(&self, x: i32, y: i32) -> bool {
        const TILE_SHIFT: i32 = 15;
        const TILE_SIZE: i32 = 1 << TILE_SHIFT;
        let left = (x >> TILE_SHIFT) << TILE_SHIFT;
        let top = (y >> TILE_SHIFT) << TILE_SHIFT;
        self.territory
            .intersects_rect((left, left + TILE_SIZE), (top, top + TILE_SIZE))
    }

    pub fn contains(&self, x: i32, y: i32, z: i32) -> bool {
        z >= self.territory.min_z && z <= self.territory.max_z && self.territory.contains_2d(x, y)
    }
}

#[cfg(test)]
mod hq_zone_tests {
    use super::*;

    /// The places where an attacking clan can put its headquarters.
    #[test]
    fn dist_castle_hq_zones_load_with_their_castle_ids() {
        const DIST: &str = crate::data::DIST_GAME;
        let data = ZoneData::load_from(DIST);
        let hq: Vec<&Zone> = data
            .zones
            .iter()
            .filter(|z| z.kind == ZoneKind::Hq)
            .collect();
        let castle_hq: Vec<&&Zone> = hq.iter().filter(|z| z.castle_id > 0).collect();
        assert_eq!(castle_hq.len(), 19, "every HQ patch in castle_hq.xml");
        assert!(
            hq.iter().all(|z| z.castle_id > 0 || z.clan_hall_id > 0),
            "each names the castle or clan hall it belongs to"
        );
        // Gludio (1) owns the first two patches; one of its nodes is inside.
        assert_eq!(data.hq_castle_at(-18000, 115000, 0), Some(1));
        // A point far outside every patch is in none.
        assert_eq!(data.hq_castle_at(0, 0, 0), None);
    }
}
