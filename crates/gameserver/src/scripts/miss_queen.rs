//! Miss Queen (31760) gives each character one coupon for a weapon of the Adventurer's Guild
//! before the first class change, and another one after it. The weapons themselves are in
//! her exchange lists.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const MISS_QUEEN: i32 = 31760;
const LEVELS: std::ops::RangeInclusive<i32> = 6..=25;

struct Coupon {
    event: &'static str,
    item: i32,
    class_level: i32,
    /// The character variable that remembers that the coupon was given.
    given_variable: &'static str,
    already_given_page: &'static str,
    given_page: &'static str,
    refused_page: &'static str,
}

const COUPONS: [Coupon; 2] = [
    Coupon {
        event: "newbie_coupon",
        item: 7832,
        class_level: 0,
        given_variable: "MissQueen_Trainees",
        already_given_page: "31760-01.htm",
        given_page: "31760-02.htm",
        refused_page: "31760-03.htm",
    },
    Coupon {
        event: "traveller_coupon",
        item: 7833,
        class_level: 1,
        given_variable: "MissQueen_Traveler",
        already_given_page: "31760-04.htm",
        given_page: "31760-05.htm",
        refused_page: "31760-06.htm",
    },
];

pub struct MissQueen;

impl QuestScript for MissQueen {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "MissQueen"
    }

    fn html_dir(&self) -> &'static str {
        "custom/MissQueen"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MISS_QUEEN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MISS_QUEEN]
    }

    fn first_talk_npcs(&self) -> &[i32] {
        &[MISS_QUEEN]
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some("31760.htm".to_string())
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let coupon = COUPONS.iter().find(|coupon| coupon.event == event)?;
        let is_eligible = ctx.player_class_level() == coupon.class_level
            && LEVELS.contains(&ctx.player_level())
            && ctx.pk_kills() == 0;
        let page = if !is_eligible {
            coupon.refused_page
        } else if ctx.player_var_int(coupon.given_variable, 0) != 0 {
            coupon.already_given_page
        } else {
            ctx.set_player_var_int(coupon.given_variable, 1);
            ctx.give_items(coupon.item, 1);
            coupon.given_page
        };
        Some(page.to_string())
    }
}
