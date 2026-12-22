//! CT_0 `ai/others/ClassMaster`: Mr. Cat, the "Test Server Helper" (31756).
//! He changes a character's class, grants noblesse, teaches every skill and
//! raises clan levels. Everything is switched by `config/ClassMaster.xml`,
//! which CT_0 ships with the class master off.
//!
//! Like CT_0, the script also listens to every bypass the player sends: a
//! `Script ClassMaster <event>` command runs again without an NPC (that is how
//! the tutorial question mark's pages work), so a click on Mr. Cat's own page
//! runs its event twice.

use crate::data::class_master_data::ClassChangeOption;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::player_class;

const CLASS_MASTER: i32 = 31756;
const CLASS_CHANGE_MARK_ID: i32 = 1001;
const BYPASS_PREFIX: &str = "Script ClassMaster ";

const FIRST_CLASS_GROUP: &str = "FIRST_CLASS_GROUP";
const SECOND_CLASS_GROUP: &str = "SECOND_CLASS_GROUP";
const THIRD_CLASS_GROUP: &str = "THIRD_CLASS_GROUP";
const FOURTH_CLASS_GROUP: &str = "FOURTH_CLASS_GROUP";

const MAX_CLAN_LEVEL: i32 = 8;
const NOBLESSE_MIN_LEVEL: i32 = 75;

const CLASS_MASTER_SPAWNS: [(i32, i32, i32, i32); 16] = [
    (110592, 220400, -3667, 0),
    (11132, 17655, -4568, 54788),
    (114880, -178144, -827, 0),
    (117200, 75824, -2725, 25000),
    (-14064, 124640, -3120, 32767),
    (147728, 27408, -2198, 16500),
    (148560, -57952, -2974, 53000),
    (15584, 142784, -2699, 16500),
    (17956, 170536, -3499, 48000),
    (44176, -48732, -800, 33000),
    (-45026, -113560, -192, 31822),
    (47648, 51296, -2989, 38500),
    (81136, 54576, -1517, 32000),
    (-81630, 150177, -3120, 16383),
    (83076, 147912, -3467, 32000),
    (-84460, 243165, -3728, 25154),
];

/// The first-transfer page of each base class.
const FIRST_OCCUPATION_PAGES: [(i32, &str); 9] = [
    (0, "test_server_helper026a.html"),
    (10, "test_server_helper026b.html"),
    (18, "test_server_helper026c.html"),
    (25, "test_server_helper026d.html"),
    (31, "test_server_helper026e.html"),
    (38, "test_server_helper026f.html"),
    (44, "test_server_helper026g.html"),
    (49, "test_server_helper026h.html"),
    (53, "test_server_helper026i.html"),
];

/// The second-transfer page of each base and first-transfer class.
const SECOND_OCCUPATION_PAGES: [(i32, &str); 27] = [
    (0, "test_server_helper012.html"),
    (1, "test_server_helper012a.html"),
    (4, "test_server_helper012b.html"),
    (7, "test_server_helper012c.html"),
    (10, "test_server_helper013.html"),
    (11, "test_server_helper013a.html"),
    (15, "test_server_helper013b.html"),
    (18, "test_server_helper014.html"),
    (19, "test_server_helper014a.html"),
    (22, "test_server_helper014b.html"),
    (25, "test_server_helper015.html"),
    (26, "test_server_helper015a.html"),
    (29, "test_server_helper015b.html"),
    (31, "test_server_helper016.html"),
    (32, "test_server_helper016a.html"),
    (35, "test_server_helper016b.html"),
    (38, "test_server_helper017.html"),
    (39, "test_server_helper017a.html"),
    (42, "test_server_helper017b.html"),
    (44, "test_server_helper018.html"),
    (45, "test_server_helper018a.html"),
    (47, "test_server_helper018b.html"),
    (49, "test_server_helper019.html"),
    (50, "test_server_helper019.html"),
    (53, "test_server_helper020.html"),
    (56, "test_server_helper020b.html"),
    (54, "test_server_helper020a.html"),
];

pub struct ClassMaster;

