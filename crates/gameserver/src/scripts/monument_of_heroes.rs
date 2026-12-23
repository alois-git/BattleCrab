//! `ai/others/MonumentOfHeroes` — CT_0 port. The five Monuments of Heroes,
//! where a crowned hero claims the status, one Infinity weapon and the Wings
//! of Destiny Circlet. The monument's main page is its own default page;
//! its hero list button (`Olympiad 4`) belongs to the Olympiad manager NPC
//! type, not to this script. Registered only while the Olympiad is enabled.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const MONUMENTS: [i32; 5] = [31690, 31769, 31770, 31771, 31772];

const WINGS_OF_DESTINY_CIRCLET: i32 = 6842;

const WEAPONS: [i32; 11] = [
    6611, // Infinity Blade
    6612, // Infinity Cleaver
    6613, // Infinity Axe
    6614, // Infinity Rod
    6615, // Infinity Crusher
    6616, // Infinity Scepter
    6617, // Infinity Stinger
    6618, // Infinity Fang
    6619, // Infinity Bow
    6620, // Infinity Wing
    6621, // Infinity Spear
];

/// A hero can claim the status only at this level or above.
const MIN_CLAIM_LEVEL: i32 = 76;

pub struct MonumentOfHeroes;

fn is_hero(ctx: &QuestCtx) -> bool {
    ctx.world.olympiad.is_hero(ctx.player)
}

const RECEIVE_HERO_PAGE: &str = "receive_hero.htm";

/// The page `HeroClaim` answers: the claim button only for an unclaimed hero
/// on the main class at the claim level.
fn claim_page(ctx: &QuestCtx) -> &'static str {
    let olympiad = &ctx.world.olympiad;
    if olympiad.is_hero(ctx.player) {
        "already_hero_status.htm"
    } else if !olympiad.is_unclaimed_hero(ctx.player)
        || ctx.is_subclass_active()
        || ctx.player_level() < MIN_CLAIM_LEVEL
    {
        "no_hero_status.htm"
    } else {
        RECEIVE_HERO_PAGE
    }
}

fn has_a_weapon(ctx: &QuestCtx) -> bool {
    WEAPONS.iter().any(|&w| ctx.quest_items_count(w) > 0)
}

impl QuestScript for MonumentOfHeroes {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "MonumentOfHeroes"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/MonumentOfHeroes"
    }
    fn start_npcs(&self) -> &[i32] {
        &MONUMENTS
    }
    fn talk_npcs(&self) -> &[i32] {
        &MONUMENTS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.world.cfg.olympiad.enabled {
            return None;
        }
        match event {
            "HeroClaim" => Some(claim_page(ctx).into()),
            // CT_0 claims with no check and relies on `receive_hero.htm` being
            // the open page, but that page stays valid after the claim, and
            // every claim adds clan reputation. So the claim re-checks what
            // offered it.
            "HeroReceive" => {
                let page = claim_page(ctx);
                if page != RECEIVE_HERO_PAGE {
                    return Some(page.into());
                }
                crate::game_loop::olympiad::claim_hero(ctx.world, ctx.player);
                None
            }
            "HeroWeapon" => {
                if !is_hero(ctx) {
                    return Some("not_a_hero.htm".into());
                }
                Some(if has_a_weapon(ctx) { "already_have_weapon.htm" } else { "weapon_list.htm" }.into())
            }
            "HeroCirclet" => {
                if !is_hero(ctx) {
                    return Some("not_a_hero.htm".into());
                }
                if ctx.quest_items_count(WINGS_OF_DESTINY_CIRCLET) > 0 {
                    return Some("already_have_circlet.htm".into());
                }
                ctx.give_items(WINGS_OF_DESTINY_CIRCLET, 1);
                None
            }
            _ => {
                let weapon = event.parse::<i32>().ok()?;
                if is_hero(ctx) && WEAPONS.contains(&weapon) && !has_a_weapon(ctx) {
                    ctx.give_items(weapon, 1);
                }
                None
            }
        }
    }
}
