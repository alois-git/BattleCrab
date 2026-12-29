//! The Ketra Orc quests (Q605 to Q610) and the Varka Silenos quests (Q611 to Q616). Each
//! Ketra quest has the same rules as one Varka quest, with other ids, names and texts. Each
//! pair is therefore implemented once here, and the `qNNNNN_*` files hold the data of one
//! side.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

/// The fields every one of these quests carries for the registry.
pub struct QuestInfo {
    pub id: i32,
    /// The name in the quest registry (`Q00605_AllianceWithKetraOrcs`).
    pub name: &'static str,
    pub title: &'static str,
    /// `quests/<name>`.
    pub html_dir: &'static str,
}

macro_rules! quest_info_methods {
    () => {
        fn id(&self) -> i32 {
            self.info.id
        }

        fn name(&self) -> &'static str {
            self.info.name
        }

        fn description(&self) -> &'static str {
            self.info.title
        }

        fn html_dir(&self) -> &'static str {
            self.info.html_dir
        }
    };
}

// Q605 and Q611: the alliance itself.

/// One enemy monster: its badge chance (of 1000) and the first cond it
/// drops a badge at, which also picks the badge (1 soldier, 2 officer,
/// 3 captain).
pub struct BadgeDrop {
    pub npc_id: i32,
    pub chance: i32,
    pub min_cond: i32,
}

pub struct AllianceQuest {
    pub info: QuestInfo,
    pub npc: i32,
    pub drops: &'static [BadgeDrop],
    pub kill_npcs: &'static [i32],
    /// The war quest of the same side: its trophies drop from these monsters too.
    pub war: &'static BattleQuest,
    /// Soldier, officer and captain badges of the enemy.
    pub badges: [i32; 3],
    /// The valor and wisdom totems (Ketra) or feathers (Varka).
    pub valor: i32,
    pub wisdom: i32,
    /// The five alliance marks of this side, level 1 to 5.
    pub marks: [i32; 5],
    /// The other side's marks: holding one refuses the quest.
    pub enemy_marks: [i32; 5],
}

const ALLIANCE_MIN_LEVEL: i32 = 74;
/// Badges needed at cond 1 to 5: soldier, officer, captain.
const SOLDIER_BADGES: [i64; 5] = [100, 200, 300, 300, 400];
const OFFICER_BADGES: [i64; 5] = [0, 100, 200, 300, 400];
const CAPTAIN_BADGES: [i64; 5] = [0, 0, 100, 200, 200];

impl AllianceQuest {
    fn needed(cond: i32) -> [i64; 3] {
        let i = (cond - 1).clamp(0, 4) as usize;
        [SOLDIER_BADGES[i], OFFICER_BADGES[i], CAPTAIN_BADGES[i]]
    }

    /// Holds at least the badges cond `cond` asks for.
    fn has_badges(&self, ctx: &QuestCtx, cond: i32) -> bool {
        self.badges
            .iter()
            .zip(Self::needed(cond))
            .all(|(&badge, n)| ctx.quest_items_count(badge) >= n)
    }

    fn wants_badge(&self, ctx: &QuestCtx, drop: &BadgeDrop) -> bool {
        let cond = ctx.cond();
        let kind = (drop.min_cond - 1) as usize;
        ctx.is_started()
            && (drop.min_cond..6).contains(&cond)
            && ctx.quest_items_count(self.badges[kind]) < Self::needed(cond)[kind]
    }

    fn page(&self, n: &str) -> String {
        format!("{}-{n}", self.npc)
    }

    /// One mark level up: the badges, `extra` and the old mark go, the next
    /// mark comes and the quest moves to `cond + 1`.
    fn level_up(&self, ctx: &mut QuestCtx, cond: i32, extra: Option<i32>) -> bool {
        let extra_ok = extra.is_none_or(|item| ctx.has_quest_items(&[item]));
        if !extra_ok || !self.has_badges(ctx, cond) {
            return false;
        }
        for &badge in &self.badges {
            ctx.take_items(badge, -1);
        }
        if let Some(item) = extra {
            ctx.take_items(item, -1);
        }
        if cond > 1 {
            ctx.take_items(self.marks[cond as usize - 2], -1);
        }
        ctx.give_items(self.marks[cond as usize - 1], 1);
        ctx.set_cond(cond + 1, true);
        true
    }
}

