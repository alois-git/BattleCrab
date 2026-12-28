//! Test of the Summoner (230) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00230_TestOfTheSummoner/Q00230_TestOfTheSummoner.java`.
//!
//! The Java's static `_duelsInProgress` (opponent template id → the player
//! and servitor that opened the duel) is a [`Mutex`]ed map on the script,
//! shared by every player as in CT_0.
//!
//! A duel is lost when the opponent kills the servitor (see
//! `servitors::on_killed`), or when it cannot go on: the servitor or the
//! opponent is gone, or the server has restarted. The summoner then offers a
//! new one. CT_0 leaves the player stuck in the lost duel.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const LARA: i32 = 30063;
const GALATEA: i32 = 30634;
const ALMORS: i32 = 30635;
const CAMONIELL: i32 = 30636;
const BELTHUS: i32 = 30637;
const BASILLA: i32 = 30638;
const CELESTIEL: i32 = 30639;
const BRYNTHEA: i32 = 30640;
// Monsters
const NOBLE_ANT: i32 = 20089;
const NOBLE_ANT_LEADER: i32 = 20090;
const WYRM: i32 = 20176;
const TYRANT: i32 = 20192;
const TYRANT_KINGPIN: i32 = 20193;
const BREKA_ORC: i32 = 20267;
const BREKA_ORC_ARCHER: i32 = 20268;
const BREKA_ORC_SHAMAN: i32 = 20269;
const BREKA_ORC_OVERLORD: i32 = 20270;
const BREKA_ORC_WARRIOR: i32 = 20271;
const FETTERED_SOUL: i32 = 20552;
const WINDSUS: i32 = 20553;
const GIANT_FUNGUS: i32 = 20555;
const MANASHEN_GARGOYLE: i32 = 20563;
const LETO_LIZARDMAN: i32 = 20577;
const LETO_LIZARDMAN_ARCHER: i32 = 20578;
const LETO_LIZARDMAN_SOLDIER: i32 = 20579;
const LETO_LIZARDMAN_WARRIOR: i32 = 20580;
const LETO_LIZARDMAN_SHAMAN: i32 = 20581;
const LETO_LIZARDMAN_OVERLORD: i32 = 20582;
const KARUL_BUGBEAR: i32 = 20600;
// Quest Monsters
const PAKO_THE_CAT: i32 = 27102;
const UNICORN_RACER: i32 = 27103;
const SHADOW_TUREN: i32 = 27104;
const MIMI_THE_CAT: i32 = 27105;
const UNICORN_PHANTASM: i32 = 27106;
const SILHOUETTE_TILFO: i32 = 27107;
// Items
const LETO_LIZARDMAN_AMULET: i32 = 3337;
const SAC_OF_REDSPORES: i32 = 3338;
const KARUL_BUGBEAR_TOTEM: i32 = 3339;
const SHARDS_OF_MANASHEN: i32 = 3340;
const BREKA_ORC_TOTEM: i32 = 3341;
const CRIMSON_BLOODSTONE: i32 = 3342;
const TALONS_OF_TYRANT: i32 = 3343;
const WINGS_OF_DRONEANT: i32 = 3344;
const TUSK_OF_WINDSUS: i32 = 3345;
const FANGS_OF_WYRM: i32 = 3346;
const LARA_LIST_1: i32 = 3347;
const LARA_LIST_2: i32 = 3348;
const LARA_LIST_3: i32 = 3349;
const LARA_LIST_4: i32 = 3350;
const LARA_LIST_5: i32 = 3351;
const GALATEA_LETTER: i32 = 3352;
const BEGINNER_ARCANA: i32 = 3353;
const ALMORS_ARCANA: i32 = 3354;
const CAMONIELL_ARCANA: i32 = 3355;
const BELTHUS_ARCANA: i32 = 3356;
const BASILLIA_ARCANA: i32 = 3357;
const CELESTIEL_ARCANA: i32 = 3358;
const BRYNTHEA_ARCANA: i32 = 3359;
// The 30 duel crystals 3360..=3389: five per summoner, in the order
// progress, in progress, foul, defeat, victory.
const CRYSTAL_FIRST: i32 = 3360;
const CRYSTAL_LAST: i32 = 3389;
// Rewards
const MARK_OF_SUMMONER: i32 = 3336;
// PlayerClass ordinals
const WIZARD: i32 = 11;
const ELVEN_WIZARD: i32 = 26;
const DARK_WIZARD: i32 = 39;
// Other
const LARA_LISTS: [[i32; 3]; 5] = [
    [LARA_LIST_1, SAC_OF_REDSPORES, LETO_LIZARDMAN_AMULET],
    [LARA_LIST_2, KARUL_BUGBEAR_TOTEM, SHARDS_OF_MANASHEN],
    [LARA_LIST_3, CRIMSON_BLOODSTONE, BREKA_ORC_TOTEM],
    [LARA_LIST_4, TUSK_OF_WINDSUS, TALONS_OF_TYRANT],
    [LARA_LIST_5, WINGS_OF_DRONEANT, FANGS_OF_WYRM],
];

