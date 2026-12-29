//! `ai/bosses/Frintezza`: the Last Imperial Tomb. A command channel clears
//! two rooms of monsters, then Frintezza plays his songs while Scarlet van
//! Halisha fights and changes form twice.
//!
//! When Frintezza can be entered again is handled in
//! [`crate::game_loop::grand_boss`].

use crate::game_loop::combat::death;
use crate::game_loop::grand_boss;
use crate::game_loop::helpers::{self, is_dead};
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::bosses::common::{in_boss_zone_strict, send_to_town};
use crate::game_loop::npc::{self, ai, cast};
use crate::game_loop::party::command_channel;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::space::zones::{broadcast_to_zone, players_in_zone};
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::components::combat::{Casting, Immobilized, Intent, SkillsDisabled};
use crate::model::components::player::AdminVisuals;
use crate::model::components::space::Collision;
use crate::model::npc::{AggroList, Npc};
use crate::network::server_packets::{
    self as packets, SmParam, earthquake, ex_show_screen_message, magic_skill_canceld,
    magic_skill_use_raw, play_sound_at, sm_ids, social_action,
};
use crate::world::World;

pub(crate) const FRINTEZZA: i32 = 29045;
pub(crate) fn is_scarlet(npc_id: i32) -> bool {
    [WEAK_SCARLET, STRONG_SCARLET].contains(&npc_id)
}

const WEAK_SCARLET: i32 = 29046;
const STRONG_SCARLET: i32 = 29047;
const EVIL_SPIRIT_A: i32 = 29048;
const EVIL_SPIRIT_B: i32 = 29049;
const BREATH_OF_HALISHA_A: i32 = 29050;
const BREATH_OF_HALISHA_B: i32 = 29051;
const FOLLOWER_DUMMY: i32 = 29052;
const SCARLET_DUMMY: i32 = 29053;
const GUIDE: i32 = 32011;
const TELEPORT_CUBE: i32 = 29061;
const HALL_ALARM_DEVICE: i32 = 18328;
const DARK_CHOIR_CAPTAIN: i32 = 18334;
const DARK_CHOIR_PLAYER: i32 = 18339;

/// Every monster of the tomb: the rooms, Scarlet, Frintezza and the hall.
const MONSTERS: [i32; 19] = [
    WEAK_SCARLET,
    STRONG_SCARLET,
    FRINTEZZA,
    18328,
    18329,
    18330,
    18331,
    18332,
    18333,
    18334,
    18335,
    18336,
    18337,
    18338,
    18339,
    EVIL_SPIRIT_A,
    EVIL_SPIRIT_B,
    BREATH_OF_HALISHA_A,
    BREATH_OF_HALISHA_B,
];

const MAGIC_FORCE_FIELD_REMOVAL_SCROLL: i32 = 8073;
/// Left from an earlier attempt.
const ITEMS_OF_THE_TOMB: [i32; 2] = [8192, 8556];
const MAX_DISTANCE_FROM_PARTY_LEADER: f64 = 1000.0;
/// When the players read how much time is left for the rooms.
const MINUTES_LEFT_SHOWN: [u64; 11] = [35, 30, 25, 20, 15, 10, 5, 4, 3, 2, 1];

pub(crate) mod status {
    /// Nobody is inside.
    pub(crate) const DORMANT: i32 = 0;
    /// A command channel is clearing the rooms.
    pub(crate) const WAITING: i32 = 1;
    pub(crate) const FIGHTING: i32 = 2;
    pub(crate) const DEAD: i32 = 3;
}

pub(crate) const TOMB_ZONE: i32 = 12011;
const HALL_CENTER: (i32, i32, i32) = (174232, -88020, -5116);
/// Frintezza brings Scarlet back when she leaves this box.
const HALL_MIN_X: i32 = 171932;
const HALL_MAX_X: i32 = 176532;
const HALL_MIN_Y: i32 = -90320;
const HALL_MAX_Y: i32 = -85720;
const HALL_MIN_Z: i32 = -5130;
/// Players north of this line have not reached Frintezza's hall yet.
const HALL_ENTRY_Y: i32 = -86130;
const FIRST_DOORS: std::ops::RangeInclusive<i32> = 25150051..=25150058;
const SECOND_DOORS: std::ops::RangeInclusive<i32> = 25150061..=25150070;
const ROOM1_EXIT_DOORS: [i32; 2] = [25150042, 25150043];
const ROOM2_EXIT_DOORS: [i32; 2] = [25150045, 25150046];

const ENTRANCES: [(i32, i32, i32); 6] = [
    (174102, -76039, -5105),
    (173235, -76884, -5105),
    (175003, -76933, -5105),
    (174196, -76190, -5105),
    (174013, -76120, -5105),
    (173263, -75161, -5105),
];

const SONG_NAMES: [&str; 6] = [
    "Rondo of Solitude",
    "Frintezza's Healing Rhapsody",
    "Frintezza's Rampaging Opus",
    "Frintezza's Power Concerto",
    "Frintezza's Plagued Concerto",
    "Frintezza's Psycho Symphony",
];
const SONG_CAST_MS: [u64; 6] = [34_000, 32_000, 32_000, 32_000, 31_000, 35_000];
const SONG_REPLAY_MS: [u64; 6] = [38_000, 36_000, 36_000, 36_000, 35_000, 39_000];
const SONG_PLAYER_CHANCES: [i32; 6] = [0, 100, 100, 100, 80, 50];
/// The skill a song gives the monsters: Greater Heal, Wind Walk, Haste and
/// Angelic Icon. Psycho Symphony gives none.
const SONG_MONSTER_SKILLS: [(i32, i32); 6] =
    [(0, 0), (1217, 33), (1204, 2), (1086, 2), (406, 3), (0, 0)];
const HEALING_RHAPSODY: usize = 1;
const RAMPAGING_OPUS: usize = 2;
const POWER_CONCERTO: usize = 3;
const PLAGUED_CONCERTO: usize = 4;
const PSYCHO_SYMPHONY: usize = 5;
/// The order in which the chances of [`song_chances`] are asked. When none
/// succeeds he plays a melody without effect.
const SONGS_BY_CHANCE: [usize; 5] = [
    HEALING_RHAPSODY,
    POWER_CONCERTO,
    PSYCHO_SYMPHONY,
    RAMPAGING_OPUS,
    PLAGUED_CONCERTO,
];
const MELODY_ONLY: usize = 0;
const TICKS_UNTIL_PLAGUE: u64 = 15 * TICKS_PER_MINUTE;
const SONG_TICK_MS: u64 = 9000;
const SONG_SKILL: i32 = 5007;
const SONG_PLAYER_SKILL: i32 = 5008;
const MELODY: i32 = 5006;
const DIMENSIONAL_SHOCK: i32 = 5004;
const BOMBER_GHOST: i32 = 5011;
const YOKE_OF_SCARLET: i32 = 5016;
const DAEMON_MORPH: i32 = 5017;
const DISRUPTING_ARROW: i32 = 2234;
/// Scarlet's weapon after her first change.
const SCARLET_SECOND_WEAPON: i32 = 7903;

/// Where Scarlet can use her charge.
const CHARGE_ZONE: i32 = 5015;

/// Skill id and level.
type ScarletSkill = (i32, i32);

/// What Scarlet does in one phase. The chances are in ten thousandths and asked
/// one after the other. When none succeeds she swings her weapon.
struct ScarletPhase {
    /// Down to this part of her health.
    min_health_ratio: f64,
    charge_all: ScarletSkill,
    charge: ScarletSkill,
    magic_circle: ScarletSkill,
    swing: ScarletSkill,
    charge_all_chance: i32,
    /// Two charges and then a charge at all.
    charge_series_chance: i32,
    yoke_chance: i32,
    magic_circle_chance: i32,
    drain_chance: i32,
}

const DRAIN: ScarletSkill = (5019, 1);

const FIRST_FORM: [ScarletPhase; 1] = [ScarletPhase {
    min_health_ratio: 0.0,
    charge_all: (5015, 4),
    charge: (5015, 1),
    magic_circle: (5018, 1),
    swing: (5014, 1),
    charge_all_chance: 2000,
    charge_series_chance: 0,
    yoke_chance: 500,
    magic_circle_chance: 0,
    drain_chance: 0,
}];

const fn second_form_phase(min_health_ratio: f64, chances: [i32; 3]) -> ScarletPhase {
    ScarletPhase {
        min_health_ratio,
        charge_all: (5015, 5),
        charge: (5015, 2),
        magic_circle: (5018, 1),
        swing: (5014, 2),
        charge_all_chance: 2000,
        charge_series_chance: chances[0],
        yoke_chance: chances[1],
        magic_circle_chance: chances[2],
        drain_chance: 0,
    }
}

const SECOND_FORM: [ScarletPhase; 2] = [
    second_form_phase(0.5, [500, 500, 500]),
    second_form_phase(0.0, [1500, 1500, 1000]),
];

const fn last_form_phase(min_health_ratio: f64, chances: [i32; 3]) -> ScarletPhase {
    ScarletPhase {
        min_health_ratio,
        charge_all: (5015, 6),
        charge: (5015, 3),
        magic_circle: (5018, 2),
        swing: (5014, 1),
        charge_all_chance: 2000,
        charge_series_chance: 1000,
        yoke_chance: chances[0],
        magic_circle_chance: chances[1],
        drain_chance: chances[2],
    }
}

const LAST_FORM: [ScarletPhase; 5] = [
    last_form_phase(0.75, [1000, 0, 0]),
    last_form_phase(0.5, [750, 500, 500]),
    last_form_phase(0.25, [750, 1000, 500]),
    last_form_phase(0.1, [1000, 1000, 1000]),
    last_form_phase(0.0, [500, 500, 0]),
];

const SCARLET_ACTS_MS: u64 = 1000;

const TICKS_PER_MINUTE: u64 = 60 * TICKS_PER_SECOND;
const MAX_TICKS_WITHOUT_ATTACK: u64 = 15 * TICKS_PER_MINUTE;
const ROOMS_TIME_LIMIT_MS: u64 = 35 * 60_000;
const CUBE_LIFETIME_MS: u64 = 15 * 60_000;
/// How long Scarlet's last form is watched for her death after a heavy blow.
const DEATH_WATCH_MS: i32 = 3000;

