//! The class changes at the village masters.
//!
//! Most masters work the same way (`ChangeScript`). A link names the new class. The player
//! must have the class before it, the right level (20 for the first change, 40 for the
//! second) and every proof item. The player then gets the class and 15 coupons for shadow
//! weapons. Each refusal has its own page.
//!
//! Only the first page differs between these scripts. The two Dark Elf scripts use a table
//! instead, and `FirstClassTransferTalk` only talks.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::player_class;

const RACE_HUMAN: i32 = 0;
const RACE_ELF: i32 = 1;
const RACE_DARK_ELF: i32 = 2;
const RACE_ORC: i32 = 3;
const RACE_DWARF: i32 = 4;
const COUPON_COUNT: i64 = 15;

/// A page of the script. `Own(n)` belongs to the master spoken to, `Of(npc, n)` to a fixed
/// one.
#[derive(Clone, Copy)]
enum Page {
    Own(u32),
    Of(i32, u32),
}

/// One branch of `ClassChangeRequested`, with its four answers.
struct Transfer {
    to: i32,
    from: i32,
    proofs: &'static [i32],
    /// Too low, proofs held.
    low: u32,
    low_no_proof: u32,
    done: u32,
    no_proof: u32,
}

struct ChangeScript {
    name: &'static str,
    npcs: &'static [i32],
    /// The pages a link may open.
    pages: &'static [&'static str],
    min_level: i32,
    coupon: i32,
    /// The master whose pages the transfer answers use; `None` for the
    /// master spoken to.
    page_owner: Option<i32>,
    /// The category checks ahead of the transfer: in that category, that page.
    gates: &'static [(&'static str, Page)],
    transfers: &'static [Transfer],
}

fn page_name(owner: i32, n: u32) -> String {
    format!("{owner}-{n:02}.htm")
}

impl ChangeScript {
    fn page(&self, ctx: &QuestCtx, page: Page) -> String {
        match page {
            Page::Own(n) => page_name(ctx.npc_id, n),
            Page::Of(owner, n) => page_name(owner, n),
        }
    }

    fn transfer_page(&self, ctx: &QuestCtx, n: u32) -> String {
        page_name(self.page_owner.unwrap_or(ctx.npc_id), n)
    }

    /// Changes the player's class, or returns the page that says why not.
    fn class_change_requested(&self, ctx: &mut QuestCtx, class_id: i32) -> Option<String> {
        if let Some(&(_, page)) = self
            .gates
            .iter()
            .find(|(category, _)| ctx.is_in_category(category))
        {
            return Some(self.page(ctx, page));
        }
        let current = ctx.player_class_id();
        let transfer = self
            .transfers
            .iter()
            .find(|t| t.to == class_id && t.from == current)?;
        let has_proofs = transfer
            .proofs
            .iter()
            .all(|&id| ctx.quest_items_count(id) > 0);
        let n = if ctx.player_level() < self.min_level {
            if has_proofs {
                transfer.low
            } else {
                transfer.low_no_proof
            }
        } else if has_proofs {
            for &id in transfer.proofs {
                ctx.take_items(id, -1);
            }
            ctx.set_class_id(transfer.to);
            ctx.give_items(self.coupon, COUPON_COUNT);
            transfer.done
        } else {
            transfer.no_proof
        };
        Some(self.transfer_page(ctx, n))
    }
}

/// A `ChangeScript` with its opening page.
pub struct VillageMaster {
    script: &'static ChangeScript,
    talk: fn(&QuestCtx) -> Option<String>,
}

impl QuestScript for VillageMaster {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        self.script.name
    }
    fn html_dir(&self) -> &'static str {
        match self.script.name {
            "DwarfBlacksmithChange1" => "ai/others/VillageMaster/DwarfBlacksmithChange1",
            "DwarfWarehouseChange1" => "ai/others/VillageMaster/DwarfWarehouseChange1",
            "OrcChange1" => "ai/others/VillageMaster/OrcChange1",
            "ElfHumanFighterChange1" => "ai/others/VillageMaster/ElfHumanFighterChange1",
            "ElfHumanWizardChange1" => "ai/others/VillageMaster/ElfHumanWizardChange1",
            "DwarfBlacksmithChange2" => "ai/others/VillageMaster/DwarfBlacksmithChange2",
            "DwarfWarehouseChange2" => "ai/others/VillageMaster/DwarfWarehouseChange2",
            "ElfHumanClericChange2" => "ai/others/VillageMaster/ElfHumanClericChange2",
            "ElfHumanFighterChange2" => "ai/others/VillageMaster/ElfHumanFighterChange2",
            "ElfHumanWizardChange2" => "ai/others/VillageMaster/ElfHumanWizardChange2",
            _ => "ai/others/VillageMaster/OrcChange2",
        }
    }
    fn start_npcs(&self) -> &[i32] {
        self.script.npcs
    }
    fn talk_npcs(&self) -> &[i32] {
        self.script.npcs
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        (self.talk)(ctx)
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if self.script.pages.contains(&event) {
            return Some(event.to_string());
        }
        let class_id = event.parse::<i32>().ok()?;
        if !self.script.transfers.iter().any(|t| t.to == class_id) {
            return None;
        }
        self.script.class_change_requested(ctx, class_id)
    }
}

fn own(ctx: &QuestCtx, n: u32) -> Option<String> {
    Some(page_name(ctx.npc_id, n))
}

fn of(owner: i32, n: u32) -> Option<String> {
    Some(page_name(owner, n))
}

fn any_category(ctx: &QuestCtx, categories: &[&str]) -> bool {
    categories.iter().any(|c| ctx.is_in_category(c))
}

