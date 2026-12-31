//! What a summon's actions do to its owner's PvP state: flagging, karma,
//! duels, and the clan-war credit a summon kill earns.

use super::*;

/// The owner is flagged for PvP when the summon attacks. Otherwise the victim could not
/// fight back without getting karma.
#[test]
fn a_summon_attacking_a_player_flags_its_owner() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let victim = OWNER + 7;
    let _rx2 = ingame_caster(&mut world, CID + 7, victim, 60, 0);
    let servitor = summon_servitor(&mut world, OWNER, PANTHER, 1, 1200, 0, 0).unwrap();

    crate::game_loop::combat::pvp::update_pvp_status_target(&mut world, servitor, victim);

    let flagged = world
        .objects
        .get_component::<model::components::combat::PvpState>(&OWNER)
        .is_some_and(|s| s.flag > 0);
    assert!(flagged, "the owner is flagged for their summon's attack");
}

/// End-to-end: a real summon swing must flag the owner, not just the helper
/// called directly. The unit test above proves `update_pvp_status_target`
/// resolves the owner; this proves the attack path actually reaches it.
#[test]
fn a_real_summon_swing_flags_the_owner() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let victim = OWNER + 7;
    let _rx2 = ingame_caster(&mut world, CID + 7, victim, 60, 0);
    let servitor = summon_servitor(&mut world, OWNER, PANTHER, 1, 1200, 0, 0).unwrap();

    combat::do_auto_attack(&mut world, servitor, victim);

    let flagged = world
        .objects
        .get_component::<model::components::combat::PvpState>(&OWNER)
        .is_some_and(|s| s.flag > 0);
    assert!(
        flagged,
        "the owner is flagged by their summon's actual swing"
    );
}

#[test]
fn a_monster_attacking_a_player_flags_nobody() {
    let (mut world, _db, _l) = servitor_world();
    let victim = OWNER + 7;
    let _rx = ingame_caster(&mut world, CID + 7, victim, 60, 0);
    add_test_npc(&mut world, FOE, PANTHER, "Monster", 20, 40, 0, 0);

    combat::do_auto_attack(&mut world, FOE, victim);

    assert!(
        world
            .objects
            .get_component::<model::components::combat::PvpState>(&victim)
            .is_none_or(|s| s.flag == 0),
        "the victim is not flagged by being attacked"
    );
    assert!(
        world
            .objects
            .get_component::<model::components::combat::PvpState>(&FOE)
            .is_none_or(|s| s.flag == 0),
        "and neither is the monster"
    );
}

#[test]
fn a_summon_killing_blow_credits_its_owner() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let servitor = summon_servitor(&mut world, OWNER, PANTHER, 1, 1200, 0, 0).unwrap();
    add_test_npc(&mut world, FOE, PANTHER + 1, "Monster", 20, 60, 0, 0);
    // The test template gives no experience, so some is set here.
    {
        let mut t = world.data.npc_data.get(PANTHER + 1).unwrap().clone();
        t.exp = 1000.0;
        t.sp = 100.0;
        world.data.npc_data.insert_for_test(t);
    }

    // The damage is written directly into the list, because a real hit would come only some
    // ticks later.
    world
        .objects
        .get_component_mut::<AggroList>(&FOE)
        .unwrap()
        .0
        .entry(servitor)
        .or_default()
        .damage = 500.0;
    world
        .objects
        .get_component_mut::<Player>(&OWNER)
        .unwrap()
        .exp = 0;
    crate::game_loop::npc::npc_do_die(&mut world, FOE, servitor);

    let exp = world.objects.get_component::<Player>(&OWNER).unwrap().exp;
    assert!(
        exp > 0,
        "the owner was credited for their summon's kill (exp {exp})"
    );
}