/// npc id, x, y, z, heading.
type MobPlace = (i32, i32, i32, i32, i32);
/// CT_0 has three more waves for the first room, which nothing starts.
const ROOM1_MOBS: [MobPlace; 18] = [
    (18328, 172894, -76019, -5107, 243),
    (18328, 174095, -77279, -5107, 16216),
    (18328, 174111, -74833, -5107, 49043),
    (18328, 175344, -76042, -5107, 32847),
    (18330, 173489, -76227, -5134, 63565),
    (18330, 173498, -75724, -5107, 58498),
    (18330, 174365, -76745, -5107, 22424),
    (18330, 174570, -75584, -5107, 31968),
    (18330, 174613, -76179, -5107, 31471),
    (18332, 173620, -75981, -5107, 4588),
    (18332, 173630, -76340, -5107, 62454),
    (18332, 173755, -75613, -5107, 57892),
    (18332, 173823, -76688, -5107, 2411),
    (18332, 174000, -75411, -5107, 54718),
    (18332, 174487, -75555, -5107, 33861),
    (18332, 174517, -76471, -5107, 21893),
    (18332, 174576, -76122, -5107, 31176),
    (18332, 174600, -75841, -5134, 35927),
];
const ALARM_DEVICES: u32 = 4;
/// Percent, for the first, second and third device destroyed. The fourth one
/// always opens the way.
const CHANCES_TO_OPEN_THE_WAY: [i32; 3] = [10, 20, 30];
/// Who comes when a device does not open the way: Hall Keeper Captains, Suicidal
/// Soldiers and Guards.
const HELPERS_BY_DEVICE: [i32; 3] = [18329, 18333, 18331];
const HELPERS_PER_DEVICE: usize = 10;
const ROOM1_CENTER: (i32, i32, i32) = (174_108, -76_036, -5072);

const ROOM2_CHOIR_PLAYERS: [MobPlace; 4] = [
    (18339, 173892, -81592, -5123, 50849),
    (18339, 173958, -81820, -5123, 7459),
    (18339, 174128, -81805, -5150, 21495),
    (18339, 174245, -81566, -5123, 41760),
];
const ROOM2_CORRIDORS: [MobPlace; 87] = [
    (18334, 173264, -81529, -5072, 1646),
    (18334, 173265, -81656, -5072, 441),
    (18334, 173267, -81889, -5072, 0),
    (18334, 173271, -82015, -5072, 65382),
    (18334, 174867, -81655, -5073, 32537),
    (18334, 174868, -81890, -5073, 32768),
    (18334, 174869, -81485, -5073, 32315),
    (18334, 174871, -82017, -5073, 33007),
    (18335, 173074, -80817, -5107, 8353),
    (18335, 173128, -82702, -5107, 5345),
    (18335, 173181, -82544, -5107, 65135),
    (18335, 173191, -80981, -5107, 6947),
    (18335, 174859, -80889, -5134, 24103),
    (18335, 174924, -82666, -5107, 38710),
    (18335, 174947, -80733, -5107, 22449),
    (18335, 175096, -82724, -5107, 42205),
    (18336, 173435, -80512, -5107, 65215),
    (18336, 173440, -82948, -5107, 417),
    (18336, 173443, -83120, -5107, 1094),
    (18336, 173463, -83064, -5107, 286),
    (18336, 173465, -80453, -5107, 174),
    (18336, 173465, -83006, -5107, 2604),
    (18336, 173468, -82889, -5107, 316),
    (18336, 173469, -80570, -5107, 65353),
    (18336, 173469, -80628, -5107, 166),
    (18336, 173492, -83121, -5107, 394),
    (18336, 173493, -80683, -5107, 0),
    (18336, 173497, -80510, -5134, 417),
    (18336, 173499, -82947, -5107, 0),
    (18336, 173521, -83063, -5107, 316),
    (18336, 173523, -82889, -5107, 128),
    (18336, 173524, -80627, -5134, 65027),
    (18336, 173524, -83007, -5107, 0),
    (18336, 173526, -80452, -5107, 64735),
    (18336, 173527, -80569, -5134, 65062),
    (18336, 174602, -83122, -5107, 33104),
    (18336, 174604, -82949, -5107, 33184),
    (18336, 174609, -80514, -5107, 33234),
    (18336, 174609, -80684, -5107, 32851),
    (18336, 174629, -80627, -5107, 33346),
    (18336, 174632, -80570, -5107, 32896),
    (18336, 174632, -83066, -5107, 32768),
    (18336, 174635, -82893, -5107, 33594),
    (18336, 174636, -80456, -5107, 32065),
    (18336, 174639, -83008, -5107, 33057),
    (18336, 174660, -80512, -5107, 33057),
    (18336, 174661, -83121, -5107, 32768),
    (18336, 174663, -82948, -5107, 32768),
    (18336, 174664, -80685, -5107, 32676),
    (18336, 174687, -83008, -5107, 32520),
    (18336, 174691, -83066, -5107, 32961),
    (18336, 174692, -80455, -5107, 33202),
    (18336, 174692, -80571, -5107, 32768),
    (18336, 174693, -80630, -5107, 32994),
    (18336, 174693, -82889, -5107, 32622),
    (18337, 172837, -82382, -5107, 58363),
    (18337, 172867, -81123, -5107, 64055),
    (18337, 172883, -82495, -5107, 64764),
    (18337, 172916, -81033, -5107, 7099),
    (18337, 172940, -82325, -5107, 58998),
    (18337, 172946, -82435, -5107, 58038),
    (18337, 172971, -81198, -5107, 14768),
    (18337, 172992, -81091, -5107, 9438),
    (18337, 173032, -82365, -5107, 59041),
    (18337, 173064, -81125, -5107, 5827),
    (18337, 175014, -81173, -5107, 26398),
    (18337, 175061, -82374, -5107, 43290),
    (18337, 175096, -81080, -5107, 24719),
    (18337, 175169, -82453, -5107, 37672),
    (18337, 175172, -80972, -5107, 32315),
    (18337, 175174, -82328, -5107, 41760),
    (18337, 175197, -81157, -5107, 27617),
    (18337, 175245, -82547, -5107, 40275),
    (18337, 175249, -81075, -5107, 28435),
    (18337, 175292, -82432, -5107, 42225),
    (18338, 173014, -82628, -5107, 11874),
    (18338, 173033, -80920, -5107, 10425),
    (18338, 173095, -82520, -5107, 49152),
    (18338, 173115, -80986, -5107, 9611),
    (18338, 173144, -80894, -5107, 5345),
    (18338, 173147, -82602, -5107, 51316),
    (18338, 174912, -80825, -5107, 24270),
    (18338, 174935, -80899, -5107, 18061),
    (18338, 175016, -82697, -5107, 39533),
    (18338, 175041, -80834, -5107, 25420),
    (18338, 175071, -82549, -5107, 39163),
    (18338, 175154, -82619, -5107, 36345),
];

/// x, y, z, heading of the Breaths of Halisha. The Evil Spirits appear above
/// them, 100 higher.
const BREATH_PLACES: [(i32, i32, i32, i32); 4] = [
    (175833, -87165, -5100, 35048),
    (175876, -88713, -5100, 28205),
    (172608, -88702, -5100, 64817),
    (172634, -87165, -5100, 57730),
];
const FIRST_HELPER_MS: u64 = 45_000;
const NEXT_HELPER_MS: u64 = 20_000;
const HELPER_RETURNS_MS: u64 = 20_000;
/// Helpers of each Evil Spirit, with the one who is there from the start.
const MAX_HELPERS: [usize; 4] = [4, 2, 2, 4];
const FRINTEZZA_PLACE: (i32, i32, i32, i32) = (174240, -89805, -5022, 16048);
const SCARLET_PLACE: (i32, i32, i32, i32) = (174232, -88020, -5110, 16384);
const PORTRAIT_DUMMY_PLACES: [(i32, i32, i32, i32); 2] = [
    (172450, -87890, -5100, 16048),
    (176012, -87890, -5100, 16048),
];
const CUBE_PLACE: (i32, i32, i32, i32) = (174232, -88020, -5114, 16384);
const EXIT: (i32, i32, i32) = (150037, -57720, -2976);

#[derive(Debug, Default)]
pub struct FrintezzaState {
    last_attack_tick: u64,
    /// Where Scarlet faced when she began to change, in degrees.
    angle: i32,
    /// The next entrance of the hall, by party.
    entrance: usize,
    breath_exploded: bool,
    death_watch_ms: i32,
    watching_death: bool,
    song: usize,
    song_end_tick: u64,
    yoke_used: bool,
    /// Skills left of the series of charges Scarlet has begun.
    charges_left: u8,
    last_form_since_tick: u64,
    /// The command channel let in.
    channel: Option<u32>,
    morphing: bool,
    second_form: bool,
    third_form: bool,
    scarlet_place: (i32, i32, i32, i32),
    killed_alarms: u32,
    killed_choir_players: u32,
    killed_choir_captains: u32,
    players_inside: Vec<i32>,
    room1_mobs: Vec<i32>,
    room2_mobs: Vec<i32>,
    /// With the place of their Evil Spirit in `evil_spirits`.
    helpers: Vec<(i32, usize)>,
    helpers_called: [usize; 4],
    helpers_killed: usize,
    frintezza: i32,
    weak_scarlet: i32,
    strong_scarlet: i32,
    /// By [`BREATH_PLACES`].
    breaths: [i32; 4],
    evil_spirits: [i32; 4],
    frintezza_dummy: i32,
    overhead_dummy: i32,
    portrait_dummies: [i32; 2],
    scarlet_dummy: i32,
}

fn status_of(world: &World) -> i32 {
    grand_boss::status(world, FRINTEZZA).unwrap_or(status::DEAD)
}

fn set_status(world: &mut World, status: i32) {
    grand_boss::set_status(world, FRINTEZZA, status);
}