const DWARF_BLACKSMITH_CHANGE1: ChangeScript = ChangeScript {
    name: "DwarfBlacksmithChange1",
    npcs: &[30499, 30504, 30595, 32093],
    pages: &[
        "30499-01.htm",
        "30499-02.htm",
        "30499-03.htm",
        "30499-04.htm",
        "30504-01.htm",
        "30504-02.htm",
        "30504-03.htm",
        "30504-04.htm",
        "30595-01.htm",
        "30595-02.htm",
        "30595-03.htm",
        "30595-04.htm",
        "32093-01.htm",
        "32093-02.htm",
        "32093-03.htm",
        "32093-04.htm",
    ],
    min_level: 20,
    coupon: 8869,
    page_owner: None,
    gates: &[
        ("SECOND_CLASS_GROUP", Page::Own(6)),
        ("THIRD_CLASS_GROUP", Page::Own(7)),
        ("FOURTH_CLASS_GROUP", Page::Of(30499, 12)),
    ],
    transfers: &[Transfer {
        to: 56,
        from: 53,
        proofs: &[1635],
        low: 8,
        low_no_proof: 9,
        done: 10,
        no_proof: 11,
    }],
};

const DWARF_WAREHOUSE_CHANGE1: ChangeScript = ChangeScript {
    name: "DwarfWarehouseChange1",
    npcs: &[30498, 30503, 30594, 32092],
    pages: &[
        "30498-01.htm",
        "30498-02.htm",
        "30498-03.htm",
        "30498-04.htm",
        "30503-01.htm",
        "30503-02.htm",
        "30503-03.htm",
        "30503-04.htm",
        "30594-01.htm",
        "30594-02.htm",
        "30594-03.htm",
        "30594-04.htm",
        "32092-01.htm",
        "32092-02.htm",
        "32092-03.htm",
        "32092-04.htm",
    ],
    min_level: 20,
    coupon: 8869,
    page_owner: None,
    gates: &[
        ("SECOND_CLASS_GROUP", Page::Own(6)),
        ("THIRD_CLASS_GROUP", Page::Own(7)),
        ("FOURTH_CLASS_GROUP", Page::Of(30498, 12)),
    ],
    transfers: &[Transfer {
        to: 54,
        from: 53,
        proofs: &[1642],
        low: 8,
        low_no_proof: 9,
        done: 10,
        no_proof: 11,
    }],
};

const ORC_CHANGE1: ChangeScript = ChangeScript {
    name: "OrcChange1",
    npcs: &[30500, 30505, 30508, 32097],
    pages: &[
        "30500-01.htm",
        "30500-02.htm",
        "30500-03.htm",
        "30500-04.htm",
        "30500-05.htm",
        "30500-06.htm",
        "30500-07.htm",
        "30500-08.htm",
        "30505-01.htm",
        "30505-02.htm",
        "30505-03.htm",
        "30505-04.htm",
        "30505-05.htm",
        "30505-06.htm",
        "30505-07.htm",
        "30505-08.htm",
        "30508-01.htm",
        "30508-02.htm",
        "30508-03.htm",
        "30508-04.htm",
        "30508-05.htm",
        "30508-06.htm",
        "30508-07.htm",
        "30508-08.htm",
        "32097-01.htm",
        "32097-02.htm",
        "32097-03.htm",
        "32097-04.htm",
        "32097-05.htm",
        "32097-06.htm",
        "32097-07.htm",
        "32097-08.htm",
    ],
    min_level: 20,
    coupon: 8869,
    page_owner: None,
    gates: &[
        ("SECOND_CLASS_GROUP", Page::Own(9)),
        ("THIRD_CLASS_GROUP", Page::Own(10)),
        ("FOURTH_CLASS_GROUP", Page::Of(30500, 24)),
    ],
    transfers: &[
        Transfer {
            to: 45,
            from: 44,
            proofs: &[1592],
            low: 11,
            low_no_proof: 12,
            done: 14,
            no_proof: 13,
        },
        Transfer {
            to: 47,
            from: 44,
            proofs: &[1615],
            low: 15,
            low_no_proof: 16,
            done: 18,
            no_proof: 17,
        },
        Transfer {
            to: 50,
            from: 49,
            proofs: &[1631],
            low: 19,
            low_no_proof: 20,
            done: 22,
            no_proof: 21,
        },
    ],
};

