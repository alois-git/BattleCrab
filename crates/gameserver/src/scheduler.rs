//! Runs tasks at a later tick.
//!
//! A task holds object ids and no references. If its target is gone when it fires, nothing
//! happens.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// A duration in milliseconds as `i32`, `i64` or `u64`. Negative values count as 0, which
/// means that the time is already over.
pub(crate) trait Millis: Copy {
    fn to_millis(self) -> u64;
}

macro_rules! impl_millis {
    (signed: $($t:ty),*) => { $(
        impl Millis for $t {
            fn to_millis(self) -> u64 {
                self.max(0) as u64
            }
        }
    )* };
    (unsigned: $($t:ty),*) => { $(
        impl Millis for $t {
            fn to_millis(self) -> u64 {
                self as u64
            }
        }
    )* };
}

impl_millis!(signed: i32, i64, isize);
impl_millis!(unsigned: u32, u64, usize);

/// Converts milliseconds to ticks of 100 ms, rounded up so that nothing happens too early.
/// 0 stays 0, which means this tick. Use `.max(1)` if the task must wait for the next one.
pub(crate) fn ms_to_ticks<T: Millis>(ms: T) -> u64 {
    ms.to_millis().div_ceil(100)
}

/// What happens again and again during the Rainbow Springs game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RainbowSpringsEvent {
    RefillChests,
    Welcome,
    CallWord,
    TellStandings,
    SulfurPulse { arena: usize, pulses_left: u8 },
}

