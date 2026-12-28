# Third CT_0 review: findings to fix

Review of branch `interlude-ct0` at `9682605d1`, 2026-12-28. **Ticked findings are fixed.** No regression was
found in the two fix commits of that morning (`7de4c1e54`, `9682605d1`).

How to read this list:

- **[test]**: reproduced by a throwaway test (see the appendix). **[read]**: found by comparing the Rust code
  with the CT_0 Java, not run.
- The "CT_0" lines say what the Java does. Any fix direction is a suggestion: if you know better how something
  should work, follow that, and record a deliberate difference in `docs/PURE_INTERLUDE.md`.
- `G/` = `crates/gameserver/src/`. `J/` = `java/org/l2jmobius/gameserver/` and `S/` = `dist/game/data/scripts/`,
  both in the L2J_Mobius_CT_0_Interlude checkout. Line numbers are those of `9682605d1`.
- Suggested order: 1 to 9 first (exploits, lost items, everyday play).

## Exploits and lost items

- [x] **1. Passive bonuses stack across subclass switches** [test]
  - Where: `G/game_loop/character/subclass.rs`, `set_active_class`.
  - Now: the skill book is swapped, but passives are not recomputed. The old class's passives stay on and the
    new class's are missing until something else recomputes them. Measured P. Def. bonus, with a +10 passive on
    the base class and +300 on the subclass: 10 on the fresh subclass (expected 0), 310 after learning the
    second (expected 300), 310 back on the base class (expected 10).
  - Watch out: `recompute_conditioned_passives` (`G/game_loop/stats/passive_skills.rs`) only drops passive buffs
    whose skill is still in the book. Calling it after the swap is therefore not enough: the old class's passives
    must be removed too.
  - CT_0: `Player.setActiveClass` removes every old skill before restoring the new class's.

- [x] **2. A subclass switch skips other CT_0 steps** [test for buffs and noble skills, read for the rest]
  - Where: same function.
  - Now: buffs carry over; noble skills are missing on the subclass; cubics carry over.
  - CT_0 `Player.setActiveClass`: stops effects and toggles (`stopAllEffectsExceptThoseThatLastThroughDeath`,
    `stopAllEffectsNotStayOnSubclassChange`, `stopAllToggles`), stops cubics, clears charges, unsummons the
    servitor, then `restoreSkills`, `rewardSkills`, `regiveTemporarySkills` (noble, hero, clan, item skills, death
    penalty) and `restoreEffects`. It keeps the reuse of hero and noble skills, and only caps HP/MP/CP to the
    new maximum.
  - To check at the same time: `set_level` refills HP/MP/CP when the new class has a higher level.

- [x] **3. Selling over 2,000,000,000 adena of items at once loses the excess** [read]
  - Where: `G/game_loop/commerce/shop.rs:593`, `handle_request_sell_item`.
  - Now: the items are removed, then the total is clamped to `MAX_ADENA`.
  - CT_0 `RequestSellItem`: prices the whole list first and refuses with
    `YOU_HAVE_EXCEEDED_YOUR_OUT_OF_POCKET_ADENA_LIMIT` if the total, or the total plus the adena held, passes
    the maximum. Nothing is removed.

- [x] **4. Multisells marked `noAugmented` take and destroy augmented weapons** [read]
  - Where: `G/data/multisell_data.rs` (attribute never read), `G/game_loop/commerce/multisell.rs:~487`.
    13 lists use it, for example 1006.
  - CT_0 `MultiSellChoose` and `PreparedListContainer`: skip augmented copies when listing, counting and taking
    ingredients.

- [x] **5. Augmented and shadow items can go into the clan warehouse** [read]
  - Where: `G/game_loop/commerce/warehouse.rs:541`, `depositable`; `G/db/commands/clans.rs:556`,
    `store_clan_warehouse`.
  - Now: this gets around `AltAllowAugmentTrade = False`. The clan warehouse save also never writes
    `item_augmentations`, so the augmentation is lost if the server restarts while the item is stored.
  - CT_0 `Item.isDepositable`: a non-private warehouse also refuses `!isTradeable()` and `isShadowItem()`.