const ELF_HUMAN_FIGHTER_CHANGE1: ChangeScript = ChangeScript {
    name: "ElfHumanFighterChange1",
    npcs: &[30066, 30288, 30373],
    pages: &[
        "30066-01.htm",
        "30066-02.htm",
        "30066-03.htm",
        "30066-04.htm",
        "30066-05.htm",
        "30066-06.htm",
        "30066-07.htm",
        "30066-08.htm",
        "30066-09.htm",
        "30066-10.htm",
        "30066-11.htm",
        "30066-12.htm",
        "30066-13.htm",
        "30066-14.htm",
        "30066-15.htm",
        "30066-16.htm",
        "30066-17.htm",
        "30288-01.htm",
        "30288-02.htm",
        "30288-03.htm",
        "30288-04.htm",
        "30288-05.htm",
        "30288-06.htm",
        "30288-07.htm",
        "30288-08.htm",
        "30288-09.htm",
        "30288-10.htm",
        "30288-11.htm",
        "30288-12.htm",
        "30288-13.htm",
        "30288-14.htm",
        "30288-15.htm",
        "30288-16.htm",
        "30288-17.htm",
        "30373-01.htm",
        "30373-02.htm",
        "30373-03.htm",
        "30373-04.htm",
        "30373-05.htm",
        "30373-06.htm",
        "30373-07.htm",
        "30373-08.htm",
        "30373-09.htm",
        "30373-10.htm",
        "30373-11.htm",
        "30373-12.htm",
        "30373-13.htm",
        "30373-14.htm",
        "30373-15.htm",
        "30373-16.htm",
        "30373-17.htm",
    ],
    min_level: 20,
    coupon: 8869,
    page_owner: None,
    gates: &[
        ("SECOND_CLASS_GROUP", Page::Own(19)),
        ("THIRD_CLASS_GROUP", Page::Own(20)),
        ("FOURTH_CLASS_GROUP", Page::Of(30066, 41)),
    ],
    transfers: &[
        Transfer {
            to: 1,
            from: 0,
            proofs: &[1145],
            low: 21,
            low_no_proof: 22,
            done: 23,
            no_proof: 24,
        },
        Transfer {
            to: 4,
            from: 0,
            proofs: &[1161],
            low: 25,
            low_no_proof: 26,
            done: 27,
            no_proof: 28,
        },
        Transfer {
            to: 7,
            from: 0,
            proofs: &[1190],
            low: 29,
            low_no_proof: 30,
            done: 31,
            no_proof: 32,
        },
        Transfer {
            to: 19,
            from: 18,
            proofs: &[1204],
            low: 33,
            low_no_proof: 34,
            done: 35,
            no_proof: 36,
        },
        Transfer {
            to: 22,
            from: 18,
            proofs: &[1217],
            low: 37,
            low_no_proof: 38,
            done: 39,
            no_proof: 40,
        },
    ],
};

const ELF_HUMAN_WIZARD_CHANGE1: ChangeScript = ChangeScript {
    name: "ElfHumanWizardChange1",
    npcs: &[30037, 30070, 30289, 32098],
    pages: &[
        "30037-01.htm",
        "30037-02.htm",
        "30037-03.htm",
        "30037-04.htm",
        "30037-05.htm",
        "30037-06.htm",
        "30037-07.htm",
        "30037-08.htm",
        "30037-09.htm",
        "30037-10.htm",
        "30037-11.htm",
        "30037-12.htm",
        "30037-13.htm",
        "30037-14.htm",
        "30070-01.htm",
        "30070-02.htm",
        "30070-03.htm",
        "30070-04.htm",
        "30070-05.htm",
        "30070-06.htm",
        "30070-07.htm",
        "30070-08.htm",
        "30070-09.htm",
        "30070-10.htm",
        "30070-11.htm",
        "30070-12.htm",
        "30070-13.htm",
        "30070-14.htm",
        "30289-01.htm",
        "30289-02.htm",
        "30289-03.htm",
        "30289-04.htm",
        "30289-05.htm",
        "30289-06.htm",
        "30289-07.htm",
        "30289-08.htm",
        "30289-09.htm",
        "30289-10.htm",
        "30289-11.htm",
        "30289-12.htm",
        "30289-13.htm",
        "30289-14.htm",
        "32098-01.htm",
        "32098-02.htm",
        "32098-03.htm",
        "32098-04.htm",
        "32098-05.htm",
        "32098-06.htm",
        "32098-07.htm",
        "32098-08.htm",
        "32098-09.htm",
        "32098-10.htm",
        "32098-11.htm",
        "32098-12.htm",
        "32098-13.htm",
        "32098-14.htm",
    ],
    min_level: 20,
    coupon: 8869,
    page_owner: None,
    gates: &[
        ("SECOND_CLASS_GROUP", Page::Own(16)),
        ("THIRD_CLASS_GROUP", Page::Own(17)),
        ("FOURTH_CLASS_GROUP", Page::Of(30037, 34)),
    ],
    transfers: &[
        Transfer {
            to: 11,
            from: 10,
            proofs: &[1292],
            low: 18,
            low_no_proof: 19,
            done: 20,
            no_proof: 21,
        },
        Transfer {
            to: 15,
            from: 10,
            proofs: &[1201],
            low: 22,
            low_no_proof: 23,
            done: 24,
            no_proof: 25,
        },
        Transfer {
            to: 26,
            from: 25,
            proofs: &[1230],
            low: 26,
            low_no_proof: 27,
            done: 28,
            no_proof: 29,
        },
        Transfer {
            to: 29,
            from: 25,
            proofs: &[1235],
            low: 30,
            low_no_proof: 31,
            done: 32,
            no_proof: 33,
        },
    ],
};

const DWARF_BLACKSMITH_CHANGE2: ChangeScript = ChangeScript {
    name: "DwarfBlacksmithChange2",
    npcs: &[30512, 30677, 30687, 30847, 30897, 31272, 31317, 31961],
    pages: &["30512-03.htm", "30512-04.htm", "30512-05.htm"],
    min_level: 40,
    coupon: 8870,
    page_owner: Some(30512),
    gates: &[("THIRD_CLASS_GROUP", Page::Of(30512, 8))],
    transfers: &[Transfer {
        to: 57,
        from: 56,
        proofs: &[3119, 3238, 2867],
        low: 9,
        low_no_proof: 10,
        done: 11,
        no_proof: 12,
    }],
};