fn state<'a>(ctx: &'a mut QuestCtx) -> &'a mut FrintezzaState {
    &mut ctx.world.frintezza
}

fn after(ctx: &mut QuestCtx, timer: &str, delay_ms: u64, npc: i32) {
    ctx.start_script_timer(timer, delay_ms, npc, 0, false);
}

fn show_to_tomb(world: &World, packet: &[u8]) {
    broadcast_to_zone(world, TOMB_ZONE, packet);
}

fn is_in_tomb(world: &World, creature: i32) -> bool {
    in_boss_zone_strict(world, TOMB_ZONE, creature)
}

/// CT_0's `SpecialCamera` with eleven numbers, which shows the sixth as the
/// time the camera holds.
fn camera(
    world: &World,
    target: i32,
    distance: i32,
    yaw: i32,
    pitch: i32,
    turn_ms: i32,
    hold_ms: i32,
) {
    let packet = packets::special_camera(
        target, distance, yaw, pitch, turn_ms, 0, hold_ms, 0, 1, 0, 0, 0,
    );
    show_to_tomb(world, &packet);
}

fn social(world: &World, npc: i32, action: i32) {
    if npc != 0 {
        show_to_tomb(world, &social_action(npc, action));
    }
}

fn self_cast_visual(world: &World, caster: i32, target: i32, skill: (i32, i32), cast_ms: u64) {
    let place = |oid: i32| {
        let (x, y, z) = crate::game_loop::space::position::pos_of(world, oid)?;
        Some((oid, x, y, z))
    };
    if let (Some(caster), Some(target)) = (place(caster), place(target)) {
        let (id, level) = skill;
        let packet = magic_skill_use_raw(caster, target, id, level, cast_ms as i32);
        show_to_tomb(world, &packet);
    }
}

fn creatures_in_tomb(world: &World) -> Vec<i32> {
    let mut creatures = players_in_zone(world, TOMB_ZONE);
    let npcs = world.npc_regions.values().flatten().copied();
    creatures.extend(npcs.filter(|&oid| is_in_tomb(world, oid)));
    creatures
}

fn is_player(world: &World, oid: i32) -> bool {
    world.objects.has_component::<crate::model::Player>(&oid)
}

fn is_monster(world: &World, oid: i32) -> bool {
    let npc = world.objects.get_component::<Npc>(&oid);
    let template = npc.and_then(|npc| npc.template(world));
    template.is_some_and(|t| t.is_auto_attackable())
}

/// `BossZone.oustAllPlayers`.
fn oust_all_players(world: &mut World) {
    for player in players_in_zone(world, TOMB_ZONE) {
        send_to_town(world, player);
    }
}

fn set_invul(world: &mut World, oid: i32, invul: bool) {
    helpers::update_admin_flags(world, oid, |flags| flags.invul = invul);
}

fn set_immobilized(world: &mut World, oid: i32, immobilized: bool) {
    if immobilized {
        world.objects.add_components(&oid, Immobilized);
    } else {
        world.objects.remove_component::<Immobilized>(&oid);
    }
}

fn set_skills_disabled(world: &mut World, oid: i32, disabled: bool) {
    if disabled {
        world.objects.add_components(&oid, SkillsDisabled);
    } else {
        world.objects.remove_component::<SkillsDisabled>(&oid);
    }
}

fn set_paralyzed(world: &mut World, player: i32, paralyzed: bool) {
    helpers::update_admin_flags(world, player, |flags| flags.paralyzed = paralyzed);
}

fn set_floating(world: &mut World, player: i32, floating: bool) {
    let Some(effect) = crate::model::skill::abnormal::abnormal_visual_index("FLOATING_ROOT") else {
        return;
    };
    match world.objects.get_component_mut::<AdminVisuals>(&player) {
        Some(visuals) => {
            visuals.0.retain(|&shown| shown != effect);
            if floating {
                visuals.0.push(effect);
            }
        }
        None if floating => world
            .objects
            .add_components(&player, AdminVisuals(vec![effect])),
        None => {}
    }
}

/// The creature does nothing more until it is released: `abortAttack`,
/// `abortCast`, `disableAllSkills`, `stopMove`, `setImmobilized(true)` and
/// `setIntentionIdle`.
fn hold(world: &mut World, oid: i32) {
    crate::game_loop::combat::abort_attack(world, oid);
    crate::game_loop::skills::cast::abort_cast(world, oid);
    set_skills_disabled(world, oid, true);
    if is_player(world, oid) {
        world.objects.remove_component::<Intent>(&oid);
        crate::game_loop::space::position::stop_movement(world, oid);
    } else {
        ai::stop_npc(world, oid);
        ai::set_active_intention(world, oid);
    }
    set_immobilized(world, oid, true);
}

fn release(world: &mut World, oid: i32) {
    set_skills_disabled(world, oid, false);
    set_immobilized(world, oid, false);
}

fn spawn(ctx: &mut QuestCtx, npc_id: i32, place: (i32, i32, i32, i32)) -> i32 {
    let (x, y, z, heading) = place;
    ctx.add_spawn(npc_id, x, y, z, heading, false, 0)
        .unwrap_or(0)
}

/// Spawned invulnerable, unable to move or use skills.
fn spawn_held(ctx: &mut QuestCtx, npc_id: i32, place: (i32, i32, i32, i32), invul: bool) -> i32 {
    let oid = spawn(ctx, npc_id, place);
    if oid != 0 {
        set_invul(ctx.world, oid, invul);
        set_immobilized(ctx.world, oid, true);
        set_skills_disabled(ctx.world, oid, true);
    }
    oid
}

fn delete(ctx: &mut QuestCtx, oid: i32) {
    if oid != 0 {
        ctx.delete_npc_oid(oid);
    }
}

fn spawn_mobs(ctx: &mut QuestCtx, mobs: &[MobPlace]) -> Vec<i32> {
    let places = mobs
        .iter()
        .map(|&(id, x, y, z, heading)| (id, (x, y, z, heading)));
    places
        .map(|(id, place)| spawn(ctx, id, place))
        .filter(|&oid| oid != 0)
        .collect()
}

fn set_doors(world: &mut World, doors: impl IntoIterator<Item = i32>, open: bool) {
    for door in doors {
        npc::doors::set_door_by_id(world, door, open);
    }
}

fn close_all_doors(world: &mut World) {
    set_doors(world, FIRST_DOORS.chain(SECOND_DOORS), false);
    set_doors(
        world,
        ROOM1_EXIT_DOORS.into_iter().chain(ROOM2_EXIT_DOORS),
        false,
    );
}

fn set_looks(world: &mut World, oid: i32, radius: f64, height: f64) {
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&oid) {
        npc.looks.collision_radius = Some(radius);
        npc.looks.collision_height = Some(height);
    }
    if let Some(collision) = world.objects.get_component_mut::<Collision>(&oid) {
        (collision.radius, collision.height) = (radius, height);
    }
    npc::introduce_npc(world, oid);
}

fn set_weapon(world: &mut World, oid: i32, weapon_id: i32) {
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&oid) {
        npc.looks.weapon_id = Some(weapon_id);
    }
}

fn set_running(world: &mut World, oid: i32) {
    if let Some(speeds) = world
        .objects
        .get_component_mut::<crate::model::components::stats::Speeds>(&oid)
    {
        speeds.running = true;
    }
}

fn is_casting(world: &World, oid: i32) -> bool {
    world.objects.has_component::<Casting>(&oid)
}

fn hp_ratio(world: &World, oid: i32) -> f64 {
    let vitals = world
        .objects
        .get_component::<crate::model::components::stats::Vitals>(&oid);
    vitals.map_or(1.0, |v| v.cur_hp / f64::from(v.max_hp.max(1)))
}

fn is_alive(world: &World, oid: i32) -> bool {
    oid != 0 && world.objects.has_component::<Npc>(&oid) && !is_dead(world, oid)
}

/// The doors of the first room are not to be selected: their shapes are
/// wrong in the data.
fn make_first_doors_untargetable(world: &mut World) {
    for door in FIRST_DOORS {
        if let Some(oid) = npc::doors::find_shared_door(world, door) {
            helpers::update_admin_flags(world, oid, |flags| flags.untargetable = true);
        }
    }
}

fn enter_tomb(ctx: &mut QuestCtx) -> Option<String> {
    if crate::game_loop::stats::weight::current_penalty(ctx.world, ctx.player) >= 3 {
        let weight_too_high = sm_ids::PROGRESS_IN_A_QUEST_IS_POSSIBLE_ONLY_WHEN_YOUR_INVENTORY_S_WEIGHT_AND_VOLUME_ARE_LESS_THAN_80_PERCENT_OF_CAPACITY;
        helpers::send_sm_to_player(ctx.world, ctx.player, weight_too_high, &[]);
        return None;
    }
    match status_of(ctx.world) {
        status::DEAD => Some(
            "<html><body>There is nothing beyond the Magic Force Field. Come back later.<br>(You \
             may not enter because Frintezza is not inside the Imperial Tomb.)</body></html>"
                .to_string(),
        ),
        status::DORMANT => {
            let is_lone_gm =
                helpers::is_gm(ctx.world, ctx.player) && ctx.party_members_of(ctx.player).is_none();
            if is_lone_gm {
                start_rooms(ctx);
                let player = ctx.player;
                bring_in(ctx, player);
                return None;
            }
            let refusal = command_channel_refusal(ctx);
            if refusal.is_some() {
                return refusal;
            }
            ctx.take_items(MAGIC_FORCE_FIELD_REMOVAL_SCROLL, 1);
            start_rooms(ctx);
            bring_in_command_channel(ctx);
            None
        }
        _ => Some(
            "<html><body>Someone else is already inside the Magic Force Field. Try again later.\
             </body></html>"
                .to_string(),
        ),
    }
}