impl QuestScript for ClassMaster {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "ClassMaster"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/ClassMaster"
    }
    fn start_npcs(&self) -> &[i32] {
        &[CLASS_MASTER]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[CLASS_MASTER]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[CLASS_MASTER]
    }
    fn handles_global_events(&self) -> bool {
        true
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some("test_server_helper001.html".into())
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        let config = &ctx.world.data.class_master;
        if !config.enabled || !config.spawn_class_masters {
            return;
        }
        for (x, y, z, heading) in CLASS_MASTER_SPAWNS {
            ctx.add_spawn(CLASS_MASTER, x, y, z, heading, false, 0);
        }
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.world.data.class_master.enabled {
            return None;
        }
        let mut tokens = event.split_whitespace();
        match tokens.next()? {
            "buyitems" => Some("test_server_helper001a.html".into()),
            "setnoble" => Some(set_noble(ctx).into()),
            "firstclass" => first_occupation_change_page(ctx).map(String::from),
            "secondclass" => second_occupation_change_page(ctx).map(String::from),
            "thirdclass" => third_class(ctx).map(String::from),
            "setclass" => set_class(ctx, tokens),
            "clanlevel" => Some(
                if ctx.is_clan_leader() {
                    "test_server_helper022.html"
                } else {
                    "pl014.html"
                }
                .into(),
            ),
            "learnskills" => {
                ctx.give_all_available_skills();
                None
            }
            "clanlevelup" => Some(clan_level_up(ctx).into()),
            "test_server_helper001.html" if ctx.npc_id == CLASS_MASTER => {
                Some("test_server_helper001.html".into())
            }
            _ => None,
        }
    }

    fn on_login(&self, ctx: &mut QuestCtx) {
        show_popup_window(ctx);
    }

    fn on_level_changed(&self, ctx: &mut QuestCtx) {
        show_popup_window(ctx);
    }

    fn on_profession_change(&self, ctx: &mut QuestCtx) {
        show_popup_window(ctx);
    }

    fn on_tutorial_mark(&self, ctx: &mut QuestCtx, mark_id: i32) {
        if !ctx.world.data.class_master.show_popup_window || mark_id != CLASS_CHANGE_MARK_ID {
            return;
        }
        if !has_option_for(ctx) {
            return;
        }
        let level = ctx.player_level();
        let page = if ctx.is_in_category(FIRST_CLASS_GROUP) && level >= 20 {
            first_occupation_change_page(ctx)
        } else if ctx.is_in_category(SECOND_CLASS_GROUP) && level >= 40 {
            second_occupation_change_page(ctx)
        } else if ctx.is_in_category(THIRD_CLASS_GROUP) && level >= 76 {
            Some("qm_thirdclass.html")
        } else {
            None
        };
        if let Some(page) = page {
            let html = ctx.get_htm(page);
            ctx.show_result(&html);
        }
    }

    fn on_player_bypass(&self, ctx: &mut QuestCtx, command: &str) {
        let Some(event) = command.strip_prefix(BYPASS_PREFIX) else {
            return;
        };
        // Without an NPC this event throws in CT_0 (`npc.getId()` on null),
        // before the tutorial window is closed.
        if ctx.world.data.class_master.enabled
            && event.split_whitespace().next() == Some("test_server_helper001.html")
        {
            return;
        }
        let html = self.on_event(ctx, event);
        ctx.tutorial_close_html();
        if let Some(html) = html {
            ctx.show_result(&html);
        }
    }
}

fn set_noble(ctx: &mut QuestCtx) -> &'static str {
    if is_noble(ctx) {
        "test_server_helper025b.html"
    } else if ctx.player_level() < NOBLESSE_MIN_LEVEL {
        "test_server_helper025a.html"
    } else {
        ctx.set_noble(true);
        "test_server_helper025.html"
    }
}

fn third_class(ctx: &mut QuestCtx) -> Option<&'static str> {
    if ctx.is_in_category(THIRD_CLASS_GROUP) && ctx.player_level() > 75 {
        if change_to_next_class(ctx) {
            ctx.play_sound("ItemSound.quest_fanfare_2");
            return Some("test_server_helper021.html");
        }
        None
    } else if ctx.is_in_category(FOURTH_CLASS_GROUP) {
        Some("test_server_helper011.html")
    } else {
        Some("test_server_helper024.html")
    }
}

fn set_class<'a>(ctx: &mut QuestCtx, mut tokens: impl Iterator<Item = &'a str>) -> Option<String> {
    let class_id_token = tokens.next()?;
    if !has_option_for(ctx) {
        return None;
    }
    let class_id: i32 = class_id_token.parse().ok()?;
    let level = ctx.player_level();
    let categories = &ctx.world.data.categories;
    let target_in = |category: &str| categories.contains(category, class_id);
    let in_first = ctx.is_in_category(FIRST_CLASS_GROUP);
    // In retail you can skip the first transfer.
    let can_change = if (ctx.is_in_category(SECOND_CLASS_GROUP) || in_first) && level >= 40 {
        target_in(THIRD_CLASS_GROUP) || (in_first && target_in(SECOND_CLASS_GROUP))
    } else if in_first && level >= 20 {
        target_in(SECOND_CLASS_GROUP)
    } else if ctx.is_in_category(THIRD_CLASS_GROUP) && level >= 76 {
        target_in(FOURTH_CLASS_GROUP)
    } else {
        false
    };
    let own_tree = player_class::exists(class_id)
        && player_class::equals_or_child_of(class_id, ctx.player_class_id());
    if !can_change || !own_tree {
        return None;
    }
    let option_index: i32 = match tokens.next() {
        Some(token) => token.parse().ok()?,
        None => -1,
    };
    if option_index == -1 && class_change_has_options(ctx) {
        return Some(options_page(ctx, class_id));
    }
    // As in CT_0, the chosen option is not checked against the player's
    // categories.
    let option = usize::try_from(option_index)
        .ok()
        .and_then(|i| ctx.world.data.class_master.options.get(i))
        .cloned();
    if let Some(option) = option
        && !pay_and_reward(ctx, &option)
    {
        return None;
    }
    ctx.set_class_id(class_id);
    ctx.play_sound("ItemSound.quest_fanfare_2");
    Some("test_server_helper021.html".into())
}