/// What the scheduler can run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduledTask {
    /// Placeholder used by tests and as the template for real tasks.
    Noop {
        object_id: i32,
    },
    /// Checks a chase again after 2 seconds if the way takes longer than 3 seconds.
    ArrivedRevalidate {
        object_id: i32,
    },
    /// The `//server_shutdown|restart` countdown beat (announce marks + the
    /// final `Shutdown::request`).
    ServerShutdownTick,
    /// A planned restart of the server: starts the countdown and plans the next one.
    ServerRestartSchedule,
    /// Sends the player's data 1.5 seconds after dismounting over water. Only then is the
    /// player in the water, and the client needs the swim speeds.
    DismountWaterUserInfo {
        object_id: i32,
    },
    /// Takes a wyvern rider down who stays on a battlefield.
    SiegeWyvernDismount {
        object_id: i32,
    },
    /// Redraws what `//debug doors`, `//debug geodata` and `//debug movement` show.
    DebugDoorTick {
        object_id: i32,
    },
    DebugGeoTick {
        object_id: i32,
    },
    DebugMoveTick {
        object_id: i32,
    },
    /// Runs every 5 seconds for a servitor: counts down its lifetime, consumes its items,
    /// sends the remaining time and calls it back if it is too far from its owner.
    ServitorLifeTick {
        servitor_oid: i32,
    },
    /// Takes one point of mana from a worn shadow item every 60 seconds. The player is
    /// warned at 10, 5 and 1, and the item is destroyed at 0. See
    /// [`crate::game_loop::items::item_mana`].
    ItemManaTick {
        player_object_id: i32,
        item_object_id: i32,
    },
    /// A grand boss may come back.
    GrandBossRespawn {
        boss_id: i32,
    },
    /// `BuyListTaskManager`'s restock beat for one limited-stock buy-list line:
    /// back to `count`. Armed by the first sale after a restock, not by each.
    BuyListRestock {
        list_id: i32,
        item_id: i32,
    },
    /// The outfit from the try-on window comes off, and the client shows the real one
    /// again.
    RemoveWornPreview {
        player_oid: i32,
    },
    ClanHallAuctionEnd {
        hall_id: i32,
    },
    ClanHallRent {
        hall_id: i32,
    },
    ClanHallFunctionFee {
        hall_id: i32,
        function: crate::model::clan_hall::HallFunction,
    },
    /// Writes the grand bosses to the database every five minutes.
    StoreGrandBosses,
    /// Raid bosses that strayed may be teleported home.
    RaidBossHomeCheck,
    /// Removes an NPC that lives only for a limited time.
    DespawnNpc {
        npc_oid: i32,
    },
    /// The next step of a boat: an announcement, the departure or the wait at the dock.
    BoatEngine {
        boat_object_id: i32,
    },
    /// Boats: advance a sailing boat (and its passengers) along its current
    /// leg; on reaching the station it stops and its engine runs 10 ms later.
    BoatMove {
        boat_object_id: i32,
    },
    /// Olympiad: look at the clock every second and do what is due (match hours,
    /// new matches, weekly points, the end of the season).
    OlympiadTick,
    /// The next step before an Olympiad match: a countdown message, the teleport or the
    /// start of the fight.
    OlympiadCountdown {
        arena: usize,
        step: usize,
    },
    /// Checks whether an Olympiad match is over because of a death, a disconnect or the
    /// time limit.
    OlympiadMatchTick {
        arena: usize,
    },
    /// Sends a player out of an instance if they are still dead `EjectDeadPlayerTime`
    /// minutes after dying.
    InstanceEjectDead {
        player_object_id: i32,
    },
    InstanceEmptyCheck {
        instance_id: i32,
    },
    /// A fish bites, or the player learns that there is none. Does nothing if the
    /// player has cast the line again since.
    FishingWaitOver {
        player_object_id: i32,
        cast_seq: u64,
    },
    /// One second of the fight with a fish.
    FishingCombatTick {
        player_object_id: i32,
        seq: u64,
    },
    /// The week of the Fishing Championship ends. A task with an old `seq` does nothing.
    FishingChampionshipFinish {
        seq: u64,
    },
    /// Runs daily at 05:00 and clears the raid points on the first day of the month.
    RaidPointsReset,
    /// A player's cubic checks whether someone needs healing, or disappears at
    /// the end of its time.
    CubicTimer {
        owner_oid: i32,
        /// `ActiveCubic::caster_oid`, so that the timer of a replaced cubic
        /// does nothing.
        cubic_oid: i32,
    },
    /// Runs every 10 seconds for a pet: it gets hungrier and eats from its own inventory
    /// when needed.
    PetFeedTick {
        pet_oid: i32,
    },
    /// Runs every 5 seconds for a Baby Buffalo, Kookaburra or Cougar, which may then heal
    /// its owner. Ends when the pet is gone.
    BabyPetHealTick {
        pet_oid: i32,
    },
    /// Runs every 10 seconds for a rider: the mount gets hungrier and throws the rider off
    /// when it has no food left. Ends when the player dismounts.
    MountFeedTick {
        player_oid: i32,
    },
    /// The first part of a cast is over, and the skill is launched. If `cast_seq` does not
    /// match the player's `CastState`, that cast was aborted and nothing happens.
    SkillLaunch {
        player_object_id: i32,
        cast_seq: u64,
    },
    /// The second part of a cast: takes MP and HP and applies the effects.
    SkillFinish {
        player_object_id: i32,
        cast_seq: u64,
    },
    /// The cast is over after its cool time, and the character can cast again.
    CastEnd {
        player_object_id: i32,
        cast_seq: u64,
    },
    /// Runs repeatedly while a skill is channeled: takes MP, looks for targets again and
    /// applies the channeling effects. Ends when `cast_seq` no longer matches the cast.
    ChannelingTick {
        player_object_id: i32,
        cast_seq: u64,
    },
    /// Runs repeatedly for a totem on the ground, which casts its skill each time. Ends
    /// when the totem is gone.
    EffectPointCast {
        npc_oid: i32,
    },
    /// A totem on the ground disappears after its time.
    EffectPointDespawn {
        npc_oid: i32,
    },
    /// The time of a buff is over.
    BuffExpire {
        player_object_id: i32,
        skill_id: i32,
    },
    /// Sends a character's visual effects 50 ms later. After a change of the model (mount,
    /// dismount, transformation), the client drops the effects it gets at the same time.
    RefreshVisuals {
        object_id: i32,
    },
    /// Runs repeatedly for poison, bleeding and similar effects and deals their damage.
    /// Ends when the effect is gone or was replaced, or the target is dead.
    DamOverTimeTick {
        caster: i32,
        target: i32,
        skill_id: i32,
        skill_level: i32,
        buff_instance_id: u64,
    },
    /// An auto-attack hits its target. Whether it hits and how hard was rolled when the
    /// swing started. Nothing happens if one of the two is dead or gone.
    AttackHit {
        attacker: i32,
        target: i32,
        damage: i32,
        miss: bool,
        crit: bool,
        /// The attacker's `AttackState::swing_seq` when the swing started. Another value
        /// now means that the swing was aborted.
        swing_seq: u64,
    },
    /// The Rust `EVT_READY_TO_ACT`: a player's swing period ended
    /// (`attack_end_tick`), releasing whatever action the swing held back
    /// (`run_queued_action`); a no-op when nothing is queued.
    AttackFinish {
        object_id: i32,
    },
    /// The Force charges expire. `seq` is the `Player::charges_seq` of the
    /// charges it was started for; a mismatch means they are gone already.
    ResetCharges {
        player_oid: i32,
        seq: u64,
    },
    /// Kills an NPC, which leaves a corpse. [`DespawnNpc`](Self::DespawnNpc) just removes
    /// it.
    NpcSuicide {
        npc_oid: i32,
    },
    /// An NPC can attack again. This lets it think at once instead of at its next turn,
    /// which comes once per second.
    NpcAttackReady {
        npc_oid: i32,
    },
    /// `DecayTaskManager` firing for a dead NPC: the corpse disappears.
    NpcDecay {
        npc_object_id: i32,
    },
    /// A raid boss whose respawn time is saved (`dbSave`) comes back. The task names its
    /// spawn line and not an object id, because the boss is not in the world yet. See
    /// [`crate::game_loop::boss_respawn`].
    BossRespawn {
        spawn_ref: (usize, usize, usize),
    },
    /// A minion comes back to its leader. See [`crate::game_loop::npc::minions`].
    MinionRespawn {
        master_object_id: i32,
        minion_npc_id: i32,
    },
    /// An NPC decides again, see [`crate::game_loop::npc::ai::answer_attack_soon`].
    NpcThink {
        npc_object_id: i32,
    },
    /// An archer backs off from the one who hit it from close by.
    ArcherRetreat {
        npc_object_id: i32,
        attacker_object_id: i32,
    },
    /// A minion whose leader died leaves unless it is fighting.
    OrphanedMinionCheck {
        minion_object_id: i32,
    },
    /// `ItemsOnGroundManager` cleanup: a dropped ground item auto-destroys after
    /// its lifetime elapses.
    GroundItemDecay {
        item_object_id: i32,
    },
    /// Spawns an NPC again after its death, from its line in `GameData.spawn_data`.
    NpcRespawn {
        spawn_idx: usize,
        group_idx: usize,
        npc_idx: usize,
    },
    /// The leader's request to dissolve the clan is due. Nothing happens if the request was
    /// cancelled, because `dissolving_expiry_time` is then 0. Boot schedules it again.
    ClanDissolve {
        clan_id: i32,
    },
    /// A party or friend invitation was not answered in time. Clears the player's
    /// `PendingRequest` if `seq` matches.
    RequestTimeout {
        object_id: i32,
        seq: u64,
    },
    /// Sends the positions of a party's members to each other every 12 seconds, as long as
    /// the party exists and `seq` matches.
    PartyPositionBroadcast {
        party_id: u32,
        seq: u64,
    },
    /// One second of a duel's pre-fight countdown.
    DuelCountdown {
        duel_id: u32,
    },
    /// Checks once per second whether a duel is over.
    DuelTick {
        duel_id: u32,
    },
    /// A quest timer fires and calls `on_timer`. If `seq` does not match the player's
    /// `QuestTimerSeqs`, the timer was cancelled. `npc` is 0 for a timer without an NPC.
    QuestTimer {
        quest: &'static str,
        name: String,
        player: i32,
        npc: i32,
        seq: u64,
    },
    /// A script timer fires and calls `on_timer`. If `seq` does not match
    /// `World.script_timers`, the timer was cancelled. With `period_ms` above 0 it repeats.
    ScriptTimer {
        quest: &'static str,
        name: String,
        npc: i32,
        player: i32,
        seq: u64,
        period_ms: u64,
    },
    /// Moves Toma to one of his three places every 30 minutes.
    TomaRelocate,
    /// Closes a new connection that has not logged in within `UnauthenticatedTimeout`
    /// (`Security.ini`).
    AuthDeadline {
        client_id: u32,
    },
    /// The mass gatekeeper of a castle teleports everyone in the owner's restart area back
    /// inside. After that he can be used again.
    CastleMassTeleport {
        npc_oid: i32,
    },
    /// `ai/others/RandomWalkingGuards`: a village guard's 15–45 s stroll
    /// beat. Reschedules itself for as long as the guard stands.
    GuardRandomWalk {
        npc_oid: i32,
    },
    /// The Sin Eater's chatter, once a minute.
    SinEaterTalk {
        owner: i32,
    },
    /// Watches for the change between day and night and tells the scripts about it.
    DayNightCheck {
        was_night: bool,
    },
    /// A raid boss whose time is over is asked again whether he still fights.
    BossWithdrawal {
        boss_oid: i32,
    },
    /// Forge of the Gods: the 15 s `"refresh"` beat that resets the
    /// Lavasaurus escalation counter; reschedules itself.
    FogRefresh,
    /// Every minute a tamed beast eats spice, or leaves after a while.
    TamedBeastMeal {
        beast_oid: i32,
    },
    /// Every 5 s a tamed beast looks whether its owner needs a buff.
    TamedBeastBuff {
        beast_oid: i32,
    },
    /// A tamed beast follows its tamer once per second and disappears when the tamer is
    /// gone.
    TamedBeastFollow {
        beast_oid: i32,
    },
    /// Shows a character's new look to the players around. The 50 ms delay joins several
    /// changes into one packet.
    BroadcastCharInfo {
        object_id: i32,
    },
    /// A player may use skills again, 3 seconds after a teleport from the community board.
    SkillsReenable {
        object_id: i32,
    },
    /// Beast Farm: a "mad cow" reverts to the plain top-stage animal 10 s
    /// after emerging, keeping its grudge against the feeder.
    MadCowPolymorph {
        cow_oid: i32,
        feeder_oid: i32,
    },
    /// A Primeval Isle Sprigant's 15 s trap cast (Anesthesia / Deadly
    /// Poison); reschedules itself while the plant lives.
    SprigantTrap {
        npc_oid: i32,
    },
    /// A ghost Tyrannosaurus on Primeval Isle leaves, unless it is fighting.
    TyrannosaurusGhostDespawn {
        npc_oid: i32,
    },
    /// Closes a door that a script has opened for a limited time. Nothing happens if the
    /// door was opened or closed again since then.
    DoorAutoClose {
        door_object_id: i32,
        seq: u64,
    },
    /// `Door.TimerOpen`: a BY_TIME door's cycle toggle; reschedules itself.
    DoorTimerToggle {
        door_object_id: i32,
    },
    /// Resets the recommendations of all players who are online, daily at 13:00.
    RecommendReset,
    /// Gives a player PC café points every `PcCafeRewardTime`. A task whose `seq` does not
    /// match the player's `pc_cafe_seq` does nothing.
    PcCafeReward {
        player_object_id: i32,
        seq: u64,
    },
    /// Runs every day at 06:30, see `daily_tasks`.
    DailyReset,
    /// Pays the castle taxes every midnight.
    CastleTaxDay,
    /// `Siege.ScheduleEndSiegeTask`: a castle siege's timed window elapsed —
    /// auto-end the siege. Dropped unless `timer_seq` is still the siege's own.
    SiegeEnd {
        castle_id: i32,
        timer_seq: u64,
    },
    /// Tells both sides of a running siege how much time is left. Dropped unless
    /// `timer_seq` is still the siege's own.
    SiegeTimeLeft {
        castle_id: i32,
        seconds_left: i64,
        timer_seq: u64,
    },
    /// Saves a running siege, then again every 10 seconds. Dropped unless
    /// `timer_seq` is still the siege's own.
    SiegeSave {
        castle_id: i32,
        timer_seq: u64,
    },
    /// The next step towards the siege of a castle. Nothing happens if `timer_seq` is not
    /// that of the siege.
    SiegeStart {
        castle_id: i32,
        timer_seq: u64,
    },
    /// The manor goes to its next daily mode: approved, maintenance, modifiable. This also
    /// starts the new period of seeds and crops at the right change, and plans the next
    /// one.
    ManorModeChange,
    /// Inventory refreshes are answered again, 1500 ms after a shop, warehouse or wear
    /// window opened.
    InventoryEnable {
        object_id: i32,
    },
    /// The character has finished sitting down after 2.5 seconds and can act again.
    SitDownFinish {
        object_id: i32,
    },
    /// The character is really standing 2.5 seconds after getting up.
    StandUpFinish {
        object_id: i32,
    },
    /// A cursed weapon disappears, because its time is over or nobody picked it up. Nothing
    /// happens if `end_time` has changed.
    CursedWeaponExpiry {
        item_id: i32,
    },
    /// Starts an event by its schedule and plans its next start.
    EventSchedule {
        name: &'static str,
        index: usize,
        pattern: String,
    },
    /// The current Seven Signs period ends and the next one begins.
    SevenSignsPeriodChange,
    /// The 30-minute Seven Signs status save.
    SevenSignsStatusSave,
    /// Shows an automatic announcement again.
    RepeatAnnouncement {
        index: usize,
        times_left: u32,
        generation: u32,
    },
    /// Spawns a group of `random_spawn`. Nothing happens if the group was switched on or
    /// off since then.
    AutoSpawn {
        group: usize,
        generation: u32,
    },
    /// Removes a group of `random_spawn`.
    AutoDespawn {
        group: usize,
    },
    /// The clock and the halls of the Festival of Darkness, every second.
    FestivalUpdate,
    /// A Dimensional Rift timer of a party; a stale `generation` lapses.
    RiftTimer {
        party_id: u32,
        timer: crate::model::rift::RiftTimer,
        generation: u32,
    },
    /// A Dimensional Rift monster's spot fills again, unless its room
    /// emptied meanwhile.
    RiftRespawn {
        area: u8,
        room: u8,
        spot: usize,
        generation: u32,
    },
    /// A clan-hall siege step; a stale `generation` was cancelled.
    HallSiege {
        hall_id: i32,
        step: crate::model::hall_siege::HallSiegeStep,
        generation: u64,
    },
    /// A clan-hall siege guard respawns, unless its siege ended meanwhile.
    HallSiegeGuardRespawn {
        hall_id: i32,
        index: usize,
        generation: u64,
    },
    /// A flag-war clan's flag comes back; stale once the siege moved on.
    FlagWarFlagRespawn {
        hall_id: i32,
        clan_id: i32,
        generation: u64,
    },
    /// The chat countdown to a clan hall battle; stale once the siege moved on.
    HallSiegeCountdown {
        hall_id: i32,
        seconds_left: i32,
        generation: u64,
    },
    FlagWarMarch {
        hall_id: i32,
        warrior_oid: i32,
    },
    /// A flag-war warrior looks for enemies; stale once it is gone.
    FlagWarLookAround {
        hall_id: i32,
        warrior_oid: i32,
    },
    /// The attacking Nurka goes on to the Fortress of Resistance; stale once the siege moved
    /// on.
    NurkaMarch {
        generation: u64,
    },
    /// A flag-war hall teleporter can be used again.
    HallTeleporterReady {
        hall_id: i32,
        index: i32,
    },
    /// Something in the Rainbow Springs game; stale once that game is over.
    RainbowSprings {
        event: RainbowSpringsEvent,
        generation: u64,
    },
    /// The sweepers of Rainbow Springs clean the arenas after the game.
    RainbowSpringsSweep {
        rounds_left: u8,
    },
    /// Two minutes after Rainbow Springs' game, its players leave the arenas.
    RainbowSpringsArenaExit,
    /// Opens a new round of the lottery and plans the end of the sale and the draw.
    LotteryStart,
    /// Ends the sale of tickets 10 minutes before the draw.
    LotteryStopSelling,
    /// Draws the winners and opens the next round.
    LotteryFinish,
    /// Moves the Monster Race on by one second.
    MonsterRaceTick,
    /// A punishment ends. For jail, the player is teleported out. Nothing happens if the
    /// punishment was already removed.
    PunishmentExpire {
        punishment_id: i32,
    },
    /// One step of a craft with `AltGameCreation`: takes materials and shows the animation.
    /// The last step leads to [`CraftFinish`](Self::CraftFinish).
    CraftPass {
        crafter_oid: i32,
    },
    /// The craft is finished.
    CraftFinish {
        crafter_oid: i32,
    },
    /// The rental of a castle function is due. The clan warehouse pays for the next period,
    /// or the function ends. Right after a purchase `charge_warehouse` is false, because
    /// the buyer has already paid.
    CastleFunctionRenew {
        castle_id: i32,
        func_type: i32,
        charge_warehouse: bool,
    },
    /// Once per second, scripts learn which creatures their NPCs have newly seen.
    CreatureSeeSweep,
    /// Punishes a player for an illegal action 5 seconds later: a message to game masters,
    /// a kick, a ban or jail. The audit log always gets an entry.
    IllegalActionPunish {
        object_id: i32,
        message: String,
        punishment: crate::model::punishment::IllegalActionPunishment,
    },
}

