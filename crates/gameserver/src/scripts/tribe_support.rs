//! CT_0 `ai/areas/KetraOrcOutpust/KetraOrcSupport` and
//! `ai/areas/VarkaSilenosBarracks/VarkaSilenosSupport`: the same seven service
//! NPCs in each village, with their own ids, marks and buff currency.

use crate::game_loop::quests::{QuestCtx, QuestScript};

/// `BUFF` — event digit → (skill, cost in horns/seeds). Same for both tribes.
const BUFFS: [(i32, i64); 8] = [
    (4359, 2), // 1: Focus
    (4360, 2), // 2: Death Whisper
    (4345, 3), // 3: Might
    (4355, 3), // 4: Acumen
    (4352, 3), // 5: Berserker
    (4354, 3), // 6: Vampiric Rage
    (4356, 6), // 7: Empower
    (4357, 6), // 8: Haste
];

struct Tribe {
    name: &'static str,
    html_dir: &'static str,
    /// Hierarch, Messenger, Buffer, Grocer, Warehouse, Trader, Teleporter.
    hierarch: i32,
    messenger: i32,
    buffer: i32,
    grocer: i32,
    warehouse: i32,
    trader: i32,
    teleporter: i32,
    /// Buffalo Horn / Nepenthese Seed.
    currency: i32,
    alliance_quest: &'static str,
    /// The five alliance marks, level 1..=5.
    marks: [i32; 5],
}

const KETRA: Tribe = Tribe {
    name: "KetraOrcSupport",
    html_dir: "ai/areas/KetraOrcOutpust/KetraOrcSupport",
    hierarch: 31370,   // Kadun
    messenger: 31371,  // Wahkan
    buffer: 31372,     // Asefa
    grocer: 31373,     // Atan
    warehouse: 31374,  // Jaff
    trader: 31375,     // Jumara
    teleporter: 31376, // Kurfa
    currency: 7186,    // Buffalo Horn
    alliance_quest: "Q00605_AllianceWithKetraOrcs",
    marks: [7211, 7212, 7213, 7214, 7215],
};

const VARKA: Tribe = Tribe {
    name: "VarkaSilenosSupport",
    html_dir: "ai/areas/VarkaSilenosBarracks/VarkaSilenosSupport",
    hierarch: 31377,   // Ashas
    messenger: 31378,  // Naran
    buffer: 31379,     // Udan
    grocer: 31380,     // Diyabu
    warehouse: 31381,  // Hagos
    trader: 31382,     // Shikon
    teleporter: 31383, // Teranu
    currency: 7187,    // Nepenthese Seed
    alliance_quest: "Q00611_AllianceWithVarkaSilenos",
    marks: [7221, 7222, 7223, 7224, 7225],
};

/// The first alliance mark in the bag, level 1 to 5; 0 for who is no ally. (The
/// Varka script counts the same levels as negative numbers.)
fn alliance_level(ctx: &QuestCtx, tribe: &Tribe) -> i32 {
    if !super::varka_ketra::is_ally(ctx, tribe.alliance_quest, &tribe.marks) {
        return 0;
    }
    for (i, mark) in tribe.marks.iter().enumerate() {
        if ctx.item_object_id(*mark).is_some() {
            return (i + 1) as i32;
        }
    }
    0
}

