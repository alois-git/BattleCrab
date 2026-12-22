//! CT_0 `conquerablehalls/DevastatedCastle`, `FortressOfResistance` and
//! `FortressOfTheDead`: the clan halls won by killing a boss. The clan that
//! dealt the boss the most damage takes the hall. The siege itself is
//! `game_loop::hall_siege`; these scripts count the damage, end the siege
//! when the boss dies and let the hall's NPCs speak.

use crate::game_loop::hall_siege;
use crate::game_loop::hall_siege::flag_war::{self, Asker, FlagWarHall, Reply};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::components::combat::Casting;
use crate::model::hall_siege::{
    BANDIT_STRONGHOLD, BEAST_FARM, DEVASTATED_CASTLE, FORTRESS_OF_RESISTANCE, FORTRESS_OF_THE_DEAD,
};

fn in_siege(ctx: &QuestCtx, hall_id: i32) -> bool {
    ctx.world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.is_in_siege())
}

fn attacker_clan(ctx: &QuestCtx) -> i32 {
    crate::game_loop::clans::clan_of_or_zero(ctx.world, ctx.player)
}

fn shout(ctx: &QuestCtx, text: &str) {
    crate::game_loop::npc::say::npc_shout_text(ctx.world, ctx.npc, text);
}

// ---------------------------------------------------------------------------
// Devastated Castle
// ---------------------------------------------------------------------------

const GUSTAV: i32 = 35410;
const MIKHAIL: i32 = 35409;
const DIETRICH: i32 = 35408;
/// Gustav's retreat, cast below a twelfth of his HP.
const GUSTAV_RETREAT_SKILL: i32 = 4235;

pub struct DevastatedCastle;

impl QuestScript for DevastatedCastle {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "DevastatedCastle"
    }
    fn html_dir(&self) -> &'static str {
        "conquerablehalls/DevastatedCastle"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[GUSTAV]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[GUSTAV]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &[MIKHAIL, DIETRICH]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        match ctx.npc_id {
            MIKHAIL => shout(
                ctx,
                "Glory to Aden, the Kingdom of the Lion! Glory to Sir Gustav, our immortal lord!",
            ),
            DIETRICH => shout(
                ctx,
                "Soldiers of Gustav, go forth and destroy the invaders!",
            ),
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if !in_siege(ctx, DEVASTATED_CASTLE) {
            return;
        }
        let clan_id = attacker_clan(ctx);
        let is_attacker = ctx
            .world
            .hall_sieges
            .get(&DEVASTATED_CASTLE)
            .is_some_and(|s| s.is_attacker(clan_id));
        if is_attacker {
            let damage = ctx.attack_damage() as i64;
            hall_siege::add_boss_damage(ctx.world, DEVASTATED_CASTLE, clan_id, damage);
        }
        let casting = ctx.world.objects.has_component::<Casting>(&ctx.npc);
        if !casting && ctx.npc_current_hp(ctx.npc) < ctx.npc_max_hp(ctx.npc) / 12.0 {
            ctx.npc_say_text(
                "This is unbelievable! Have I really been defeated? I shall return and take your head!",
            );
            let npc = ctx.npc;
            ctx.npc_cast(npc, npc, GUSTAV_RETREAT_SKILL, 1);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if in_siege(ctx, DEVASTATED_CASTLE) {
            hall_siege::mission_accomplished(ctx.world, DEVASTATED_CASTLE);
        }
    }
}

// ---------------------------------------------------------------------------
// Fortress of Resistance
// ---------------------------------------------------------------------------

const MESSENGER: i32 = 35382;
const MESSENGER_PAGE: &str = "partisan_ordery_brakel001.htm";

pub struct FortressOfResistance;