fn command_channel_refusal(ctx: &mut QuestCtx) -> Option<String> {
    let Some(parties) = ctx.led_command_channel(ctx.player) else {
        return Some(
            "<html><body>No reaction. Contact must be initiated by the Command Channel Leader.\
             </body></html>"
                .to_string(),
        );
    };
    if !(4..=5).contains(&parties.len()) {
        return Some(
            "<html><body>Your command channel needs to have at least 4 parties and a maximum \
             of 5.</body></html>"
                .to_string(),
        );
    }
    if !ctx.has_quest_items(&[MAGIC_FORCE_FIELD_REMOVAL_SCROLL]) {
        return Some(
            "<html><head><body>The Magic Force Field is currently inpenetrable. Something else \
             is necessary.<br>(Frintezza's Magic Force Field Removal Scroll may be obtained by \
             completing the \"Jouney to a Settlement\" quest.)</body></html>"
                .to_string(),
        );
    }
    None
}

fn take_items_of_the_tomb(ctx: &mut QuestCtx, player: i32) {
    if let Some(mut member) = QuestCtx::for_player(ctx.world, player, Frintezza.name()) {
        for item in ITEMS_OF_THE_TOMB {
            member.take_items(item, -1);
        }
    }
}

fn start_rooms(ctx: &mut QuestCtx) {
    let guide = ctx.npc;
    set_status(ctx.world, status::WAITING);
    after(ctx, "close", 0, 0);
    after(ctx, "room1_spawn", 5000, 0);
    after(ctx, "room_final", ROOMS_TIME_LIMIT_MS, guide);
    for minutes in MINUTES_LEFT_SHOWN {
        let elapsed_ms = ROOMS_TIME_LIMIT_MS - minutes * 60_000;
        after(ctx, &format!("minutes_left_{minutes}"), elapsed_ms, 0);
    }
    ctx.start_script_timer("frintezza_despawn", 60_000, guide, 0, true);
    state(ctx).last_attack_tick = ctx.world.tick;
}

fn bring_in(ctx: &mut QuestCtx, player: i32) {
    state(ctx).players_inside.push(player);
    let (x, y, z) = ENTRANCES[ctx.world.frintezza.entrance];
    let (x, y) = (x + ctx.roll(50), y + ctx.roll(50));
    death::teleport_player(ctx.world, player, x, y, z);
}

/// Who is too far from the leader of their party stays outside.
fn bring_in_command_channel(ctx: &mut QuestCtx) {
    let channel = command_channel::channel_of(ctx.world, ctx.player);
    state(ctx).channel = channel;
    let parties = ctx.led_command_channel(ctx.player).unwrap_or_default();
    for members in parties {
        let Some(&leader) = members.first() else {
            continue;
        };
        let is_near = |&member: &i32| {
            crate::geo::distance::within_3d(
                ctx.world,
                leader,
                member,
                MAX_DISTANCE_FROM_PARTY_LEADER,
            )
        };
        let near_members: Vec<i32> = members.iter().copied().filter(is_near).collect();
        for member in near_members {
            bring_in(ctx, member);
        }
        for member in members {
            take_items_of_the_tomb(ctx, member);
        }
        // CT_0 never uses the first entrance again.
        let next = ctx.world.frintezza.entrance + 1;
        state(ctx).entrance = if next >= ENTRANCES.len() { 1 } else { next };
    }
}

fn clean(state: &mut FrintezzaState) {
    state.last_attack_tick = 0;
    state.entrance = 0;
    state.death_watch_ms = 0;
    state.watching_death = false;
    state.yoke_used = false;
    state.morphing = false;
    state.second_form = false;
    state.third_form = false;
    state.killed_alarms = 0;
    state.killed_choir_players = 0;
    state.killed_choir_captains = 0;
    state.charges_left = 0;
    state.channel = None;
    state.players_inside.clear();
}

fn delete_room(ctx: &mut QuestCtx, mobs: Vec<i32>) {
    for mob in mobs {
        delete(ctx, mob);
    }
}

fn delete_hall(ctx: &mut QuestCtx) {
    let s = &mut ctx.world.frintezza;
    let mut npcs = vec![s.frintezza, s.weak_scarlet, s.strong_scarlet];
    npcs.extend(s.breaths);
    npcs.extend(s.evil_spirits);
    (s.frintezza, s.weak_scarlet, s.strong_scarlet) = (0, 0, 0);
    (s.breaths, s.evil_spirits) = ([0; 4], [0; 4]);
    for npc in npcs {
        delete(ctx, npc);
    }
}

fn keep_scarlet_in_hall(ctx: &mut QuestCtx) {
    let scarlet = ctx.npc;
    if status_of(ctx.world) != status::FIGHTING {
        return;
    }
    let Some((x, y, z)) = ctx.object_pos(scarlet) else {
        return;
    };
    let out_of_box = !(HALL_MIN_X..=HALL_MAX_X).contains(&x)
        || !(HALL_MIN_Y..=HALL_MAX_Y).contains(&y)
        || z < HALL_MIN_Z;
    if !is_in_tomb(ctx.world, scarlet) || out_of_box {
        let (x, y, z) = HALL_CENTER;
        let heading = ctx.npc_heading(scarlet);
        npc::relocate_npc(ctx.world, scarlet, x, y, z, heading);
    }
}

/// The intro: Frintezza, his Breaths of Halisha, Scarlet and the Evil
/// Spirits appear, and then the fight begins.
fn begin_intro(ctx: &mut QuestCtx) {
    set_status(ctx.world, status::FIGHTING);
    let frintezza_dummy = spawn_held(ctx, FOLLOWER_DUMMY, FRINTEZZA_PLACE, true);
    let (x, y, z, heading) = SCARLET_PLACE;
    let overhead_dummy = spawn_held(ctx, FOLLOWER_DUMMY, (x, y, z, heading), true);
    if let Some(npc) = ctx.world.objects.get_component_mut::<Npc>(&overhead_dummy) {
        npc.looks.collision_height = Some(600.0);
    }
    npc::introduce_npc(ctx.world, overhead_dummy);
    let [left, right] = PORTRAIT_DUMMY_PLACES;
    let portrait_dummies = [
        spawn_held(ctx, FOLLOWER_DUMMY, left, true),
        spawn_held(ctx, FOLLOWER_DUMMY, right, true),
    ];
    let scarlet_dummy = spawn_held(ctx, SCARLET_DUMMY, SCARLET_PLACE, true);
    let s = state(ctx);
    s.frintezza_dummy = frintezza_dummy;
    s.overhead_dummy = overhead_dummy;
    s.portrait_dummies = portrait_dummies;
    s.scarlet_dummy = scarlet_dummy;
    after(ctx, "stop_pc", 0, 0);
    after(ctx, "camera_2", 1000, overhead_dummy);
}

fn spawn_frintezza_and_breaths(ctx: &mut QuestCtx) {
    let frintezza = spawn_held(ctx, FRINTEZZA, FRINTEZZA_PLACE, true);
    let mut breaths = [0; 4];
    for (slot, place) in BREATH_PLACES.into_iter().enumerate() {
        // The first and last are of one kind, the middle two of the other.
        let id = if slot == 0 || slot == 3 {
            BREATH_OF_HALISHA_A
        } else {
            BREATH_OF_HALISHA_B
        };
        breaths[slot] = spawn_held(ctx, id, place, false);
    }
    let s = state(ctx);
    s.frintezza = frintezza;
    s.breaths = breaths;
    s.helpers.extend(breaths.into_iter().zip(0..));
    s.helpers_called = [1; 4];
}

fn spawn_evil_spirits(ctx: &mut QuestCtx) {
    let mut spirits = [0; 4];
    for (slot, (x, y, z, heading)) in BREATH_PLACES.into_iter().enumerate() {
        let id = if slot == 0 || slot == 3 {
            EVIL_SPIRIT_A
        } else {
            EVIL_SPIRIT_B
        };
        spirits[slot] = spawn_held(ctx, id, (x, y, z + 100, heading), false);
    }
    state(ctx).evil_spirits = spirits;
}

/// `camera_9b` and `camera_9c`: each player looks at the Breath on their
/// side of the hall.
fn show_breaths(ctx: &QuestCtx, hold_ms: i32) {
    let [left, right] = ctx.world.frintezza.portrait_dummies;
    for player in players_in_zone(ctx.world, TOMB_ZONE) {
        let Some((x, _, _)) = ctx.object_pos(player) else {
            continue;
        };
        let (target, yaw) = if x < HALL_CENTER.0 {
            (left, 118)
        } else {
            (right, 62)
        };
        let packet = packets::special_camera(target, 1000, yaw, 0, 0, 0, hold_ms, 0, 1, 0, 0, 0);
        broadcast::broadcast_including_self(ctx.world, player, &packet);
    }
}

fn start_fight(ctx: &mut QuestCtx) {
    let s = &ctx.world.frintezza;
    let mut fighters: Vec<i32> = s.breaths.to_vec();
    fighters.extend(s.evil_spirits);
    let scarlet = s.weak_scarlet;
    for oid in fighters.iter().copied().filter(|&oid| oid != 0) {
        release(ctx.world, oid);
    }
    if scarlet != 0 {
        set_invul(ctx.world, scarlet, false);
        release(ctx.world, scarlet);
        set_running(ctx.world, scarlet);
    }
    for spirit in ctx.world.frintezza.evil_spirits {
        if spirit != 0 {
            after(ctx, "spawn_minion", FIRST_HELPER_MS, spirit);
        }
    }
}

fn hold_tomb(ctx: &mut QuestCtx) {
    for oid in creatures_in_tomb(ctx.world) {
        ctx.clear_target_of(oid);
        hold(ctx.world, oid);
    }
}

fn release_tomb(ctx: &mut QuestCtx) {
    let frintezza = ctx.world.frintezza.frintezza;
    for oid in creatures_in_tomb(ctx.world) {
        if oid != frintezza {
            release(ctx.world, oid);
        }
    }
}

/// `stop_npc`: remembers where Scarlet faces, in degrees.
fn remember_angle(ctx: &mut QuestCtx) {
    let heading = ctx.npc_heading(ctx.npc);
    let degrees = (f64::from(heading) / 182.044444444) as i32;
    state(ctx).angle = if heading < 32768 {
        (180 - degrees).abs()
    } else {
        (540 - degrees).abs()
    };
}

