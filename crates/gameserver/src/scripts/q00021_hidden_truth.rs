//! Hidden Truth (21) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00021_HiddenTruth/Q00021_HiddenTruth.java`.
//!
//! Java's `private Npc _duke` / `_page` fields (one Duke and one Page for the
//! whole server) are the [`DUKE`] / [`PAGE`] statics: an object id, 0 for
//! `null`. Scripts are `Send + Sync` singletons built as unit structs, so a
//! mutable script field becomes an atomic.

use std::sync::atomic::{AtomicI32, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

const MIN_LEVEL: i32 = 63;

// NPCs
const MYSTERIOUS_WIZARD: i32 = 31522;
const TOMBSTONE: i32 = 31523;
const VON_HELLMAN_DUKE: i32 = 31524;
const VON_HELLMAN_PAGE: i32 = 31525;
const BROKEN_BOOKSHELF: i32 = 31526;
const AGRIPEL: i32 = 31348;
const DOMINIC: i32 = 31350;
const BENEDICT: i32 = 31349;
const INNOCENTIN: i32 = 31328;

// Items
const CROSS_OF_EINHASAD: i32 = 7140;
const CROSS_OF_EINHASAD_NEXT_QUEST: i32 = 7141;

const PAGE_LOCS: [(i32, i32, i32); 7] = [
    (51462, -54539, -3160),
    (51870, -54398, -3152),
    (52164, -53964, -3152),
    (52390, -53282, -3152),
    (52058, -52071, -3080),
    (52237, -51483, -3080),
    (52024, -51262, -3096),
];

/// Java `_duke` (object id, 0 = null).
static DUKE: AtomicI32 = AtomicI32::new(0);
/// Java `_page` (object id, 0 = null).
static PAGE: AtomicI32 = AtomicI32::new(0);

/// The live handle in `slot`. A handle whose NPC is no longer in this world
/// reads as `null` (and is cleared): the statics outlive a world, so a stale
/// id must not block the next spawn.
fn handle(ctx: &QuestCtx, slot: &AtomicI32) -> i32 {
    let oid = slot.load(Ordering::Relaxed);
    if oid != 0 && ctx.object_pos(oid).is_none() {
        slot.store(0, Ordering::Relaxed);
        return 0;
    }
    oid
}

pub struct Q00021HiddenTruth;

impl Q00021HiddenTruth {
    fn spawn_the_duke(ctx: &mut QuestCtx) {
        if handle(ctx, &DUKE) == 0
            && let Some(duke) = ctx.add_spawn(VON_HELLMAN_DUKE, 51432, -54570, -3136, 0, false, 0)
        {
            DUKE.store(duke, Ordering::Relaxed);
            ctx.broadcast_npc_text(duke, "Who awoke me?");
            let player = ctx.player;
            ctx.start_script_timer("dukeDespawn", 300000, duke, player, false);
        }
    }

    fn spawn_the_page(ctx: &mut QuestCtx) {
        if handle(ctx, &PAGE) == 0
            && let Some(page) = ctx.add_spawn(VON_HELLMAN_PAGE, 51608, -54520, -3168, 0, false, 0)
        {
            PAGE.store(page, Ordering::Relaxed);
            let text = format!(
                "My master has instructed me to be your guide, {}.",
                ctx.player_name()
            );
            ctx.broadcast_npc_text(page, &text);
            let player = ctx.player;
            ctx.start_script_timer("1", 4000, page, player, false);
            ctx.start_script_timer("pageDespawn", 120000, page, player, false);
        }
    }
}

impl QuestScript for Q00021HiddenTruth {
    fn id(&self) -> i32 {
        21
    }

    fn name(&self) -> &'static str {
        "Q00021_HiddenTruth"
    }

    fn description(&self) -> &'static str {
        "Hidden Truth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00021_HiddenTruth"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MYSTERIOUS_WIZARD]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            MYSTERIOUS_WIZARD,
            TOMBSTONE,
            VON_HELLMAN_DUKE,
            VON_HELLMAN_PAGE,
            BROKEN_BOOKSHELF,
            AGRIPEL,
            DOMINIC,
            BENEDICT,
            INNOCENTIN,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[CROSS_OF_EINHASAD]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "31522-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "31523-03.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    Self::spawn_the_duke(ctx);
                }
            }
            "31524-06.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                    Self::spawn_the_page(ctx);
                }
            }
            "31526-08.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                }
            }
            "31526-14.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                    ctx.give_items(CROSS_OF_EINHASAD, 1);
                }
            }
            "31328-05.htm" => {
                // Deliberate fix to CT_0: Java checks `isCond(6)` here, but
                // Innocentin only offers this page at cond 7 (set once all
                // three priests are visited), so the quest could never
                // complete and the Q022/Q023 chain stayed blocked.
                if ctx.is_cond(7) && ctx.has_quest_items(&[CROSS_OF_EINHASAD]) {
                    ctx.take_items(CROSS_OF_EINHASAD, -1);
                    ctx.give_items(CROSS_OF_EINHASAD_NEXT_QUEST, 1);
                    ctx.exit_quest(false, true);
                }
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, event: &str) {
        if !ctx.has_qs() {
            return;
        }

        let player = ctx.player;
        let page = handle(ctx, &PAGE);
        // Walk step `n` (timers "1".."7"): move to PAGE_LOCS[n - 1], then arm
        // the next step.
        let walk = |ctx: &mut QuestCtx, step: usize, next: &str, delay: u64| {
            if page == 0 {
                return;
            }
            let (x, y, z) = PAGE_LOCS[step];
            ctx.npc_move_to(page, x, y, z);
            ctx.start_script_timer(next, delay, page, player, false);
        };
        match event {
            "1" => {
                if page != 0 {
                    let (x, y, z) = PAGE_LOCS[0];
                    ctx.npc_move_to(page, x, y, z);
                    ctx.broadcast_npc_text(page, "Follow me...");
                    ctx.start_script_timer("2", 3000, page, player, false);
                }
            }
            "2" => walk(ctx, 1, "3", 6000),
            "3" => walk(ctx, 2, "4", 7000),
            "4" => walk(ctx, 3, "5", 9000),
            "5" => walk(ctx, 4, "6", 16000),
            "6" => walk(ctx, 5, "7", 8000),
            "7" => walk(ctx, 6, "8", 5000),
            "8" => {
                ctx.set_var("end_walk", "1");
                if page != 0 {
                    let text = format!("Please check this bookcase, {}.", ctx.player_name());
                    ctx.broadcast_npc_text(page, &text);
                    ctx.start_script_timer("9", 47000, page, player, false);
                }
            }
            "9" => {
                if page != 0 {
                    ctx.broadcast_npc_text(page, "I'm confused! Maybe it's time to go back.");
                }
            }
            "dukeDespawn" => {
                let duke = handle(ctx, &DUKE);
                if duke != 0 {
                    ctx.delete_npc_oid(duke);
                }
                DUKE.store(0, Ordering::Relaxed);
            }
            "pageDespawn" => {
                if page != 0 {
                    ctx.delete_npc_oid(page);
                }
                PAGE.store(0, Ordering::Relaxed);
            }
            _ => {}
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                if ctx.npc_id == MYSTERIOUS_WIZARD {
                    htmltext = if ctx.player_level() < MIN_LEVEL {
                        "31522-03.htm"
                    } else {
                        "31522-01.htm"
                    }
                    .into();
                }
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    MYSTERIOUS_WIZARD => htmltext = "31522-05.htm".into(),
                    TOMBSTONE => {
                        if cond == 1 {
                            htmltext = "31523-01.htm".into();
                        } else if cond == 2 || cond == 3 {
                            htmltext = "31523-04.htm".into();
                            Self::spawn_the_duke(ctx);
                        } else if cond > 3 {
                            htmltext = "31523-04.htm".into();
                        }
                    }
                    VON_HELLMAN_DUKE => {
                        if cond == 2 {
                            htmltext = "31524-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "31524-07.htm".into();
                            Self::spawn_the_page(ctx);
                        } else if cond > 3 {
                            htmltext = "31524-07a.htm".into();
                        }
                    }
                    VON_HELLMAN_PAGE => {
                        if cond == 3 {
                            if ctx.get_int("end_walk") == 1 {
                                htmltext = "31525-02.htm".into();
                                ctx.set_cond(4, true);
                            } else {
                                htmltext = "31525-01.htm".into();
                            }
                        } else if cond == 4 {
                            htmltext = "31525-02.htm".into();
                        }
                    }
                    BROKEN_BOOKSHELF => {
                        if (cond == 3 && ctx.get_int("end_walk") == 1) || cond == 4 {
                            htmltext = "31526-01.htm".into();
                            ctx.set_cond(5, true);

                            let player = ctx.player;
                            let page = handle(ctx, &PAGE);
                            if page != 0 {
                                ctx.cancel_script_timer("9", page, player);
                                ctx.cancel_script_timer("pageDespawn", page, player);
                                ctx.delete_npc_oid(page);
                                PAGE.store(0, Ordering::Relaxed);
                            }

                            let duke = handle(ctx, &DUKE);
                            if duke != 0 {
                                ctx.cancel_script_timer("dukeDespawn", duke, player);
                                ctx.delete_npc_oid(duke);
                                DUKE.store(0, Ordering::Relaxed);
                            }
                        } else if cond == 5 {
                            htmltext = "31526-10.htm".into();
                        } else if cond > 5 {
                            htmltext = "31526-15.htm".into();
                        }
                    }
                    AGRIPEL | BENEDICT | DOMINIC => {
                        if (cond == 6 || cond == 7) && ctx.has_quest_items(&[CROSS_OF_EINHASAD]) {
                            let npc_id = ctx.npc_id;

                            // For cond 6, make checks until cond 7 is activated.
                            if cond == 6 {
                                let (npc_id1, npc_id2) = match npc_id {
                                    AGRIPEL => (BENEDICT, DOMINIC),
                                    BENEDICT => (AGRIPEL, DOMINIC),
                                    _ => (AGRIPEL, BENEDICT),
                                };

                                if ctx.get_int(&npc_id1.to_string()) == 1
                                    && ctx.get_int(&npc_id2.to_string()) == 1
                                {
                                    ctx.set_cond(7, true);
                                } else {
                                    ctx.set_var(npc_id.to_string().as_str(), "1");
                                }
                            }

                            htmltext = format!("{npc_id}-01.htm");
                        }
                    }
                    INNOCENTIN => {
                        if cond == 7 && ctx.has_quest_items(&[CROSS_OF_EINHASAD]) {
                            htmltext = "31328-01.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => {
                htmltext = if ctx.npc_id == INNOCENTIN {
                    "31328-06.htm".into()
                } else {
                    ctx.already_completed_html()
                };
            }
            _ => {}
        }

        Some(htmltext)
    }
}