/// CT_0 `changeToNextClass`: the third transfer, to the first class whose
/// parent is the player's.
fn change_to_next_class(ctx: &mut QuestCtx) -> bool {
    let current = ctx.player_class_id();
    let Some(next_class) = player_class::all().find(|&c| player_class::parent(c) == Some(current))
    else {
        tracing::warn!(
            "ClassMaster: No new classId found for player {}.",
            ctx.player
        );
        return false;
    };
    if class_change_has_options(ctx) {
        let html = options_page(ctx, next_class);
        show_without_npc(ctx, &html);
        return false;
    }
    let option = options_for(ctx).into_iter().next();
    if let Some(option) = option
        && !pay_and_reward(ctx, &option)
    {
        return false;
    }
    ctx.set_class_id(next_class);
    true
}

fn pay_and_reward(ctx: &mut QuestCtx, option: &ClassChangeOption) -> bool {
    if option
        .required_items
        .iter()
        .any(|&(item_id, count)| ctx.quest_items_count(item_id) < count)
    {
        ctx.send_message("You do not have enough items.");
        return false;
    }
    for &(item_id, count) in &option.required_items {
        ctx.take_items(item_id, count);
    }
    for &(item_id, count) in &option.rewarded_items {
        ctx.give_items(item_id, count);
    }
    if option.reward_noblesse {
        ctx.set_noble(true);
    }
    if option.reward_hero {
        crate::game_loop::admin::hero::set_hero(ctx.world, ctx.player, true);
    }
    true
}

fn clan_level_up(ctx: &mut QuestCtx) -> &'static str {
    let Some(clan_id) = ctx.player_clan_id().filter(|_| ctx.is_clan_leader()) else {
        return "pl014.html";
    };
    let clan_level = ctx.clan_level();
    if clan_level >= MAX_CLAN_LEVEL {
        return "test_server_helper022a.html";
    }
    crate::game_loop::clans::set_clan_level(ctx.world, clan_id, clan_level + 1);
    crate::game_loop::clans::broadcast_clan_status(ctx.world, clan_id);
    "test_server_helper022c.html"
}

fn show_popup_window(ctx: &mut QuestCtx) {
    if !ctx.world.data.class_master.show_popup_window || !has_option_for(ctx) {
        return;
    }
    let level = ctx.player_level();
    let in_first = ctx.is_in_category(FIRST_CLASS_GROUP);
    if (in_first && level >= 20)
        || ((ctx.is_in_category(SECOND_CLASS_GROUP) || in_first) && level >= 40)
        || (ctx.is_in_category(THIRD_CLASS_GROUP) && level >= 76)
    {
        ctx.tutorial_show_question_mark(CLASS_CHANGE_MARK_ID);
    }
}

fn first_occupation_change_page(ctx: &QuestCtx) -> Option<&'static str> {
    if ctx.is_in_category(FIRST_CLASS_GROUP) {
        if ctx.player_level() < 20 {
            return Some("test_server_helper027.html");
        }
        let class_id = ctx.player_class_id();
        FIRST_OCCUPATION_PAGES
            .iter()
            .find(|&&(id, _)| id == class_id)
            .map(|&(_, page)| page)
    } else if ctx.is_in_category(SECOND_CLASS_GROUP) {
        Some("test_server_helper028.html")
    } else if ctx.is_in_category(THIRD_CLASS_GROUP) {
        Some("test_server_helper010.html")
    } else if ctx.is_in_category(FOURTH_CLASS_GROUP) {
        Some("test_server_helper011.html")
    } else {
        None
    }
}