fn first_change_done(ctx: &mut QuestCtx) {
    let scarlet = ctx.world.frintezza.weak_scarlet;
    let frintezza = ctx.world.frintezza.frintezza;
    social(ctx.world, scarlet, 4);
    ctx.apply_skill_effects(scarlet, scarlet, DAEMON_MORPH, 1);
    set_looks(ctx.world, scarlet, 54.0, 109.4);
    after(ctx, "morph_end", 6000, scarlet);
    after(ctx, "start_pc", 3000, 0);
    after(ctx, "start_npc", 3000, scarlet);
    let song_delay = 10_000 + ctx.roll(10_000) as u64;
    after(ctx, "songs_play", song_delay, frintezza);
    let skill_delay = 10_000 + ctx.roll(10_000) as u64;
    after(ctx, "scarlet_acts", skill_delay, scarlet);
}

/// `morph_06`: Scarlet is replaced by a copy that cannot fight, to die in the
/// scene.
fn replace_weak_scarlet(ctx: &mut QuestCtx) {
    let frintezza = ctx.world.frintezza.frintezza;
    camera(ctx.world, frintezza, 250, 120, 15, 0, 10_000);
    ctx.cancel_script_timers("loc_check");
    let old = ctx.world.frintezza.weak_scarlet;
    let place = ctx.npc_location(old).unwrap_or(SCARLET_PLACE);
    delete(ctx, old);
    let scarlet = spawn_held(ctx, WEAK_SCARLET, place, true);
    set_weapon(ctx.world, scarlet, SCARLET_SECOND_WEAPON);
    let s = state(ctx);
    s.scarlet_place = place;
    s.weak_scarlet = scarlet;
    after(ctx, "morph_07", 7000, frintezza);
}

fn spawn_strong_scarlet(ctx: &mut QuestCtx) {
    let place = ctx.world.frintezza.scarlet_place;
    let scarlet = spawn_held(ctx, STRONG_SCARLET, place, true);
    let now = ctx.world.tick;
    let s = state(ctx);
    s.strong_scarlet = scarlet;
    s.last_form_since_tick = now;
    if let Some(channel) = s.channel {
        command_channel::grant_loot_rights(ctx.world, scarlet, channel);
    }
    let angle = ctx.world.frintezza.angle;
    camera(ctx.world, scarlet, 450, angle, 12, 500, 14_000);
    after(ctx, "morph_14", 3000, scarlet);
    if scarlet != 0 {
        ctx.start_script_timer("loc_check", 60_000, scarlet, 0, true);
    }
}

fn second_change_done(ctx: &mut QuestCtx) {
    let scarlet = ctx.world.frintezza.strong_scarlet;
    let frintezza = ctx.world.frintezza.frintezza;
    social(ctx.world, scarlet, 2);
    ctx.apply_skill_effects(scarlet, scarlet, DAEMON_MORPH, 1);
    set_looks(ctx.world, scarlet, 115.0, 130.0);
    after(ctx, "morph_end", 9000, scarlet);
    after(ctx, "start_pc", 6000, 0);
    after(ctx, "start_npc", 6000, scarlet);
    let song_delay = 10_000 + ctx.roll(10_000) as u64;
    after(ctx, "songs_play", song_delay, frintezza);
    let skill_delay = 10_000 + ctx.roll(10_000) as u64;
    after(ctx, "scarlet_acts", skill_delay, scarlet);
}

/// In ten thousandths, for [`SONGS_BY_CHANCE`].
fn song_chances(ctx: &QuestCtx) -> [i32; 5] {
    let s = &ctx.world.frintezza;
    let is_late = ctx.world.tick - s.last_form_since_tick > TICKS_UNTIL_PLAGUE;
    if s.strong_scarlet != 0 {
        match hp_ratio(ctx.world, s.strong_scarlet) {
            ratio if ratio >= 0.75 => [0, 1500, 625, 2500, 0],
            ratio if ratio >= 0.5 => [1500, 0, 625, 3000, 0],
            ratio if ratio >= 0.25 && is_late => [0, 1500, 0, 3000, 1500],
            ratio if ratio >= 0.1 && is_late => [1500, 0, 625, 3000, 1500],
            ratio if ratio >= 0.1 => [1500, 0, 1500, 3000, 0],
            _ => [1500, 1500, 0, 3000, 0],
        }
    } else if !s.second_form {
        [2000, 2000, 0, 0, 0]
    } else if hp_ratio(ctx.world, s.weak_scarlet) >= 0.5 {
        [1500, 1500, 1000, 2000, 0]
    } else {
        [1000, 2000, 1000, 2000, 0]
    }
}

fn play_song(ctx: &mut QuestCtx) {
    let frintezza = ctx.world.frintezza.frintezza;
    if !is_alive(ctx.world, frintezza) || ctx.world.frintezza.morphing {
        return;
    }
    let chances = song_chances(ctx);
    let song = SONGS_BY_CHANCE
        .into_iter()
        .zip(chances)
        .find(|&(_, chance)| ctx.roll(10_000) < chance)
        .map_or(MELODY_ONLY, |(song, _)| song);
    state(ctx).song = song;
    // Psycho Symphony waits while a Disrupting Arrow holds Frintezza.
    if song == PSYCHO_SYMPHONY && ctx.is_affected_by_skill(frintezza, DISRUPTING_ARROW) {
        after(ctx, "songs_play", 10_000, frintezza);
        return;
    }
    let cast_ms = SONG_CAST_MS[song];
    state(ctx).song_end_tick = ctx.world.tick + cast_ms * TICKS_PER_SECOND / 1000;
    self_cast_visual(
        ctx.world,
        frintezza,
        frintezza,
        if song == MELODY_ONLY {
            (MELODY, 1)
        } else {
            (SONG_SKILL, song as i32)
        },
        cast_ms,
    );
    show_to_tomb(
        ctx.world,
        &ex_show_screen_message(SONG_NAMES[song], 2, 3000),
    );
    if song != MELODY_ONLY {
        after(ctx, "songs_effect", SONG_TICK_MS, frintezza);
    }
    after(ctx, "songs_play", SONG_REPLAY_MS[song], frintezza);
}

/// While a song plays, it reaches the hall every 9 seconds: its effect on
/// the players, and a skill on the monsters.
fn song_effect(ctx: &mut QuestCtx) {
    let frintezza = ctx.world.frintezza.frintezza;
    if !is_alive(ctx.world, frintezza) || ctx.world.tick >= ctx.world.frintezza.song_end_tick {
        return;
    }
    let song = ctx.world.frintezza.song;
    let (monster_skill, monster_skill_level) = SONG_MONSTER_SKILLS[song];
    for oid in creatures_in_tomb(ctx.world) {
        if is_dead(ctx.world, oid) {
            continue;
        }
        if is_player(ctx.world, oid) {
            if ctx.roll(100) < SONG_PLAYER_CHANCES[song] {
                ctx.apply_skill_effects(frintezza, oid, SONG_PLAYER_SKILL, song as i32);
                if song >= 4 {
                    let skill = SmParam::SkillName {
                        id: SONG_PLAYER_SKILL,
                        level: song as i32,
                    };
                    let message = sm_ids::THE_EFFECTS_OF_S1_FLOW_THROUGH_YOU;
                    helpers::send_sm_to_player(ctx.world, oid, message, &[skill]);
                }
            }
        } else if monster_skill != 0 && is_monster(ctx.world, oid) {
            ctx.apply_skill_effects(frintezza, oid, monster_skill, monster_skill_level);
        }
    }
    after(ctx, "songs_effect", SONG_TICK_MS, frintezza);
}

fn end_yoke(ctx: &mut QuestCtx) {
    for player in players_in_zone(ctx.world, TOMB_ZONE) {
        set_floating(ctx.world, player, false);
        release(ctx.world, player);
        set_paralyzed(ctx.world, player, false);
        crate::game_loop::character::player_info::broadcast_user_info(ctx.world, player);
    }
    state(ctx).yoke_used = false;
}

/// Players caught by the Yoke of Scarlet float, unable to act, for 25
/// seconds.
fn float_yoked(ctx: &mut QuestCtx) {
    let scarlet = ctx.npc;
    if is_casting(ctx.world, scarlet) {
        after(ctx, "float_effect", 500, scarlet);
        return;
    }
    for player in players_in_zone(ctx.world, TOMB_ZONE) {
        if !ctx.is_affected_by_skill(player, YOKE_OF_SCARLET) {
            continue;
        }
        hold(ctx.world, player);
        set_paralyzed(ctx.world, player, true);
        set_floating(ctx.world, player, true);
        crate::game_loop::character::player_info::broadcast_user_info(ctx.world, player);
    }
    after(ctx, "stop_effect", 25_000, scarlet);
}

fn stop_attacks(ctx: &mut QuestCtx) {
    for timer in ["scarlet_acts", "songs_play", "songs_effect"] {
        ctx.cancel_script_timers(timer);
    }
    let frintezza = ctx.world.frintezza.frintezza;
    if frintezza != 0 {
        show_to_tomb(ctx.world, &magic_skill_canceld(frintezza));
    }
}

/// Watches Scarlet's last form for her death, for 3 seconds after a blow
/// that could kill her.
fn watch_death(ctx: &mut QuestCtx) {
    let scarlet = ctx.npc;
    if is_dead(ctx.world, scarlet) {
        state(ctx).morphing = true;
        if let Some((x, y, z)) = ctx.object_pos(scarlet) {
            show_to_tomb(ctx.world, &play_sound_at("BS01_D", scarlet, x, y, z));
        }
        let frintezza = ctx.world.frintezza.frintezza;
        after(ctx, "attack_stop", 0, frintezza);
        after(ctx, "stop_pc", 0, 0);
        after(ctx, "stop_npc", 0, scarlet);
        after(ctx, "morph_16", 0, scarlet);
        return;
    }
    // CT_0 looks every 10 ms; a timer here waits at least one tick.
    let tick_ms = (1000 / TICKS_PER_SECOND) as i32;
    state(ctx).death_watch_ms += tick_ms;
    if ctx.world.frintezza.death_watch_ms < DEATH_WATCH_MS {
        after(ctx, "check_hp", 0, scarlet);
    } else {
        let s = state(ctx);
        s.watching_death = false;
        s.death_watch_ms = 0;
    }
}