impl QuestScript for FortressOfResistance {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "FortressOfResistance"
    }
    fn html_dir(&self) -> &'static str {
        "conquerablehalls/FortressOfResistance"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[MESSENGER]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[hall_siege::halls::BLOODY_LORD_NURKA]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[hall_siege::halls::BLOODY_LORD_NURKA]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// The messenger tells when Nurka comes next: the siege date, as
    /// `yyyy-MM-dd HH:mm:ss`.
    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let next = ctx
            .world
            .hall_sieges
            .get(&FORTRESS_OF_RESISTANCE)
            .map_or(0, |s| s.next_siege_ms);
        let (y, mo, d, h, mi, s) = commons::util::civil_from_millis(next);
        let date = format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}");
        Some(ctx.get_htm(MESSENGER_PAGE).replace("%nextSiege%", &date))
    }

    /// Every clan's damage counts here, registered or not.
    fn on_attack(&self, ctx: &mut QuestCtx) {
        if !in_siege(ctx, FORTRESS_OF_RESISTANCE) {
            return;
        }
        let clan_id = attacker_clan(ctx);
        if clan_id > 0 {
            let damage = ctx.attack_damage() as i64;
            hall_siege::add_boss_damage(ctx.world, FORTRESS_OF_RESISTANCE, clan_id, damage);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !in_siege(ctx, FORTRESS_OF_RESISTANCE) {
            return;
        }
        if let Some(siege) = ctx.world.hall_sieges.get_mut(&FORTRESS_OF_RESISTANCE) {
            siege.mission_accomplished = true;
        }
        let npc = ctx.npc;
        hall_siege::halls::forget_boss(ctx.world, FORTRESS_OF_RESISTANCE, npc);
        ctx.delete_npc();
        hall_siege::cancel_siege_task(ctx.world, FORTRESS_OF_RESISTANCE);
        hall_siege::end_siege(ctx.world, FORTRESS_OF_RESISTANCE);
    }
}

// ---------------------------------------------------------------------------
// Fortress of the Dead
// ---------------------------------------------------------------------------

const LIDIA: i32 = 35629;
const ALFRED: i32 = 35630;
const GISELLE: i32 = 35631;

pub struct FortressOfTheDead;