impl QuestScript for AllianceQuest {
    quest_info_methods!();

    fn start_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.npc)
    }

    fn talk_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.npc)
    }

    fn kill_npcs(&self) -> &[i32] {
        self.kill_npcs
    }

    fn quest_items(&self) -> &[i32] {
        &self.badges
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        let no_quest = ctx.no_quest_html();
        let step = event.strip_prefix(&format!("{}-", self.npc))?;
        match step {
            "12a.html" | "12b.html" | "25.html" => {}
            "04.htm" => {
                if ctx.has_at_least_one_quest_item(&self.enemy_marks) {
                    return Some(self.page("03.htm"));
                }
                ctx.set_state(state::STARTED);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ACCEPT);
                for (i, &mark) in self.marks.iter().enumerate() {
                    if ctx.has_quest_items(&[mark]) {
                        ctx.set_cond(i as i32 + 2, false);
                        return Some(self.page(&format!("0{}.htm", i + 5)));
                    }
                }
                ctx.set_cond(1, false);
            }
            "12.html" => {
                if !self.level_up(ctx, 1, None) {
                    return Some(no_quest);
                }
            }
            "15.html" => {
                if !self.level_up(ctx, 2, None) {
                    return Some(no_quest);
                }
            }
            "18.html" => {
                if !self.level_up(ctx, 3, None) {
                    return Some(no_quest);
                }
            }
            "21.html" => {
                if !self.level_up(ctx, 4, Some(self.valor)) {
                    return Some(no_quest);
                }
            }
            "26.html" => {
                if ctx.is_started() {
                    for &mark in &self.marks {
                        ctx.take_items(mark, -1);
                    }
                    ctx.take_items(self.valor, -1);
                    ctx.take_items(self.wisdom, -1);
                    ctx.exit_quest(true, true);
                }
            }
            _ => return None,
        }
        Some(event.to_string())
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(badge_drop) = self.drops.iter().find(|d| d.npc_id == ctx.npc_id) else {
            return;
        };
        let trophy_drop = self.war.drops.iter().find(|d| d.0 == ctx.npc_id);
        let wants_badge = |ctx: &QuestCtx| self.wants_badge(ctx, badge_drop);
        let wants_trophy =
            |ctx: &QuestCtx| trophy_drop.is_some() && ctx.other_quest_cond(self.war.info.name) == 1;
        let Some(member) =
            ctx.random_party_member_where(|ctx| wants_badge(ctx) || wants_trophy(ctx))
        else {
            return;
        };
        let killer = ctx.player;
        ctx.retarget(member);
        let badge = (
            self.badges[(badge_drop.min_cond - 1) as usize],
            badge_drop.chance,
        );
        let (item, chance) = match trophy_drop {
            Some(&(_, chance)) if wants_trophy(ctx) && (!wants_badge(ctx) || ctx.roll_bool()) => {
                (self.war.trophy, chance)
            }
            _ => badge,
        };
        if ctx.roll(1000) < chance {
            ctx.give_items(item, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
        ctx.retarget(killer);
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = self.page(if ctx.player_level() >= ALLIANCE_MIN_LEVEL {
                    "01.htm"
                } else {
                    "02.htm"
                });
            }
            state::STARTED => match ctx.cond() {
                1 => {
                    htmltext = self.page(if self.has_badges(ctx, 1) {
                        "11.html"
                    } else {
                        "10.html"
                    })
                }
                2 => {
                    let ready = ctx.has_quest_items(&[self.marks[0]]) && self.has_badges(ctx, 2);
                    htmltext = self.page(if ready { "14.html" } else { "13.html" });
                }
                3 => {
                    let ready = ctx.has_quest_items(&[self.marks[1]]) && self.has_badges(ctx, 3);
                    htmltext = self.page(if ready { "17.html" } else { "16.html" });
                }
                4 => {
                    let ready = ctx.has_quest_items(&[self.marks[2], self.valor])
                        && self.has_badges(ctx, 4);
                    htmltext = self.page(if ready { "20.html" } else { "19.html" });
                }
                5 => {
                    let ready = ctx.has_quest_items(&[self.marks[3], self.wisdom])
                        && self.has_badges(ctx, 5);
                    if !ready {
                        return Some(self.page("22.html"));
                    }
                    ctx.set_cond(6, true);
                    for &badge in &self.badges {
                        ctx.take_items(badge, -1);
                    }
                    ctx.take_items(self.wisdom, -1);
                    ctx.take_items(self.marks[3], -1);
                    ctx.give_items(self.marks[4], 1);
                    htmltext = self.page("23.html");
                }
                6 => {
                    if ctx.has_quest_items(&[self.marks[4]]) {
                        htmltext = self.page("24.html");
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }
}

// Q606 and Q612: the war. Enemy trophies are traded for horns (Ketra) or seeds (Varka). The
// trophies drop in `AllianceQuest::on_kill`, where a kill pays a badge or a trophy.

pub struct BattleQuest {
    pub info: QuestInfo,
    pub npc: i32,
    /// Monster and trophy chance of 1000.
    pub drops: &'static [(i32, i32)],
    /// The trophy (Varka mane, Ketra molar) and what 100 of them buy.
    pub trophy: i32,
    pub reward: i32,
}

const BATTLE_MIN_LEVEL: i32 = 74;
const TROPHIES_PER_TRADE: i64 = 100;

impl QuestScript for BattleQuest {
    quest_info_methods!();

    fn start_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.npc)
    }

    fn talk_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.npc)
    }

    fn quest_items(&self) -> &[i32] {
        std::slice::from_ref(&self.trophy)
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        match event.strip_prefix(&format!("{}-", self.npc))? {
            "03.htm" => {
                if ctx.is_created() && ctx.player_level() >= BATTLE_MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "06.html" => {}
            "07.html" => {
                if ctx.quest_items_count(self.trophy) < TROPHIES_PER_TRADE {
                    return Some(format!("{}-08.html", self.npc));
                }
                ctx.take_items(self.trophy, TROPHIES_PER_TRADE);
                ctx.give_items(self.reward, 20);
            }
            "09.html" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            _ => return None,
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let npc = self.npc;
        Some(match ctx.state() {
            state::CREATED => {
                format!(
                    "{npc}-{}",
                    if ctx.player_level() >= BATTLE_MIN_LEVEL {
                        "01.htm"
                    } else {
                        "02.htm"
                    }
                )
            }
            state::STARTED => {
                format!(
                    "{npc}-{}",
                    if ctx.has_quest_items(&[self.trophy]) {
                        "04.html"
                    } else {
                        "05.html"
                    }
                )
            }
            _ => ctx.no_quest_html(),
        })
    }
}

// Q607, Q608, Q613 and Q614: the head of an enemy raid boss for a totem.

pub struct BossHeadQuest {
    pub info: QuestInfo,
    pub npc: i32,
    pub boss: i32,
    pub head: i32,
    /// The totem (Ketra) or feather (Varka) the head buys.
    pub reward: i32,
    /// The alliance mark the quest asks for (level 3 or 4).
    pub mark: i32,
}

const BOSS_HEAD_MIN_LEVEL: i32 = 75;

impl QuestScript for BossHeadQuest {
    quest_info_methods!();

    fn start_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.npc)
    }

    fn talk_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.npc)
    }

    fn kill_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.boss)
    }

    fn quest_items(&self) -> &[i32] {
        std::slice::from_ref(&self.head)
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        match event.strip_prefix(&format!("{}-", self.npc))? {
            "04.htm" => {
                if ctx.is_created() && ctx.player_level() >= BOSS_HEAD_MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "07.html" => {
                if ctx.has_quest_items(&[self.head]) && ctx.is_cond(2) {
                    ctx.give_items(self.reward, 1);
                    ctx.add_exp_and_sp(10000, 0);
                    ctx.exit_quest(true, true);
                } else {
                    return Some(ctx.no_quest_html());
                }
            }
            _ => return None,
        }
        Some(event.to_string())
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let killer = ctx.player;
        for player in ctx.for_each_player_targets(true, false) {
            ctx.retarget(player);
            if ctx.has_qs() && ctx.is_cond(1) && ctx.in_party_range(player, false) {
                ctx.give_items(self.head, 1);
                ctx.set_cond(2, true);
            }
        }
        ctx.retarget(killer);
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let npc = self.npc;
        Some(match ctx.state() {
            state::CREATED => {
                let page = if ctx.player_level() < BOSS_HEAD_MIN_LEVEL {
                    "03.htm"
                } else if ctx.has_quest_items(&[self.mark]) {
                    "01.htm"
                } else {
                    "02.htm"
                };
                format!("{npc}-{page}")
            }
            state::STARTED => {
                let ready = ctx.is_cond(2) && ctx.has_quest_items(&[self.head]);
                format!("{npc}-{}", if ready { "05.html" } else { "06.html" })
            }
            _ => ctx.no_quest_html(),
        })
    }
}