struct Entry {
    fire_at: u64,
    seq: u64,
    task: ScheduledTask,
}

// Min-heap on `fire_at`, FIFO within the same tick via `seq`. `BinaryHeap` is a
// max-heap, so all comparisons are reversed.
impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.fire_at == other.fire_at && self.seq == other.seq
    }
}
impl Eq for Entry {}
impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .fire_at
            .cmp(&self.fire_at)
            .then_with(|| other.seq.cmp(&self.seq))
    }
}
impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Default)]
pub struct Scheduler {
    heap: BinaryHeap<Entry>,
    next_seq: u64,
}

impl Scheduler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs the task at the tick `fire_at`.
    pub fn schedule(&mut self, fire_at: u64, task: ScheduledTask) {
        let seq = self.next_seq;
        self.next_seq += 1;
        self.heap.push(Entry { fire_at, seq, task });
    }

    /// Pop every task due at or before `now`, in (fire_at, insertion) order.
    /// The caller runs each against `&mut World`.
    pub fn drain_due(&mut self, now: u64) -> Vec<ScheduledTask> {
        let mut due = Vec::new();
        while let Some(entry) = self.heap.peek() {
            if entry.fire_at > now {
                break;
            }
            due.push(self.heap.pop().unwrap().task);
        }
        due
    }

    /// For tests: the ticks that have tasks.
    #[cfg(test)]
    pub fn pending_ticks_for_test(&self) -> Vec<u64> {
        self.heap.iter().map(|e| e.fire_at).collect()
    }

    /// For tests: the tasks that are waiting, for example to count `SiegeStart`.
    #[cfg(test)]
    pub fn pending_tasks_for_test(&self) -> Vec<ScheduledTask> {
        self.heap.iter().map(|e| e.task.clone()).collect()
    }

    /// Both together, for a test that needs to find *when* a particular task
    /// is due (e.g. the raid respawn window a config multiplier scaled).
    #[cfg(test)]
    pub fn pending_for_test(&self) -> Vec<(u64, ScheduledTask)> {
        self.heap
            .iter()
            .map(|e| (e.fire_at, e.task.clone()))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.heap.len()
    }

    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }
}