/// The damage of the owner and of the summon counts as one share.
#[test]
fn an_owner_and_their_summon_share_one_slice() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let rival = OWNER + 9;
    let _rx2 = ingame_caster(&mut world, CID + 9, rival, 20, 0);
    let servitor = summon_servitor(&mut world, OWNER, PANTHER, 1, 1200, 0, 0).unwrap();
    add_test_npc(&mut world, FOE, PANTHER + 1, "Monster", 20, 60, 0, 0);
    {
        let mut t = world.data.npc_data.get(PANTHER + 1).unwrap().clone();
        t.exp = 1000.0;
        world.data.npc_data.insert_for_test(t);
    }

    // Owner 100 + their summon 100 = 200; the rival also does 200.
    {
        let aggro = &mut world
            .objects
            .get_component_mut::<AggroList>(&FOE)
            .unwrap()
            .0;
        aggro.entry(OWNER).or_default().damage = 100.0;
        aggro.entry(servitor).or_default().damage = 100.0;
        aggro.entry(rival).or_default().damage = 200.0;
    }
    for oid in [OWNER, rival] {
        world.objects.get_component_mut::<Player>(&oid).unwrap().exp = 0;
    }

    crate::game_loop::npc::npc_do_die(&mut world, FOE, servitor);

    let owner_exp = world.objects.get_component::<Player>(&OWNER).unwrap().exp;
    let rival_exp = world.objects.get_component::<Player>(&rival).unwrap().exp;
    assert!(
        owner_exp > 0 && rival_exp > 0,
        "both earned ({owner_exp} / {rival_exp})"
    );
    assert_eq!(
        owner_exp, rival_exp,
        "equal damage earns equal exp — the pair merged into one slice"
    );
}

#[test]
fn a_summon_killing_a_player_gives_its_owner_the_karma() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let victim = OWNER + 7;
    let _rx2 = ingame_caster(&mut world, CID + 7, victim, 60, 0);
    let servitor = summon_servitor(&mut world, OWNER, PANTHER, 1, 1200, 0, 0).unwrap();

    let before = world
        .objects
        .get_component::<Player>(&OWNER)
        .unwrap()
        .pk_kills;
    crate::game_loop::death::player_do_die(&mut world, victim, servitor);
    let after = world
        .objects
        .get_component::<Player>(&OWNER)
        .unwrap()
        .pk_kills;

    assert!(
        after > before,
        "the owner took the PK for their summon's kill ({before} → {after})"
    );
}

/// A duel never kills, also when a summon strikes.
#[test]
fn a_summons_blow_cannot_kill_a_duel_opponent() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let foe_player = OWNER + 7;
    let _rx2 = ingame_caster(&mut world, CID + 7, foe_player, 60, 0);
    let servitor = summon_servitor(&mut world, OWNER, PANTHER, 1, 1200, 0, 0).unwrap();

    // Put the two players in a duel with each other.
    world
        .objects
        .add_components(&OWNER, model::components::social::DuelRef(1));
    world
        .objects
        .add_components(&foe_player, model::components::social::DuelRef(1));
    // The snapshot the end-of-duel restore puts back: both at full.
    let snap = |world: &World, oid: i32| {
        let v = world.objects.get_component::<Vitals>(&oid).unwrap();
        (v.max_hp as f64, v.max_mp as f64, 0.0)
    };
    world.duels.insert(
        1,
        crate::game_loop::combat::duel::Duel {
            snapshot: [snap(&world, OWNER), snap(&world, foe_player)],
            id: 1,
            player_a: OWNER,
            player_b: foe_player,
            countdown: 0,
            ends_at_tick: u64::MAX,
            surrender: 0,
            party: false,
            team_a: Vec::new(),
            team_b: Vec::new(),
            member_snapshot: Vec::new(),
            instance_id: 0,
            defeated: Vec::new(),
            winner_team: 0,
        },
    );
    world
        .objects
        .get_component_mut::<Vitals>(&foe_player)
        .unwrap()
        .cur_hp = 50.0;

    let capped =
        crate::game_loop::combat::duel::duel_lethal_guard(&mut world, servitor, foe_player, 9999.0);
    assert!(capped, "the summon's lethal blow was capped");
    // The cap sets 1 HP and ends the duel, and ending it runs
    // `restorePlayerConditions`, which heals both sides — so the observable
    // post-condition is "alive", not "at 1 HP".
    let v = world.objects.get_component::<Vitals>(&foe_player).unwrap();
    assert!(
        !v.dead && v.cur_hp > 0.0,
        "the duel opponent survived ({} HP)",
        v.cur_hp
    );
}