/// One summoner and the opponent their duel is fought against. The Java
/// spells the six out case by case; they differ only in these fields.
struct Duel {
    summoner: i32,
    var: &'static str,
    opponent: i32,
    /// The summoner's own arcana, the duel's reward.
    arcana: i32,
    /// Crystal of progress; in progress, foul, defeat and victory follow.
    crystal: i32,
    start_say: &'static str,
    win_say: &'static str,
    foul_say: &'static str,
}

impl Duel {
    fn progress(&self) -> i32 {
        self.crystal
    }
    fn in_progress(&self) -> i32 {
        self.crystal + 1
    }
    fn foul(&self) -> i32 {
        self.crystal + 2
    }
    fn defeat(&self) -> i32 {
        self.crystal + 3
    }
    fn victory(&self) -> i32 {
        self.crystal + 4
    }
}

const DUELS: [Duel; 6] = [
    Duel {
        summoner: ALMORS,
        var: "Almors",
        opponent: PAKO_THE_CAT,
        arcana: ALMORS_ARCANA,
        crystal: 3360,
        start_say: "Whhiisshh!",
        win_say: "I'm sorry, Lord!",
        foul_say: "Rule violation!",
    },
    Duel {
        summoner: CAMONIELL,
        var: "Camoniell",
        opponent: UNICORN_RACER,
        arcana: CAMONIELL_ARCANA,
        crystal: 3365,
        start_say: "START DUEL",
        win_say: "I LOSE",
        foul_say: "RULE VIOLATION",
    },
    Duel {
        summoner: BELTHUS,
        var: "Belthus",
        opponent: SHADOW_TUREN,
        arcana: BELTHUS_ARCANA,
        crystal: 3370,
        start_say: "So shall we start?!",
        win_say: "Ugh! I lost...!",
        foul_say: "Rule violation!!!",
    },
    Duel {
        summoner: BASILLA,
        var: "Basilla",
        opponent: MIMI_THE_CAT,
        arcana: BASILLIA_ARCANA,
        crystal: 3375,
        start_say: "Whish! Fight!",
        win_say: "Lost! Sorry, Lord!",
        foul_say: "Rule violation!",
    },
    Duel {
        summoner: CELESTIEL,
        var: "Celestiel",
        opponent: UNICORN_PHANTASM,
        arcana: CELESTIEL_ARCANA,
        crystal: 3380,
        start_say: "START DUEL",
        win_say: "I LOSE",
        foul_say: "RULE VIOLATION",
    },
    Duel {
        summoner: BRYNTHEA,
        var: "Brynthea",
        opponent: SILHOUETTE_TILFO,
        arcana: BRYNTHEA_ARCANA,
        crystal: 3385,
        start_say: "I'll walk all over you!",
        win_say: "Ugh! Can this be happening?!",
        foul_say: "Rule violation!!!",
    },
];

fn duel_of_summoner(npc_id: i32) -> Option<&'static Duel> {
    DUELS.iter().find(|d| d.summoner == npc_id)
}

fn duel_of_opponent(npc_id: i32) -> Option<&'static Duel> {
    DUELS.iter().find(|d| d.opponent == npc_id)
}

fn lose_duel(ctx: &mut QuestCtx, duel: &Duel) {
    ctx.set_var(duel.var, "4");
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
    ctx.take_items(duel.in_progress(), -1);
    ctx.give_items(duel.defeat(), 1);
}

/// The opponent killed the servitor of the ctx player.
pub(crate) fn on_servitor_killed(ctx: &mut QuestCtx, opponent_npc_id: i32) {
    if let Some(duel) = duel_of_opponent(opponent_npc_id)
        && ctx.is_started()
        && ctx.get_int(duel.var) == 3
    {
        lose_duel(ctx, duel);
    }
}

/// Java's `ProgressDuelMob`: who opened the duel, and with which servitor.
#[derive(Clone, Copy)]
struct ProgressDuelMob {
    attacker: i32,
    pet: Option<i32>,
    opponent: i32,
}