// Q609 and Q615: stealing the totem of the enemy shaman from his box without being seen.

pub struct StolenTotemQuest {
    pub info: QuestInfo,
    /// Who starts the quest (Wahkan, Naran Ashanuk).
    pub starter: i32,
    /// This side's shaman (Asefa, Udan), who sends you and lifts the gaze.
    pub shaman: i32,
    /// The enemy shaman's box and his eye.
    pub box_npc: i32,
    pub eye: i32,
    /// The enemy monsters, whose attack draws the eye.
    pub attack_npcs: &'static [i32],
    pub stolen_totem: i32,
    /// The totem the shaman makes of it (green, red).
    pub totem: i32,
    /// This side's marks of level 2 to 5: one is needed.
    pub marks: [i32; 4],
    /// The shaman, the starter and the box, in this order.
    pub talk_npcs: [i32; 3],
    /// The eye's two lines: "already seen your face", "can't avoid the eyes".
    pub seen_text: &'static str,
    pub eye_text: &'static str,
}

const STOLEN_TOTEM_MIN_LEVEL: i32 = 74;
const THIEF_KEY: i32 = 1661;
const WISDOM_STONE: i32 = 7081;
const GAZE_OF_WATCHER: i32 = 4547;
const DISPEL_WATCHER_GAZE: i32 = 4548;
const EYE_STAY_MS: u64 = 10_000;
/// Set once an enemy has seen the player during cond 2.
const SPOTTED: &str = "spawned";