- [x] **6. Blacksmiths craft without the recipe** [read]
  - Where: `G/game_loop/commerce/multisell.rs:406`, `if ing.maintain { continue; }`. 21 recipes in
    `multisell/1004.xml`.
  - CT_0 `MultiSellChoose`: always requires the ingredient, and consumes `count * amount` of it when
    `AltBlacksmithUseRecipes` is on (`True` in the shipped `Player.ini`; the Rust code never reads the key).

## Broken features

- [x] **7. Trainers and Adventurer Guildsmen say "I have nothing to say to you"** [test]
  - Where: `G/game_loop/combat/target.rs:843`, `load_chat_window_html`: no folder for the NPC types `Trainer`
    (`html/trainer/`) and `Adventurer` (`html/adventurer_guildsman/`).
  - Affects 140 trainers and 80 guildsmen that have their own page, including the "Learn skills" button.
    Tested with NPCs 30846 and 31729.

- [x] **8. The Harvester does nothing** [test: the item has no handler]
  - Where: item 5125, handler `Harvester`; `G/data/item_data/parse.rs:326` maps it to `ItemHandler::None`. Skill
    2098 appears to have no other source, so manor crops cannot be harvested. The `Harvesting` effect already
    exists in `G/game_loop/skills/effects/gathering.rs`.
  - CT_0: `S/handlers/items/Harvester.java` (manor allowed, target is a dead monster, then casts the item's skill).

- [x] **9. Golden Spice (6643) and Crystal Spice (6644) do nothing** [test: the items have no handler]
  - Where: handler `BeastSpice`, same `parse.rs` fallback. Beast Farm feeding
    (`G/scripts/feedable_beasts.rs`, skills 2188 and 2189) cannot be started.
  - CT_0: `S/handlers/items/BeastSpice.java` (target must be a `FeedableBeast`, else `INVALID_TARGET`).

- [ ] **10. The Festival of Darkness can open an arena twice** [test]
  - Where: `G/game_loop/seven_signs/festival/mod.rs`, `handle_step`. Only `FestivalStep::Run` checks
    `generation`; the `NobodyWaitOver` loop reschedules itself and survives `cancel_manager`.
  - Now: after a competition where nobody signed up, the next one (same server run) has two loops. Both open the
    arena, and the second overwrites `original_locations` with arena coordinates, so players are not sent home.
    From reading: the first arena's monsters are also left behind.
  - CT_0 `SevenSignsFestival` has the same flaw, so fixing it is a deliberate difference to record.

- [x] **11. Closing the enchant window blocks augmenting** [read]
  - Where: `G/game_loop/items/augment.rs:207`, `player_can_augment` refuses while an `EnchantRequest` exists.
  - Now: augmenting and removing an augmentation are refused until the player enchants something, uses the
    warehouse or relogs.
  - CT_0: checks `isEnchanting()`, but nothing ever sets that flag to true, so it never refuses here.

- [x] **12. Siege golems cannot attack flags in clan hall sieges** [read]
  - Where: `G/game_loop/servitor/ai.rs:323`, `is_door_or_siege_flag` looks only in `world.sieges`; hall flags are in
    `world.hall_sieges`. `attackable_siege_flag` in `G/game_loop/siege/battlefield.rs` checks both.
  - Affects the attack order and the Siege Hammer / cannon buttons (`G/game_loop/client/actions.rs`).

- [x] **13. Clicks on static objects are ignored** [test for thrones, read for maps and signboards]
  - Where: `G/game_loop/combat/target.rs:154`, `handle_action` has no branch for `StaticObj`.
  - Now: a throne cannot be selected, so a castle owner cannot sit on it. The 14 town maps and the arena
    signboards do not open; the `SHOW_TOWN_MAP` packet has an opcode but is never built.
  - The existing test `the_castle_owner_sits_on_the_throne` misses this because it sets the target directly.
  - CT_0: `S/handlers/actions/click/StaticObjectClick.java`.

- [x] **14. Some NPC buttons do nothing** [read]
  - Where: `G/game_loop/client/bypass.rs` has no handler for `questlist` (72 `adventurer_guildsman` pages) or
    `BuyShadowItem` (13 `merchant` pages).
  - CT_0: `S/handlers/bypass/npc/QuestList.java` (sends `ExShowQuestInfo`) and `BuyShadowItem.java` (page by level).
  - Also unhandled, but only in custom pages: `voice .x` (13 links under `mods/`) and `WithdrawSortedP` /
    `WithdrawSortedC`.

- [x] **15. Beast soulshots and spiritshots do nothing when used by hand** [read]
  - Where: `G/game_loop/items/etc_item.rs:58`. Its comment says Java does the same; that is wrong.
  - CT_0: `S/handlers/items/BeastSoulShot.java` charges the summon. `G/game_loop/servitor/shots.rs`, which charges on
    the summon's swing, was not reviewed.

## Smaller problems

- [x] **16. Some item restrictions are not applied** [test: the conditions are not loaded]
  - Where: `G/data/item_cond.rs:179`, `player_condition` skips `isNoble`, `academy` and `isPvpFlagged`.
  - Items: Noblesse Tiara (7694), the ten Clan Oath pieces (7850 to 7859), Mana Drug (726). The Clan Oath pieces
    that also have a race condition keep only that half.
  - CT_0: `ConditionPlayerIsNoble`, `ConditionPlayerAcademy` (academy member, or the item is already worn),
    `ConditionPlayerIsPvpFlagged`.

- [ ] **17. More items without a handler** [test, except 5555 and 8516 to 8519, which are read]
  - Charm of Courage (8515 to 8520, `CharmOfCourage`), World Map 1665 and Map: Elmore 1863 (`Maps`), Calculator
    4393 (`Calculator`), Token of Love 5555 (`SpecialXMas`). Same `parse.rs` fallback as 8.

- [x] **18. Pets cannot be renamed** [read]
  - Where: `REQUEST_CHANGE_PET_NAME` (0x89) is declared but never handled. CT_0:
    `J/network/clientpackets/RequestChangePetName.java`.

- [x] **19. Wrong message when a castle owner registers for their own siege** [read]
  - Where: `G/game_loop/siege/packets.rs:38`. It says a clan ally registered with the opponent.
  - CT_0: `THE_CLAN_THAT_OWNS_THE_CASTLE_IS_AUTOMATICALLY_REGISTERED_ON_THE_DEFENDING_SIDE`.

- [x] **20. Siege fame is announced as SP** [read] (the fame system was removed)
  - Where: `G/game_loop/siege/mod.rs:220`. The existing `siege_schedule_tests.rs:327` expects the wrong message, so
    it has to change too.
  - CT_0 `FameTask`: the text "You have acquired N reputation."

- [x] **21. Wrong message when servitor upkeep items run out** [read]
  - Where: `G/game_loop/servitor/lifetime.rs:178` sends message 1142 ("already exists nearby").
  - CT_0 `Servitor`: 1143,
    `SINCE_YOU_DO_NOT_HAVE_ENOUGH_ITEMS_TO_MAINTAIN_THE_SERVITOR_S_STAY_THE_SERVITOR_WILL_DISAPPEAR`.

- [x] **22. Skill effects with no matching code** [read, effect on players not checked]
  - `ClanGate` (skill 3632), `StaticDamage` (3260, 3262), `Debuff` (including 5143 to 5145), `Ride` (custom
    `mount_skills.xml`). Also `ChangeFishingMastery` (2274, the Fisherman's Potions), found later.
  - `Ride` is left without code: see "Skill data" in `docs/PURE_INTERLUDE.md`.

- [x] **23. Outdated doc** [read]
  - `docs/PURE_INTERLUDE.md` (karma section) says the festival-participant drop exemption is not ported. It is, at
    `G/game_loop/combat/death/rewards.rs:1114`.

## Already known, not counted above

Clan hall managers, auctioneers and doormen still use Classic scripts whose pages do not exist in CT_0, so clan hall
functions and auctions do not work. `docs/PURE_INTERLUDE.md` already lists this under "Engine follow-ups".

## Appendix: reproduction tests

Nine tests covering 1, 2, 7, 8, 9, 10, 13, 16 and 17. Each one **fails** at `9682605d1` and asserts the expected
behaviour, so it can become a regression test (rename it and drop the `println!`). To use them, save the block
below as `probes.patch` and run:

```sh
git apply probes.patch
cargo test -p gameserver --lib zz_probe -- --nocapture
```

```diff
diff --git a/crates/gameserver/src/game_loop/tests/mod.rs b/crates/gameserver/src/game_loop/tests/mod.rs
index bb40246c1..440ca0a2a 100644
--- a/crates/gameserver/src/game_loop/tests/mod.rs
+++ b/crates/gameserver/src/game_loop/tests/mod.rs
@@ -243,6 +243,7 @@ mod weight_tests;
 mod wyvern_tests;
 mod zone_kinds_tests;
 mod zones_tests;
+mod zz_probe_tests;
 
 /// The dist catalogues — see [`crate::data::dist`]. Re-exported here because
 /// nearly every user is a `game_loop::tests` module and `dist::skills()` reads
diff --git a/crates/gameserver/src/game_loop/tests/player_actions_tests.rs b/crates/gameserver/src/game_loop/tests/player_actions_tests.rs
index c220f8a32..a4685e881 100644
--- a/crates/gameserver/src/game_loop/tests/player_actions_tests.rs
+++ b/crates/gameserver/src/game_loop/tests/player_actions_tests.rs
@@ -367,3 +367,21 @@ fn the_manufacture_actions_open_their_book() {
     press(&mut world, 1, actions::action::GENERAL_MANUFACTURE);
     assert_eq!(flag(drain(&mut rx)), Some(1), "common book");
 }
+
+#[test]
+fn zz_probe_clicking_a_throne_selects_it() {
+    let (mut world, ..) = test_world();
+    let throne = gludio_throne(&mut world);
+    let mut rx = ingame_player(&mut world, 1, 7014, -18112, 108761 - 50, -2492);
+    drain(&mut rx);
+    let mut w = PacketWriter::new();
+    w.write_i32(throne);
+    w.write_i32(-18112);
+    w.write_i32(108711);
+    w.write_i32(-2492);
+    w.write_u8(0);
+    crate::game_loop::combat::target::handle_action(&mut world, 1, &w.into_bytes());
+    let t = crate::game_loop::combat::target::current(&world, 7014);
+    println!("PROBE throne click target: {t:?} (want {throne})");
+    assert_eq!(t, Some(throne));
+}
diff --git a/crates/gameserver/src/game_loop/tests/seven_signs_festival_tests.rs b/crates/gameserver/src/game_loop/tests/seven_signs_festival_tests.rs
index 9997533a5..c27288cce 100644
--- a/crates/gameserver/src/game_loop/tests/seven_signs_festival_tests.rs
+++ b/crates/gameserver/src/game_loop/tests/seven_signs_festival_tests.rs
@@ -672,3 +672,24 @@ fn festival_monsters_are_always_aggressive() {
     assert!(template.is_aggressive);
     assert!(!template.random_animation);
 }
+
+#[test]
+fn zz_probe_two_waiting_loops() {
+    let mut oracle = Oracle::new();
+    festival::start_manager(&mut oracle.world);
+    let old = oracle.world.festival.manager_generation;
+    oracle.step(FestivalStep::Run);
+    oracle.step(FestivalStep::SignUpOver); // nobody: loop A waits
+    festival::cancel_manager(&mut oracle.world); // the competition ends
+    festival::start_manager(&mut oracle.world); // two weeks later
+    oracle.step(FestivalStep::Run);
+    oracle.step(FestivalStep::SignUpOver); // nobody: loop B waits
+    oracle.sign_up();
+    festival::handle_step(&mut oracle.world, FestivalStep::NobodyWaitOver, old);
+    assert!(oracle.world.festival.initialized, "loop A of the cancelled manager still opens a festival");
+    let first = oracle.world.festival.arenas[&DAWN_ARENA_31].original_locations.clone();
+    oracle.step(FestivalStep::NobodyWaitOver);
+    let second = oracle.world.festival.arenas[&DAWN_ARENA_31].original_locations.clone();
+    println!("PROBE festival first={first:?}\nPROBE festival second={second:?}");
+    assert_eq!(first, second, "return locations overwritten by the second loop");
+}
diff --git a/crates/gameserver/src/game_loop/tests/subclass_tests.rs b/crates/gameserver/src/game_loop/tests/subclass_tests.rs
index 5bac4d2c6..cc0ee8cf2 100644
--- a/crates/gameserver/src/game_loop/tests/subclass_tests.rs
+++ b/crates/gameserver/src/game_loop/tests/subclass_tests.rs
@@ -681,3 +681,90 @@ fn modify_subclass_wipes_the_slot_and_replaces_it() {
     assert!(pl.subclasses.is_empty(), "the slot is gone even on failure");
     assert_eq!(pl.class_index, 0, "reverted to the base class");
 }
+
+#[test]
+fn zz_probe_switch_keeps_noble_skills() {
+    let (mut world, _db, _l) = sub_world();
+    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
+    world.data.skill_trees.set_noble_skills_for_test(vec![(1323, 1)]);
+    add_subclass(&mut world, PLAYER, 3).unwrap();
+    crate::game_loop::admin::hero::set_noble(&mut world, PLAYER, true);
+    assert!(knows(&world, 1323, PLAYER));
+    set_active_class(&mut world, PLAYER, 1);
+    println!("PROBE noble skill on the subclass: {}", knows(&world, 1323, PLAYER));
+    assert!(knows(&world, 1323, PLAYER));
+}
+
+#[test]
+fn zz_probe_switch_strips_buffs() {
+    use crate::model::skill::effects::SkillEffect;
+    let (mut world, _db, _l) = sub_world();
+    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
+    add_subclass(&mut world, PLAYER, 3).unwrap();
+    let skill = crate::model::skill::Skill {
+        id: 9700,
+        level: 1,
+        abnormal_time: 600,
+        abnormal_level: 1,
+        abnormal_type: "PROBE".to_string(),
+        activate_rate: -1,
+        effects: vec![SkillEffect::HealOverTime { power: 1.0, ticks: 5 }],
+        ..Default::default()
+    };
+    world.data.skill_data.insert_for_test(skill.clone());
+    crate::game_loop::skills::effects::apply_skill_effects(&mut world, PLAYER, PLAYER, &skill);
+    let has = |w: &World| {
+        w.objects
+            .get_component::<crate::model::components::skills::Buffs>(&PLAYER)
+            .is_some_and(|b| b.0.iter().any(|x| x.skill_id == 9700))
+    };
+    assert!(has(&world), "the buff landed");
+    set_active_class(&mut world, PLAYER, 1);
+    println!("PROBE buff kept on the subclass: {}", has(&world));
+    assert!(!has(&world));
+}
+
+#[test]
+fn zz_probe_switch_moves_passive_stats() {
+    use crate::model::components::stats::StatModifiers;
+    use crate::model::skill::effects::{SkillEffect, StatModifierEffect};
+    use crate::model::skill::target::OperateType;
+    use crate::model::stats::Stat;
+    let (mut world, _db, _l) = sub_world();
+    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
+    for (id, amount) in [(9801, 10.0), (9802, 300.0)] {
+        world.data.skill_data.insert_for_test(crate::model::skill::Skill {
+            id,
+            level: 3,
+            operate_type: OperateType::Passive,
+            effects: vec![SkillEffect::StatModifier(StatModifierEffect {
+                stat: Stat::PhysicalDefence,
+                amount,
+                ..Default::default()
+            })],
+            ..Default::default()
+        });
+    }
+    let recompute = crate::game_loop::stats::passive_skills::recompute_conditioned_passives;
+    let bonus = |w: &World| {
+        w.objects
+            .get_component::<StatModifiers>(&PLAYER)
+            .and_then(|m| m.add.get(&Stat::PhysicalDefence).copied())
+            .unwrap_or(0.0)
+    };
+    add_subclass(&mut world, PLAYER, 3).unwrap();
+    learn_by_hand(&mut world, 9801);
+    recompute(&mut world, PLAYER);
+    let base = bonus(&world);
+    set_active_class(&mut world, PLAYER, 1);
+    let sub_fresh = bonus(&world);
+    learn_by_hand(&mut world, 9802);
+    recompute(&mut world, PLAYER);
+    let sub_learned = bonus(&world);
+    set_active_class(&mut world, PLAYER, 0);
+    println!(
+        "PROBE passives: base={base} sub_fresh={sub_fresh} (want 0) sub_learned={sub_learned} (want 300) back_on_base={} (want 10)",
+        bonus(&world)
+    );
+    assert_eq!((sub_fresh, sub_learned, bonus(&world)), (0.0, 300.0, 10.0));
+}
diff --git a/crates/gameserver/src/game_loop/tests/zz_probe_tests.rs b/crates/gameserver/src/game_loop/tests/zz_probe_tests.rs
new file mode 100644
index 000000000..b9500f3a9
--- /dev/null
+++ b/crates/gameserver/src/game_loop/tests/zz_probe_tests.rs
@@ -0,0 +1,47 @@
+use super::*;
+use crate::data::dist;
+use crate::data::item_data::kinds::ItemHandler;
+
+fn page(type_name: &str, npc_id: i32) -> String {
+    let (mut world, ..) = test_world();
+    world.data.root = crate::data::DIST_GAME.to_string();
+    world.data.npc_data = dist::npcs_owned();
+    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
+    add_test_npc(&mut world, NPC_OID, npc_id, type_name, 70, 10, 0, 0);
+    drain(&mut rx);
+    crate::game_loop::combat::target::show_chat_window(&mut world, 1, NPC_OID, 0);
+    drain(&mut rx).iter().find_map(|p| decode_npc_html(p)).unwrap_or_default()
+}
+
+#[test]
+fn zz_probe_trainer_page() {
+    let p = page("Trainer", 30846);
+    println!("PROBE trainer: {p}");
+    assert!(p.contains("SkillList"));
+}
+#[test]
+fn zz_probe_adventurer_page() {
+    let p = page("Adventurer", 31729);
+    println!("PROBE adventurer: {p}");
+    assert!(p.contains("questlist"));
+}
+#[test]
+fn zz_probe_handlers() {
+    let items = dist::items_owned();
+    let dead: Vec<_> = [5125, 6643, 6644, 8515, 8520, 1665, 1863, 4393]
+        .into_iter()
+        .filter(|id| items.get(*id).unwrap().handler == ItemHandler::None)
+        .collect();
+    println!("PROBE dead handlers: {dead:?}");
+    assert!(dead.is_empty());
+}
+#[test]
+fn zz_probe_conditions() {
+    let items = dist::items_owned();
+    let open: Vec<_> = [726, 7694, 7850, 7851, 7854, 7857]
+        .into_iter()
+        .map(|id| (id, items.get(id).unwrap().pre_conditions.len()))
+        .collect();
+    println!("PROBE conditions: {open:?}");
+    assert!(open.iter().all(|(_, n)| *n > 0));
+}
```