/// Scarlet uses one skill after the other.
fn scarlet_acts(ctx: &mut QuestCtx) {
    let scarlet = ctx.npc;
    let s = &ctx.world.frintezza;
    let is_there = [s.weak_scarlet, s.strong_scarlet].contains(&scarlet);
    if !is_there || !is_alive(ctx.world, scarlet) || s.morphing {
        return;
    }
    after(ctx, "scarlet_acts", SCARLET_ACTS_MS, scarlet);
    let aggro = ctx.world.objects.get_component::<AggroList>(&scarlet);
    let target = aggro.and_then(|aggro| aggro.most_hated());
    if is_casting(ctx.world, scarlet) || target.is_none() {
        return;
    }
    let skill = pick_scarlet_skill(ctx, scarlet);
    if !cast_scarlet_skill(ctx, scarlet, target, skill) {
        let swing = scarlet_phase(ctx, scarlet).swing;
        cast_scarlet_skill(ctx, scarlet, target, swing);
    }
}

fn scarlet_phase(ctx: &QuestCtx, scarlet: i32) -> &'static ScarletPhase {
    let s = &ctx.world.frintezza;
    let phases: &[ScarletPhase] = if s.third_form {
        &LAST_FORM
    } else if s.second_form {
        &SECOND_FORM
    } else {
        &FIRST_FORM
    };
    let health = hp_ratio(ctx.world, scarlet);
    let current = phases.iter().find(|phase| health > phase.min_health_ratio);
    current.unwrap_or(&phases[phases.len() - 1])
}

fn pick_scarlet_skill(ctx: &mut QuestCtx, scarlet: i32) -> ScarletSkill {
    let phase = scarlet_phase(ctx, scarlet);
    let can_charge = in_boss_zone_strict(ctx.world, CHARGE_ZONE, scarlet);
    let charges_left = std::mem::take(&mut state(ctx).charges_left);
    let succeeds = |chance: i32| ctx.roll(10_000) < chance;
    if charges_left > 0 && can_charge {
        state(ctx).charges_left = charges_left - 1;
        if charges_left == 1 {
            phase.charge_all
        } else {
            phase.charge
        }
    } else if succeeds(phase.charge_all_chance) && can_charge {
        phase.charge_all
    } else if succeeds(phase.charge_series_chance) && can_charge {
        state(ctx).charges_left = 2;
        phase.charge
    } else if succeeds(phase.yoke_chance) && !ctx.world.frintezza.yoke_used {
        (YOKE_OF_SCARLET, 1)
    } else if succeeds(phase.magic_circle_chance) {
        phase.magic_circle
    } else if succeeds(phase.drain_chance) {
        DRAIN
    } else {
        phase.swing
    }
}

/// Whether she began. Out of reach she runs on to her target.
fn cast_scarlet_skill(
    ctx: &mut QuestCtx,
    scarlet: i32,
    target: Option<i32>,
    (skill_id, level): ScarletSkill,
) -> bool {
    let skill = crate::game_loop::skills::skill_by_id(ctx.world, skill_id, level);
    let range = skill.map_or(0, |skill| skill.cast_range);
    let is_in_range = range <= 0
        || target.is_some_and(|target| {
            let range = f64::from(range);
            crate::geo::distance::within_3d_collision(ctx.world, scarlet, target, range)
        });
    if !is_in_range {
        return false;
    }
    ai::stop_npc(ctx.world, scarlet);
    cast::do_cast(ctx.world, scarlet, target, skill_id, level);
    let has_begun = is_casting(ctx.world, scarlet);
    if has_begun && skill_id == YOKE_OF_SCARLET {
        state(ctx).yoke_used = true;
        after(ctx, "float_effect", 3500, scarlet);
    }
    has_begun
}

/// Calls the helpers of an Evil Spirit one by one until it has all of them.
fn call_next_helper(ctx: &mut QuestCtx) {
    let spirit = ctx.npc;
    let Some(slot) = slot_of_spirit(ctx, spirit) else {
        return;
    };
    if ctx.world.frintezza.helpers_called[slot] >= MAX_HELPERS[slot] {
        return;
    }
    state(ctx).helpers_called[slot] += 1;
    call_helper(ctx);
    after(ctx, "spawn_minion", NEXT_HELPER_MS, spirit);
}

fn slot_of_spirit(ctx: &QuestCtx, spirit: i32) -> Option<usize> {
    let mut spirits = ctx.world.frintezza.evil_spirits.iter();
    spirits.position(|&oid| oid == spirit && oid != 0)
}

fn call_helper(ctx: &mut QuestCtx) {
    let spirit = ctx.npc;
    let frintezza = ctx.world.frintezza.frintezza;
    let slot = slot_of_spirit(ctx, spirit)
        .filter(|_| is_alive(ctx.world, spirit) && is_alive(ctx.world, frintezza));
    let (Some(slot), Some(spirit_id)) = (slot, npc::npc_id_of(ctx.world, spirit)) else {
        return;
    };
    let place = ctx.npc_location(spirit).unwrap_or_default();
    let helper = spawn(ctx, spirit_id + 2, place);
    if helper != 0 {
        state(ctx).helpers.push((helper, slot));
        after(ctx, "action", 200, helper);
    }
}

/// Another one comes in its place, as long as the Evil Spirit lives.
fn on_helper_killed(ctx: &mut QuestCtx) {
    let killed = ctx.npc;
    let s = state(ctx);
    let Some(index) = s.helpers.iter().position(|&(helper, _)| helper == killed) else {
        return;
    };
    let (_, slot) = s.helpers.swap_remove(index);
    s.helpers_killed += 1;
    let (spirit, timer) = (
        s.evil_spirits[slot],
        format!("helper_returns_{}", s.helpers_killed),
    );
    after(ctx, &timer, HELPER_RETURNS_MS, spirit);
}

fn delete_helpers(ctx: &mut QuestCtx) {
    let helpers = std::mem::take(&mut state(ctx).helpers);
    for (helper, _) in helpers {
        delete(ctx, helper);
    }
}

fn fail_rooms(ctx: &mut QuestCtx) {
    let guide = ctx.npc;
    let message = "Exceeded his time limit, challenge failed!";
    let packet = packets::npc_say(guide, packets::CHAT_NPC_SHOUT, GUIDE, message);
    show_to_tomb(ctx.world, &packet);
    oust_all_players(ctx.world);
    ctx.cancel_script_timers("waiting");
    ctx.cancel_script_timers("frintezza_despawn");
    for timer in ["clean", "close", "room1_del", "room2_del"] {
        after(ctx, timer, 1000, 0);
    }
    set_status(ctx.world, status::DORMANT);
}

fn give_up_if_idle(ctx: &mut QuestCtx) {
    if ctx.world.tick - ctx.world.frintezza.last_attack_tick <= MAX_TICKS_WITHOUT_ATTACK {
        return;
    }
    oust_all_players(ctx.world);
    stop_room_clock(ctx);
    for timer in ["loc_check", "spawn_minion"] {
        ctx.cancel_script_timers(timer);
    }
    for timer in [
        "clean",
        "close",
        "attack_stop",
        "room1_del",
        "room3_del",
        "minions_despawn",
    ] {
        after(ctx, timer, 1000, 0);
    }
    set_status(ctx.world, status::DORMANT);
    ctx.cancel_script_timers("frintezza_despawn");
}

fn on_scarlet_attacked(ctx: &mut QuestCtx) {
    let scarlet = ctx.npc;
    let fighting = status_of(ctx.world) == status::FIGHTING;
    let s = &ctx.world.frintezza;
    let (second, third, morphing) = (s.second_form, s.third_form, s.morphing);
    let frintezza = s.frintezza;
    let hp = hp_ratio(ctx.world, scarlet);
    if ctx.npc_id == WEAK_SCARLET && !second && !third && !morphing && hp < 0.6 && fighting {
        after(ctx, "attack_stop", 0, frintezza);
        let s = state(ctx);
        (s.second_form, s.morphing) = (true, true);
        after(ctx, "stop_pc", 1000, 0);
        after(ctx, "stop_npc", 1000, scarlet);
        after(ctx, "morph_01", 1100, scarlet);
    } else if ctx.npc_id == WEAK_SCARLET && second && !third && !morphing && hp <= 0.2 && fighting {
        after(ctx, "attack_stop", 0, frintezza);
        let s = state(ctx);
        (s.third_form, s.morphing) = (true, true);
        after(ctx, "stop_pc", 2000, 0);
        after(ctx, "stop_npc", 2000, scarlet);
        after(ctx, "morph_05a", 2000, scarlet);
        after(ctx, "morph_05", 2100, scarlet);
    } else if ctx.npc_id == STRONG_SCARLET && second && third && fighting {
        // The hit has already been taken here, so this asks whether one more
        // like it would kill her.
        let hp_left = ctx.npc_current_hp(scarlet);
        if !ctx.world.frintezza.watching_death && ctx.attack_damage() >= hp_left {
            state(ctx).watching_death = true;
            after(ctx, "check_hp", 0, scarlet);
        }
    }
}

fn on_breath_attacked(ctx: &mut QuestCtx) {
    let breath = ctx.npc;
    if ctx.world.frintezza.breath_exploded || hp_ratio(ctx.world, breath) >= 0.1 {
        return;
    }
    if ctx.roll(100) < 30 {
        state(ctx).breath_exploded = true;
        after(ctx, "bomber", 3000, breath);
        cast::do_cast(ctx.world, breath, Some(breath), BOMBER_GHOST, 1);
    }
}