const DWARF_WAREHOUSE_CHANGE2: ChangeScript = ChangeScript {
    name: "DwarfWarehouseChange2",
    npcs: &[30511, 30676, 30685, 30845, 30894, 31269, 31314, 31958],
    pages: &["30511-03.htm", "30511-04.htm", "30511-05.htm"],
    min_level: 40,
    coupon: 8870,
    page_owner: Some(30511),
    gates: &[("THIRD_CLASS_GROUP", Page::Of(30511, 8))],
    transfers: &[Transfer {
        to: 55,
        from: 54,
        proofs: &[3119, 3238, 2809],
        low: 9,
        low_no_proof: 10,
        done: 11,
        no_proof: 12,
    }],
};

const ELF_HUMAN_CLERIC_CHANGE2: ChangeScript = ChangeScript {
    name: "ElfHumanClericChange2",
    npcs: &[30120, 30191, 30857, 30905, 31279, 31328, 31968, 32095],
    pages: &[
        "30120-02.htm",
        "30120-03.htm",
        "30120-04.htm",
        "30120-05.htm",
        "30120-06.htm",
        "30120-07.htm",
        "30120-08.htm",
        "30120-10.htm",
        "30120-11.htm",
        "30120-12.htm",
    ],
    min_level: 40,
    coupon: 8870,
    page_owner: Some(30120),
    gates: &[("THIRD_CLASS_GROUP", Page::Of(30120, 15))],
    transfers: &[
        Transfer {
            to: 16,
            from: 15,
            proofs: &[2721, 2734, 2820],
            low: 16,
            low_no_proof: 17,
            done: 18,
            no_proof: 19,
        },
        Transfer {
            to: 17,
            from: 15,
            proofs: &[2721, 2734, 2821],
            low: 20,
            low_no_proof: 21,
            done: 22,
            no_proof: 23,
        },
        Transfer {
            to: 30,
            from: 29,
            proofs: &[2721, 3140, 2820],
            low: 24,
            low_no_proof: 25,
            done: 26,
            no_proof: 27,
        },
    ],
};

const ELF_HUMAN_FIGHTER_CHANGE2: ChangeScript = ChangeScript {
    name: "ElfHumanFighterChange2",
    npcs: &[
        30109, 30187, 30689, 30849, 30900, 31276, 31321, 31965, 32094,
    ],
    pages: &[
        "30109-02.htm",
        "30109-03.htm",
        "30109-04.htm",
        "30109-05.htm",
        "30109-06.htm",
        "30109-07.htm",
        "30109-08.htm",
        "30109-09.htm",
        "30109-10.htm",
        "30109-11.htm",
        "30109-12.htm",
        "30109-13.htm",
        "30109-14.htm",
        "30109-15.htm",
        "30109-16.htm",
        "30109-17.htm",
        "30109-18.htm",
        "30109-19.htm",
        "30109-20.htm",
        "30109-21.htm",
        "30109-22.htm",
        "30109-23.htm",
        "30109-24.htm",
        "30109-25.htm",
        "30109-26.htm",
        "30109-27.htm",
        "30109-28.htm",
        "30109-29.htm",
        "30109-30.htm",
        "30109-31.htm",
        "30109-32.htm",
        "30109-33.htm",
        "30109-34.htm",
        "30109-35.htm",
        "30109-36.htm",
    ],
    min_level: 40,
    coupon: 8870,
    page_owner: Some(30109),
    gates: &[("THIRD_CLASS_GROUP", Page::Of(30109, 39))],
    transfers: &[
        Transfer {
            to: 2,
            from: 1,
            proofs: &[2627, 2734, 2762],
            low: 40,
            low_no_proof: 41,
            done: 42,
            no_proof: 43,
        },
        Transfer {
            to: 3,
            from: 1,
            proofs: &[2627, 2734, 3276],
            low: 44,
            low_no_proof: 45,
            done: 46,
            no_proof: 47,
        },
        Transfer {
            to: 5,
            from: 4,
            proofs: &[2633, 2734, 2820],
            low: 48,
            low_no_proof: 49,
            done: 50,
            no_proof: 51,
        },
        Transfer {
            to: 6,
            from: 4,
            proofs: &[2633, 2734, 3307],
            low: 52,
            low_no_proof: 53,
            done: 54,
            no_proof: 55,
        },
        Transfer {
            to: 8,
            from: 7,
            proofs: &[2673, 2734, 2809],
            low: 56,
            low_no_proof: 57,
            done: 58,
            no_proof: 59,
        },
        Transfer {
            to: 9,
            from: 7,
            proofs: &[2673, 2734, 3293],
            low: 60,
            low_no_proof: 61,
            done: 62,
            no_proof: 63,
        },
        Transfer {
            to: 20,
            from: 19,
            proofs: &[2633, 3140, 2820],
            low: 64,
            low_no_proof: 65,
            done: 66,
            no_proof: 67,
        },
        Transfer {
            to: 21,
            from: 19,
            proofs: &[2627, 3140, 2762],
            low: 68,
            low_no_proof: 69,
            done: 70,
            no_proof: 71,
        },
        Transfer {
            to: 23,
            from: 22,
            proofs: &[2673, 3140, 2809],
            low: 72,
            low_no_proof: 73,
            done: 74,
            no_proof: 75,
        },
        Transfer {
            to: 24,
            from: 22,
            proofs: &[2673, 3140, 3293],
            low: 76,
            low_no_proof: 77,
            done: 78,
            no_proof: 79,
        },
    ],
};