impl QuestScript for StolenTotemQuest {
    quest_info_methods!();

    fn start_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.starter)
    }

    fn talk_npcs(&self) -> &[i32] {
        &self.talk_npcs
    }

    fn attack_npcs(&self) -> &[i32] {
        self.attack_npcs
    }

    fn quest_items(&self) -> &[i32] {
        std::slice::from_ref(&self.stolen_totem)
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        if event == format!("{}-02.html", self.starter) {
            if !ctx.is_created() || ctx.player_level() < STOLEN_TOTEM_MIN_LEVEL {
                return None;
            }
            ctx.start_quest();
            return Some(event.to_string());
        }
        if event == "open_box" {
            let box_npc = self.box_npc;
            if !ctx.has_quest_items(&[THIEF_KEY]) {
                return Some(format!("{box_npc}-02.html"));
            }
            if ctx.is_cond(2) {
                if ctx.is_set(SPOTTED) {
                    ctx.take_items(THIEF_KEY, 1);
                    return Some(format!("{box_npc}-04.html"));
                }
                ctx.give_items(self.stolen_totem, 1);
                ctx.take_items(THIEF_KEY, 1);
                ctx.set_cond(3, true);
                return Some(format!("{box_npc}-03.html"));
            }
        }
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name == "eye_despawn" {
            ctx.npc_say_text(self.seen_text);
            ctx.delete_npc();
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if ctx.attack_is_summon() || !ctx.has_qs() || !ctx.is_cond(2) || ctx.is_set(SPOTTED) {
            return;
        }
        ctx.set_var(SPOTTED, "1");
        let (npc, attacker) = (ctx.npc, ctx.player);
        ctx.npc_cast(npc, attacker, GAZE_OF_WATCHER, 1);
        if let Some(eye) = ctx.add_spawn_at_object(self.eye, npc, false, 0) {
            ctx.broadcast_npc_text(eye, self.eye_text);
            ctx.start_script_timer("eye_despawn", EYE_STAY_MS, eye, attacker, false);
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        let npc_id = ctx.npc_id;
        if npc_id == self.starter {
            match ctx.state() {
                state::CREATED => {
                    let page = if ctx.player_level() < STOLEN_TOTEM_MIN_LEVEL {
                        "00b.html"
                    } else if ctx.has_at_least_one_quest_item(&self.marks) {
                        "01.htm"
                    } else {
                        "00a.html"
                    };
                    htmltext = format!("{npc_id}-{page}");
                }
                state::STARTED => {
                    if ctx.is_cond(1) {
                        htmltext = format!("{npc_id}-03.html");
                    }
                }
                _ => {}
            }
        } else if npc_id == self.shaman {
            if ctx.is_started() {
                match ctx.cond() {
                    1 => {
                        htmltext = format!("{npc_id}-01.html");
                        ctx.set_cond(2, true);
                    }
                    2 => {
                        if ctx.is_set(SPOTTED) {
                            ctx.unset(SPOTTED);
                            let (npc, player) = (ctx.npc, ctx.player);
                            ctx.npc_cast(npc, player, DISPEL_WATCHER_GAZE, 1);
                            htmltext = format!("{npc_id}-03.html");
                        } else {
                            htmltext = format!("{npc_id}-02.html");
                        }
                    }
                    3 => {
                        ctx.give_items(self.totem, 1);
                        ctx.give_items(WISDOM_STONE, 1);
                        ctx.exit_quest(true, true);
                        htmltext = format!("{npc_id}-04.html");
                    }
                    _ => {}
                }
            }
        } else if npc_id == self.box_npc && ctx.is_cond(2) {
            htmltext = format!("{npc_id}-01.html");
        }
        Some(htmltext)
    }
}

// Q610 and Q616: summoning the guardian of the enemy at his totem and taking its heart.

pub struct GuardianHeartQuest {
    pub info: QuestInfo,
    /// This side's shaman (Asefa, Udan).
    pub shaman: i32,
    /// The enemy totem the guardian is summoned at, and where it stands.
    pub enemy_totem: i32,
    pub enemy_totem_loc: (i32, i32, i32, i32),
    pub guardian: i32,
    pub guardian_loc: (i32, i32, i32),
    /// The totem item that summons it, and the guardian's heart.
    pub totem: i32,
    pub heart: i32,
    pub talk_npcs: [i32; 2],
    pub quest_items: [i32; 2],
    /// The guardian's line when it comes.
    pub summon_text: &'static str,
    /// The global variable of the next allowed summon.
    pub respawn_var: &'static str,
    /// The script timer that ends the guardian's visit.
    pub despawn_timer: &'static str,
}

const GUARDIAN_MIN_LEVEL: i32 = 75;
const GUARDIAN_STAY_MS: u64 = 1_200_000;
/// The enemy totem leaves with every summon, whatever happens to the guardian.
const ENEMY_TOTEM_RETURN_MS: i64 = 36 * 60 * 60 * 1000;
const FAILED_TEXT: &str = "The power of constraint is getting weaker. Your ritual has failed!";

impl GuardianHeartQuest {
    fn spawn_enemy_totem(&self, ctx: &mut QuestCtx) {
        let (x, y, z, heading) = self.enemy_totem_loc;
        ctx.add_spawn(self.enemy_totem, x, y, z, heading, false, 0);
    }

    /// The totem goes for 36 hours and the guardian comes for 20 minutes.
    fn summon_guardian(&self, ctx: &mut QuestCtx) -> String {
        let totem_npc = self.enemy_totem;
        if ctx.has_script_timer("spawn_npc", 0, 0) {
            return format!("{totem_npc}-03.html");
        }
        if ctx.is_cond(1) {
            ctx.take_items(self.totem, 1);
            ctx.set_cond(2, true);
        }
        ctx.delete_npc();
        ctx.set_global(
            self.respawn_var,
            ctx.wall_clock_ms() + ENEMY_TOTEM_RETURN_MS,
        );
        ctx.start_script_timer("spawn_npc", ENEMY_TOTEM_RETURN_MS as u64, 0, 0, false);
        let (x, y, z) = self.guardian_loc;
        if let Some(guardian) = ctx.add_spawn(self.guardian, x, y, z, 0, false, 0) {
            ctx.broadcast_npc_text(guardian, self.summon_text);
            ctx.start_script_timer(self.despawn_timer, GUARDIAN_STAY_MS, guardian, 0, false);
        }
        format!("{totem_npc}-02.html")
    }
}

impl QuestScript for GuardianHeartQuest {
    quest_info_methods!();

    fn start_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.shaman)
    }

    fn talk_npcs(&self) -> &[i32] {
        &self.talk_npcs
    }

    fn kill_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.guardian)
    }

    fn quest_items(&self) -> &[i32] {
        &self.quest_items
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        let next = ctx.global_i64(self.respawn_var, 0);
        let remain = if next != 0 {
            next - ctx.wall_clock_ms()
        } else {
            0
        };
        if remain > 0 {
            ctx.start_script_timer("spawn_npc", remain as u64, 0, 0, false);
        } else {
            self.spawn_enemy_totem(ctx);
        }
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.player == 0 || !ctx.has_qs() {
            return None;
        }
        if event == format!("{}-02.html", self.shaman) {
            if !ctx.is_created() || ctx.player_level() < GUARDIAN_MIN_LEVEL {
                return None;
            }
            ctx.start_quest();
            return Some(event.to_string());
        }
        match event {
            "give_heart" => {
                if ctx.has_quest_items(&[self.heart]) {
                    ctx.add_exp_and_sp(10000, 0);
                    ctx.exit_quest(true, true);
                    Some(format!("{}-06.html", self.shaman))
                } else {
                    Some(format!("{}-07.html", self.shaman))
                }
            }
            "spawn_totem" => {
                if ctx.has_quest_items(&[self.totem]) {
                    Some(self.summon_guardian(ctx))
                } else {
                    Some(format!("{}-04.html", self.enemy_totem))
                }
            }
            _ => None,
        }
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name == self.despawn_timer {
            ctx.npc_say_text(FAILED_TEXT);
            ctx.delete_npc();
        } else if name == "spawn_npc" {
            self.spawn_enemy_totem(ctx);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        ctx.cancel_script_timer(self.despawn_timer, npc, 0);
        let killer = ctx.player;
        for player in ctx.for_each_player_targets(true, false) {
            ctx.retarget(player);
            if !ctx.has_qs() || !ctx.in_party_range(player, false) {
                continue;
            }
            let cond = ctx.cond();
            if cond == 1 || cond == 2 {
                // Condition 1 also does what condition 2 does.
                if cond == 1 {
                    ctx.take_items(self.totem, 1);
                }
                if !ctx.has_quest_items(&[self.heart]) {
                    ctx.give_items(self.heart, 1);
                }
                ctx.set_cond(3, true);
            }
        }
        ctx.retarget(killer);
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        let npc_id = ctx.npc_id;
        if npc_id == self.shaman {
            match ctx.state() {
                state::CREATED => {
                    let page = if ctx.player_level() < GUARDIAN_MIN_LEVEL {
                        "00b.html"
                    } else if ctx.has_quest_items(&[self.totem]) {
                        "01.htm"
                    } else {
                        "00a.html"
                    };
                    htmltext = format!("{npc_id}-{page}");
                }
                state::STARTED => {
                    let page = if ctx.is_cond(1) {
                        "03.html"
                    } else if ctx.has_quest_items(&[self.heart]) {
                        "04.html"
                    } else {
                        "05.html"
                    };
                    htmltext = format!("{npc_id}-{page}");
                }
                _ => {}
            }
        } else if npc_id == self.enemy_totem && ctx.is_started() {
            match ctx.cond() {
                1 => htmltext = format!("{npc_id}-01.html"),
                2 => htmltext = self.summon_guardian(ctx),
                3 => htmltext = format!("{npc_id}-05.html"),
                _ => {}
            }
        }
        Some(htmltext)
    }
}