impl QuestScript for FortressOfTheDead {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "FortressOfTheDead"
    }
    fn html_dir(&self) -> &'static str {
        "conquerablehalls/FortressOfTheDead"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[LIDIA, ALFRED, GISELLE]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[LIDIA]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &[LIDIA, ALFRED, GISELLE]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        match ctx.npc_id {
            LIDIA => shout(
                ctx,
                "Hmm, those who are not of the bloodline are coming this way to take over the castle?! Humph! The bitter grudges of the dead. You must not make light of their power!",
            ),
            ALFRED => shout(
                ctx,
                "Heh Heh... I see that the feast has begun! Be wary! The curse of the Hellmann family has poisoned this land!",
            ),
            GISELLE => shout(
                ctx,
                "Arise, my faithful servants! You, my people who have inherited the blood. It is the calling of my daughter. The feast of blood will now begin!",
            ),
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if !in_siege(ctx, FORTRESS_OF_THE_DEAD) {
            return;
        }
        let clan_id = attacker_clan(ctx);
        let is_attacker = ctx
            .world
            .hall_sieges
            .get(&FORTRESS_OF_THE_DEAD)
            .is_some_and(|s| s.is_attacker(clan_id));
        if is_attacker {
            let damage = ctx.attack_damage() as i64;
            hall_siege::add_boss_damage(ctx.world, FORTRESS_OF_THE_DEAD, clan_id, damage);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !in_siege(ctx, FORTRESS_OF_THE_DEAD) {
            return;
        }
        match ctx.npc_id {
            ALFRED | GISELLE => shout(
                ctx,
                "Aargh...! If I die, then the magic force field of blood will...!",
            ),
            LIDIA => {
                shout(
                    ctx,
                    "Grarr! For the next 2 minutes or so, the game arena are will be cleaned. Throw any items you don't need to the floor now.",
                );
                hall_siege::mission_accomplished(ctx.world, FORTRESS_OF_THE_DEAD);
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Bandit Stronghold and Wild Beast Reserve (the flag wars)
// ---------------------------------------------------------------------------


const Q504: &str = "Q00504_CompetitionForTheBanditStronghold";

/// One flag-war hall's script: the messenger, the six teleporters and the
/// five warriors.
pub struct FlagWarScript {
    hall_id: i32,
    first_talk: [i32; 7],
}

impl FlagWarScript {
    const fn new(hall_id: i32, h: &FlagWarHall) -> Self {
        let t = h.teleport_1;
        Self {
            hall_id,
            first_talk: [h.messenger, t, t + 1, t + 2, t + 3, t + 4, t + 5],
        }
    }

    fn hall(&self) -> &'static FlagWarHall {
        if self.hall_id == BANDIT_STRONGHOLD {
            &flag_war::BANDIT
        } else {
            &flag_war::WILD_BEAST
        }
    }

    /// Bandit Stronghold's trophy only counts for the battle its quest was
    /// taken for, at the quest's last step.
    fn trophy_allowed(&self, ctx: &QuestCtx) -> bool {
        if self.hall_id != BANDIT_STRONGHOLD {
            return true;
        }
        let next = ctx
            .world
            .hall_sieges
            .get(&BANDIT_STRONGHOLD)
            .map_or(0, |s| s.next_siege_ms);
        ctx.other_quest_cond(Q504) == 3
            && ctx.other_quest_var(Q504, "siege").as_deref() == Some(next.to_string().as_str())
    }

    fn reply(reply: Reply) -> Option<String> {
        match reply {
            Reply::Page(page) | Reply::Html(page) => Some(page),
            Reply::Sent => None,
        }
    }
}

pub const BANDIT_STRONGHOLD_SCRIPT: FlagWarScript = FlagWarScript::new(BANDIT_STRONGHOLD, &flag_war::BANDIT);
pub const WILD_BEAST_RESERVE_SCRIPT: FlagWarScript = FlagWarScript::new(BEAST_FARM, &flag_war::WILD_BEAST);

impl QuestScript for FlagWarScript {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        self.hall().script
    }
    fn html_dir(&self) -> &'static str {
        if self.hall_id == BANDIT_STRONGHOLD {
            "conquerablehalls/BanditStronghold"
        } else {
            "conquerablehalls/WildBeastReserve"
        }
    }
    fn start_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.first_talk[0])
    }
    fn talk_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.first_talk[0])
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &self.first_talk
    }
    fn kill_npcs(&self) -> &[i32] {
        &self.hall().allies
    }
    fn spawn_npcs(&self) -> &[i32] {
        &self.hall().allies
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        if ctx.npc_id == self.hall().messenger {
            let clan_id = attacker_clan(ctx);
            let htm = ctx.get_htm(&format!("{}-00.htm", self.hall().messenger));
            let reply = flag_war::messenger_first_talk(ctx.world, self.hall_id, clan_id, &htm);
            return Self::reply(reply);
        }
        let npc_id = ctx.npc_id;
        flag_war::teleporter_first_talk(ctx.world, self.hall_id, npc_id)
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let trophy_allowed = self.trophy_allowed(ctx);
        let pages: Vec<(String, String)> = flag_war::filled_pages(self.hall_id)
            .into_iter()
            .map(|name| {
                let html = ctx.get_htm(&name);
                (name, html)
            })
            .collect();
        let asker = Asker {
            client_id: ctx.client_id,
            player: ctx.player,
            trophy_allowed,
            clan_id: attacker_clan(ctx),
            is_leader: ctx.is_clan_leader(),
            pages: &pages,
        };
        let (reply, trophy_taken) = flag_war::on_event(ctx.world, self.hall_id, &asker, event);
        if trophy_taken && self.hall_id == BANDIT_STRONGHOLD {
            ctx.exit_other_quest(Q504, true);
        }
        Self::reply(reply)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        flag_war::on_warrior_killed(ctx.world, self.hall_id, npc);
    }

    /// The warriors march to the middle of the hall.
    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let (x, y, z) = self.hall().center;
        let npc = ctx.npc;
        ctx.npc_move_to(npc, x, y, z);
    }
}
