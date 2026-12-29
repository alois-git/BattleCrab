//! Quest 419: Get a Pet.
//!
//! Pet Manager Martin gives a level 15 player the Animal Slayer List of their race: 50
//! bloody proofs from the local animals. The player must then meet the three members of the
//! Animal Lovers Association, Bella, Metty and Ellie. Martin's quiz of ten questions gives
//! the Wolf Collar.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const MARTIN: i32 = 30731;
const BELLA: i32 = 30256;
const METTY: i32 = 30072;
const ELLIE: i32 = 30091;
// Items
const ANIMAL_LOVER_LIST: i32 = 3417;
const ANIMAL_SLAYER_LIST_1: i32 = 3418;
const ANIMAL_SLAYER_LIST_2: i32 = 3419;
const ANIMAL_SLAYER_LIST_3: i32 = 3420;
const ANIMAL_SLAYER_LIST_4: i32 = 3421;
const ANIMAL_SLAYER_LIST_5: i32 = 3422;
const BLOODY_FANG: i32 = 3423;
const BLOODY_CLAW: i32 = 3424;
const BLOODY_NAIL: i32 = 3425;
const BLOODY_KASHA_FANG: i32 = 3426;
const BLOODY_TARANTULA_NAIL: i32 = 3427;
// Reward
const WOLF_COLLAR: i32 = 2375;
// Misc
const MIN_LEVEL: i32 = 15;
const REQUIRED_PROOFS: i64 = 50;
const DROP_CHANCE_MAX: i32 = 1_000_000;
const QUIZ_QUESTIONS: &str = "20 21 22 23 24 25 26 27 28 29 30 31 32 33";
const QUIZ_ANSWERS: i32 = 10;
// The Animal Lovers Association members, as flags of the `progress` var.
const MET_BELLA: i32 = 1;
const MET_METTY: i32 = 2;
const MET_ELLIE: i32 = 4;
const MET_ALL_MEMBERS: i32 = MET_BELLA | MET_METTY | MET_ELLIE;

const SLAYER_LISTS: [i32; 5] = [
    ANIMAL_SLAYER_LIST_1,
    ANIMAL_SLAYER_LIST_2,
    ANIMAL_SLAYER_LIST_3,
    ANIMAL_SLAYER_LIST_4,
    ANIMAL_SLAYER_LIST_5,
];
const PROOFS: [i32; 5] = [
    BLOODY_FANG,
    BLOODY_CLAW,
    BLOODY_NAIL,
    BLOODY_KASHA_FANG,
    BLOODY_TARANTULA_NAIL,
];

/// NPC id, proof, required list, chance out of 1,000,000.
const DROPLIST: [(i32, i32, i32, i32); 14] = [
    (20103, BLOODY_FANG, ANIMAL_SLAYER_LIST_1, 600_000),
    (20106, BLOODY_FANG, ANIMAL_SLAYER_LIST_1, 750_000),
    (20108, BLOODY_FANG, ANIMAL_SLAYER_LIST_1, 1_000_000),
    (20460, BLOODY_CLAW, ANIMAL_SLAYER_LIST_2, 600_000),
    (20308, BLOODY_CLAW, ANIMAL_SLAYER_LIST_2, 750_000),
    (20466, BLOODY_CLAW, ANIMAL_SLAYER_LIST_2, 1_000_000),
    (20025, BLOODY_NAIL, ANIMAL_SLAYER_LIST_3, 600_000),
    (20105, BLOODY_NAIL, ANIMAL_SLAYER_LIST_3, 750_000),
    (20034, BLOODY_NAIL, ANIMAL_SLAYER_LIST_3, 1_000_000),
    (20474, BLOODY_KASHA_FANG, ANIMAL_SLAYER_LIST_4, 600_000),
    (20476, BLOODY_KASHA_FANG, ANIMAL_SLAYER_LIST_4, 750_000),
    (20478, BLOODY_KASHA_FANG, ANIMAL_SLAYER_LIST_4, 1_000_000),
    (20403, BLOODY_TARANTULA_NAIL, ANIMAL_SLAYER_LIST_5, 750_000),
    (
        20508,
        BLOODY_TARANTULA_NAIL,
        ANIMAL_SLAYER_LIST_5,
        1_000_000,
    ),
];
const KILL_NPCS: [i32; 14] = {
    let mut ids = [0; 14];
    let mut i = 0;
    while i < DROPLIST.len() {
        ids[i] = DROPLIST[i].0;
        i += 1;
    }
    ids
};

pub struct Q00419GetAPet;

/// Flags an association member as met; the middle sound once all three are.
fn meet_member(ctx: &mut QuestCtx, member: i32) {
    let progress = ctx.get_int("progress");
    let updated = progress | member;
    if updated == progress {
        return;
    }
    ctx.set_var("progress", updated.to_string());
    if updated == MET_ALL_MEMBERS {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
    }
}

