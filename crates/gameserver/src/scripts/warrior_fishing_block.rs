//! `ai/others/WarriorFishingBlock` — CT_0 port. The monsters a won fishing
//! fight sometimes pulls out of the water: two seconds after the spawn they
//! taunt and attack the fisher, and they leave after 50 seconds.

use crate::game_loop::activities::fishing::combat::CaughtBy;
use crate::game_loop::quests::{QuestCtx, QuestScript};

const MONSTERS: [i32; 8] = [
    18319, // Caught Frog
    18320, // Caught Undine
    18321, // Caught Rakul
    18322, // Caught Sea Giant
    18323, // Caught Sea Horse Soldier
    18324, // Caught Homunculus
    18325, // Caught Flava
    18326, // Caught Gigantic Eye
];

/// What one kind of monster says. `$s1` is the name of its fisher.
struct Lines {
    on_spawn: [&'static str; 3],
    when_hit: [&'static str; 3],
    on_death: [&'static str; 3],
}

/// In the order of [`MONSTERS`].
const LINES: [Lines; 8] = [
    // Frog
    Lines {
        on_spawn: [
            "Croak, Croak! Food like $s1 in this place?!",
            "$s1, How lucky I am!",
            "Pray that you caught a wrong fish $s1!",
        ],
        when_hit: [
            "Do you know what a frog tastes like?",
            "I will show you the power of a frog!",
            "I will swallow at a mouthful!",
        ],
        on_death: [
            "Ugh, no chance. How could this elder pass away like this!",
            "Croak! Croak! A frog is dying!",
            "A frog tastes bad! Yuck!",
        ],
    },
    // Undine
    Lines {
        on_spawn: [
            "Kaak! $s1, What are you doing now?",
            "Huh, $s1 You pierced into the body of the Spirit with a needle. Are you ready?",
            "Ooh $s1 That's you. But, no lady is pleased with this savage invitation!",
        ],
        when_hit: [
            "You made me angry!",
            "It is but a scratch! Is that all you can do?!",
            "Feel my pain!",
        ],
        on_death: [
            "I'll get you for this!",
            "I will tell fish not to take your bait!",
            "You bothered such a weak spirit...Huh, Huh",
        ],
    },
    // Rakul
    Lines {
        on_spawn: [
            "Ke, ke, ke..$s1...I'm eating..Ke..",
            "Kuh..Ooh..$s1..Enmity...Fish....",
            "$s1...? Huh... Huh..huh...",
        ],
        when_hit: [
            "Ke, ke, ke, Rakul! Spin! Eh, eh, eh!",
            "Ah! Fafurion! Ah! Ah!",
            "Rakul! Rakul! Ra-kul!",
        ],
        on_death: [
            "Eh..Enmity...Fish...",
            "I won't be eaten up...Kah, ah, ah",
            "Cough! Rakul! Cough, Cough! Keh...",
        ],
    },
    // Sea Giant
    Lines {
        on_spawn: [
            "Glory to Fafurion! Death to $s1!",
            "$s1! You are the one who bothered my poor fish!",
            "Fafurion! A curse upon $s1!",
        ],
        when_hit: [
            "Giant Special Attack!",
            "Know the enmity of fish!",
            "I will show you the power of a spear!",
        ],
        on_death: [
            "Glory to Fafurion!",
            "Yipes!",
            "An old soldier does not die..! but just disappear...!",
        ],
    },
    // Sea Horse Soldier
    Lines {
        on_spawn: [
            "$s1, Take my challenge, the knight of water!",
            "Discover $s1 in the treasure chest of fish!",
            "$s1, I took your bait!",
        ],
        when_hit: [
            "I will show you spearmanship used in Dragon King's Palace!",
            "This is the last gift I give you!",
            "Your bait was too delicious! Now, I will kill you!",
        ],
        on_death: [
            "What a regret! The enmity of my brethren!",
            "I'll pay you back! Somebody will have my revenge!",
            "Cough... But, I won't be eaten up by you...!",
        ],
    },
    // Homunculus
    Lines {
        on_spawn: [
            "....? $s1... I will kill you...",
            "$s1... How could you catch me from the deep sea...",
            "$s1... Do you think I am a fish?",
        ],
        when_hit: [
            "Ebibibi~",
            "He, he, he. Do you want me to roast you well?",
            "You didn't keep your eyes on me because I come from the sea?",
        ],
        on_death: [
            "Eeek... I feel sick...yow...!",
            "I have failed...",
            "Activity of life... Is stopped... Chizifc...",
        ],
    },
    // Flava
    Lines {
        on_spawn: [
            "Growling! $s1~ Growling!",
            "I can smell $s1..!",
            "Looks delicious, $s1!",
        ],
        when_hit: [
            "I will catch you!",
            "Uah, ah, ah, I couldn't eat anything for a long time!",
            "I can swallow you at a mouthful!",
        ],
        on_death: [
            "What?! I am defeated by the prey!",
            "You are my food! I have to kill you!",
            "I can't believe I am eaten up by my prey... Gah!",
        ],
    },
    // Gigantic Eye
    Lines {
        on_spawn: [
            "....You caught me, $s1...?",
            "You're lucky to have even seen me, $s1.",
            "$s1, you can't leave here alive. Give up.",
        ],
        when_hit: [
            "I will show you the power of the deep sea!",
            "I will break the fishing pole!",
            "Your corpse will be good food for me!",
        ],
        on_death: [
            "You are a good fisherman.",
            "Aren't you afraid of Fafurion?!",
            "You are excellent....",
        ],
    },
];

const SPAWN_TIMER: &str = "SPAWN";
const DESPAWN_TIMER: &str = "DESPAWN";
const SPAWN_DELAY_MS: u64 = 2000;
const DESPAWN_DELAY_MS: u64 = 50_000;
const CHANCE_TO_SHOUT_ON_ATTACK: i32 = 33;
const TAUNT_HATE: f64 = 2000.0;

pub struct WarriorFishingBlock;

fn lines_of(ctx: &QuestCtx) -> &'static Lines {
    let kind = MONSTERS.iter().position(|&npc_id| npc_id == ctx.npc_id);
    &LINES[kind.unwrap_or(0)]
}

fn random_line(ctx: &mut QuestCtx, lines: &[&'static str; 3]) -> &'static str {
    lines[ctx.roll(lines.len() as i32) as usize]
}

impl QuestScript for WarriorFishingBlock {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "WarriorFishingBlock"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/WarriorFishingBlock"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn spawn_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        ctx.cancel_script_timer(SPAWN_TIMER, npc, 0);
        ctx.cancel_script_timer(DESPAWN_TIMER, npc, 0);
        ctx.start_script_timer(SPAWN_TIMER, SPAWN_DELAY_MS, npc, 0, false);
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        match name {
            SPAWN_TIMER => {
                // `npc.getTarget()`: the fisher the monster was set on.
                let fisher = ctx
                    .world
                    .objects
                    .get_component::<CaughtBy>(&npc)
                    .map(|c| c.0)
                    .filter(|&p| ctx.world.objects.has_component::<crate::model::Player>(&p));
                let Some(fisher) = fisher else {
                    ctx.delete_npc();
                    return;
                };
                let fisher_name =
                    crate::game_loop::helpers::player_name_or_empty(ctx.world, fisher);
                let line = random_line(ctx, &lines_of(ctx).on_spawn).replace("$s1", &fisher_name);
                ctx.broadcast_npc_text(npc, &line);
                ctx.add_damage_hate(npc, fisher, 0.0, TAUNT_HATE);
                ctx.set_npc_attack_intention(npc);
                ctx.start_script_timer(DESPAWN_TIMER, DESPAWN_DELAY_MS, npc, fisher, false);
            }
            DESPAWN_TIMER => ctx.delete_npc(),
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if ctx.roll(100) < CHANCE_TO_SHOUT_ON_ATTACK {
            let line = random_line(ctx, &lines_of(ctx).when_hit);
            ctx.broadcast_npc_text(ctx.npc, line);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let line = random_line(ctx, &lines_of(ctx).on_death);
        ctx.broadcast_npc_text(ctx.npc, line);
        // Keyed on the killer: a monster killed by someone other than its
        // fisher keeps its despawn timer (as in Java).
        let (npc, killer) = (ctx.npc, ctx.player);
        ctx.cancel_script_timer(DESPAWN_TIMER, npc, killer);
    }
}
