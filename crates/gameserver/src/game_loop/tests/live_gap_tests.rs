//! Scrolls, potions and other item effects that players can really get.

use super::*;
use crate::game_loop;
use crate::game_loop::space::position;
use crate::model::components::skills::Buffs;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::skill::Skill;
use crate::model::skill::condition::SkillCondition;
use crate::model::skill::effects::{EscapeDest, SkillEffect};
use crate::model::skill::target::{AffectObject, AffectScope, OperateType, TargetType};

const CASTER: i32 = 4101;
const CID: u32 = 1;

/// A minimal instant skill carrying exactly one effect.
fn instant(id: i32, effect: SkillEffect) -> Skill {
    Skill {
        id,
        level: 1,
        name: format!("S{id}"),
        operate_type: OperateType::Active,
        target_type: TargetType::Self_,
        affect_scope: AffectScope::Single,
        affect_object: AffectObject::All,
        effects: vec![effect],
        ..Default::default()
    }
}

fn land(world: &mut World, skill: &Skill, caster: i32, target: i32) {
    effects::apply_skill_effects(world, caster, target, skill);
}

// ---------------------------------------------------------------------------
// Escape — the residence destinations
// ---------------------------------------------------------------------------

/// A hall owned by `owner_id`, restarting at `owner_restart`.
fn hall(id: i32, owner_id: i32, owner_restart: (i32, i32, i32)) -> model::clan_hall::ClanHall {
    model::clan_hall::ClanHall {
        owner_restart,
        owner_id,
        ..model::clan_hall::ClanHall::unowned(
            id,
            &format!("Hall {id}"),
            model::clan_hall::ClanHallType::Auctionable,
        )
    }
}

/// The bare minimum clan these tests read: an id and a castle.
fn clan_owning(id: i32, castle_id: i32) -> Clan {
    Clan {
        id,
        name: format!("C{id}"),
        leader_id: 0,
        level: 5,
        reputation_score: 0,
        castle_id,
        members: Vec::new(),
        skills: Default::default(),
        warehouse: Default::default(),
        char_penalty_expiry_time: 0,
        dissolving_expiry_time: 0,
        rank_privs: Default::default(),
        new_leader_id: 0,
        sub_pledges: Default::default(),
        ally_id: 0,
        ally_name: String::new(),
        ally_penalty_expiry_time: 0,
        ally_penalty_type: 0,
        crest_id: 0,
        crest_large_id: 0,
        ally_crest_id: 0,
    }
}

fn pos_of(world: &World, oid: i32) -> (i32, i32) {
    let (x, y, _) = position::pos_of(world, oid).expect("object has a position");
    (x, y)
}

/// Scroll of Escape: Clan Hall (2040) leads to the `<ownerRestartPoint>` of the hall.
#[test]
fn clan_hall_escape_lands_at_the_owned_halls_restart_point() {
    let (mut world, ..) = cast_test_world();
    with_town(&mut world);
    let _rx = ingame_player(&mut world, CID, CASTER, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&CASTER)
        .unwrap()
        .clan_id = 77;
    world
        .clan_halls
        .insert(21, hall(21, 77, (-100, -200, -300)));

    let skill = instant(
        2040,
        SkillEffect::Escape {
            dest: EscapeDest::ClanHall,
        },
    );
    land(&mut world, &skill, CASTER, CASTER);
    assert_eq!(
        pos_of(&world, CASTER),
        (-100, -200),
        "the hall's owner restart point, not the town"
    );
}

/// A player without a clan hall goes to the town instead.
#[test]
fn clan_hall_escape_falls_through_to_town_without_a_hall() {
    let (mut world, ..) = cast_test_world();
    with_town(&mut world);
    let _rx = ingame_player(&mut world, CID, CASTER, 0, 0, 0);

    let skill = instant(
        2040,
        SkillEffect::Escape {
            dest: EscapeDest::ClanHall,
        },
    );
    land(&mut world, &skill, CASTER, CASTER);
    assert_eq!(pos_of(&world, CASTER), (5000, 6000), "town fallback");
}

/// Scroll of Escape: Castle (1830) leads to the castle. A player with karma arrives at
/// another place.
#[test]
fn castle_escape_honours_ownership_and_karma() {
    for (karma, expect) in [(0, (700, 800)), (5, (900, 1000))] {
        let (mut world, ..) = cast_test_world();
        with_town(&mut world);
        let _rx = ingame_player(&mut world, CID, CASTER, 0, 0, 0);
        {
            let p = world.objects.get_component_mut::<Player>(&CASTER).unwrap();
            p.clan_id = 77;
            p.karma = karma;
        }
        world.clans.insert(77, clan_owning(77, 3));
        world.data.castle_restart_points.insert(
            3,
            crate::data::castle_zone_data::CastleRespawnPoints {
                spawn: vec![(700, 800, 10)],
                chaotic: vec![(900, 1000, 10)],
                ..Default::default()
            },
        );

        let skill = instant(
            2041,
            SkillEffect::Escape {
                dest: EscapeDest::Castle,
            },
        );
        land(&mut world, &skill, CASTER, CASTER);
        assert_eq!(
            pos_of(&world, CASTER),
            expect,
            "karma {karma} picks the right list"
        );
    }
}