const ELF_HUMAN_WIZARD_CHANGE2: ChangeScript = ChangeScript {
    name: "ElfHumanWizardChange2",
    npcs: &[30115, 30174, 30176, 30694, 30854, 31331, 31755, 31996],
    pages: &[
        "30115-02.htm",
        "30115-03.htm",
        "30115-04.htm",
        "30115-05.htm",
        "30115-06.htm",
        "30115-07.htm",
        "30115-08.htm",
        "30115-09.htm",
        "30115-10.htm",
        "30115-11.htm",
        "30115-12.htm",
        "30115-13.htm",
        "30115-14.htm",
        "30115-15.htm",
        "30115-16.htm",
        "30115-17.htm",
        "30115-18.htm",
    ],
    min_level: 40,
    coupon: 8870,
    page_owner: Some(30115),
    gates: &[("THIRD_CLASS_GROUP", Page::Of(30115, 21))],
    transfers: &[
        Transfer {
            to: 12,
            from: 11,
            proofs: &[2674, 2734, 2840],
            low: 22,
            low_no_proof: 23,
            done: 24,
            no_proof: 25,
        },
        Transfer {
            to: 13,
            from: 11,
            proofs: &[2674, 2734, 3307],
            low: 26,
            low_no_proof: 27,
            done: 28,
            no_proof: 29,
        },
        Transfer {
            to: 14,
            from: 11,
            proofs: &[2674, 2734, 3336],
            low: 30,
            low_no_proof: 31,
            done: 32,
            no_proof: 33,
        },
        Transfer {
            to: 27,
            from: 26,
            proofs: &[2674, 3140, 2840],
            low: 34,
            low_no_proof: 35,
            done: 36,
            no_proof: 37,
        },
        Transfer {
            to: 28,
            from: 26,
            proofs: &[2674, 3140, 3336],
            low: 38,
            low_no_proof: 39,
            done: 40,
            no_proof: 41,
        },
    ],
};

const ORC_CHANGE2: ChangeScript = ChangeScript {
    name: "OrcChange2",
    npcs: &[
        30513, 30681, 30704, 30865, 30913, 31288, 31326, 31336, 31977,
    ],
    pages: &[
        "30513-03.htm",
        "30513-04.htm",
        "30513-05.htm",
        "30513-07.htm",
        "30513-08.htm",
        "30513-09.htm",
        "30513-10.htm",
        "30513-11.htm",
        "30513-12.htm",
        "30513-13.htm",
        "30513-14.htm",
        "30513-15.htm",
        "30513-16.htm",
    ],
    min_level: 40,
    coupon: 8870,
    page_owner: Some(30513),
    gates: &[("THIRD_CLASS_GROUP", Page::Of(30513, 19))],
    transfers: &[
        Transfer {
            to: 46,
            from: 45,
            proofs: &[2627, 3203, 3276],
            low: 20,
            low_no_proof: 21,
            done: 22,
            no_proof: 23,
        },
        Transfer {
            to: 48,
            from: 47,
            proofs: &[2627, 3203, 2762],
            low: 24,
            low_no_proof: 25,
            done: 26,
            no_proof: 27,
        },
        Transfer {
            to: 51,
            from: 50,
            proofs: &[2721, 3203, 3390],
            low: 28,
            low_no_proof: 29,
            done: 30,
            no_proof: 31,
        },
        Transfer {
            to: 52,
            from: 50,
            proofs: &[2721, 3203, 2879],
            low: 32,
            low_no_proof: 33,
            done: 34,
            no_proof: 35,
        },
    ],
};

fn dwarf_blacksmith_change1_talk(ctx: &QuestCtx) -> Option<String> {
    own(
        ctx,
        if ctx.is_in_category("WARSMITH_GROUP") {
            1
        } else {
            5
        },
    )
}

fn dwarf_warehouse_change1_talk(ctx: &QuestCtx) -> Option<String> {
    own(
        ctx,
        if ctx.is_in_category("BOUNTY_HUNTER_GROUP") {
            1
        } else {
            5
        },
    )
}

/// Any other Orc gets no answer.
fn orc_change1_talk(ctx: &QuestCtx) -> Option<String> {
    if ctx.player_race() != RACE_ORC {
        return own(ctx, 23);
    }
    if ctx.is_in_category("FIGHTER_GROUP") {
        own(ctx, 1)
    } else if ctx.is_in_category("MAGE_GROUP") {
        own(ctx, 6)
    } else {
        None
    }
}

fn elf_human_fighter_change1_talk(ctx: &QuestCtx) -> Option<String> {
    let race = ctx.player_race();
    if ctx.is_in_category("FIGHTER_GROUP") && (race == RACE_HUMAN || race == RACE_ELF) {
        own(ctx, if race == RACE_HUMAN { 1 } else { 11 })
    } else {
        own(ctx, 18)
    }
}

fn elf_human_wizard_change1_talk(ctx: &QuestCtx) -> Option<String> {
    let race = ctx.player_race();
    if ctx.is_in_category("MAGE_GROUP") && (race == RACE_HUMAN || race == RACE_ELF) {
        own(ctx, if race == RACE_HUMAN { 1 } else { 8 })
    } else {
        own(ctx, 15)
    }
}

fn dwarf_blacksmith_change2_talk(ctx: &QuestCtx) -> Option<String> {
    if ctx.is_in_category("FOURTH_CLASS_GROUP") {
        of(30512, 1)
    } else if ctx.is_in_category("WARSMITH_GROUP") {
        // Artisan or Warsmith: the class list; else not yet transferred.
        of(
            30512,
            if matches!(ctx.player_class_id(), 56 | 57) {
                2
            } else {
                6
            },
        )
    } else {
        of(30512, 7)
    }
}