/// The next quiz question, or the collar once enough answers are right.
fn check_questions(ctx: &mut QuestCtx) -> String {
    let correct = ctx.get_int("correct");
    if correct < QUIZ_ANSWERS {
        let quiz = ctx.get_var("quiz").unwrap_or_default();
        let mut questions: Vec<&str> = quiz.split(' ').collect();
        let index = ctx.roll(questions.len() as i32) as usize;
        let question = questions[index].to_string();
        if questions.len() > (QUIZ_ANSWERS - correct) as usize {
            let last = questions[questions.len() - 1];
            questions[index] = last;
            questions.pop();
            ctx.set_var("quiz", questions.join(" "));
        }
        return format!("30731-{question}.htm");
    }
    ctx.take_items(ANIMAL_LOVER_LIST, -1);
    ctx.give_items(WOLF_COLLAR, 1);
    ctx.exit_quest(true, true);
    "30731-15.htm".into()
}

impl QuestScript for Q00419GetAPet {
    fn id(&self) -> i32 {
        419
    }

    fn name(&self) -> &'static str {
        "Q00419_GetAPet"
    }

    fn description(&self) -> &'static str {
        "Get a Pet"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00419_GetAPet"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MARTIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MARTIN, BELLA, ELLIE, METTY]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[
            ANIMAL_LOVER_LIST,
            ANIMAL_SLAYER_LIST_1,
            ANIMAL_SLAYER_LIST_2,
            ANIMAL_SLAYER_LIST_3,
            ANIMAL_SLAYER_LIST_4,
            ANIMAL_SLAYER_LIST_5,
            BLOODY_FANG,
            BLOODY_CLAW,
            BLOODY_NAIL,
            BLOODY_KASHA_FANG,
            BLOODY_TARANTULA_NAIL,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        match event {
            "task" => {
                if !ctx.is_created() || ctx.player_level() < MIN_LEVEL {
                    return None;
                }
                let race = ctx.player_race();
                let (page, slayer_list) = match race {
                    0..=4 => (
                        format!("30731-0{}.htm", race + 4),
                        SLAYER_LISTS[race as usize],
                    ),
                    _ => return None,
                };
                ctx.start_quest();
                ctx.give_items(slayer_list, 1);
                Some(page)
            }
            "30731-12.htm" => {
                if !ctx.is_started() {
                    return None;
                }
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                for item in SLAYER_LISTS.into_iter().chain(PROOFS) {
                    ctx.take_items(item, -1);
                }
                ctx.give_items(ANIMAL_LOVER_LIST, 1);
                Some(event.to_string())
            }
            "test" => {
                if ctx.get_int("progress") != MET_ALL_MEMBERS {
                    return None;
                }
                ctx.unset("correct");
                ctx.set_var("quiz", QUIZ_QUESTIONS);
                Some(check_questions(ctx))
            }
            "right" => {
                ctx.get_var("quiz")?;
                let correct = ctx.get_int("correct") + 1;
                ctx.set_var("correct", correct.to_string());
                Some(check_questions(ctx))
            }
            "wrong" => {
                ctx.get_var("quiz")?;
                ctx.unset("progress");
                ctx.unset("quiz");
                ctx.unset("correct");
                Some("30731-14.htm".into())
            }
            _ => Some(event.to_string()),
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                if ctx.npc_id == MARTIN {
                    htmltext = if ctx.player_level() < MIN_LEVEL {
                        "30731-01.htm"
                    } else {
                        "30731-02.htm"
                    }
                    .into();
                }
            }
            state::STARTED => match ctx.npc_id {
                MARTIN => {
                    htmltext = if ctx.has_at_least_one_quest_item(&SLAYER_LISTS) {
                        let proofs: i64 = PROOFS.iter().map(|&p| ctx.quest_items_count(p)).sum();
                        if proofs == 0 {
                            "30731-09.htm"
                        } else if proofs < REQUIRED_PROOFS {
                            "30731-10.htm"
                        } else {
                            "30731-11.htm"
                        }
                    } else if ctx.get_int("progress") == MET_ALL_MEMBERS {
                        "30731-13.htm"
                    } else {
                        "30731-16.htm"
                    }
                    .into();
                }
                npc @ (BELLA | METTY | ELLIE) => {
                    if ctx.has_quest_items(&[ANIMAL_LOVER_LIST]) {
                        let (member, page) = match npc {
                            BELLA => (MET_BELLA, "30256-01.htm"),
                            METTY => (MET_METTY, "30072-01.htm"),
                            _ => (MET_ELLIE, "30091-01.htm"),
                        };
                        meet_member(ctx, member);
                        htmltext = page.into();
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let Some(&(_, proof, list, chance)) = DROPLIST.iter().find(|d| d.0 == ctx.npc_id) else {
            return;
        };
        if !ctx.has_quest_items(&[list])
            || ctx.quest_items_count(proof) >= REQUIRED_PROOFS
            || ctx.roll(DROP_CHANCE_MAX) >= chance
        {
            return;
        }
        ctx.give_items(proof, 1);
        if ctx.quest_items_count(proof) < REQUIRED_PROOFS {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
        }
    }
}
