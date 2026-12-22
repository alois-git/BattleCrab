//! CT_0 `ai/others/SevenSignsDungeonGuard`: the monsters of the
//! necropolises and catacombs send away a player who may not be there,
//! when attacked, when they see a skill, and when the player comes into view.
//!
//! The seal a monster guards and where it sends the intruder come from its
//! spawn's `SSQLoserTeleport` and `SSQTelPosX/Y/Z` parameters; a monster
//! spawned without them (by a GM, say) guards nothing.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::seven_signs::{Cabal, Seal};

const GUARDS: [i32; 110] = [
    21139, 21140, 21141, 21142, 21143, 21144, 21145, 21146, 21147, 21148, 21149, 21150, 21151,
    21152, 21153, 21154, 21155, 21156, 21157, 21158, 21159, 21160, 21161, 21162, 21163, 21164,
    21165, 21166, 21167, 21168, 21169, 21170, 21171, 21172, 21173, 21174, 21175, 21176, 21177,
    21178, 21179, 21180, 21181, 21182, 21183, 21184, 21185, 21186, 21187, 21188, 21189, 21190,
    21191, 21192, 21193, 21194, 21195, 21196, 21197, 21198, 21199, 21200, 21201, 21202, 21203,
    21204, 21205, 21206, 21207, 21208, 21209, 21210, 21211, 21213, 21214, 21215, 21217, 21218,
    21219, 21221, 21222, 21223, 21224, 21225, 21226, 21227, 21228, 21229, 21230, 21231, 21236,
    21237, 21238, 21239, 21240, 21241, 21242, 21243, 21244, 21245, 21246, 21247, 21248, 21249,
    21250, 21251, 21252, 21253, 21254, 21255,
];

pub struct SevenSignsDungeonGuard;

impl QuestScript for SevenSignsDungeonGuard {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "SevenSignsDungeonGuard"
    }

    fn html_dir(&self) -> &'static str {
        "ai/others"
    }

    fn start_npcs(&self) -> &[i32] {
        &[]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn attack_npcs(&self) -> &[i32] {
        &GUARDS
    }

    fn skill_see_npcs(&self) -> &[i32] {
        &GUARDS
    }

    fn creature_see_npcs(&self) -> &[i32] {
        &GUARDS
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        check_access(ctx);
    }

    fn on_skill_see(&self, ctx: &mut QuestCtx, _skill_id: i32) {
        check_access(ctx);
    }

    fn on_creature_see(&self, ctx: &mut QuestCtx, _creature: i32) {
        check_access(ctx);
    }
}

fn check_access(ctx: &mut QuestCtx) {
    let (world, npc, player) = (&*ctx.world, ctx.npc, ctx.player);
    if player == 0 || crate::game_loop::helpers::is_gm(world, player) || in_peace_zone(ctx) {
        return;
    }
    let param = |name| {
        crate::game_loop::npc::spawn_parameter(world, npc, name).and_then(|v| v.parse::<i32>().ok())
    };
    let Some(seal) = param("SSQLoserTeleport").and_then(Seal::from_id) else {
        return;
    };
    let state = &world.seven_signs;
    let player_cabal = state.player_cabal(player);
    if state.is_seal_validation() {
        let owner = state.seal_owner(seal);
        let welcome = if owner == Cabal::None {
            player_cabal != Cabal::None
        } else {
            player_cabal == owner
        };
        if welcome {
            return;
        }
    } else if !state.is_competition() || player_cabal != Cabal::None {
        return;
    }
    let (Some(x), Some(y), Some(z)) = (
        param("SSQTelPosX"),
        param("SSQTelPosY"),
        param("SSQTelPosZ"),
    ) else {
        return;
    };
    ctx.npc_stop_hating_player();
    ctx.teleport_to(x, y, z);
}

fn in_peace_zone(ctx: &QuestCtx) -> bool {
    ctx.world
        .objects
        .get_component::<crate::model::components::space::Position>(&ctx.npc)
        .is_some_and(|p| {
            ctx.world.data.zone_data.mask_at(p.x, p.y, p.z)
                & crate::data::zone_data::ZoneKind::Peace.bit()
                != 0
        })
}