fn dwarf_warehouse_change2_talk(ctx: &QuestCtx) -> Option<String> {
    if ctx.is_in_category("FOURTH_CLASS_GROUP") && ctx.is_in_category("BOUNTY_HUNTER_GROUP") {
        of(30511, 1)
    } else if ctx.is_in_category("BOUNTY_HUNTER_GROUP") {
        // Scavenger or Bounty Hunter: the class list.
        of(
            30511,
            if matches!(ctx.player_class_id(), 54 | 55) {
                2
            } else {
                6
            },
        )
    } else {
        of(30511, 7)
    }
}

fn elf_human_cleric_change2_talk(ctx: &QuestCtx) -> Option<String> {
    let calls = any_category(ctx, &["HUMAN_CALL_CLASS", "ELF_CALL_CLASS"]);
    if ctx.is_in_category("CLERIC_GROUP") && ctx.is_in_category("FOURTH_CLASS_GROUP") && calls {
        of(30120, 1)
    } else if ctx.is_in_category("CLERIC_GROUP") && calls {
        of(
            30120,
            match ctx.player_class_id() {
                15..=17 => 2, // Cleric, Bishop, Prophet
                29 | 30 => 9, // Oracle, Elder
                _ => 13,
            },
        )
    } else {
        of(30120, 14)
    }
}

fn elf_human_fighter_change2_talk(ctx: &QuestCtx) -> Option<String> {
    let falls = any_category(ctx, &["HUMAN_FALL_CLASS", "ELF_FALL_CLASS"]);
    if ctx.is_in_category("FIGHTER_GROUP") && ctx.is_in_category("FOURTH_CLASS_GROUP") && falls {
        of(30109, 1)
    } else if ctx.is_in_category("FIGHTER_GROUP") && falls {
        of(
            30109,
            match ctx.player_class_id() {
                1..=3 => 2,    // Warrior, Gladiator, Warlord
                4..=6 => 9,    // Knight, Paladin, Dark Avenger
                7..=9 => 16,   // Rogue, Treasure Hunter, Hawkeye
                19..=21 => 23, // Elven Knight, Temple Knight, Swordsinger
                22..=24 => 30, // Elven Scout, Plains Walker, Silver Ranger
                _ => 37,
            },
        )
    } else {
        of(30109, 38)
    }
}

fn elf_human_wizard_change2_talk(ctx: &QuestCtx) -> Option<String> {
    let malls = any_category(ctx, &["HUMAN_MALL_CLASS", "ELF_MALL_CLASS"]);
    if ctx.is_in_category("WIZARD_GROUP") && ctx.is_in_category("FOURTH_CLASS_GROUP") && malls {
        of(30115, 1)
    } else if ctx.is_in_category("WIZARD_GROUP") && malls {
        of(
            30115,
            match ctx.player_class_id() {
                11..=14 => 2,  // Wizard, Sorcerer, Necromancer, Warlock
                26..=28 => 12, // Elven Wizard, Spellsinger, Elemental Summoner
                _ => 19,
            },
        )
    } else {
        of(30115, 20)
    }
}

fn orc_change2_talk(ctx: &QuestCtx) -> Option<String> {
    let orc = any_category(ctx, &["ORC_MALL_CLASS", "ORC_FALL_CLASS"]);
    if ctx.is_in_category("FOURTH_CLASS_GROUP") && orc {
        of(30513, 1)
    } else if orc {
        of(
            30513,
            match ctx.player_class_id() {
                45 | 46 => 2,  // Orc Raider, Destroyer
                47 | 48 => 6,  // Orc Monk, Tyrant
                50..=52 => 10, // Orc Shaman, Overlord, Warcryer
                _ => 17,
            },
        )
    } else {
        of(30513, 18)
    }
}

pub const DWARF_BLACKSMITH_CHANGE1_SCRIPT: VillageMaster = VillageMaster {
    script: &DWARF_BLACKSMITH_CHANGE1,
    talk: dwarf_blacksmith_change1_talk,
};
pub const DWARF_WAREHOUSE_CHANGE1_SCRIPT: VillageMaster = VillageMaster {
    script: &DWARF_WAREHOUSE_CHANGE1,
    talk: dwarf_warehouse_change1_talk,
};
pub const ORC_CHANGE1_SCRIPT: VillageMaster = VillageMaster {
    script: &ORC_CHANGE1,
    talk: orc_change1_talk,
};
pub const ELF_HUMAN_FIGHTER_CHANGE1_SCRIPT: VillageMaster = VillageMaster {
    script: &ELF_HUMAN_FIGHTER_CHANGE1,
    talk: elf_human_fighter_change1_talk,
};
pub const ELF_HUMAN_WIZARD_CHANGE1_SCRIPT: VillageMaster = VillageMaster {
    script: &ELF_HUMAN_WIZARD_CHANGE1,
    talk: elf_human_wizard_change1_talk,
};
pub const DWARF_BLACKSMITH_CHANGE2_SCRIPT: VillageMaster = VillageMaster {
    script: &DWARF_BLACKSMITH_CHANGE2,
    talk: dwarf_blacksmith_change2_talk,
};
pub const DWARF_WAREHOUSE_CHANGE2_SCRIPT: VillageMaster = VillageMaster {
    script: &DWARF_WAREHOUSE_CHANGE2,
    talk: dwarf_warehouse_change2_talk,
};
pub const ELF_HUMAN_CLERIC_CHANGE2_SCRIPT: VillageMaster = VillageMaster {
    script: &ELF_HUMAN_CLERIC_CHANGE2,
    talk: elf_human_cleric_change2_talk,
};
pub const ELF_HUMAN_FIGHTER_CHANGE2_SCRIPT: VillageMaster = VillageMaster {
    script: &ELF_HUMAN_FIGHTER_CHANGE2,
    talk: elf_human_fighter_change2_talk,
};
pub const ELF_HUMAN_WIZARD_CHANGE2_SCRIPT: VillageMaster = VillageMaster {
    script: &ELF_HUMAN_WIZARD_CHANGE2,
    talk: elf_human_wizard_change2_talk,
};
pub const ORC_CHANGE2_SCRIPT: VillageMaster = VillageMaster {
    script: &ORC_CHANGE2,
    talk: orc_change2_talk,
};