#[cfg(test)]
mod millis_tests {
    use super::ms_to_ticks;

    #[test]
    fn a_partial_tick_rounds_up() {
        assert_eq!(ms_to_ticks(0), 0);
        assert_eq!(ms_to_ticks(1), 1);
        assert_eq!(ms_to_ticks(100), 1);
        assert_eq!(ms_to_ticks(101), 2);
        assert_eq!(ms_to_ticks(3_000), 30);
    }

    /// A negative delay is already over. Converted directly to `u64`, it would be 184
    /// million years.
    #[test]
    fn a_negative_delay_is_due_now() {
        assert_eq!(ms_to_ticks(-1), 0);
        assert_eq!(ms_to_ticks(i32::MIN), 0);
        assert_eq!(ms_to_ticks(i64::MIN), 0);
    }

    /// Every width a caller holds a duration in, without a cast at the call
    /// site — the casts are what this replaced.
    #[test]
    fn it_takes_a_duration_in_any_integer_width() {
        assert_eq!(ms_to_ticks(250i32), 3);
        assert_eq!(ms_to_ticks(250i64), 3);
        assert_eq!(ms_to_ticks(250isize), 3);
        assert_eq!(ms_to_ticks(250u32), 3);
        assert_eq!(ms_to_ticks(250u64), 3);
        assert_eq!(ms_to_ticks(250usize), 3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fires_in_tick_then_insertion_order() {
        let mut s = Scheduler::new();
        s.schedule(5, ScheduledTask::Noop { object_id: 2 });
        s.schedule(3, ScheduledTask::Noop { object_id: 1 });
        s.schedule(5, ScheduledTask::Noop { object_id: 3 });

        assert!(s.drain_due(2).is_empty());
        assert_eq!(s.drain_due(3), vec![ScheduledTask::Noop { object_id: 1 }]);
        assert_eq!(
            s.drain_due(10),
            vec![
                ScheduledTask::Noop { object_id: 2 },
                ScheduledTask::Noop { object_id: 3 }
            ]
        );
        assert!(s.is_empty());
    }
}