fn first_talk(ctx: &mut QuestCtx, tribe: &Tribe) -> Option<String> {
    let level = alliance_level(ctx, tribe);
    let id = ctx.npc_id;
    let html = if id == tribe.hierarch || id == tribe.messenger || id == tribe.grocer {
        if level > 0 {
            format!("{id}-friend.html")
        } else {
            format!("{id}-no.html")
        }
    } else if id == tribe.buffer {
        match level {
            l if l >= 3 => format!("{id}-04.html"),
            l if l > 0 => format!("{id}-01.html"),
            _ => format!("{id}-03.html"),
        }
    } else if id == tribe.warehouse {
        match level {
            1 => format!("{id}-01.html"),
            l if l > 1 => format!("{id}-02.html"),
            _ => format!("{id}-no.html"),
        }
    } else if id == tribe.trader {
        match level {
            1 | 2 => format!("{id}-01.html"),
            3 | 4 => format!("{id}-02.html"),
            5 => format!("{id}-03.html"),
            _ => format!("{id}-no.html"),
        }
    } else if id == tribe.teleporter {
        match level {
            1..=3 => format!("{id}-01.html"),
            4 => format!("{id}-02.html"),
            5 => format!("{id}-03.html"),
            _ => format!("{id}-no.html"),
        }
    } else {
        return Some(ctx.no_quest_html());
    };
    Some(html)
}

fn on_event(ctx: &mut QuestCtx, tribe: &Tribe, event: &str) -> Option<String> {
    if let Ok(n) = event.parse::<usize>() {
        if (1..=BUFFS.len()).contains(&n) {
            let (skill_id, cost) = BUFFS[n - 1];
            if ctx.take_exactly(tribe.currency, cost) {
                cast_buff(ctx, skill_id);
                return None;
            }
            return Some(format!("{}-02.html", tribe.buffer));
        }
        return None;
    }
    if event == "TELEPORT" {
        show_teleports(ctx, tribe);
    }
    None
}

/// `TeleporterData.getHolder(npc, "list<alliance level>")`. CT_0 only has
/// `list1` and `list2`, while its pages offer the link at levels 4 and 5, so
/// there it opens nothing.
fn show_teleports(ctx: &mut QuestCtx, tribe: &Tribe) {
    let list_name = format!("list{}", alliance_level(ctx, tribe));
    if ctx.world.data.teleporters.holder(ctx.npc_id, &list_name).is_none() {
        return;
    }
    let bypass = format!("npc_{}_teleport", ctx.npc);
    crate::game_loop::npc::teleporter::show_teleport_list(
        ctx.world,
        ctx.client_id,
        ctx.player,
        ctx.npc,
        &list_name,
        &bypass,
    );
}

/// `npc.doCast(buff)` + the HP/MP top-up that keeps the buffer from running
/// dry (Java `setCurrentHpMp(max, max)` after every cast).
fn cast_buff(ctx: &mut QuestCtx, skill_id: i32) {
    let npc = ctx.npc;
    let player = ctx.player;
    ctx.npc_cast(npc, player, skill_id, 1);
    if let Some(v) = ctx
        .world
        .objects
        .get_component_mut::<crate::model::components::stats::Vitals>(&npc)
    {
        v.cur_hp = v.max_hp as f64;
        v.cur_mp = v.max_mp as f64;
    }
}

macro_rules! tribe_script {
    ($struct_name:ident, $tribe:expr) => {
        pub struct $struct_name;

        impl QuestScript for $struct_name {
            fn id(&self) -> i32 {
                -1
            }
            fn name(&self) -> &'static str {
                $tribe.name
            }
            fn html_dir(&self) -> &'static str {
                $tribe.html_dir
            }
            fn start_npcs(&self) -> &[i32] {
                &[$tribe.teleporter, $tribe.warehouse]
            }
            fn talk_npcs(&self) -> &[i32] {
                &[$tribe.buffer, $tribe.teleporter, $tribe.warehouse]
            }
            fn first_talk_npcs(&self) -> &[i32] {
                &[
                    $tribe.hierarch,
                    $tribe.messenger,
                    $tribe.buffer,
                    $tribe.grocer,
                    $tribe.warehouse,
                    $tribe.trader,
                    $tribe.teleporter,
                ]
            }

            fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
                None
            }

            fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
                first_talk(ctx, &$tribe)
            }

            fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
                on_event(ctx, &$tribe, event)
            }
        }
    };
}

tribe_script!(KetraOrcSupport, KETRA);
tribe_script!(VarkaSilenosSupport, VARKA);