pub struct Q00230TestOfTheSummoner {
    duels_in_progress: Mutex<HashMap<i32, ProgressDuelMob>>,
}

impl Q00230TestOfTheSummoner {
    pub fn new() -> Self {
        Self { duels_in_progress: Mutex::new(HashMap::new()) }
    }

    fn duels(&self) -> std::sync::MutexGuard<'_, HashMap<i32, ProgressDuelMob>> {
        self.duels_in_progress.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn duel_can_go_on(&self, ctx: &QuestCtx, duel: &Duel) -> bool {
        self.duels().get(&duel.opponent).is_some_and(|in_progress| {
            in_progress.attacker == ctx.player
                && in_progress.pet.is_some_and(|pet| ctx.owner_servitor() == Some(pet) && !ctx.is_oid_dead(pet))
                && !ctx.is_oid_dead(in_progress.opponent)
        })
    }
}

impl Default for Q00230TestOfTheSummoner {
    fn default() -> Self {
        Self::new()
    }
}

/// A Lara list drop: while list `lara` is the current one, on
/// `getRandom(100) < chance`, below 30.
fn lara_drop(ctx: &mut QuestCtx, lara: i32, chance: i32, item: i32) {
    if ctx.get_int("Lara") == lara && ctx.roll(100) < chance && ctx.quest_items_count(item) < 30 {
        ctx.give_items(item, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

/// `getRandom(5)` → one of Lara's lists, remembered 1-based in "Lara".
fn give_lara_list(ctx: &mut QuestCtx) {
    let random = ctx.roll(5);
    ctx.give_items(LARA_LISTS[random as usize][0], 1);
    ctx.set_var("Lara", (random + 1).to_string()); // avoid 0
}

impl QuestScript for Q00230TestOfTheSummoner {
    fn id(&self) -> i32 {
        230
    }
    fn name(&self) -> &'static str {
        "Q00230_TestOfTheSummoner"
    }
    fn description(&self) -> &'static str {
        "Test of the Summoner"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00230_TestOfTheSummoner"
    }
    fn start_npcs(&self) -> &[i32] {
        &[GALATEA]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[GALATEA, ALMORS, CAMONIELL, BELTHUS, BASILLA, CELESTIEL, BRYNTHEA, LARA]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            NOBLE_ANT,
            NOBLE_ANT_LEADER,
            WYRM,
            TYRANT,
            TYRANT_KINGPIN,
            BREKA_ORC,
            BREKA_ORC_ARCHER,
            BREKA_ORC_SHAMAN,
            BREKA_ORC_OVERLORD,
            BREKA_ORC_WARRIOR,
            FETTERED_SOUL,
            WINDSUS,
            GIANT_FUNGUS,
            MANASHEN_GARGOYLE,
            LETO_LIZARDMAN,
            LETO_LIZARDMAN_ARCHER,
            LETO_LIZARDMAN_SOLDIER,
            LETO_LIZARDMAN_WARRIOR,
            LETO_LIZARDMAN_SHAMAN,
            LETO_LIZARDMAN_OVERLORD,
            KARUL_BUGBEAR,
            PAKO_THE_CAT,
            UNICORN_RACER,
            SHADOW_TUREN,
            MIMI_THE_CAT,
            UNICORN_PHANTASM,
            SILHOUETTE_TILFO,
        ]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[PAKO_THE_CAT, UNICORN_RACER, SHADOW_TUREN, MIMI_THE_CAT, UNICORN_PHANTASM, SILHOUETTE_TILFO]
    }
    fn quest_items(&self) -> &[i32] {
        const ITEMS: [i32; 53] = {
            let mut items = [0; 53];
            let mut i = 0;
            while i < 23 {
                items[i] = LETO_LIZARDMAN_AMULET + i as i32; // 3337..=3359
                i += 1;
            }
            while i < 53 {
                items[i] = CRYSTAL_FIRST + (i as i32 - 23); // 3360..=3389
                i += 1;
            }
            items
        };
        const _: () = assert!(ITEMS[52] == CRYSTAL_LAST);
        &ITEMS
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        let mut htmltext = event.to_string();
        match event {
            "30634-08.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    for var in ["Belthus", "Brynthea", "Celestiel", "Camoniell", "Basilla", "Almors"] {
                        ctx.set_var(var, "1");
                    }
                    ctx.give_items(GALATEA_LETTER, 1);
                }
            }
            "30063-02.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[GALATEA_LETTER]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(GALATEA_LETTER, -1);
                    give_lara_list(ctx);
                }
            }
            "30063-04.htm" => {
                if (ctx.is_cond(2) || ctx.is_cond(3)) && ctx.get_int("Lara") == 0 {
                    let random = ctx.roll(5);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(LARA_LISTS[random as usize][0], 1);
                    ctx.set_var("Lara", (random + 1).to_string());
                }
            }
            _ => {
                // "<summoner>-02.htm": the offer page, "-03" with an arcana in
                // hand. "<summoner>-04.htm": an arcana for the progress crystal.
                let Some((id, page)) = event.strip_suffix(".htm").and_then(|e| e.split_once('-')) else {
                    return Some(htmltext);
                };
                let Some(duel) = id.parse().ok().and_then(duel_of_summoner) else {
                    return Some(htmltext);
                };
                match page {
                    "02" => {
                        if ctx.has_quest_items(&[BEGINNER_ARCANA]) {
                            htmltext = format!("{id}-03.htm");
                        }
                    }
                    "04" => {
                        if ctx.is_started()
                            && ctx.has_quest_items(&[BEGINNER_ARCANA])
                            && !ctx.has_quest_items(&[duel.progress()])
                        {
                            ctx.set_var(duel.var, "2"); // set state ready to fight
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.take_items(duel.foul(), -1); // just in case he cheated or lost
                            ctx.take_items(duel.defeat(), -1);
                            ctx.take_items(BEGINNER_ARCANA, 1);
                            ctx.give_items(duel.progress(), 1); // give Starting Crystal
                            let (npc, player) = (ctx.npc, ctx.player);
                            ctx.npc_cast(npc, player, 4126, 1);
                        }
                    }
                    _ => {}
                }
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let cond = ctx.cond();
        match ctx.state() {
            state::CREATED => {
                let class_id = ctx.player_class_id();
                htmltext = if class_id != WIZARD && class_id != ELVEN_WIZARD && class_id != DARK_WIZARD {
                    "30634-01.htm"
                } else if ctx.player_level() < 39 {
                    "30634-02.htm"
                } else {
                    "30634-03.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                LARA => {
                    if cond == 1 {
                        htmltext = "30063-01.htm".into();
                    } else if ctx.get_int("Lara") == 0 {
                        htmltext = "30063-03.htm".into();
                    } else {
                        let lara_part = LARA_LISTS[(ctx.get_int("Lara") - 1) as usize];
                        if ctx.quest_items_count(lara_part[1]) < 30 || ctx.quest_items_count(lara_part[2]) < 30 {
                            htmltext = "30063-05.htm".into();
                        } else {
                            htmltext = "30063-06.htm".into();
                            ctx.set_cond(3, true);
                            ctx.unset("Lara");
                            ctx.take_items(lara_part[0], 1);
                            ctx.take_items(lara_part[1], -1);
                            ctx.take_items(lara_part[2], -1);
                            ctx.give_items(BEGINNER_ARCANA, 2);
                        }
                    }
                }
                GALATEA => {
                    if cond == 1 {
                        htmltext = "30634-09.htm".into();
                    } else if cond == 2 || cond == 3 {
                        htmltext = if !ctx.has_quest_items(&[BEGINNER_ARCANA]) {
                            "30634-10.htm"
                        } else {
                            "30634-11.htm"
                        }
                        .into();
                    } else if cond == 4 {
                        htmltext = "30634-12.htm".into();
                        ctx.take_items(BEGINNER_ARCANA, -1);
                        ctx.take_items(ALMORS_ARCANA, -1);
                        ctx.take_items(BASILLIA_ARCANA, -1);
                        ctx.take_items(BELTHUS_ARCANA, -1);
                        ctx.take_items(BRYNTHEA_ARCANA, -1);
                        ctx.take_items(CAMONIELL_ARCANA, -1);
                        ctx.take_items(CELESTIEL_ARCANA, -1);
                        for [list, _, _] in LARA_LISTS {
                            ctx.take_items(list, -1);
                        }
                        ctx.give_items(MARK_OF_SUMMONER, 1);
                        ctx.add_exp_and_sp(148409, 30000);
                        let player = ctx.player;
                        ctx.broadcast_social_action(player, 3);
                        ctx.exit_quest(false, true);
                    }
                }
                npc_id => {
                    if let Some(duel) = duel_of_summoner(npc_id) {
                        if ctx.get_int(duel.var) == 3 && !self.duel_can_go_on(ctx, duel) {
                            lose_duel(ctx, duel);
                        }
                        let stat = ctx.get_int(duel.var);
                        let page = match stat {
                            1 => "01",
                            2 => "08",
                            3 => "09",
                            4 => "05",
                            5 => "06",
                            6 => "07",
                            7 => "10",
                            _ => "",
                        };
                        if !page.is_empty() {
                            htmltext = format!("{npc_id}-{page}.htm");
                        }
                        if stat == 6 {
                            ctx.set_var(duel.var, "7");
                            ctx.take_items(duel.victory(), -1);
                            ctx.give_items(duel.arcana, 1);
                            let others: Vec<i32> =
                                DUELS.iter().filter(|d| d.summoner != npc_id).map(|d| d.arcana).collect();
                            if ctx.has_quest_items(&others) {
                                ctx.set_cond(4, true);
                            } else {
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            }
                        }
                    }
                }
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let npc_id = ctx.npc_id;
        match npc_id {
            GIANT_FUNGUS => lara_drop(ctx, 1, 80, SAC_OF_REDSPORES),
            LETO_LIZARDMAN | LETO_LIZARDMAN_ARCHER => lara_drop(ctx, 1, 25, LETO_LIZARDMAN_AMULET),
            LETO_LIZARDMAN_SOLDIER | LETO_LIZARDMAN_WARRIOR => lara_drop(ctx, 1, 50, LETO_LIZARDMAN_AMULET),
            LETO_LIZARDMAN_SHAMAN | LETO_LIZARDMAN_OVERLORD => lara_drop(ctx, 1, 75, LETO_LIZARDMAN_AMULET),
            MANASHEN_GARGOYLE => lara_drop(ctx, 2, 80, SHARDS_OF_MANASHEN),
            KARUL_BUGBEAR => lara_drop(ctx, 2, 80, KARUL_BUGBEAR_TOTEM),
            BREKA_ORC | BREKA_ORC_ARCHER | BREKA_ORC_WARRIOR => lara_drop(ctx, 3, 25, BREKA_ORC_TOTEM),
            BREKA_ORC_SHAMAN | BREKA_ORC_OVERLORD => lara_drop(ctx, 3, 50, BREKA_ORC_TOTEM),
            FETTERED_SOUL => lara_drop(ctx, 3, 60, CRIMSON_BLOODSTONE),
            WINDSUS => lara_drop(ctx, 4, 70, TUSK_OF_WINDSUS),
            TYRANT | TYRANT_KINGPIN => lara_drop(ctx, 4, 50, TALONS_OF_TYRANT),
            NOBLE_ANT | NOBLE_ANT_LEADER => lara_drop(ctx, 5, 60, WINGS_OF_DRONEANT),
            WYRM => lara_drop(ctx, 5, 50, FANGS_OF_WYRM),
            _ => {
                let Some(duel) = duel_of_opponent(npc_id) else {
                    return;
                };
                if ctx.get_int(duel.var) == 3 && self.duels().contains_key(&npc_id) {
                    ctx.set_var(duel.var, "6");
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.take_items(duel.in_progress(), -1);
                    ctx.give_items(duel.victory(), 1);
                    ctx.npc_say_text(duel.win_say);
                    self.duels().remove(&npc_id);
                }
            }
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let npc_id = ctx.npc_id;
        let Some(duel) = duel_of_opponent(npc_id) else {
            return;
        };
        let npc = ctx.npc;
        let is_pet = ctx.attack_is_summon();
        let stat = ctx.get_int(duel.var);
        if stat == 2 && is_pet && ctx.npc_current_hp(npc) + ctx.attack_damage() >= ctx.npc_max_hp(npc) {
            ctx.set_var(duel.var, "3");
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            ctx.take_items(duel.progress(), -1);
            ctx.give_items(duel.in_progress(), 1);
            ctx.npc_say_text(duel.start_say);
            let entry = ProgressDuelMob { attacker: ctx.player, pet: ctx.owner_servitor(), opponent: npc };
            self.duels().insert(npc_id, entry);
        } else if stat == 3 {
            let Some(duel_mob) = self.duels().get(&npc_id).copied() else {
                return;
            };
            // check if the attacker is the same pet as the one that attacked before.
            if !is_pet || ctx.owner_servitor() != duel_mob.pet {
                // A foul: the duel's owner is charged, the crystals of the
                // player who struck are swapped (as CT_0 does).
                if ctx.set_var_of(duel_mob.attacker, duel.var, "5") {
                    ctx.take_items(duel.progress(), -1);
                    ctx.take_items(duel.in_progress(), -1);
                    ctx.give_items(duel.foul(), 1);
                    ctx.npc_say_text(duel.foul_say);
                    ctx.npc_do_die_self(npc);
                }
            }
        }
    }
}