fn on_strong_scarlet_killed(ctx: &mut QuestCtx) {
    let scarlet = ctx.npc;
    if status_of(ctx.world) != status::FIGHTING {
        return;
    }
    if !ctx.world.frintezza.watching_death {
        state(ctx).watching_death = true;
        after(ctx, "stop_pc", 0, 0);
        after(ctx, "stop_npc", 0, scarlet);
        after(ctx, "morph_16", 0, scarlet);
        return;
    }
    for timer in ["loc_check", "spawn_minion", "frintezza_despawn"] {
        ctx.cancel_script_timers(timer);
    }
    // In CT_0 these hang on Scarlet, whose corpse is gone after 7 seconds,
    // so they never come and the tomb is never cleaned.
    after(ctx, "clean", 30_000, 0);
    after(ctx, "close", 30_000, 0);
    after(ctx, "room3_del", 60_000, 0);
    after(ctx, "minions_despawn", 60_000, 0);
    after(ctx, "remove_players", CUBE_LIFETIME_MS, 0);
    let window = ctx.world.cfg.grand_boss.frintezza;
    grand_boss::start_respawn_window(ctx.world, FRINTEZZA, window);
}

fn on_room_monster_killed(ctx: &mut QuestCtx) {
    match ctx.npc_id {
        HALL_ALARM_DEVICE => on_alarm_destroyed(ctx),
        DARK_CHOIR_PLAYER => {
            state(ctx).killed_choir_players += 1;
            if ctx.world.frintezza.killed_choir_players == 2 {
                set_doors(
                    ctx.world,
                    ROOM1_EXIT_DOORS.into_iter().chain(ROOM2_EXIT_DOORS),
                    false,
                );
                let players = ctx.world.frintezza.players_inside.clone();
                let on_the_way = players.into_iter().filter(|&player| {
                    is_in_tomb(ctx.world, player)
                        && ctx
                            .object_pos(player)
                            .is_some_and(|(_, y, _)| y > HALL_ENTRY_Y)
                });
                if on_the_way.count() == 0 {
                    after(ctx, "room2_del", 100, 0);
                    stop_room_clock(ctx);
                } else {
                    set_doors(ctx.world, SECOND_DOORS, true);
                    after(ctx, "room2_spawn2", 1000, 0);
                }
            }
        }
        DARK_CHOIR_CAPTAIN => {
            state(ctx).killed_choir_captains += 1;
            if ctx.world.frintezza.killed_choir_captains == 8 {
                after(ctx, "room2_del", 100, 0);
                set_doors(ctx.world, ROOM2_EXIT_DOORS, true);
                stop_room_clock(ctx);
            }
        }
        _ => {}
    }
}

fn on_alarm_destroyed(ctx: &mut QuestCtx) {
    let destroyed_before = ctx.world.frintezza.killed_alarms;
    if destroyed_before >= ALARM_DEVICES {
        return;
    }
    let slot = destroyed_before as usize;
    let opens = CHANCES_TO_OPEN_THE_WAY
        .get(slot)
        .is_none_or(|&chance| ctx.roll(100) < chance);
    if !opens {
        state(ctx).killed_alarms += 1;
        call_room1_helpers(ctx, HELPERS_BY_DEVICE[slot]);
        return;
    }
    state(ctx).killed_alarms = ALARM_DEVICES;
    npc::say::npc_shout_text(ctx.world, ctx.npc, "De-activate the alarm.");
    after(ctx, "room1_del", 100, 0);
    after(ctx, "room2_spawn", 100, 0);
    set_doors(ctx.world, ROOM1_EXIT_DOORS, true);
    set_doors(ctx.world, FIRST_DOORS, true);
}

/// They appear anywhere in the first room, a square standing on its corner.
fn call_room1_helpers(ctx: &mut QuestCtx, npc_id: i32) {
    const HALF_SIDE: i32 = 450;
    let (center_x, center_y, z) = ROOM1_CENTER;
    for _ in 0..HELPERS_PER_DEVICE {
        let (a, b) = (
            ctx.roll_range(-HALF_SIDE, HALF_SIDE),
            ctx.roll_range(-HALF_SIDE, HALF_SIDE),
        );
        let helper = spawn(ctx, npc_id, (center_x + a - b, center_y + a + b, z, 0));
        if helper != 0 {
            state(ctx).room1_mobs.push(helper);
        }
    }
}

fn stop_room_clock(ctx: &mut QuestCtx) {
    ctx.cancel_script_timers("room_final");
    for minutes in MINUTES_LEFT_SHOWN {
        ctx.cancel_script_timers(&format!("minutes_left_{minutes}"));
    }
}

pub struct Frintezza;