// DarkElfChange1 / DarkElfChange2

/// A row of the Dark Elf `CLASSES` tables: the link is the row index.
struct DarkElfRow {
    to: i32,
    from: i32,
    low_no_proof: u32,
    low: u32,
    no_proof: u32,
    done: u32,
    proofs: &'static [i32],
}

const SHADOW_COUPON_D_GRADE: i32 = 8869;
const SHADOW_COUPON_C_GRADE: i32 = 8870;

const DARK_ELF_CHANGE1_ROWS: [DarkElfRow; 4] = [
    DarkElfRow {
        to: 32,
        from: 31,
        low_no_proof: 15,
        low: 16,
        no_proof: 17,
        done: 18,
        proofs: &[1244],
    }, // Palus Knight
    DarkElfRow {
        to: 35,
        from: 31,
        low_no_proof: 19,
        low: 20,
        no_proof: 21,
        done: 22,
        proofs: &[1252],
    }, // Assassin
    DarkElfRow {
        to: 39,
        from: 38,
        low_no_proof: 23,
        low: 24,
        no_proof: 25,
        done: 26,
        proofs: &[1261],
    }, // Dark Wizard
    DarkElfRow {
        to: 42,
        from: 38,
        low_no_proof: 27,
        low: 28,
        no_proof: 29,
        done: 30,
        proofs: &[1270],
    }, // Shillien Oracle
];

const MARK_OF_CHALLENGER: i32 = 2627;
const MARK_OF_DUTY: i32 = 2633;
const MARK_OF_SEEKER: i32 = 2673;
const MARK_OF_SCHOLAR: i32 = 2674;
const MARK_OF_PILGRIM: i32 = 2721;
const MARK_OF_DUELIST: i32 = 2762;
const MARK_OF_SEARCHER: i32 = 2809;
const MARK_OF_REFORMER: i32 = 2821;
const MARK_OF_MAGUS: i32 = 2840;
const MARK_OF_FATE: i32 = 3172;
const MARK_OF_SAGITTARIUS: i32 = 3293;
const MARK_OF_WITCHCRAFT: i32 = 3307;
const MARK_OF_SUMMONER: i32 = 3336;

const DARK_ELF_CHANGE2_ROWS: [DarkElfRow; 7] = [
    DarkElfRow {
        to: 33,
        from: 32,
        low_no_proof: 26,
        low: 27,
        no_proof: 28,
        done: 29,
        proofs: &[MARK_OF_DUTY, MARK_OF_FATE, MARK_OF_WITCHCRAFT],
    }, // Shillien Knight
    DarkElfRow {
        to: 34,
        from: 32,
        low_no_proof: 30,
        low: 31,
        no_proof: 32,
        done: 33,
        proofs: &[MARK_OF_CHALLENGER, MARK_OF_FATE, MARK_OF_DUELIST],
    }, // Bladedancer
    DarkElfRow {
        to: 43,
        from: 42,
        low_no_proof: 34,
        low: 35,
        no_proof: 36,
        done: 37,
        proofs: &[MARK_OF_PILGRIM, MARK_OF_FATE, MARK_OF_REFORMER],
    }, // Shillien Elder
    DarkElfRow {
        to: 36,
        from: 35,
        low_no_proof: 38,
        low: 39,
        no_proof: 40,
        done: 41,
        proofs: &[MARK_OF_SEEKER, MARK_OF_FATE, MARK_OF_SEARCHER],
    }, // Abyss Walker
    DarkElfRow {
        to: 37,
        from: 35,
        low_no_proof: 42,
        low: 43,
        no_proof: 44,
        done: 45,
        proofs: &[MARK_OF_SEEKER, MARK_OF_FATE, MARK_OF_SAGITTARIUS],
    }, // Phantom Ranger
    DarkElfRow {
        to: 40,
        from: 39,
        low_no_proof: 46,
        low: 47,
        no_proof: 48,
        done: 49,
        proofs: &[MARK_OF_SCHOLAR, MARK_OF_FATE, MARK_OF_MAGUS],
    }, // Spellhowler
    DarkElfRow {
        to: 41,
        from: 39,
        low_no_proof: 50,
        low: 51,
        no_proof: 52,
        done: 53,
        proofs: &[MARK_OF_SCHOLAR, MARK_OF_FATE, MARK_OF_SUMMONER],
    }, // Phantom Summoner
];

/// Xenos, Tobias, Tronix.
const DARK_ELF_CHANGE1_NPCS: [i32; 3] = [30290, 30297, 30462];
/// Brecson, Medown, Angus, Fairen, Andromeda, Oltran, Xairakin, Samael,
/// Tifaren, Drizzit, Helminter.
const DARK_ELF_CHANGE2_NPCS: [i32; 11] = [
    30195, 30699, 30474, 30175, 31324, 30862, 30910, 31285, 31334, 31974, 32096,
];
/// Every Dark Elf second-transfer page belongs to Angus.
const DARK_ELF_CHANGE2_PAGE_OWNER: i32 = 30474;

pub struct DarkElfChange {
    second: bool,
}

pub const DARK_ELF_CHANGE1: DarkElfChange = DarkElfChange { second: false };
pub const DARK_ELF_CHANGE2: DarkElfChange = DarkElfChange { second: true };