fn second_occupation_change_page(ctx: &QuestCtx) -> Option<&'static str> {
    if ctx.is_in_category(SECOND_CLASS_GROUP) || ctx.is_in_category(FIRST_CLASS_GROUP) {
        if ctx.player_level() < 40 {
            return Some("test_server_helper023.html");
        }
        let class_id = ctx.player_class_id();
        SECOND_OCCUPATION_PAGES
            .iter()
            .find(|&&(id, _)| id == class_id)
            .map(|&(_, page)| page)
    } else if ctx.is_in_category(THIRD_CLASS_GROUP) {
        Some("test_server_helper010.html")
    } else if ctx.is_in_category(FOURTH_CLASS_GROUP) {
        Some("test_server_helper011.html")
    } else {
        Some("test_server_helper029.html")
    }
}

fn is_noble(ctx: &QuestCtx) -> bool {
    ctx.world
        .objects
        .get_component::<crate::model::Player>(&ctx.player)
        .is_some_and(|p| p.is_noble)
}

fn option_applies(ctx: &QuestCtx, option: &ClassChangeOption) -> bool {
    option
        .categories
        .iter()
        .any(|category| ctx.is_in_category(category))
}

fn options_for(ctx: &QuestCtx) -> Vec<ClassChangeOption> {
    ctx.world
        .data
        .class_master
        .options
        .iter()
        .filter(|option| option_applies(ctx, option))
        .cloned()
        .collect()
}

fn has_option_for(ctx: &QuestCtx) -> bool {
    ctx.world
        .data
        .class_master
        .options
        .iter()
        .any(|option| option_applies(ctx, option))
}

/// CT_0 `checkIfClassChangeHasOptions`: a payment to make, or more than one
/// reward to choose from.
fn class_change_has_options(ctx: &QuestCtx) -> bool {
    let options = options_for(ctx);
    options
        .iter()
        .any(|option| !option.required_items.is_empty())
        || options
            .iter()
            .filter(|option| !option.rewarded_items.is_empty())
            .count()
            > 1
}

fn options_page(ctx: &QuestCtx, class_id: i32) -> String {
    let class_name = ctx.world.data.class_list.class_name(class_id);
    ctx.get_htm("cc_options.html")
        .replace("%name%", &class_name)
        .replace("%options%", &options_table(ctx, class_id))
}

/// CT_0 `getClassChangeOptions`: one table per option that applies to the
/// player, its link carrying the option's index in the whole list.
fn options_table(ctx: &QuestCtx, class_id: i32) -> String {
    let item_row = |&(item_id, count): &(i32, i64)| {
        format!(
            "<tr><td><font color=\"LEVEL\">{count}</font> {}</td><td width=30></td></tr>",
            ctx.item_name(item_id)
        )
    };
    let mut html = String::new();
    for (index, option) in ctx.world.data.class_master.options.iter().enumerate() {
        if !option_applies(ctx, option) {
            continue;
        }
        html.push_str("<tr><td><img src=L2UI.SquareGray width=300 height=1></td></tr>");
        html.push_str("<tr><td><table bgcolor=000000 width=100%>");
        html.push_str(&format!(
            "<tr><td align=center><a action=\"bypass -h Script ClassMaster setclass {class_id} {index}\">{}:</a></td></tr>",
            option.name
        ));
        html.push_str("<tr><td><table width=310>");
        html.push_str("<tr><td>Requirements:<br1></td></tr>");
        if option.required_items.is_empty() {
            html.push_str("<tr><td><font color=\"LEVEL\">Free</font></td></tr>");
        } else {
            option
                .required_items
                .iter()
                .for_each(|item| html.push_str(&item_row(item)));
        }
        html.push_str("<tr><td><img src=L2UI.SquareGray width=300 height=1></td></tr>");
        html.push_str("<tr><td>Rewards:<br1></td></tr>");
        if option.rewarded_items.is_empty() && !option.reward_noblesse && !option.reward_hero {
            html.push_str("<tr><td><font color=\"LEVEL\">none</font></td></tr>");
        } else {
            option
                .rewarded_items
                .iter()
                .for_each(|item| html.push_str(&item_row(item)));
            if option.reward_noblesse {
                html.push_str("<tr><td><font color=\"LEVEL\">Noblesse status.</font></td></tr>");
            }
            if option.reward_hero {
                html.push_str("<tr><td><font color=\"LEVEL\">Hero status.</font></td></tr>");
            }
        }
        html.push_str("</table></td></tr>");
        html.push_str("</table></td></tr>");
        html.push_str("<tr><td><img src=L2UI.SquareBlank width=300 height=5></td></tr>");
        html.push_str("<tr><td><img src=L2UI.SquareGray width=300 height=1></td></tr>");
    }
    html
}

/// `showResult(player, html)` with no NPC, as CT_0's `changeToNextClass` does.
fn show_without_npc(ctx: &mut QuestCtx, html: &str) {
    let npc = std::mem::replace(&mut ctx.npc, 0);
    ctx.show_result(html);
    ctx.npc = npc;
}