/// Owning no castle is a town escape, not a refusal.
#[test]
fn castle_escape_falls_through_to_town_without_a_castle() {
    let (mut world, ..) = cast_test_world();
    with_town(&mut world);
    let _rx = ingame_player(&mut world, CID, CASTER, 0, 0, 0);

    let skill = instant(
        2041,
        SkillEffect::Escape {
            dest: EscapeDest::Castle,
        },
    );
    land(&mut world, &skill, CASTER, CASTER);
    assert_eq!(pos_of(&world, CASTER), (5000, 6000), "town fallback");
}

// ---------------------------------------------------------------------------
// DispelAll — skill 4177 Cancellation
// ---------------------------------------------------------------------------

/// A high-level Cancel Magic takes every buff but an `irreplacableBuff`.
#[test]
fn dispel_all_strips_every_buff_but_spares_the_irreplacable_ones() {
    let (mut world, ..) = cast_test_world();
    let _rx = ingame_player(&mut world, CID, CASTER, 0, 0, 0);

    // An ordinary buff, and one that stays after death.
    for (id, stays) in [(9401, false), (9402, true)] {
        let mut s = instant(id, SkillEffect::StatModifier(Default::default()));
        s.abnormal_type = format!("T{id}");
        s.abnormal_time = 600;
        s.is_continuous = true;
        s.stay_after_death = stays;
        s.target_type = TargetType::Target;
        world.data.skill_data.insert_for_test(s.clone());
        land(&mut world, &s, CASTER, CASTER);
    }
    let before = world
        .objects
        .get_component::<Buffs>(&CASTER)
        .map_or(0, |b| b.0.iter().filter(|x| !x.passive).count());
    assert_eq!(before, 2, "both buffs landed");

    let cancel = Skill {
        magic_level: 95,
        ..instant(4177, SkillEffect::DispelAll)
    };
    land(&mut world, &cancel, CASTER, CASTER);

    let left: Vec<i32> = live_buffs(&world, CASTER);
    assert_eq!(left, vec![9402], "only the irreplacable buff survives");
}

// ---------------------------------------------------------------------------
// GiveSp — SP Scrolls, Primeval Isle crystals
// ---------------------------------------------------------------------------

#[test]
fn give_sp_credits_the_caster() {
    let (mut world, ..) = cast_test_world();
    let _rx = ingame_player(&mut world, CID, CASTER, 0, 0, 0);
    let before = world.objects.get_component::<Player>(&CASTER).unwrap().sp;

    let skill = instant(2167, SkillEffect::GiveSp { sp: 5_000 });
    land(&mut world, &skill, CASTER, CASTER);

    let after = world.objects.get_component::<Player>(&CASTER).unwrap().sp;
    assert_eq!(after - before, 5_000, "the scroll's flat SP grant");
}