impl QuestScript for Frintezza {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Frintezza"
    }
    fn html_dir(&self) -> &'static str {
        "ai/bosses/Frintezza"
    }
    fn start_npcs(&self) -> &[i32] {
        &[GUIDE, TELEPORT_CUBE]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[GUIDE, TELEPORT_CUBE]
    }
    fn attack_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn skill_see_npcs(&self) -> &[i32] {
        &[FRINTEZZA]
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        make_first_doors_untargetable(ctx.world);
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        enter_tomb(ctx)
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if event == "EXIT" && ctx.npc_id == TELEPORT_CUBE {
            let (x, y, z) = EXIT;
            let (x, y) = (x + ctx.roll(500), y + ctx.roll(500));
            death::teleport_player(ctx.world, ctx.player, x, y, z);
        }
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        let s = &ctx.world.frintezza;
        let (frintezza, weak_scarlet, strong_scarlet) =
            (s.frintezza, s.weak_scarlet, s.strong_scarlet);
        let (overhead, frintezza_dummy, scarlet_dummy) =
            (s.overhead_dummy, s.frintezza_dummy, s.scarlet_dummy);
        let angle = s.angle;
        match name {
            "waiting" => {
                after(ctx, "close", 27_000, 0);
                after(ctx, "camera_1", 30_000, 0);
                let (x, y, z) = HALL_CENTER;
                show_to_tomb(ctx.world, &earthquake(x, y, z, 45, 27));
            }
            "room1_spawn" => {
                let mobs = spawn_mobs(ctx, &ROOM1_MOBS);
                state(ctx).room1_mobs.extend(mobs);
            }
            "room2_spawn" => {
                let mobs = spawn_mobs(ctx, &ROOM2_CHOIR_PLAYERS);
                state(ctx).room2_mobs.extend(mobs);
            }
            "room2_spawn2" => {
                let mobs = spawn_mobs(ctx, &ROOM2_CORRIDORS);
                state(ctx).room2_mobs.extend(mobs);
            }
            "room1_del" => {
                let mobs = std::mem::take(&mut state(ctx).room1_mobs);
                delete_room(ctx, mobs);
            }
            "room2_del" => {
                let mobs = std::mem::take(&mut state(ctx).room2_mobs);
                delete_room(ctx, mobs);
                // Not after a failed attempt: CT_0 would play the scene in an
                // empty hall and keep the tomb closed.
                if status_of(ctx.world) == status::WAITING {
                    after(ctx, "waiting", 180_000, 0);
                }
            }
            "room3_del" => delete_hall(ctx),
            "clean" => clean(state(ctx)),
            "close" => close_all_doors(ctx.world),
            "loc_check" => keep_scarlet_in_hall(ctx),
            "camera_1" => begin_intro(ctx),
            "camera_2" => {
                camera(ctx.world, overhead, 0, 75, -89, 0, 100);
                after(ctx, "camera_2b", 0, overhead);
            }
            "camera_2b" => {
                camera(ctx.world, overhead, 0, 75, -89, 0, 100);
                after(ctx, "camera_3", 0, overhead);
            }
            "camera_3" => {
                camera(ctx.world, overhead, 300, 90, -10, 6500, 7000);
                spawn_frintezza_and_breaths(ctx);
                after(ctx, "camera_4", 6500, overhead);
            }
            "camera_4" => {
                camera(ctx.world, frintezza_dummy, 1800, 90, 8, 6500, 7000);
                after(ctx, "camera_5", 900, frintezza_dummy);
            }
            "camera_5" => {
                camera(ctx.world, frintezza_dummy, 140, 90, 10, 2500, 4500);
                after(ctx, "camera_5b", 4000, frintezza_dummy);
            }
            "camera_5b" => {
                camera(ctx.world, frintezza, 40, 75, -10, 0, 1000);
                after(ctx, "camera_6", 0, frintezza);
            }
            "camera_6" => {
                camera(ctx.world, frintezza, 40, 75, -10, 0, 12_000);
                after(ctx, "camera_7", 1350, frintezza);
            }
            "camera_7" => {
                social(ctx.world, frintezza, 2);
                after(ctx, "camera_8", 7000, frintezza);
            }
            "camera_8" => {
                after(ctx, "camera_9", 1000, frintezza);
                delete(ctx, frintezza_dummy);
                state(ctx).frintezza_dummy = 0;
            }
            "camera_9" => {
                let [_, middle_a, middle_b, _] = ctx.world.frintezza.breaths;
                social(ctx.world, middle_a, 1);
                social(ctx.world, middle_b, 1);
                after(ctx, "camera_9b", 400, frintezza);
            }
            "camera_9b" => {
                let [outer_a, _, _, outer_b] = ctx.world.frintezza.breaths;
                social(ctx.world, outer_a, 1);
                social(ctx.world, outer_b, 1);
                show_breaths(ctx, 1000);
                after(ctx, "camera_9c", 0, frintezza);
            }
            "camera_9c" => {
                show_breaths(ctx, 10_000);
                after(ctx, "camera_10", 2000, frintezza);
            }
            "camera_10" => {
                camera(ctx.world, frintezza, 240, 90, 0, 0, 1000);
                after(ctx, "camera_11", 0, frintezza);
            }
            "camera_11" => {
                camera(ctx.world, frintezza, 240, 90, 25, 5500, 10_000);
                social(ctx.world, frintezza, 3);
                let dummies = std::mem::take(&mut state(ctx).portrait_dummies);
                for dummy in dummies {
                    delete(ctx, dummy);
                }
                after(ctx, "camera_12", 4500, frintezza);
            }
            "camera_12" => {
                camera(ctx.world, frintezza, 100, 195, 35, 0, 10_000);
                after(ctx, "camera_13", 700, frintezza);
            }
            "camera_13" => {
                camera(ctx.world, frintezza, 100, 195, 35, 0, 10_000);
                after(ctx, "camera_14", 1300, frintezza);
            }
            "camera_14" => {
                camera(ctx.world, frintezza, 120, 180, 45, 1500, 10_000);
                self_cast_visual(ctx.world, frintezza, frintezza, (MELODY, 1), 34_000);
                after(ctx, "camera_16", 1500, frintezza);
            }
            "camera_16" => {
                camera(ctx.world, frintezza, 520, 135, 45, 8000, 10_000);
                after(ctx, "camera_17", 7500, frintezza);
            }
            "camera_17" => {
                camera(ctx.world, frintezza, 1500, 110, 25, 10_000, 13_000);
                after(ctx, "camera_18", 9500, frintezza);
            }
            "camera_18" => {
                camera(ctx.world, overhead, 930, 160, -20, 0, 1000);
                after(ctx, "camera_18b", 0, overhead);
            }
            "camera_18b" => {
                camera(ctx.world, overhead, 600, 180, -25, 0, 10_000);
                self_cast_visual(
                    ctx.world,
                    scarlet_dummy,
                    overhead,
                    (DIMENSIONAL_SHOCK, 1),
                    5800,
                );
                let (x, y, z, heading) = SCARLET_PLACE;
                let scarlet = ctx
                    .add_spawn_summoned(WEAK_SCARLET, x, y, z, heading, false, 0)
                    .unwrap_or(0);
                if scarlet != 0 {
                    set_invul(ctx.world, scarlet, true);
                    set_immobilized(ctx.world, scarlet, true);
                    set_skills_disabled(ctx.world, scarlet, true);
                }
                state(ctx).weak_scarlet = scarlet;
                after(ctx, "camera_19", 2400, scarlet_dummy);
                after(ctx, "camera_19b", 5000, scarlet_dummy);
            }
            "camera_19" => {
                let (x, y, z, _) = SCARLET_PLACE;
                if weak_scarlet != 0 {
                    let heading = ctx.npc_heading(weak_scarlet);
                    npc::relocate_npc(ctx.world, weak_scarlet, x, y, z, heading);
                }
            }
            "camera_19b" => {
                camera(ctx.world, scarlet_dummy, 800, 180, 10, 1000, 10_000);
                after(ctx, "camera_20", 2100, scarlet_dummy);
            }
            "camera_20" => {
                camera(ctx.world, weak_scarlet, 300, 60, 8, 0, 10_000);
                after(ctx, "camera_21", 2000, weak_scarlet);
            }
            "camera_21" => {
                camera(ctx.world, weak_scarlet, 500, 90, 10, 3000, 5000);
                after(ctx, "camera_22", 3000, weak_scarlet);
            }
            "camera_22" => {
                spawn_evil_spirits(ctx);
                delete(ctx, overhead);
                delete(ctx, scarlet_dummy);
                let s = state(ctx);
                (s.overhead_dummy, s.scarlet_dummy) = (0, 0);
                after(ctx, "camera_23", 2000, weak_scarlet);
                after(ctx, "start_pc", 2000, 0);
                if weak_scarlet != 0 {
                    ctx.start_script_timer("loc_check", 60_000, weak_scarlet, 0, true);
                }
                let song_delay = 10_000 + ctx.roll(10_000) as u64;
                after(ctx, "songs_play", song_delay, frintezza);
                let skill_delay = 10_000 + ctx.roll(10_000) as u64;
                after(ctx, "scarlet_acts", skill_delay, weak_scarlet);
            }
            "camera_23" => start_fight(ctx),
            "stop_pc" => hold_tomb(ctx),
            "stop_npc" => remember_angle(ctx),
            "start_pc" => release_tomb(ctx),
            "start_npc" => {
                set_running(ctx.world, npc);
                set_invul(ctx.world, npc, false);
            }
            "morph_end" => state(ctx).morphing = false,
            "morph_01" => {
                camera(ctx.world, weak_scarlet, 250, angle, 12, 2000, 15_000);
                after(ctx, "morph_02", 3000, weak_scarlet);
            }
            "morph_02" => {
                social(ctx.world, weak_scarlet, 1);
                set_weapon(ctx.world, weak_scarlet, SCARLET_SECOND_WEAPON);
                after(ctx, "morph_03", 4000, weak_scarlet);
            }
            "morph_03" => after(ctx, "morph_04", 1500, weak_scarlet),
            "morph_04" => first_change_done(ctx),
            "morph_05a" => social(ctx.world, frintezza, 4),
            "morph_05" => {
                camera(ctx.world, frintezza, 250, 120, 15, 0, 1000);
                after(ctx, "morph_06", 0, frintezza);
            }
            "morph_06" => replace_weak_scarlet(ctx),
            "morph_07" => {
                self_cast_visual(ctx.world, frintezza, frintezza, (MELODY, 1), 34_000);
                camera(ctx.world, frintezza, 500, 70, 15, 3000, 10_000);
                after(ctx, "morph_08", 3000, frintezza);
            }
            "morph_08" => {
                camera(ctx.world, frintezza, 2500, 90, 12, 6000, 10_000);
                after(ctx, "morph_09", 3000, frintezza);
            }
            "morph_09" => {
                camera(ctx.world, weak_scarlet, 250, angle, 12, 0, 1000);
                after(ctx, "morph_10", 0, weak_scarlet);
            }
            "morph_10" => {
                camera(ctx.world, weak_scarlet, 250, angle, 12, 0, 10_000);
                after(ctx, "morph_11", 500, weak_scarlet);
            }
            "morph_11" => {
                npc::npc_do_die(ctx.world, weak_scarlet, weak_scarlet);
                camera(ctx.world, weak_scarlet, 450, angle, 14, 8000, 8000);
                after(ctx, "morph_12", 6250, weak_scarlet);
                // Not on Scarlet, whom `morph_12` deletes at the same moment.
                after(ctx, "morph_13", 6250, 0);
            }
            "morph_12" => {
                delete(ctx, weak_scarlet);
                state(ctx).weak_scarlet = 0;
            }
            "morph_13" => spawn_strong_scarlet(ctx),
            "morph_14" => after(ctx, "morph_15", 5100, strong_scarlet),
            "morph_15" => second_change_done(ctx),
            "morph_16" => {
                camera(ctx.world, strong_scarlet, 300, angle - 180, 5, 0, 7000);
                after(ctx, "morph_17", 0, strong_scarlet);
            }
            "morph_17" => {
                camera(ctx.world, strong_scarlet, 200, angle, 85, 4000, 10_000);
                after(ctx, "morph_17b", 7400, frintezza);
                after(ctx, "morph_18", 7500, frintezza);
            }
            "morph_17b" => npc::npc_do_die(ctx.world, frintezza, frintezza),
            "morph_18" => {
                camera(ctx.world, frintezza, 100, 120, 5, 0, 7000);
                after(ctx, "morph_19", 0, frintezza);
            }
            "morph_19" => {
                camera(ctx.world, frintezza, 100, 90, 5, 5000, 15_000);
                after(ctx, "morph_20", 7000, frintezza);
                after(ctx, "spawn_cubes", 7000, frintezza);
            }
            "morph_20" => {
                camera(ctx.world, frintezza, 900, 90, 25, 7000, 10_000);
                after(ctx, "start_pc", 7000, 0);
            }
            "songs_play" => play_song(ctx),
            "songs_effect" => song_effect(ctx),
            "stop_effect" => end_yoke(ctx),
            "attack_stop" => stop_attacks(ctx),
            "check_hp" => watch_death(ctx),
            "scarlet_acts" => scarlet_acts(ctx),
            "float_effect" => float_yoked(ctx),
            "action" => social(ctx.world, npc, 1),
            "bomber" => state(ctx).breath_exploded = false,
            "room_final" => fail_rooms(ctx),
            "frintezza_despawn" => give_up_if_idle(ctx),
            "minions_despawn" => delete_helpers(ctx),
            "spawn_minion" => call_next_helper(ctx),
            "spawn_cubes" => {
                let (x, y, z, heading) = CUBE_PLACE;
                ctx.add_spawn(TELEPORT_CUBE, x, y, z, heading, false, CUBE_LIFETIME_MS);
            }
            "remove_players" => oust_all_players(ctx.world),
            _ => {
                if let Some(minutes) = name.strip_prefix("minutes_left_") {
                    let left = format!("{minutes} minute(s) are remaining.");
                    show_to_tomb(ctx.world, &ex_show_screen_message(&left, 2, 10_000));
                } else if name.starts_with("helper_returns_") {
                    call_helper(ctx);
                }
            }
        }
    }

    /// A Disrupting Arrow on Frintezza stops his song. The next one comes a
    /// second later.
    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        if skill_id != DISRUPTING_ARROW || !ctx.skill_see_targeted() {
            return;
        }
        let frintezza = ctx.npc;
        ctx.cancel_script_timers("songs_play");
        ctx.cancel_script_timers("songs_effect");
        crate::game_loop::skills::cast::abort_cast(ctx.world, frintezza);
        show_to_tomb(ctx.world, &magic_skill_canceld(frintezza));
        after(ctx, "songs_play", 1000, frintezza);
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        state(ctx).last_attack_tick = ctx.world.tick;
        let npc = ctx.npc;
        match ctx.npc_id {
            FRINTEZZA => {
                if let Some(vitals) = ctx
                    .world
                    .objects
                    .get_component_mut::<crate::model::components::stats::Vitals>(&npc)
                {
                    vitals.cur_hp = f64::from(vitals.max_hp);
                    vitals.cur_mp = 0.0;
                }
            }
            WEAK_SCARLET | STRONG_SCARLET => on_scarlet_attacked(ctx),
            BREATH_OF_HALISHA_A | BREATH_OF_HALISHA_B => on_breath_attacked(ctx),
            _ => {}
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        match ctx.npc_id {
            FRINTEZZA => {}
            STRONG_SCARLET => on_strong_scarlet_killed(ctx),
            BREATH_OF_HALISHA_A | BREATH_OF_HALISHA_B => on_helper_killed(ctx),
            _ => on_room_monster_killed(ctx),
        }
    }
}