/// The kill consequences follow the acting player: a kill by a pet counts for
/// its owner.
#[test]
fn a_summon_kill_counts_for_its_owner() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let victim = OWNER + 7;
    let _rx2 = ingame_caster(&mut world, CID + 7, victim, 60, 0);
    let servitor = summon_servitor(&mut world, OWNER, PANTHER, 1, 1200, 0, 0).unwrap();

    // The kill handling returns early unless the *killer* resolves to a
    // player; before the resolution a summon killer fell out immediately.
    let reached = crate::game_loop::combat::pvp::acting_player(&world, servitor);
    assert_eq!(
        reached, OWNER,
        "the summon resolves to its owner for war credit"
    );
    crate::game_loop::death::player_do_die(&mut world, victim, servitor);
    assert!(
        world
            .objects
            .get_component::<Player>(&OWNER)
            .unwrap()
            .pk_kills
            > 0,
        "the kill was attributed to the owner"
    );
}

/// Two players side by side; the second one owns a servitor.
fn world_with_an_enemy_servitor() -> (World, UnboundedReceiver<bytes::Bytes>, i32, i32) {
    let (mut world, _db, _l) = servitor_world();
    let mut attacker_rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let enemy = OWNER + 7;
    let _enemy_rx = ingame_caster(&mut world, CID + 7, enemy, 60, 0);
    let servitor = summon_servitor(&mut world, enemy, PANTHER, 1, 1200, 0, 0).unwrap();
    drain(&mut attacker_rx);
    (world, attacker_rx, enemy, servitor)
}

fn is_flagged(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<model::components::combat::PvpState>(&player)
        .is_some_and(|state| state.flag > 0)
}

fn curse() -> Skill {
    Skill {
        id: 9971,
        level: 1,
        effect_point: -100,
        ..Default::default()
    }
}

#[test]
fn attacking_a_players_servitor_flags_the_attacker() {
    let (mut world, _rx, _enemy, servitor) = world_with_an_enemy_servitor();
    combat::do_auto_attack(&mut world, OWNER, servitor);
    assert!(is_flagged(&world, OWNER));
}

#[test]
fn cursing_a_players_servitor_flags_the_attacker() {
    let (mut world, _rx, _enemy, servitor) = world_with_an_enemy_servitor();
    apply_bad_skill_aggro_for_test(&mut world, OWNER, servitor, &curse());
    assert!(is_flagged(&world, OWNER));
}

/// The flag exceptions are the owner's: a player with karma, a duel
/// opponent, and yourself.
#[test]
fn attacking_a_servitor_flags_nobody_when_its_owner_is_exempt() {
    use crate::game_loop::combat::pvp::update_pvp_status_target;
    let (mut world, _rx, enemy, servitor) = world_with_an_enemy_servitor();

    world
        .objects
        .get_component_mut::<Player>(&enemy)
        .unwrap()
        .karma = 100;
    update_pvp_status_target(&mut world, OWNER, servitor);
    assert!(!is_flagged(&world, OWNER), "the owner has karma");
    world
        .objects
        .get_component_mut::<Player>(&enemy)
        .unwrap()
        .karma = 0;

    for player in [OWNER, enemy] {
        world
            .objects
            .add_components(&player, model::components::social::DuelRef(1));
    }
    update_pvp_status_target(&mut world, OWNER, servitor);
    assert!(!is_flagged(&world, OWNER), "a duel raises no flag");

    update_pvp_status_target(&mut world, enemy, servitor);
    assert!(!is_flagged(&world, enemy), "their own servitor");
}