/// The caster gets nothing either.
#[test]
fn give_sp_pays_nothing_when_the_target_is_dead() {
    let (mut world, ..) = cast_test_world();
    let _rx = ingame_player(&mut world, CID, CASTER, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Vitals>(&CASTER)
        .unwrap()
        .dead = true;
    let before = world.objects.get_component::<Player>(&CASTER).unwrap().sp;

    let skill = instant(2167, SkillEffect::GiveSp { sp: 5_000 });
    land(&mut world, &skill, CASTER, CASTER);

    assert_eq!(
        world.objects.get_component::<Player>(&CASTER).unwrap().sp,
        before
    );
}

// ---------------------------------------------------------------------------
// SetSkill — the Ancient Book: Divine Inspiration family
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Conditions
// ---------------------------------------------------------------------------

fn refuses(world: &World, caster: i32, skill: &Skill, target: i32) -> bool {
    conditions::check_cast(world, caster, skill, target).is_err()
}

/// `OpAlignment` on the caster — the race-village Scrolls of Escape are
/// `LAWFUL`-only, so a PK cannot scroll home.
#[test]
fn op_alignment_reads_the_casters_karma() {
    let (mut world, ..) = cast_test_world();
    let _rx = ingame_player(&mut world, CID, CASTER, 0, 0, 0);
    let mut lawful = instant(
        2213,
        SkillEffect::Escape {
            dest: EscapeDest::Town,
        },
    );
    lawful.conditions = vec![SkillCondition::Alignment {
        affect: model::skill::AffectType::Caster,
        chaotic: false,
    }];

    assert!(!refuses(&world, CASTER, &lawful, CASTER), "clean player");
    world
        .objects
        .get_component_mut::<Player>(&CASTER)
        .unwrap()
        .karma = 1;
    assert!(refuses(&world, CASTER, &lawful, CASTER), "a PK is refused");
}

// ---------------------------------------------------------------------------
// Grow — the NPC swell on Might / Ultimate Buff / Berserker Spirit
// ---------------------------------------------------------------------------

/// The collision radius counts for the reach, so a bigger monster also hits from further
/// away.
#[test]
fn grow_swaps_the_npc_collision_cylinder_and_restores_it() {
    use crate::game_loop;
    use crate::model::components::space::Collision;

    let (mut world, ..) = cast_test_world();
    // A template with both cylinders, shaped like Timak Orc Prefect (20588),
    // registered before `add_test_npc` so it is not overwritten by the default.
    const NPC: i32 = 20588;
    // NPC object ids live above `FIRST_NPC_OBJECT_ID`; a player-range id
    // makes `is_npc_oid` take the player branch and the buff never lands.
    const MOB: i32 = game_loop::npc::FIRST_NPC_OBJECT_ID + 501;
    {
        let mut tpl = crate::data::npc_data::default_template(NPC);
        tpl.type_name = "Monster".into();
        tpl.level = 40;
        tpl.base_hp_max = 100.0;
        tpl.base_mp_max = 50.0;
        tpl.collision_radius = 12.0;
        tpl.collision_height = 24.0;
        tpl.collision_radius_grown = 14.5;
        tpl.collision_height_grown = 28.8;
        world.data.npc_data.insert_for_test(tpl);
    }
    add_test_npc(&mut world, MOB, NPC, "Monster", 40, 0, 0, 0);
    // `Npc::for_test` hard-codes its cylinder; start from the template's, the
    // way a real spawn does.
    {
        let c = world
            .objects
            .get_component_mut::<Collision>(&MOB)
            .expect("collision");
        c.radius = 12.0;
        c.height = 24.0;
    }

    let mut might = instant(4028, SkillEffect::Grow);
    might.abnormal_type = "PA_UP".into();
    might.abnormal_time = 300;
    might.is_continuous = true;
    might.target_type = TargetType::Target;
    world.data.skill_data.insert_for_test(might.clone());

    land(&mut world, &might, MOB, MOB);
    let c = *world.objects.get_component::<Collision>(&MOB).unwrap();
    assert_eq!((c.radius, c.height), (14.5, 28.8), "grown while buffed");

    effects::handle_buff_expire(&mut world, MOB, 4028);
    let c = *world.objects.get_component::<Collision>(&MOB).unwrap();
    assert_eq!((c.radius, c.height), (12.0, 24.0), "restored on exit");
}

// ---------------------------------------------------------------------------
// TeleportToTarget — skill 4671, the Splendor mobs' gap-closer
// ---------------------------------------------------------------------------

/// The caster appears 25 units behind the target. The target looks along the x axis, so
/// that is 25 units lower on it.
#[test]
fn teleport_to_target_puts_the_caster_behind_its_target() {
    let (mut world, ..) = cast_test_world();
    const MOB: i32 = game_loop::npc::FIRST_NPC_OBJECT_ID + 601;
    add_test_npc(&mut world, MOB, 21524, "Monster", 60, 3000, 0, 0);
    let _rx = ingame_player(&mut world, CID, CASTER, 0, 0, 0);
    // Heading 0 = facing +x, so "behind" is -x.
    world
        .objects
        .get_component_mut::<Position>(&CASTER)
        .unwrap()
        .heading = 0;

    let skill = instant(4671, SkillEffect::TeleportToTarget);
    land(&mut world, &skill, MOB, CASTER);

    let (x, y) = pos_of(&world, MOB);
    assert_eq!((x, y), (-25, 0), "25 units behind a target facing +x");
    // And the target itself has not moved — this is a dash, not a swap.
    assert_eq!(pos_of(&world, CASTER), (0, 0));
}

/// `ChangeFace` / `ChangeHairStyle` / `ChangeHairColor` — the Facelifting, Hair
/// Style Change and Dye potions, all Interlude items whose skills did nothing.
#[test]
fn the_appearance_potions_change_the_head_and_say_so() {
    use crate::model::skill::effects::AppearancePart;

    let (mut world, ..) = cast_test_world();
    let mut rx = ingame_caster(&mut world, CID, CASTER, 0, 0);
    drain(&mut rx);

    for (part, value, read) in [
        (AppearancePart::Face, 2, 0usize),
        (AppearancePart::HairStyle, 3, 1),
        (AppearancePart::HairColor, 1, 2),
    ] {
        let skill = instant(2122, SkillEffect::ChangeAppearance { part, value });
        land(&mut world, &skill, CASTER, CASTER);
        let p = world
            .objects
            .get_component::<Player>(&CASTER)
            .expect("player");
        let got = [p.face, p.hair_style, p.hair_color][read];
        assert_eq!(got, value, "{part:?} written");
    }
    // `broadcastUserInfo()` — without it the client keeps drawing the old head.
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == crate::network::user_info::OPCODE_USER_INFO),
        "the change is broadcast"
    );
}