impl DarkElfChange {
    fn rows(&self) -> &'static [DarkElfRow] {
        if self.second {
            &DARK_ELF_CHANGE2_ROWS
        } else {
            &DARK_ELF_CHANGE1_ROWS
        }
    }

    fn page(&self, ctx: &QuestCtx, n: u32) -> String {
        let owner = if self.second {
            DARK_ELF_CHANGE2_PAGE_OWNER
        } else {
            ctx.npc_id
        };
        format!("{owner}-{n:02}.html")
    }

    fn is_dark_elf_class(ctx: &QuestCtx) -> bool {
        player_class::race(ctx.player_class_id()) == Some(RACE_DARK_ELF)
    }
}

impl QuestScript for DarkElfChange {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        if self.second {
            "DarkElfChange2"
        } else {
            "DarkElfChange1"
        }
    }
    fn html_dir(&self) -> &'static str {
        if self.second {
            "ai/others/VillageMaster/DarkElfChange2"
        } else {
            "ai/others/VillageMaster/DarkElfChange1"
        }
    }
    fn start_npcs(&self) -> &[i32] {
        if self.second {
            &DARK_ELF_CHANGE2_NPCS
        } else {
            &DARK_ELF_CHANGE1_NPCS
        }
    }
    fn talk_npcs(&self) -> &[i32] {
        self.start_npcs()
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        if ctx.is_subclass_active() {
            return Some(ctx.no_quest_html());
        }
        let class_id = ctx.player_class_id();
        let level = player_class::level(class_id);
        if !Self::is_dark_elf_class(ctx) {
            return Some(self.page(ctx, if self.second { 56 } else { 33 }));
        }
        let n = if self.second {
            match class_id {
                32 => 1,  // Palus Knight
                42 => 8,  // Shillien Oracle
                35 => 12, // Assassin
                39 => 19, // Dark Wizard
                _ if level == 0 => 55,
                _ if level >= 2 => 54,
                _ => 56,
            }
        } else {
            match class_id {
                31 => 1, // Dark Fighter
                38 => 8, // Dark Mage
                _ if level == 1 => 32,
                _ if level >= 2 => 31,
                _ => return Some(ctx.no_quest_html()),
            }
        };
        Some(self.page(ctx, n))
    }

    /// The link is the row index; anything else comes back as it was sent.
    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let Ok(i) = event.parse::<usize>() else {
            return Some(event.to_string());
        };
        let row = self.rows().get(i)?;
        if !Self::is_dark_elf_class(ctx) || ctx.player_class_id() != row.from {
            return Some(event.to_string());
        }
        let has_proofs = row.proofs.iter().all(|&id| ctx.quest_items_count(id) > 0);
        let min_level = if self.second { 40 } else { 20 };
        let n = if ctx.player_level() < min_level {
            if has_proofs {
                row.low
            } else {
                row.low_no_proof
            }
        } else if !has_proofs {
            row.no_proof
        } else {
            for &id in row.proofs {
                ctx.take_items(id, -1);
            }
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_FANFARE_2);
            ctx.set_class_id(row.to);
            ctx.give_items(
                if self.second {
                    SHADOW_COUPON_C_GRADE
                } else {
                    SHADOW_COUPON_D_GRADE
                },
                COUPON_COUNT,
            );
            row.done
        };
        Some(self.page(ctx, n))
    }
}

// FirstClassTransferTalk

/// `(master, race)`: the seven newbie-village masters, who only talk about
/// the first transfer.
const TALK_MASTERS: [(i32, i32); 7] = [
    (30026, RACE_HUMAN),    // Blitz, Talking Island fighter guild
    (30031, RACE_HUMAN),    // Biotin, Talking Island temple
    (30154, RACE_ELF),      // Asterios
    (30358, RACE_DARK_ELF), // Thifiell
    (30565, RACE_ORC),      // Kakai
    (30520, RACE_DWARF),    // Reed
    (30525, RACE_DWARF),    // Bronk
];
const TALK_MASTER_IDS: [i32; 7] = [30026, 30031, 30154, 30358, 30565, 30520, 30525];

pub struct FirstClassTransferTalk;

impl QuestScript for FirstClassTransferTalk {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "FirstClassTransferTalk"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/VillageMaster/FirstClassTransferTalk"
    }
    fn start_npcs(&self) -> &[i32] {
        &TALK_MASTER_IDS
    }
    fn talk_npcs(&self) -> &[i32] {
        &TALK_MASTER_IDS
    }

    fn on_event(&self, _ctx: &mut QuestCtx, event: &str) -> Option<String> {
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let npc = ctx.npc_id;
        let &(_, race) = TALK_MASTERS.iter().find(|(id, _)| *id == npc)?;
        if race != ctx.player_race() {
            return Some(format!("{npc}_no.html"));
        }
        let level = player_class::level(ctx.player_class_id());
        let page = match level {
            0 => match race {
                RACE_HUMAN if ctx.is_mage_class() => {
                    if crate::scripts::guild_master::is_priest_master(npc) {
                        "mystic"
                    } else {
                        "no"
                    }
                }
                RACE_HUMAN => {
                    if crate::scripts::guild_master::is_fighter_master(npc) {
                        "fighter"
                    } else {
                        "no"
                    }
                }
                RACE_DWARF => "fighter",
                _ if ctx.is_mage_class() => "mystic",
                _ => "fighter",
            },
            1 => "transfer_1",
            _ => "transfer_2",
        };
        Some(format!("{npc}_{page}.html"))
    }
}