/// A servitor is attackable exactly when its owner is.
#[test]
fn a_servitor_is_attackable_as_its_owner_is() {
    let (mut world, mut attacker_rx, enemy, servitor) = world_with_an_enemy_servitor();
    assert!(!is_auto_attackable(&world, OWNER, servitor), "clean owner");

    crate::game_loop::combat::pvp::update_pvp_flag(&mut world, enemy, 1);
    assert!(is_auto_attackable(&world, OWNER, servitor), "flagged owner");
    assert!(
        !is_auto_attackable(&world, enemy, servitor),
        "never by its own owner"
    );
    let told = subject_ids(
        &drain(&mut attacker_rx),
        server_packets::opcodes::RELATION_CHANGED,
    );
    assert!(
        told.contains(&enemy) && told.contains(&servitor),
        "the client learns about both: {told:?}"
    );

    // The second click on it attacks, as on a flagged player.
    interact_with_npc(&mut world, CID, OWNER, servitor);
    assert!(world.objects.has_component::<Intent>(&OWNER));
}

/// Ctrl attacks a clean player's servitor even when plain NPCs cannot be
/// attacked.
#[test]
fn a_clean_players_servitor_can_be_attacked_with_ctrl() {
    let (mut world, _rx, _enemy, servitor) = world_with_an_enemy_servitor();
    world.cfg.npc.alt_attackable_npcs = false;
    combat::start_attack_intent(&mut world, CID, OWNER, servitor);
    assert!(
        !world.objects.has_component::<Intent>(&OWNER),
        "not without Ctrl"
    );
    handle_attack_request(&mut world, CID, &attack_request_body(servitor));
    assert!(world.objects.has_component::<Intent>(&OWNER));
}

/// The owner reads what the summon gives and takes. Poison is not announced.
#[test]
fn the_owner_is_told_about_the_hits_of_the_summon() {
    use server_packets::sm_ids;

    for is_pet in [false, true] {
        let (mut world, _db, _l) = servitor_world();
        let mut rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
        let summon = summon_servitor(&mut world, OWNER, PANTHER, 1, 1200, 0, 0).unwrap();
        if is_pet {
            let pet = PetOf {
                collar_object_id: 1,
                fed: 1,
                max_fed: 1,
                level: 1,
                exp: 0,
                sp: 0,
                exp_before_death: 0,
            };
            world.objects.add_components(&summon, pet);
        }
        add_test_npc(&mut world, FOE, PANTHER, "Monster", 20, 40, 0, 0);
        let (critical, given, taken) = if is_pet {
            (
                sm_ids::PET_S_CRITICAL_HIT,
                sm_ids::YOUR_PET_HIT_FOR_S1_DAMAGE,
                sm_ids::YOUR_PET_RECEIVED_S2_DAMAGE_CAUSED_BY_S1,
            )
        } else {
            (
                sm_ids::SUMMONED_MONSTER_S_CRITICAL_HIT,
                sm_ids::THE_SUMMONED_MONSTER_GAVE_DAMAGE_OF_S1,
                sm_ids::THE_SUMMONED_MONSTER_RECEIVED_DAMAGE_OF_S2_CAUSED_BY_S1,
            )
        };
        let swing_of = |world: &World, oid: i32| {
            world
                .objects
                .get_component::<model::components::combat::AttackState>(&oid)
                .map_or(0, |s| s.swing_seq)
        };
        drain(&mut rx);

        let swing = swing_of(&world, summon);
        combat::attack::handle_attack_hit(&mut world, summon, FOE, 1, false, true, swing);
        let packets = drain(&mut rx);
        assert!(has_system_message(&packets, critical), "pet: {is_pet}");
        assert!(has_system_message(&packets, given), "pet: {is_pet}");

        combat::apply_attack_damage(&mut world, FOE, summon, 1.0, true, None);
        assert!(!has_system_message(&drain(&mut rx), taken), "poison");
        combat::apply_attack_damage(&mut world, FOE, summon, 1.0, false, None);
        assert!(has_system_message(&drain(&mut rx), taken), "pet: {is_pet}");
    }
}
