# HANDOFF — BattleCrab → pure Interlude (protocol 746)

Last updated: 2026-12-18 (after the datapack merge). Read this first when resuming (any account / session).

> Lives in git at `docs/pure-interlude/HANDOFF.md` on branch `pure-interlude`, with the agent briefs
> (`agent_common.md` = general rules for any agent, `quest_port_brief.md`; older finished ones: `audit_brief.md`,
> `test_fix_brief.md`) and the protocol tools (`tools/`: `extract.py`, `gen_tables.py`,
> `apply_renames.py`, `drop_arms.py`, `rm.py`, `inventory.py`, `ct0_protocol.json`). The `_work/` folder outside the
> repo is not needed (old `_work` paths in the finished briefs are historical).

> **To run the server locally (no Postgres; SQLite) and the test bot, see [`RUNNING.md`](RUNNING.md).**

## Session 2026-12-19 (Linux machine, /home/alo/git/lineage2/BattleCrab)
- CT_0 fishing (branch `ct0-fishing`, #8 done): cast/bite/fight/catch, fishing monsters
  (WarriorFishingBlock), skills 1312–1315 + fishingExpertise, Fisherman skill learns (FISHING type) and
  Fishing Championship (General.ini, `fishing_championship` table); Classic auto-fish, `FishingData` and
  `PremiumOnlyFishing` removed. Kept bugs and differences in `docs/PURE_INTERLUDE.md` "Fishing".
Merged into `pure-interlude` (each from an agent worktree branch, then verified: clippy clean,
`cargo nextest run --workspace` 3649 pass / 73 skipped at `b8250609e`):
- Karma/PvP `b8ee4fa80` (#7 done): Classic reputation → CT_0 karma (migration `m20261219_000001_ct0_karma`).
- Skill gaps `ecabbac42`: every learnable CT_0 skill handled except fishing 1312–1315; new Death Penalty system
  (skill 5076, Black Judge 30981). Not ported: CT_0 GetAgro (chance + faction + forced player attack).
- Actions + transformations `e5a6c4699`/`0fbb13cee` (#10 done, #14 RequestActionUse done, #17 mostly done):
  CT_0 RequestActionUse switch, PetSkillData loader, transformations removed, //playmovie, //settruehero removed.
- Combat formulas `4b5a9af78`: CT_0 Formulas/finalizers/rolls/timing (see ledger "Combat and stat formulas").
  Merge notes: B's VulnAsMultiplier dropped in favour of A's debuffVuln reader; B's shield-angle helpers
  dropped (A's `roll_shield` reads `ShieldDefenceAngle`); two target-cancel tests made deterministic (CT_0
  `calcProbability` has a +30−INT margin).
- Quest groundwork (Q1) `54be66cdf`/`22df06e4b`: framework at CT_0 parity, `quest_port_brief.md`,
  `quest_inventory.md/.tsv`, 7 reference ports (Q001 Q037 Q300 Q370 Q401 Q641 Q652).
**Decision (user):** port all CT_0 quests fresh, delete Classic quest ports; same later for AI/NPC scripts
(CT_0 `scripts/ai`). Next: quest batches 1–5 (see inventory), then AI/NPC scripts.
- Quest batch 1 (Q002–Q114, incl. 31 sagas) merged `1f9d8e4b7`: 3753 pass / 72 skipped. Open: CT_0 bug in Q021
  (`31328-05.htm` checks cond 6, Innocentin only offers it at cond 7 → Q021/Q022/Q023 uncompletable) kept
  faithful pending the user's decision.
- Batches 2–5 were interrupted by a crash; their untested drafts were DELETED 2026-12-19 at the user's
  request ("redo from CT_0 Java"). Remaining quest batches (inventory numbering) 2–5 start fresh from
  `pure-interlude`. Run them ONE at a time, medium effort, agents must not spawn sub-agents.
- History rewritten 2026-12-19 (commit author identity changed at the user's request, force-pushed;
  pre-rewrite tip kept locally as `refs/backup/pure-interlude-before-author-rewrite`).
- Newbie flag ported (`characters.newbie`, `AltNewCharAlwaysIsNewbie`, newbie-buffer gate). Known flaky
  (timing) tests seen once each: `effect_zone_tests::the_zone_fires_on_its_own_reuse_not_every_sweep`,
  `skills_tests::targeting::queued_skill_on_far_retarget_walks_into_range_after_cast`.
- Quest batch Q115–Q221 merged `6cb16c081` (all of Q115–Q171 + Q211–Q221 from CT_0): clippy clean,
  `cargo nextest run --workspace` 3790 pass / 71 skipped. 145/344 quests ported; inventory re-split the rest
  (new Batch 1 = Q222–Q263…). Open CT_0 bug kept faithful pending the user's decision: Q214 at cond 26, a
  player who already holds scripture chapters 1–3 + Poitan's notes gets `30612-02.htm`, whose button leads to
  `30612-04.htm` (needs cond 27, only set by `30612-01.htm`) → stuck. All agent worktrees removed.
- Quest batch Q222–Q263 merged `89eead54e` (26 quests incl. new Q241/Q242/Q246/Q247, Q255 Tutorial with its
  core events, `AltVillagesRepQuestReward`): clippy clean, 3814 pass / 70 skipped. 171/344 quests ported;
  inventory re-split the rest (new Batch 1 = Q264–Q336). Kept CT_0 bugs and the Q999/NewbieHelper gap are
  in `docs/PURE_INTERLUDE.md`. Classic `q00261::give_newbie_reward` goes with Q276's re-port.
- Classic quest cleanup (branch `quests-classic-cleanup`, user's request "start fresh"): every remaining
  Classic quest script deleted (79 Classic versions of CT_0 quests, 32 Classic-only Q10866/Q10993–Q11023,
  `alliance.rs`, `newbie_chain.rs`, `q00261::give_newbie_reward`) with their tests. Engine tests that used a
  deleted quest now use CT_0 Q154 (champion quest drop, party kill credit); the two `quest_window` tests
  are ignored until Q404 is re-ported. Q021's tests now take a lock (its Duke/Page statics raced under
  `cargo test`'s parallel threads). Inventory: 171 ported, 173 `new`, no `replace` left.
- First class change Q402–Q418 (branch `quests-q402-q418`): all 17 "Path to…" quests ported from CT_0,
  41 tests in `quests_tests/ct0_class_change.rs`; the two `quest_window` tests are back on (Q404).
  188/344 quests ported, 156 left. Kept CT_0 bugs (in `docs/PURE_INTERLUDE.md`): the second ending of
  Q414 (Tazeer), Q416 (Umos), Q417 (Yasheni) and Q418 (Obi–Hitchi) can never finish; the other ending
  of each works, so every first class can still be earned.
- Clan quests Q501–Q510 (branch `quests-q501-q510`): all 7 ported from CT_0, 15 tests in
  `quests_tests/ct0_clan.rs`. New `QuestCtx` helpers in `game_loop/quests/ctx_clan.rs` (clan level,
  clan-quest reputation, clan-wide quest copy/removal, NPC teleport, skill effects, abnormal check),
  a `DbCommand::InsertStartedQuestState` for offline members, and CT_0's `canReturnToSpawnPoint` on
  NPCs. Q504 waits on clan-hall sieges and Q505 on the Seven Signs (stubs with `TODO` markers).
  195/344 quests ported.
- Pet quests Q419–Q422 (branch `quests-q419-q422`): all 4 ported, 11 tests in
  `quests_tests/ct0_pets.rs`. Helpers in `game_loop/quests/ctx_pets.rs` (pet row hand-over to a new
  collar, live minions, summon npc id, PK setter) and `DbCommand::MovePetRow`. 199/344 ported.
- Village quests Q264–Q299 (branch `quests-q264-q299`): all 20 ported, 20 tests in
  `quests_tests/ct0_q264_q299.rs`. No new helpers. 219/344 ported.
- Hunting quests Q303–Q331 (branch `quests-q303-q331`): all 14 ported, 15 tests in
  `quests_tests/ct0_q303_q331.rs`. No new helpers. 233/344 ported.
- Long quests Q333–Q336 (branch `quests-q333-q336`): all 4 ported, 7 tests in
  `quests_tests/ct0_q333_q336.rs`. New helper
  `QuestCtx::random_party_member_memo_weighted` (Q336's own party pick, the
  killer counted twice). Q335 cannot be started in CT_0; on the user's word the port fixes it (create the state on talk, state numbers moved down one).
  237/344 ported.
- Quests Q337–Q347 (branch `quests-q337-q347`): all 8 ported (Q337, Q338,
  Q340, Q341, Q343, Q344, Q345, Q347), 8 tests in `quests_tests/ct0_q337_q347.rs`.
  No new helpers. Q347 cannot be finished in CT_0; fixed on the user's word (Brunon pays at cond 6). 245/344 ported.
- Quests Q348–Q362 (branch `quests-q348-q362`): all 13 ported (Q348, Q350–Q360,
  Q362), 12 tests in `quests_tests/ct0_q348_q362.rs`. Q350 is the full soul
  crystal quest again, with CT_0's party absorb types (one random member,
  33% each, whole party, last hit). New helpers:
  `QuestCtx::random_party_member_memo_holding` (Q348's fabric holder pick),
  `npc_is_absorbed`, `reset_absorbers`, `npc_name`,
  `within_party_range_of_player`. Q347 made finishable on the user's word.
  258/344 ported.
- Exploits closed on the user's word: Q362's reward link, Q420's hatching
  links and Q234's weapon exchange now check their quest step (CT_0 relies
  on Java accepting only bypasses from pages it served, which this port does
  not check).
- Quests Q330, Q363–Q379 (branch `quests-q363-q379`): all 17 ported (Q330,
  Q363–Q369, Q371–Q379), 13 tests in `quests_tests/ct0_q363_q379.rs`. New
  helper: `QuestCtx::is_affected_by_skill` (Q365's chest poison). Q367 charges
  its lamp on Catherok's spell (`spell_finished_npcs`). Q379 cannot be
  finished in CT_0 (wine at cond 1, kills set cond 2); fixed to cond 2. Q369
  kept as CT_0 has it (the 50-shard round never comes). 275/344 ported.
- Quests Q380–Q432 (branch `quests-q380-q432`): all 10 ported (Q380–Q386,
  Q426, Q431, Q432), 8 tests in `quests_tests/ct0_q380_q432.rs`. The bingo
  board of Q384 and Q386 is shared in `scripts/quest_bingo.rs`. New helper:
  `QuestCtx::random_party_member_started_weighted` (their killer-twice party
  pick). The quest registry now dispatches a kill once for an id a script
  lists twice (Q426's 21263). Q432 fixed (cond 2, like Q379); Q380's recipe
  link and Q383's chest check their step. 285/344 ported.
- Quests Q601–Q619 (branch `quests-q601-q619`): all 19 ported, 10 tests in
  `quests_tests/ct0_q601_q619.rs`. Each Ketra quest (Q605–Q610) and its
  Varka mirror (Q611–Q616) share one implementation in
  `scripts/ketra_varka_quests.rs`; the `qNNNNN` files hold one side's data.
  New `ctx_raid.rs` helpers for the quest-summoned raids (Daimon, Ashutar,
  Nastron): `global_i64`/`set_global` (GlobalVariablesManager),
  `wall_clock_ms`, `quest_raid_present`, `set_quest_raid_respawn`. 304/344
  ported.
- Quests Q620–Q661 and Q688 (branch `quests-q620-q688`): 37 ported, 15
  tests in `quests_tests/ct0_q620_q688.rs`. New engine pieces: a quest
  `on_enter_zone` hook (`QuestScript::enter_zones`, edge-triggered from
  `revalidate_zone` via `ZoneFlags::quest_zone`; Q636's Pagan mark),
  `active_quest_count`, `party_or_self`/`within_3d_of_npc`,
  `broadcast_npc_self_cast`, `clan_owns_hall`. Q655 waits for clan-hall
  sieges (`TODO(clanhall-siege)`). 341/344 ported.
- Quests Q662–Q663 (branch `quests-q662-q663`): Klump's and Wilbert's card
  games ported, 2 tests in `quests_tests/ct0_q662_q663.rs`. 343/344 ported.
- Q999 Tutorial (branch `quests-q999`): the tutorial's NPC half, plus CT_0
  `ai/others/NewbieHelper` and `NewbieTravelToken` replacing the Classic
  `newbie_guide.rs`. 4 tests in `quests_tests/ct0_q999.rs`. **All 344 CT_0
  quests ported.**
- AI/NPC scripts: inventory in `docs/pure-interlude/ai_inventory.md`
  (CT_0 script → BattleCrab status). First port: CT_0
  `VillageMaster/GuildMaster` (branch `npc-guild-master`), every village
  master's chat window and the subclass desk (`Script GuildMaster
  Subclass`); the Classic `npc_<oid>_Subclass` handler and its inline pages
  are gone. New data: `ClassListData` (`classList.xml` names) and
  `model::player_class` (CT_0 `PlayerClass` hierarchy).
- AI/NPC: Abercrombie, Asamah, Dorian, Kier, Selina, ClanTrader ported
  (tests in `quests_tests/ct0_ai_talkers.rs`; new `QuestCtx::
  set_other_quest_cond`, `send_sm_int`; Feature config gains the Clan
  Trader reputation keys). Intermittent under the parallel run, passing
  alone: `effect_zone_tests::the_zone_fires_on_its_own_reuse_not_every_sweep`,
  `confuse_tests::a_far_higher_level_target_is_never_confused`,
  `ct0_clan::q00501_full_proof` (seen once).
- AI/NPC: TownPets and OracleTeleport ported (OracleTeleport leaves out
  the Seven Signs dungeon flag). HuntingGroundsTeleport, GatekeeperSpirit,
  SevenSignsDungeonGuard and the NpcBuffers/CabaleBuffer need the Seven
  Signs system first.
- Olympiad: re-ported from CT_0 (`Olympiad.ini` keys, classed and
  non-classed lists, the 22 stadiums, the `OlympiadManager` NPC type,
  gate passes). What is still missing is listed in
  `docs/pure-interlude/olympiad_port.md` (stadium zone rules, skill and item
  restrictions on the port, `_match` hero fights, dualbox checks).
- AI/NPC: ClanMaster, AllianceMaster, KetraOrcSupport and
  VarkaSilenosSupport re-ported (branch `npc-clan-masters`). The clan and
  alliance commands are now events of the two scripts (`Script ClanMaster
  create_clan <name>`), not `npc_` verbs, and both serve CT_0's 90 village
  masters. CT_0 clan level prices (levels 6 to 8 cost reputation and
  members), siege skills (246, 247, 326 for nobles, 844/845 with a castle)
  and `SiegeClanMinLevel` 4. The Classic Clan Advent aura is gone.
  Teleport lists are plain links without client strings. Kept from CT_0: the
  Ketra/Varka teleporters open nothing at alliance levels 4 and 5, because
  the data only has `list1` and `list2`.
- AI/NPC: the castle staff re-ported (branch `npc-castle-staff`):
  CastleBlacksmith, CastleWarehouse, CastleMercenaryManager,
  CastleSiegeManager and CastleTeleporter in `scripts/castle_services.rs`.
  CT_0's `Doorman`/`CastleDoorman` types replace the Classic
  CastleDoorManager (`game_loop/npc/doorman.rs`, `html/doorman/`); a doorman
  only obeys links that are on its own page. Waiting on other systems: the
  siegable halls' doormen and siege managers, and the mercenary manager's
  Seven Signs pages (it sells at any time until the Seven Signs exist). Kept
  from CT_0: Aden and Rune show the common mercenary limit page.
- AI/NPC: CastleChamberlain re-ported (branch `npc-castle-chamberlain`),
  and with it what its pages change. The castle tax is the owner's rate
  (`castle.taxPercent`, 0 to 15 %), applied at midnight UTC, instead of
  Classic's rate per castle side; the `BuyTaxFor…`/`SellTaxFor…` keys are gone
  from `Feature.ini`. Rented functions are saved in `castle_functions`. A
  castle captured in a siege loses its reinforced doors, traps and functions,
  and every door is restored at siege start and end, not only broken ones.
  Unlike CT_0, a negative tax rate from a forged packet is ignored. Waiting on
  the Seven Signs: tax limit and prices by seal, the seal validation period and
  the Dawn tickets.
- Merchant prices as in CT_0 (branch `merchant-prices`): a shop adds the base
  tax of its town (`data/MerchantPriceConfig.xml`, 10 to 50 %) and the castle's
  rate. As in CT_0, a merchant outside a town uses the prices of the first town
  that touches its map tile, else those of Gludio Castle. A multisell only
  taxes its `isTaxIngredient` adena, in a town whose castle has an owner. A
  line that sold out during the purchase is refunded. Kept from CT_0: the
  mercenary managers show their tickets without the tax and charge it, and the
  refund of a ticket ignores `RateSiegeGuardsPrice` (it refunds too much if
  that rate is set below 1; it ships as 1).
- AI/NPC: SymbolMaker, TeleportWithCharm, Toma and WyvernManager re-ported
  (branch `npc-small-classic`). The symbol makers' Draw and Remove links work
  again. The plain Quest link no longer runs TeleportWithCharm (it used up the
  gatekeeper token) or NpcLocationInfo. Castle wyvern managers now give
  wyverns, because the Seal of Strife block needs the Seven Signs. With them
  come CT_0's siege rules for riders: during a siege only the castle's lord may
  mount a strider or get a wyvern, a GM may ride anything, and any other wyvern
  rider has 5 seconds to leave the battlefield. `AllowRideWyvernDuringSiege`
  is now False, as in CT_0. Not ported: the same forced dismount in no-landing
  zones (`NoLandingZone.onEnter`).
- AI/NPC: DayNightSpawns, NoRandomActivity, Servitors, SinEater and
  ValakasTeleporters re-ported (branch `npc-spawns-servitors`). The links to
  the Hall of Flames, the lair of Valakas and out of it work again, and Klein
  takes the Floating Stone. Kept from CT_0: a servitor killed in a duel of
  quest 230 costs crystals only while its master holds crystal 3371, and four
  of the six opponents take the crystals of another duel. Not ported: the
  30 seconds a player gets to enter the zone of Valakas (`BossZone`).
- AI/NPC: FeedableBeasts and PrimevalIsle re-ported (branch
  `npc-beasts-primeval`). A wild beast that grows now comes back later at its
  spawn (it was lost before), and taming one counts for quests 20 and 655.
  The Anesthesia Sprigant only casts in a fight,
  because its skill needs a target. New: `npc/cast.rs::do_cast`, with the
  target and range checks of CT_0's `doCast`.
- AI/NPC: FourSepulchers re-ported (branch `npc-four-sepulchers`). A party now
  enters between minute 55 and the full hour, and is sent to town at minute 50
  of the next hour. Before, it could enter at any time and had 60 minutes.
  New: `Npc::core_ai_disabled`
  (CT_0's `disableCoreAI`).
- AI/NPC: the bosses Core and Dr. Chaos re-ported (branch `npc-core-dr-chaos`).
  Core has its 17 minions (it had 3), brings back those that leave its room,
  and leaves two cubes that teleport out when it dies. A monster that a script
  or `//spawn` places now brings the "Privates" of its template, as in CT_0's
  `Spawn`, and minions no longer appear behind walls. `GrandBoss.ini` is
  CT_0's now: other respawn times for every grand boss. Its keys
  `*RecognizeHero` (except those of Antharas, Baium and Valakas) and `DisableRaidBoss*FromPlayers` are
  not read yet. Core and the golem are stored every five minutes and at
  shutdown; add a boss to `STORED_WHILE_ALIVE` in `grand_boss.rs` when it is
  re-ported, once it no longer respawns at its stored place.
- AI/NPC: the bosses Orfen, Queen Ant and Zaken re-ported (branch
  `npc-orfen-queen-ant-zaken`). Zaken had no script at all before. New hook for
  scripts: `faction_call_npcs` / `on_faction_call`. An NPC that is teleported
  now stops walking; before, it went on along its old path. A dead minion only
  brings back itself, not all the others that are missing.
  CT_0 bugs, kept:
  - Riba Iren never heals Orfen because she herself is wounded.
  - Zaken never comes to help his crew.
- CT_0 bugs fixed on purpose, at the user's request (branch
  `npc-fix-ct0-bugs`). Keep these differences when comparing with the Java:
  - Each of the Four Sepulchers can be played again (CT_0: once per server
    start).
  - Zaken's own teleport (skill 4222) moves him, and his spawn point with him.
  - Zaken's crew leaves when he dies.
  - Orfen's Raikel Leos return six minutes after they are killed.
  - A tamed beast eats one of its spice a minute and then stays 30 minutes
    instead of 6. It buffs, heals and recharges its owner, and weakens those
    who attack a healthy owner.
  - Queen Ant moves the players out of her nest when she appears (CT_0: the
    zone is disabled in the datapack, so it finds no players).
  Fixed in the port itself: a script now also hears of the end of a cast that
  has no cool time (`on_spell_finished`).
- AI/NPC: the boss Antharas re-ported (branch `npc-antharas`, 16 tests in
  `game_loop/tests/antharas_tests.rs`). He is 29019 now, not the Classic 29068.
  A player enters alone with a Portal Stone, and Antharas comes 20 minutes after
  the first one. Nobody escapes from his nest during the fight (no `/unstuck`,
  no escape skills). His `//grandboss` buttons work. A respawn timer older than
  the last death of a grand boss is now ignored.
  CT_0 bugs, kept:
  - After a fight that the raid gave up, he does not regenerate in the next one.
  - His tail and his curse hit those to the west of him on the map, not those
    behind him.
  Differences from CT_0:
  - A fight that is given up always sends him home (CT_0: only if he is in the
    nest).
  - When his target is out of range he does not walk up to cast. He chases, and
    chooses again at the next hit.
- AI/NPC: the boss Baium re-ported (branch `npc-baium`, 14 tests in
  `game_loop/tests/baium_tests.rs`). He now also turns against those he sees,
  healers first when he is weak, and against the archangels. The archangels
  attack him when no player is near. His `//grandboss` buttons work. Antharas
  and Baium share `npc/bosses/threats.rs`, which picks the target of their next
  skill.
  Differences from CT_0:
  - His death always counts. In CT_0 nothing happens when the killer stands
    outside the roof: no cube, no respawn time.
  - The fight begins even if the player who woke him logs out.
- AI/NPC: the boss Frintezza re-ported (branch `npc-frintezza`, 19 tests in
  `game_loop/tests/frintezza_tests.rs`). The Classic port ran him in an
  instance; CT_0 runs him in the world, in the zone of the tomb (12011). A
  command channel of 4 or 5 parties enters with the scroll, clears two rooms
  within 35 minutes, then fights Scarlet van Halisha while Frintezza plays his
  songs. A GM alone enters without a scroll. `GrandBoss.ini`'s Frintezza keys
  are read now. Engine changes: an invulnerable NPC (CT_0 `setInvul`) now
  keeps its health, though hits still count for hate and scripts; `Npc.looks`
  holds a script's weapon and size changes (CT_0 `setRHandId`,
  `setCollisionRadius`). CT_0 has three more waves for the first room that
  nothing starts; they are left out.
  Differences from CT_0 (the first two chosen by the user):
  - After a win, the tomb is cleaned and the players sent out after 15
    minutes. In CT_0 those timers hang on Scarlet, whose corpse is gone after
    7 seconds, so they never come: the hall stays as it is and the next
    Scarlet never changes form.
  - A group that runs out of time in the rooms no longer starts the boss scene
    3 minutes later in an empty hall, which in CT_0 keeps the tomb closed until
    a restart.
  - Scarlet's last form appears after the second change. Its timer hangs on
    no NPC: on the dying Scarlet, which is deleted at the same moment, it can be
    dropped.
  - After a restart the tomb opens again when Frintezza's time is over (the
    shared grand-boss timer), not by a script timer.
  - CT_0 watches Scarlet's last form for her death every 10 ms for 3 seconds;
    here every tick (100 ms).
  Kept from CT_0: the zone does not keep out players who were not let in
  (`BossZone` permissions are not ported).
- AI/NPC: the boss Sailren re-ported (branch `npc-sailren`, 10 tests in
  `game_loop/tests/sailren_tests.rs`). A party leader with a Gazkh brings the
  party (those within 1000 of the statue) into the nest; Velociraptors,
  Pterosaur, Tyrannosaurus and then Sailren follow, with CT_0's camera scene.
  A win locks the nest for one hour (global variable `SailrenRespawn`); 10
  minutes without an attack, or 53 minutes in all, send everyone to town and
  clear the nest. Differences from CT_0: none in play. The lock is read from
  the variable when someone asks to enter instead of being kept by a timer,
  because global variables arrive from the database after the scripts load.
  Kept from CT_0: kills and attacks by a player outside the nest do not count
  (a Sailren killed from outside leaves no cube and no lock); with nobody in
  the nest the 10-minute check stops and only the 53-minute limit ends the
  attempt; the bypass `Script Sailren TIME_OUT` ends a fight for anyone who
  can send it from the statue or cube.
- AI/NPC: the boss Valakas re-ported (branch `npc-valakas`, 13 tests in
  `game_loop/tests/valakas_tests.rs`). Between fights he waits invulnerable in
  a hidden place; the first player through the Heart of Volcano starts the
  wait (`ValakasWaitTime`), then he flies into the lair with CT_0's scene and
  fights with his skill AI (a target among the players and servitors he sees,
  Lava Skin, crowd skills when 20 players are near) and his regeneration.
  `ValakasRecognizeHero` is read now. The script is `scripts/valakas.rs`; the
  teleporter keeps its own entry count.
  Differences from CT_0:
  - The count of players let in (at most 200) starts again when Valakas comes
    back or gives up a fight. CT_0 never resets it, so after 200 entries the
    lair stays closed until a restart.
  - He follows a target out of reach by walking to where it stands, again at
    each skill tick, instead of CT_0's follow intention.
  Kept from CT_0: after a fight nobody finished he waits at his resting place,
  not invulnerable; like any monster he cannot cast while he walks, so a
  regeneration tick can pass without a cast.
- Events: the Race ported (branch `npc-race`, 9 tests in
  `game_loop/tests/race_tests.rs`). It did not exist before: the inventory
  row pointed at the Monster Race. A GM (`//event_start Race`) or the
  schedule in its `config.xml` (none in the dist) opens sign-up with a manager
  in Dion; five minutes later the players near him ride striders to a finish
  NPC at one of four places, and the first to talk to it mounted wins a
  reward. The event engine now knows two events, reads each one's schedule
  and passes `//event_bypass <name> <bypass>` (the Race's admin menu) on.
  Kept from CT_0: the fifth reward (Blessed Scroll of Escape) is never drawn;
  anyone mounted can finish, signed up or not; the started page's quit
  button names a script that does not exist (`eventmodRace`); sign-up stays
  open during the race. Different: a scheduled start with the custom NPC
  table off only logs (CT_0 throws on the missing GM).
- Events: TvT removed (branch `npc-remove-tvt`). It is an L2J custom event,
  not retail Interlude, and the user chose to drop it (2026-12-22); the Race
  stays, though it is custom too. Gone: the scripts, the TvT scheduled tasks,
  the event-manager state, the colosseum HQ zone tracking and the hooks on
  logout and death. The core checks that read `Player.isOnEvent()` and the
  event team stay, now in `game_loop/events/mod.rs`; nothing sets them.
  The CT_0 dist still ships the TvT html, its NPC (70010) and Ghost
  Walking (100000).
- Seven Signs, core (branch `seven-signs-core`, 19 tests in
  `game_loop/tests/seven_signs_tests.rs`): `model/seven_signs.rs` holds the
  state, `game_loop/seven_signs` runs it. The `seven_signs` and
  `seven_signs_status` rows load at boot; the period changes Monday 18:00 and
  15 minutes later (run at boot if one was missed), announce themselves,
  settle the seals (35% of the winner's members to claim, 10% to keep) and
  start a new cycle. The Seal of Strife gives The Victor / The Vanquished of
  War (5074/5075, max CP ±10%) during the seal validation, also at login.
  `RequestSSQStatus`, the record item (5707) and `ShowMiniMap`'s period byte
  are live. Saves: on every period change, every 30 minutes (status),
  with each player store (their row) and at shutdown. `Feature.ini` gains
  Different: times are UTC like the port's other schedules (CT_0 uses local
  time). Kept from CT_0: with the Seal of Strife unclaimed, every signed-up
  player online at the start of the seal validation gets The Vanquished of
  War until they log in again.
  CT_0's Seven Signs section (the priests read part of it, see below).
  The Festival of Darkness and the Dimensional Rift are below.
- Seven Signs, priests (branch `seven-signs-priests`, 23 tests in
  `game_loop/tests/seven_signs_priest_tests.rs`): `game_loop/seven_signs/
  priests.rs` ports `DawnPriest`/`DuskPriest` (landing page by side, period
  and winner; every `Chat` link reopens it) and `SignsPriest`'s
  `SevenSigns <n>` links: the record for 500 adena, joining (class transfer,
  competition only, 80% inventory, Dusk closed to castle owners, the Dawn fee
  of 50,000 adena or a Lord of the Manor's certificate from the second
  class without a castle), seal stones (one colour or all, red first, capped
  by `AltMaxPlayerContrib`), the winners' Ancient Adena reward and stone
  exchange, Mammon's Ancient Adena to adena, the hunting-ground teleport and
  the seal pages. `Feature.ini` keys read: `AltCastleForDawn/Dusk`,
  `AltMaxPlayerContrib`, `SevenSignsJoinDawnFee`,
  `SevenSignsManorsAgreementId`, `AltSevenSignsLazyUpdate`.
  Kept from CT_0: the Mammon NPCs (plain `SignsPriest`) answer as Dusk; the
  teleport trusts the coordinates and the price in the link; a reward under
  3 Ancient Adena is cleared and lost; stones turned in by a player who never
  signed up are destroyed and credited to no one. Where CT_0 throws (a
  colour page for an unknown stone type), nothing is shown.
- Seven Signs, event NPCs (branch `seven-signs-spawns`, 9 tests in
  `game_loop/tests/seven_signs_spawn_tests.rs`): `game_loop/auto_spawn.rs`
  ports CT_0 `AutoSpawnHandler` over the `random_spawn` tables (already
  seeded): every group is switched on at boot and spawns 30 seconds later,
  once, or every hour at a random place for the Merchant and Blacksmith of
  Mammon (gone a second before the next). `seven_signs/spawns.rs` ports
  `spawnSevenSignsNPC`, run at boot and each period change: in the results
  and the seal validation, Gnosis held by the winner brings the Blacksmith,
  orators and preachers; Avarice held by the winner brings the Merchant, the
  winner's crests and Lilith (Dawn) or Anakim (Dusk). Also the three Tantan
  NPCs of Q652 now appear. `seven_signs/npc_pages.rs` ports the Seven Signs
  cases of `Npc.showChatWindow`: the Mammon pages (`StrictSevenSigns`, False
  on the dist), the festival guides and witches, the Rift's Guardians of the
  Border, and `%festivalMins%` (counted since the festival slice).
  `MapRegion` keeps its `town` for the spawn announcement.
  Removed: BattleCrab's Classic Mammons (`scripts/mammons.rs` and the
  30-minute relocation in `npc/area.rs`, with Priest of Mammon 33511, not an
  Interlude NPC). `NPC.ini` `AnnounceMammonSpawn` is now CT_0's False.
  Different: a random spawn point taken by another NPC is retried as many
  times as there are points (CT_0 loops until it finds a free one).
  Kept from CT_0: a group switched off and on within the hour can lose its
  new NPCs to the old despawn timer; the marketeer rule switches on groups
  that do not exist (the marketeers are ordinary spawns); Lilith or Anakim
  killed stays dead until the next seal validation brings them back.
- Seven Signs, dungeons (branch `seven-signs-dungeons`, 12 tests in
  `game_loop/tests/seven_signs_dungeon_tests.rs`): `seven_signs/dungeons.rs`
  ports `DungeonGatekeeper` (`necro`/`cata` enter by the Avarice/Gnosis
  rules or `AltOpenNecropolis`/`AltOpenCatacumbs`, `exit`, `goto`; pages
  from `html/teleporter`), the `isIn7sDungeon` flag (new column
  `characters.isin7sdungeon`, migration `m20261222_000001`, saved with the
  player, cleared by a restart point), the login check, the period-change
  send-out (`teleLosingCabalFromDungeons`), the Seven Signs compass code
  and the summon refusal from inside a dungeon (Summon Friend, Mass
  Summon, the court magician's Clan Gate). OracleTeleport now sets and
  clears the flag. New scripts: `SevenSignsDungeonGuard` (110 dungeon
  monsters send away whoever may not be there, by their spawn's
  `SSQLoserTeleport`/`SSQTelPos*` parameters, now reachable through
  `npc::spawn_parameter`), `GatekeeperSpirit` (Lilith's and Anakim's rooms
  and their exit gatekeeper) and `HuntingGroundsTeleport` (the priests'
  hunting-ground lists, cheaper for the Gnosis voters who hold it). Q505's
  rift posts read the real Seven Signs. GatekeeperSpirit and
  HuntingGroundsTeleport have no tests of their own.
  Kept from CT_0: the period change into the competition sends out the
  players who *signed up* (and those with no row), with the "not signed"
  message; the gatekeeper sets the flag even when the teleport fails.
- Seven Signs, castles (branch `seven-signs-castles`, 15 tests in
  `seven_signs_castle_tests.rs`, `castle_treasury_tests.rs`,
  `wyvern_tests.rs`, `mercenary_tests.rs`, `others_scripts_tests.rs`):
  `seven_signs/castles.rs` holds what the Seal of Strife does to castles.
  Winning it caps every castle's tax and next tax (25% Dawn, 5% Dusk, 15%
  nobody; `validateTaxes`). Gates and walls take `AltDawn/DuskGatesP/MdefMult`
  (new `get_double` in the config parser). The chamberlain uses the tax
  limit, the seal owners in his report, door and trap prices x0.8 (Dawn) or
  x3 (Dusk), sells siege functions only in the seal validation
  (`chamberlain-26.html`) and sells Lord of the Manor's Certificates to a
  Dawn lord during the competition (`SevenSignsDawnTicket*`,
  `castle.ticketBuyCount`). The mercenary manager greets by the seal and
  hires only in the seal validation; a ticket is posted only in the seal
  validation and the seal decides which (`checkIsDawnPostingTicket`,
  `checkIsRookiePostingTicket`). A castle's wyvern manager refuses during
  the seal validation while Dusk holds the seal. `CanSummonSiegeGolem` is
  now CT_0's own condition (its INVALID_TARGET and castle-walls refusals and
  `checkSummonConditions`); `BuildCamp` keeps the old shared check. Siege
  dates move a week on when they would miss the seal validation
  (`isDateInSealValidPeriod`); for that the Seven Signs now load before the
  sieges at boot, as in CT_0's `GameServer`. New script `CabaleBuffer` (the
  Orator of Revelations and the Preacher of Doom).
  Kept from CT_0: CabaleBuffer means to stop after one blessing and one
  curse a pass but its `continue` skips the check, so it serves everyone in
  reach; it reads the effect level right after starting the cast, so the
  "strong" lines need the cast to land at once.
  Not ported: `SiegeCycle` (2 weeks) and `getMaxConcurrent` in
  `setNextSiegeDate` (the next weekly slot is still used, then moved to the
  seal validation); the `Wedding` voiced command's dungeon check (the
  wedding commands are a custom feature, not ported).
- Seven Signs, Festival of Darkness (branch `seven-signs-festival`, 18 tests
  in `seven_signs_festival_tests.rs`): `seven_signs/festival/` ports
  `SevenSignsFestival`, `FestivalGuide`, `FestivalMonster` and the
  `festival`/`festivaldesc` bypass handler. State in `model/festival.rs`
  (`world.festival`); the arena spawn tables in `festival/spawns.rs` are
  generated from the Java arrays. The manager's waits are scheduled steps
  (`ScheduledTask::FestivalStep`, fixed-rate like CT_0: the next run is a
  cycle after the last was due), monster respawns are
  `ScheduledTask::FestivalRespawn`. Records load with the Seven Signs rows
  and save to `seven_signs_festival` (`DbCommand::SaveSevenSignsFestival`)
  with the 30-minute save, at shutdown and on a new score. The `AltFestival*`
  and `FestivalOfDarknessWin` settings of `Feature.ini` are read.
  Hooked in: the period changes (start at the competition, stop and reward
  the best parties' clans at its end, reset at the new cycle), the Seven
  Signs record's festival page, `%festivalMins%`, logout and restart, party
  leave and disband, summoning, the restart point (revive in place), the PvE
  death drop and the exp loss /4, HP/MP regen falling off from the arena's
  centre, cursed-weapon drops, and `FestivalMonster` always aggressive.
  Kept from CT_0:
  - `getFestivalForPlayer` steps the level range twice a round and looks up
    Dusk one range ahead, so it finds Dawn parties of ranges 0, 2 and 4 and
    Dusk parties of 1 and 3 only. It is used by `updateParticipants` (a
    party member leaving or logging out) and by the regen modifier.
  - The guide's bonus link takes the player's share out of the bonus pool
    but never gives the Ancient Adena, and its pages `festival_0a/0b.htm` do
    not ship ("My Text is missing").
  - Paying the stones takes them before looking for the party, so a player
    without a party pays and signs up an empty level range.
  - A member leaving re-registers the party without them before the
    "fewer than 5" check looks for the leaver, so a party below five stays
    signed up.
  - A restart notifies the party twice ("removed from the upcoming
    festival" from `RequestRestart`, then again from `canLogout`).
  - The high-score page shows the month counted from 0.
  - A score record's member check for the bonus matches a name anywhere in
    the list, so a name inside another counts.
  Changed: CT_0 starts a second manager at the competition while the one
  started at boot keeps running; here starting the manager replaces the
  old one (two managers would run every festival step twice). The blank
  records of the current cycle are made at load when the database has
  none (CT_0 makes them only at a new cycle, so a fresh database could not
  record a score until then). The chat guides who shout the announcements
  are found by NPC id instead of CT_0's spawn listener.
- Seven Signs, Dimensional Rift (branch `seven-signs-rift`, 16 tests in
  `seven_signs_rift_tests.rs`): `seven_signs/rift.rs` ports
  `DimensionalRiftManager`, `DimensionalRift`, `DimensionalRiftRoom` and
  the `Rift` bypass handler (`EnterRift <area>`, `ChangeRiftRoom`,
  `ExitRift`, from any NPC). State in `model/rift.rs` (`world.rift`, one
  run per party id). The rooms load at boot from the seeded
  `dimensional_rift` table (`DbEvent::DimensionalRiftLoaded`), the monsters
  from `DimensionalRift.xml` (`data/dimensional_rift_data.rs`), each placed
  once at a random point of its room. Timers are `ScheduledTask::RiftTimer`
  (the room's monsters 10 seconds after entering, the jump after 8 to 10
  minutes, x1.5 in a boss room, and the earthquake 7 seconds before it) and
  `RiftRespawn` (a room monster comes back its delay after its corpse
  decays, until the room empties). `General.ini` gains CT_0's Dimension
  Rift section (`RiftMinPartySize` = 2 to `HeroCost`).
  Hooked in: a member joining, leaving or being dismissed and a disband send
  the party back to the waiting room; leaving and dismissing are refused in
  the rift, and so are invitations; a death counts against the next jump
  (all dead: back) until a revive inside a room; a login among the rooms
  starts in the waiting room; `RiftInvader` drops no cursed weapon.
  Kept from CT_0:
  - Going back to the waiting room ends Q635 at cond 1, so the rift posts'
    Q635 link no longer knows the necropolis the player came from
    (OracleTeleport's own `Return` still does).
  - The first room never counts as a boss room for the jump time; CT_0 sets
    the flag only on a jump.
  - A rift link used outside the rift, or a second entry, is cheating:
    `Cheater.htm`, and `DefaultPunish` (a kick) for a non-GM.
  - CT_0's list of members revived in the waiting room is never filled
    (`usedTeleport` has no caller), so nobody may leave the party during a
    run and every member, dead or not, moves at each jump. The list is not
    ported.
  - The fee check wants at least one fragment even when the fee is 0.
  Different: a member who disconnects is not moved (CT_0 moves only an
  online player; the login check places them). With no free room for a
  jump the party goes back (CT_0 would throw; one room always stays free).
  An unknown area in `EnterRift` does nothing after the party checks (CT_0
  throws).
- Clan-hall sieges, core (branch `clanhall-siege-core`, 18 tests in
  `hall_siege_tests.rs`): `game_loop/hall_siege/` ports `ClanHallSiegeEngine`,
  `SiegableHall` and `CHSiegeManager`; state in `model/hall_siege.rs`
  (`world.hall_sieges`, beside the castle `world.sieges`; ownership stays on
  `world.clan_halls`). The halls load at boot from `siegable_clanhall`,
  `clanhall_siege_attackers` and `clanhall_siege_guards`
  (`DbEvent::HallSiegesLoaded`); `ConquerableHallSiege.ini` is read
  (`config/conquerable_hall_siege.rs`); `clan_hall_siege.xml` and
  `clan_hall_hq.xml` now load. The siege runs in three steps
  (`ScheduledTask::HallSiege`): `PrepareOwner` (the owner turns attacker and
  loses the hall, the hall is emptied, registration closes), `Start` (doors
  closed and mended, guards spawned, attackers get siege state 1, the
  battlefield turns into a combat zone) and `End` (the top clan wins if the
  boss died, otherwise a draw; the next date comes from the schedule
  config). Ported halls: Devastated Castle (Gustav), Fortress of Resistance
  (Bloody Lord Nurka, every clan's damage counts, no registration needed),
  Fortress of the Dead (Lidia, starts only at night) in
  `scripts/conquerable_halls.rs`. Hooked in: `RequestJoinSiege` and
  `RequestSiegeAttackerList` for hall ids, the headquarters (`BuildCamp`,
  placement in the hall's `HqZone`, one per clan), restart at headquarters,
  hall doors attackable only by attackers during the battle, the siege
  manager, castle doormen and wyvern manager of the two castle-like halls,
  PvP/siege-zone checks (`active_siege_field_at`: castle or hall), login
  (siege state for an attacker's member), a disbanded clan, and castle
  registration (a hall siege on the same weekday counts). A siege zone's
  `ZoneKind::Siege` flag is now set only while its battle runs, for castles
  too (CT_0 `SiegeZone.onEnter`); before, it was set by the geometry alone.
  Kept from CT_0:
  - The "registration has ended" message shows the script's name
    (`DevastatedCastle`), not the hall's.
  - A siege cancelled for lack of attackers schedules the next
    `PrepareOwner` with the next date as a delay (decades), and the hall
    stays waiting for battle, registration closed, until a restart.
  - Fortress of Resistance never clears Nurka's damage table between
    sieges, and spawns a new Nurka at each start; a Nurka killed outside a
    siege respawns in 3 hours.
  - The start does not set the siege side, so the hall's crown and fame
    checks see only members who log in during the battle.
  - The death window offers the headquarters to any registered attacker
    near the hall, siege or not; a restart there without a flag does nothing,
    and with a flag it goes to town (CT_0's `SIEGEFLAG` handles castles only).
  Different: the hall guards use the generic aggro with CT_0's `Defender`
  rule instead of CT_0's 3-second `checkGuardsAggro` task; the attacker list
  is saved on every change (CT_0 at the siege's end and on shutdown); flags
  are removed at the end; dates are computed in UTC. Castle fix found on the
  way: the restart type for headquarters is 3 (it was 4, a Classic
  leftover), and a castle headquarters restart without a flag now does
  nothing, as in CT_0.
- Clan halls: the flag wars ported (branch `clanhall-flagwar`, 12 tests in
  `game_loop/tests/hall_flag_war_tests.rs`). Bandit Stronghold (35) and Wild
  Beast Reserve (63) share `game_loop/hall_siege/flag_war.rs`; the two scripts
  are `FlagWarScript` in `scripts/conquerable_halls.rs`. Registration at the
  messenger (Q504's or Q655's trophy, or 200 000 adena), warrior choice,
  18-member rosters, the owner put on the list, the two rounds, flags that
  respawn, the six hall teleporters (`clanhall_teleport.xml` zones, now
  loaded), the restart inside the hall without a flag (`getInnerSpawnLoc`,
  challenger points from `clan_hall.xml`), and the `siegable_hall_flagwar_*`
  tables. Q504 and Q655 read the real hall state; the census entry
  `clanhall-siege` is gone.
  Different from CT_0, on the user's decision: CT_0 never turns its first
  round on, so every challenger would share one post and the first warrior
  killed would end the siege with an arbitrary winner (the last kill throws).
  The port runs the rounds as the script means them.
  Kept from CT_0: fewer than two clans cancel the battle without scheduling
  the next one, so the hall waits for battle until a restart; Wild Beast
  Reserve's registration window is the hour before registration closes;
  members a leader did not list lose their siege side at the start.
  Not ported: the warrior's clan crest (NpcInfo carries none).
- Clan halls: Rainbow Springs Château and `AdminCHSiege` ported (branch
  `clanhall-rainbow-springs`, 12 tests in
  `game_loop/tests/hall_rainbow_springs_tests.rs`). The game is
  `game_loop/hall_siege/rainbow_springs.rs`, the messenger, coordinator and
  yetis `scripts/rainbow_springs_chateau.rs`. Registration with every War
  Decree the leader holds (`rainbowsprings_attacker_list`, now loaded and
  written), the refund of half, the selection of the owner and the three
  clans with the most decrees, the arenas (gourds, yetis that call a word
  every five minutes, sweeper yetis, ten treasure boxes and two mimics
  refilled every minute), the coordinator's party checks and the trip into
  the arena, letters dropped by broken boxes, words traded for Hot Spring
  items, the four items used on the yeti (`onSkillSee`), the gourd that wins
  the hall, the 58-minute draw and the trip home two minutes after the end.
  New timers `ScheduledTask::RainbowSpringsChests`, `RainbowSpringsWord`,
  `RainbowSpringsArenaExit` and `HallSiegeStep::FinishGame`. `//chsiege_*`
  (CT_0 `AdminCHSiege`) is `game_loop/admin/ch_siege.rs` on
  `html/admin/siegablehall.htm`. All six conquerable halls now have their
  script.
  Kept from CT_0 (details in PURE_INTERLUDE "Clan-hall sieges"): the owner
  loses the hall at the end even in a draw; the hall's status never becomes
  "running" (so `//chsiege_endsSiege` always refuses it); a game with fewer
  than two clans schedules nothing after; the decrees and the selected clans
  stay in memory after the game; "Cancel" only deletes the saved row and the
  refund is a separate step; only the last yeti's word task stops at the
  end, and all yetis call at once so only the last word counts; TRITON wants
  an O it does not take; Water does nothing with two clans and with more
  moves one gourd onto another and forgets the other (left standing after
  the game); Sulfur does nothing; a box broken by an outsider stays counted; the
  fourth yeti stands 1000 off its arena; `//chsiege_setSiegeDate` refuses
  January, gives March 28 days and refuses hour 0.
  Different: CT_0 never forgets a deleted yeti, so no game after the first
  since a restart has yetis (always a draw); the port forgets them (for the
  user to confirm). The decree list is no longer read from or written to
  `clanhall_siege_attackers` (CT_0 writes it at shutdown, never reads it).
  `//chsiege_startSiege` drops the pending `PrepareOwner` timer (CT_0 lets
  it fire later). Dates are UTC.
  Note: treasure boxes 35594/35595 are `Folk` in CT_0's data, so with this
  dist's `AltAttackableNpcs = False` only the mimic 35593 can be broken for
  letters.
- AI/NPC: ClassMaster ported (branch `npc-classmaster`, 14 tests in
  `game_loop/tests/class_master_tests.rs`). Mr. Cat (31756) changes classes,
  grants noblesse, teaches every skill of the level and raises clan levels,
  all switched by `config/ClassMaster.xml` (`data/class_master_data.rs`).
  That file is CT_0's now: the class master is off, as CT_0 ships it
  (BattleCrab's Classic file had it on, but nothing read it). New script
  hooks: `on_level_changed`, `on_profession_change` (class transfer and
  subclass switch) and `on_player_bypass` (every `RequestBypassToServer`
  and tutorial bypass press, after its own handling). A tutorial bypass
  `Script <Name> <event>` now runs at the last folk NPC in reach, as CT_0's
  `ScriptLink` does.
  Kept from CT_0:
  - The bypass listener runs every `Script ClassMaster …` click a second
    time without an NPC. Most events then do nothing or show a second page
    ("already noble", "already changed"), but `clanlevelup` raises the clan
    two levels per click (one if it is at 7).
  - `setclass <class> <option>` does not check that the option applies to
    the player, and a missing option means a free change: a hand-made
    bypass skips the payment (in CT_0 through the tutorial bypass, which is
    not validated). Matters only when the class master is turned on.
  - "Learn all skills" sends no skill list.
- AI/NPC: HealerTrainer ported (branch `npc-healer-trainer`, 3 tests in
  `game_loop/tests/healer_trainer_tests.rs`). The 42 priests who teach
  healers open with their own page and its skill-transfer links; as in
  CT_0 there is never a transfer skill to learn or cleanse (the pages say
  so, the cleansing first asks for `FeeDeleteTransferSkills`, now read).
- AI/NPC: ManorManager ported (branch `npc-manor-manager`, 3 tests in
  `game_loop/tests/manor_manager_tests.rs`): the town Manor Managers' chat
  window (the castle lord's own page, help pages, the default page when
  `AllowManor` is off). Their manor buttons were already CT_0's in
  `game_loop/manor`. `QuestCtx::get_htm` now reads a `data/…` name from
  the datapack root, as Java's `getHtm` does. Kept from CT_0: with the
  manor off the page shows `%npcname%` unfilled; the listener's extra id
  36456 is left out (no such NPC in CT_0).
- AI/NPC: CastleCourtMagician ported (branch `npc-castle-court-magician`,
  4 tests in `game_loop/tests/castle_court_magician_tests.rs`). For the
  owning clan: the epaulette-for-talisman trade, the (empty) squad skill
  page, and the Clan Gate teleport to the leader with CT_0's summon checks.
  Kept from CT_0: the datapack has no Knight's Epaulette (9912) nor any
  talisman, so the trade always answers "not enough epaulettes"; the
  inventory-full check compares the item count with the limit exactly.
- AI/NPC: SiegeGuards ported (branch `npc-siege-guards`, 3 tests in
  `game_loop/tests/siege_guards_tests.rs`). Castle guards and mercenaries
  never stroll, only sword and pole fighters leave their post (the others
  are immobilized; NPC templates now keep their `<attack type>`), and a
  three-second check per castle makes each idle guard hate (999) the first
  playable it sees in its aggro range that is not a defender of its castle.
  A defender of another castle who hits a guard gets no hate. This replaces
  BattleCrab's Classic `SiegeGuardAI` scan in `npc/ai/think.rs`.
  Different from CT_0: the guards of a castle are found by their script
  value instead of a list, and the siege's own despawn
  (`siege::end_siege`) stands in for the script's `ON_CASTLE_SIEGE_FINISH`
  cleanup. Not ported: CT_0's `Defender` instance class (its
  `isAutoAttackable`, `addDamageHate` and heal-the-weakest `useMagic`);
  BattleCrab keeps its own `attackable_siege_guard`.
- AI/NPC: Rooney ported (branch `npc-rooney`, 1 test in
  `game_loop/tests/rooney_tests.rs`). The Blacksmith of Wind (quest 617)
  spawns at boot at one of 39 places in the Forge of the Gods; once he sees
  a player he says "Welcome!", grumbles once a minute for four minutes, then
  teleports to another random place (possibly the same one, as in CT_0) and
  waits for the next player. Nothing to replace: BattleCrab had no Rooney
  spawn before, so quest 617's last step could not be reached.
- AI/NPC: Rafforty ported (branch `npc-rafforty`, 2 tests in
  `game_loop/tests/rafforty_tests.rs`). His chat window (32020.html) and
  the necklace + bottle for blessed necklace trade. Kept from CT_0: the
  trade items (16025-16027) and its pages (32020-01 to -08) do not exist
  on this dist, so only the chat window is ever seen.
- AI/NPC: Vervato ported (branch `npc-vervato`, 2 tests in
  `game_loop/tests/vervato_tests.rs`). For 200,000 adena he casts Corpse
  Revival (5121) and teleports the payer's dead, online party members who
  are outside instances and in his map region to his hut; the payer gets
  32104-04.html three seconds later. One summoning at a time (the script
  value holds the payer). Kept from CT_0: skill 5121 has no hit time, so
  the bodies move on the next tick; the payer's own body counts too, and a
  dead member of a party the payer left after paying is not moved.
- AI/NPC: Venom ported (branch `npc-venom`, 5 tests in
  `game_loop/tests/venom_tests.rs`). Massymore (35506) teleports players
  into the prison in the 24 hours before Rune's siege; during the siege
  Venom casts Venom Teleport / Range Teleport on attackers (sending them to
  one of the places around the castle), takes the throne once at most one
  control tower stands and is brought back if he leaves the siege zone;
  killed outside a siege he leaves a Teleportation Cubic for two minutes;
  `VenomStatus` (global variable) keeps him and Massymore away until the
  siege ends. New engine pieces: `QuestScript::siege_castles` with
  `on_castle_siege_start` / `on_castle_siege_finish` (fired at the end of
  `siege::start_siege` / `end_siege`), and `onSpawn` now runs after the NPC
  is in `npcs_by_id`, so a script can delete it there.
  Different from CT_0 (content lock): on CT_0 nothing ever spawns Venom —
  his spawn line is commented out "spawned by the Venom script", but the
  script only spawns him in `changeLocation(PRISON)`, which runs only for a
  living Venom. Here he spawns in the dungeon at boot (and deletes himself
  if `VenomStatus` is DEAD), and the siege end marks him alive first and
  then always brings him back, spawning a new one if he is dead.
  Kept from CT_0: Range Teleport measures the 250 range to the marked
  players from where the main target has just landed, so it rarely takes
  anyone along; the last of the 12 teleport places is never picked
  (`getRandom(11)`); while `VenomStatus` is DEAD Massymore deletes himself
  on every respawn. Not ported: `disableSkill`/`enableSkill` of 4995/4996
  (the script only casts them during a siege anyway) and `isTeleporting`.
- AI/NPC: MonasteryOfSilence ported (branch `npc-monastery-of-silence`, 4
  tests in `game_loop/tests/monastery_of_silence_tests.rs`). The old
  `scripts/mod.rs` comment calling it dead content was wrong: its seven
  monks (22124-22127, 22129, 22134, 22135) spawn in
  `spawns/Goddard/MonasteryOfSilence.xml`. The monks hate only players
  holding a weapon (`onNpcHate`); a brother who sees or spawns next to an
  armed player says "You cannot carry a weapon without authorization!" and
  attacks with 999 hate, the Solina Brother and Silent Seeker (and on spawn
  the Silent Brother) casting Decrease Speed (4589 lv 8) first; the two
  guardians answer a GetAgro skill aimed at them with the caster's name and
  999 hate. Kept from CT_0: the Silent Brother slows first only on spawn.
  Different: CT_0's "NPC has a target" is read as "casting or hating
  someone", since BattleCrab NPCs keep no target.
- AI/NPC: IceQueensCastle ported (branch `npc-ice-queens-castle`, 4 tests
  in `game_loop/tests/ice_queens_castle_tests.rs`). Freya's Steward (32029)
  lets one party in at a time: its leader must ask, every member pays 10
  Silver Hemocytes, the leader gets 3 Petrification Scrolls; two minutes
  later the ice barriers close, the five `schuttgart13_mb2314_0Xm1` spawn
  groups fill the garden and the members within 1000 of the Steward are
  sent to its entrance (a party that grew since paying is refused). Kills
  apply the CT_0 effects (Resist Cold from the Garden Sculpture to the
  party, Sirra's weaknesses, Page Weakness on Sirra's Pages); the garden
  opens again when Sirra dies or 34.5 minutes after she spawns. New engine
  helpers: `spawn_scripts::spawn_group_named` / `despawn_group_named`
  (`SpawnGroup.spawnAll` / `despawnAll` by name). Kept from CT_0: the
  Garden Sculpture is moved to its post when the gates close and never
  moved back; the hemocyte check names the first member short of them.
- AI/NPC: AndreasVanHalter ported (branch `npc-andreas-van-halter`, 3
  tests in `game_loop/tests/andreas_van_halter_tests.rs`). High Priestess
  van Halter (29062) waits behind the closed altar doors; the 16th kill of
  a balcony royal guard while she is dormant closes the balcony doors,
  opens the altar doors, spawns the four Altar Gatekeepers and the Ritual
  Offering, and three seconds later plays the ritual cinematic (she casts
  Curse Poison 1168 lv 7 on the offering, stands immobilized, BS04_A sound,
  five SpecialCamera shots) before the fight. Five hours without an attack
  reset the raid (she returns to her spawn point, the ritual NPCs go, the
  doors swap back); her death clears the altar. If she is dragged below the
  altar floor or next to an altar door she is teleported back. New packet
  helper `play_sound_of_type_at` (CT_0 sends sound type 0 here). Kept from
  CT_0: the offering is set to 0 HP without dying, and the 11-argument
  `SpecialCamera` writes its range argument as the duration.
- AI/NPC: ImperialTombRooms ported (branch `npc-imperial-tomb-rooms`, 4
  tests in `game_loop/tests/imperial_tomb_rooms_tests.rs`). The Imperial
  Tomb rooms refill by their `godard14_<room>_<maker>` spawn groups: rooms
  05-08 fill their second maker when the unique Soldier Scarab dies; in
  rooms 09-11 each death fills one of the three makers at random after the
  dead one's maker delay (60/45/35 s); in rooms 12-14 the first maker
  refills seven times (40 s) before the elite second maker, whose deaths
  start the seven again; in rooms 18-20 the first maker is despawned when
  the Seer of Blood spawns and filled when it dies. It does not touch
  `scripts/frintezza.rs` (Frintezza's lair has its own spawns). New engine
  pieces: `spawn_scripts::fill_group_named`, `group_name_of`,
  `spawn_name_of`, and `World::stopped_spawn_groups` — a group despawned by
  a script drops its pending respawns until it is filled again (Java's
  `stopRespawn`), so the Seer rooms' mobs do not walk back in.
- AI/NPC: NpcBuffers ported (branch `npc-buffers-turek-enchant`, 5 tests
  in `game_loop/tests/npc_buffers_tests.rs`). The NPCs a player summons that
  keep putting a skill on the creatures around them: the Special Christmas
  Tree (13007, Special Tree Recovery Bonus to friends every 10 s, nothing in
  a peace zone) and the nine `EffectPoint` totems 13018-13026 (Maximum
  Defense, Anti-Music, Day of Doom, Anti-Summoning Field…, every 2 or 5 s).
  Each run applies the skill with no cast to the creatures within its
  affect range: friends are the summoner and players or summons sharing
  their party, command channel, clan, alliance or siege side; enemies are
  monsters, a tamed beast of an enemy, and flagged, chaotic, clan-war or
  arena players (hitting a player or summon flags the summoner). A buffer
  without a player summoner stops. New `QuestCtx` relation helpers in
  `game_loop/quests/ctx_relations.rs` (`in_party_with`,
  `in_command_channel_with`, `in_clan_with`, `in_ally_with`,
  `on_same_siege_side_with`, `at_war_with`, `is_pvp_flagged`,
  `in_pvp_zone`, `update_pvp_status_against`). Nothing to replace: there
  was no Classic NpcBuffers. Kept from CT_0: the xml's `initialDelay` is
  never read (Java reads `skillInitDelay`), so the first application comes
  at once; the totems are `EffectPoint`s too, so their `union_skill` cast
  (`game_loop/skills/effect_point.rs`) and this script both put the same
  skill on, each at its own rate; the skill lands with the target as its
  own caster. Different: `NpcBuffersData.xml` is compiled in
  (`NPC_BUFFERS`, a test checks it against the dist file); a tamed beast
  with no owner counts as no enemy (Java throws there and the buffer stops).
- AI/NPC: TurekOrcs ported (branch `npc-buffers-turek-enchant`, 4 tests in
  `game_loop/tests/turek_orcs_tests.rs`). A Turek orc hit again between 30
  and 50 % HP by a player above 25 % HP has a 10 % chance to shout, run to
  its flee point (`fleeX`/`fleeY`/`fleeZ` parameters) with its core AI off,
  warn the Turek orcs within 400 there (they attack the player with 99,999
  hate) and, 15 s later if healed above 70 % and not fighting, walk home.
  New engine pieces: the script hooks `move_finished_npcs` /
  `on_move_finished` (fired on an NPC's arrival in
  `visibility::movement_tick`, not while casting) and `event_received_npcs` /
  `on_event_received` with `QuestCtx::broadcast_event`
  (`quests::dispatch::broadcast_event`, CT_0 `Npc.broadcastEvent`); NPC AI
  helpers in `game_loop/quests/ctx_npc_ai.rs` (`disable_core_ai`,
  `return_home`, `stays_in_spawn_loc`, `add_damage_hate`,
  `set_npc_attack_intention`, `npc_is_attacking`, `has_npc_var`,
  `remove_npc_var`, `npc_has_param`). `disableCoreAI` now also keeps a hit
  from turning the NPC on its attacker (CT_0 `AttackableAI.onEvtAttacked`:
  hate and running still apply), in `combat/damage.rs`. Kept from CT_0: no
  template or spawn of the datapack sets the flee parameters, so the orcs
  never flee and the script only marks the first hit. Different: the flee
  point is read from the template parameters only (BattleCrab keeps no
  per-spawn NPC parameters); the script events run at once, where Java
  queues them (`notifyEventAsync`).
- Skills: the three enchant-skill follow-ups ported (branch
  `npc-buffers-turek-enchant`; 11 tests in
  `game_loop/tests/skill_trainer_tests.rs`, 2 more in
  `skill_enchant_tests.rs`). (1) The class-skill trainer: the `SkillList`
  bypass ("Learn skills" on every trainer page) did nothing; it now opens
  CT_0's `Folk.showSkillList` window (new `game_loop/skills/trainer.rs`):
  the no-teach page unless the trainer teaches the class (`canTeach`), the
  `AcquireSkillList`, or "come back at level N" / "no other skills"
  (`getMinLevelForNewSkill`). `RequestAcquireSkillInfo` and
  `RequestAcquireSkill` now go through the last folk NPC within reach (GMs:
  anywhere), learn from the learning class's tree (`LearningClass`
  component, set by the window, cleared on a subclass switch), and the info
  needs a trainer of that class. A learn sends "You have earned S1", the
  skill list and the refreshed window, as CT_0 `giveSkill` does. (2)
  `AltGameSkillLearn` (new `Character.ini` key, CT_0 default False): the
  bypass without a class opens CT_0's class picker, `SkillList <classId>`
  lists another class's skills at twice the SP (three times between fighter
  and mystic), and `RequestExEnchantSkill` lets a step the character cannot
  take go ahead with Java's placeholder costs (10M SP, 100k XP, rate 0)
  instead of kicking. (3) Passive stats follow the enchant sub-level: the
  stat pipeline (`conditioned_passive_buffs`, login and recompute) reads
  the enchanted instance, and an enchant recomputes them (Boost HP 211 and
  Blunt Mastery 205 are the enchantable passives). Different from CT_0
  (the user's decision, 2026-12-22): `RequestAcquireSkill` keeps a
  previous-level check, so a forged request can neither skip levels nor
  learn a lower level over a higher or enchanted one (CT_0 has no check).
  Kept from CT_0: the `AltGameSkillLearn` enchant failure resets the skill to
  level 1 (the placeholder base level), and a request for a plain level
  leaves the skill alone but moves the shortcuts to that level; the
  picker's text, its double space and "mageskills" included; a learned skill
  sends no `AcquireSkillDone` (commented out in CT_0). Different: Java's
  "my class list is empty" page is unreachable (it sits behind `canTeach`)
  and is left out; a picker or enchant request on a skill or class that does
  not exist stops where Java throws.
- Clan wars (backlog #12, branch `ct0-clan-wars`, 8 tests in
  `game_loop/tests/clan_war_ct0_tests.rs`, 1 in
  `crates/migration/tests/ct0_clan_wars.rs`): Classic's war states, 7-day
  timeout, kill counters, 500-reputation stop, surrender win and war history
  are gone (`ScheduledTask::ClanWarTimeout`/`ClanWarDelete` and the boot
  re-arm removed). CT_0's model: `world.clan_wars` holds one-way
  declarations (`ClanWarDeclaration`), a war is fought both ways when both
  exist. Declare/stop/surrender/war list as CT_0, `clan_wars` reshaped by
  migration `m20261222_000002_ct0_clan_wars` (see `docs/PURE_INTERLUDE.md`
  "Clan wars" for the schema change and every engine use). Kept from CT_0:
  surrender checks neither the war privilege nor combat, names the clan as
  typed and refreshes no user info; the reputation check on a kill reads the
  killer's clan after its gain; the dissolve gate counts only our own
  declarations. Different: the `RequestReply*PledgeWar` packets stay
  ignored (CT_0 acts on any pending request, a party invite included, with
  no checks, and throws for a clanless player); the AntiFeed check is not
  ported (off on this dist). Not ported: the war leg of `checkPvpSkill`
  (BattleCrab has no `checkPvpSkill` yet).
- Next: the rest of the AI inventory (missing first, then re-ports of the
  Classic ones), then the missing systems below, one agent at a time.
  ~~`dist/game/config` is still BattleCrab's Classic set~~ CT_0's (branch `ct0-config`).
Later idea (user): a C4 (protocol 660) variant — Mobius C4 is CT_0 minus augmentation/duels/cursed weapons/
academy/pledge skills, ~40 packet layouts differ; do it as a chronicle setting after Interlude parity.

## Goal (user's words, condensed)
Adapt the Rust server **BattleCrab** (a port of Mobius *Classic* Interlude,
protocol 110) into a **pure Interlude** server for the stock Interlude client (protocol 746), as complete as
**L2J Mobius CT_0_Interlude** (`L2J_Mobius/L2J_Mobius_CT_0_Interlude`) — CT_0 is the
source of truth (Java code + `dist/game/data`). Remove Classic-only systems. No Postgres needed for the port.
Current user request: branch `pure-interlude` supporting protocol 746, clean up unused (Classic) packets,
login crypto pinned to Mobius; datapack loaders in parallel.


## Machine layout (current: macOS)
- BattleCrab: `/Users/alois/git/personal/BattleCrab`, branch **`pure-interlude`** (pushed to `origin`).
- L2J Mobius (Java reference): `/Users/alois/git/personal/L2J_Mobius` (master).
  - CT_0 = source of truth: `L2J_Mobius_CT_0_Interlude/` (`java/…`, `dist/game/data`).
  - Classic tree BattleCrab was ported from: not checked out; recreate with
    `git -C /Users/alois/git/personal/L2J_Mobius archive 1ed8aa63f90^ L2J_Mobius_Classic_Interlude | tar -x -C <dir>`.
- `cargo-nextest` is not installed here: use `cargo test` (or `cargo install cargo-nextest`).

## Branch history
- `595940430` login: CT_0 login protocol + crypto golden tests (`crates/commons/testdata/mobius_ct0_crypto/`).
- `a0e6a5d15`..`499e012f6` game protocol port to CT_0; gameserver + workspace tests green before the merge.
- `origin/pure-interlude-datapack` (HEAD `c199aa127`): CT_0 datapack in `dist/`, loaders ported to CT_0 layout,
  skill_data on CT_0 effect handlers, CT_0 schema + static seed SQL, ledger `docs/PURE_INTERLUDE.md`.
- `a5796b6c8` **merge of the datapack branch into `pure-interlude`** (12 conflicting files, all tests + `data/mod.rs`
  + `commerce/warehouse.rs`). Rules used: packet layout from `pure-interlude`, datapack values from the datapack
  branch, Classic-only tests deleted on `pure-interlude` stay deleted. Also: pledge-skill item cost switched to
  CT_0 SM ids; `every_datapack_abnormal_visual_name_resolves` un-ignored (18 CT_0 names). Compiles clean
  (`cargo check --workspace --tests`).

## Session 2026-12-22/23 (branch `ct0-followups`, merged 273c90d9a)
- PvP: CT_0 `checkIfPvP` karma legs, death exp penalty in siege zones (quartered, 10% cap, new
  `PeaceZoneDeathNoPenalty`, `DelevelMinimum` removed), `checkPvpSkill` with its war leg. Kept bug: its
  Ctrl legs always refuse (CT_0 never sets `_currentSkill`), user to decide.
- Boats: `isInBoat` checks (attack, duel in CT_0's full `canDuel` order, self-buff halt, offline trade).
- Augmentation: grade penalty is CT_0 skill 4267 (Classic 6209/6213 did not exist in the datapack, so the
  old penalty did nothing) and turns augment bonuses off; `AltAllowAugmentTrade` default False and gates
  every hand-over; warehouse keeps augments; character delete as `deleteCharByObjId`; `item_variations`
  dropped.
- #11 recommendations: CT_0 model (characters columns, per-day list, 13:00 restart, `AltRecommend`);
  `character_reco_bonus` dropped. #16: PetStatusShow, PetInventoryUpdate, swamp `eventId` triggers.
- Details, kept bugs and differences: `docs/PURE_INTERLUDE.md` "Karma / PvP", "Boats", "Augmentation",
  "Recommendations", "Pets and zones". Migrations `m20261222_000010`/`000011`.

## Session 2026-12-23 (branch `ct0-config`, merged)
- `dist/game/config` is CT_0's (`Character.ini` → `Player.ini`, new `Database.ini`/`Threads.ini`/
  `IdManager.ini`/`Development.ini`, Classic-only files removed; `Dashboard.ini`, `Logging.ini`,
  `Monitor.ini`, `Security.ini`, `hexid.txt`, `ipconfig.xml` kept). Loaders read CT_0's files and keys,
  every fallback equals CT_0's shipped value, and `config_boot_warnings` loads every loader. The game
  server's database URL override is now `CONFIG_DATABASE_URL` (RUNNING.md/README updated).
  `AdminCommands.xml` is CT_0's prefix-less format. Community teleports read `CommunityTeleportList`.
  Per-file decisions, renamed keys, Classic keys fixed in code and the notable value changes (rates ×1,
  customs off, vitality off, `PacketEncryption` off, `HtmCache` off, …): `docs/PURE_INTERLUDE.md` "Config".
- Checks: gameserver lib 3663 pass / 39 ignored; nextest (rest of the workspace) 499 pass / 6 skipped;
  clippy clean; boot smoke test: no config WARN, registers on login.
- For the user: `HtmCache = False` (CT_0) reads html from disk on the game thread (the old deviation
  preloaded it); `PacketEncryption = False` (CT_0), kept: the bot now follows the KeyPacket flag; `ipconfig.xml` still holds the 192.168.1.17 LAN setup;
  `dist/login/config` is not converted to CT_0's split files; stun break roll is still 1-in-14 (CT_0 10).

## Second review (2026-12-28)

Fixed with tests: olympiad buff removal, private-store re-check, unchecked boat boarding, siege skills
after an olympiad match, trade-request timeout, festival place takeover, herbs against equal buffs,
soulshot grade on swept hits. Details: `docs/PURE_INTERLUDE.md` "Review fixes (2026-12-28)" and the
skill notes.

Open, not fixed:
- `DebuffOverridesBuff` (Player.ini, True) is not read: a buff replaces a debuff of the same abnormal type
  at an equal level, where CT_0 refuses it. Waiting for the user's decision.
- A buy store with two lines of the same item at different prices can decrement the wrong line
  (`private_store.rs`, matched by item id only).
- The `loginserver` integration tests (`auth`, `gs_link`, `m5_parity`) fail now and then: `TestDb::new`
  (`commons/src/db.rs`) can give two parallel tests the same file name. They pass with `--test-threads=1`.

## Done
- Opcode tables regenerated from CT_0 (271 server / 162 client / 46 client-ex); Classic-only packets removed.
- SystemMessageId regenerated from CT_0 (2083 msgs); CT_0 SM wire format (i32 id, i32 count, i32 type/param).
  Messages the Interlude client lacks → literal text via S1_2 (`helpers::send_message`).
- Login→world packets on CT_0 (KeyPacket, CharSelectionInfo, CharSelected, UserInfo, CharInfo, ItemList,
  SkillList, QuestList…), EnterWorld order per CT_0. Full packet audit of every builder/reader vs CT_0.
- `AllowedProtocolRevisions = 746` (dist/game/config/Server.ini + default in config/server.rs).
- CT_0 datapack shipped and loaded (see `docs/PURE_INTERLUDE.md` for the loader table and ignored-test ledger).

## Decisions waiting for the user (2026-12-23)

On 2026-12-22/23 five branches were merged locally (`clanhall-rainbow-springs`, `olympiad-gaps`,
`ct0-followups`, `core-followups`, `ct0-config`). Each followed CT_0 where a choice came up; these are the
points to confirm or change. Details are in `docs/PURE_INTERLUDE.md` (sections named below).

Deviations from CT_0 already made (keep or revert):
1. Rainbow Springs clears its yetis at the end of a game (CT_0 never does, so from the 2nd game after a
   restart there are no yetis and every game is a draw). "Clan-hall sieges".
2. The flag wars run CT_0's never-enabled first round (decided 2026-12-22). The clan-war reply packets stay
   ignored (decided 2026-12-22).
3. Daily resets and hero pages use UTC (CT_0: server local time): recommendations at 13:00, raid points at
   05:00, hero history cut, Rainbow Springs dates.

CT_0 behaviour now in place that players will notice (keep, or fix as a deviation):
4. `checkPvpSkill` Ctrl bug: Ctrl never lets you debuff a clean player or a party/clan member.
5. Freight is collected only at the warehouse it was sent from.
6. Raid points: the killer's whole party, no range check, `level/2 ± 5`; monthly clan reputation.
7. Boss kills go in the hero diary of every noble in the killer's party (no range check).
8. Claiming the hero title clears the hero's message.
9. A second enchant scroll replaces the first pending one.
10. Fixed-res restart only for access levels with allowFixedRes.
11. Rainbow Springs keeps ~15 CT_0 bugs (the owner loses the hall even on a draw, …). "Clan-hall sieges".
12. Treasure boxes 35594/35595 are Folk; `AltAttackableNpcs` is now True with CT_0's config, check they
    can be hit.

Config (`ct0-config`, "Config" section of the ledger):
13. All rates ×1 (the old dist had ×10/×15), custom features off, AutoLoot/Vitality/AutoLearnSkills off.
14. `HtmCache = False` (CT_0): html read from disk on the game thread. Flip to True to preload.
15. ~~`PacketEncryption = False` (CT_0)~~ kept as CT_0 (user, 2026-12-23); the l2_rust bot now follows the
    KeyPacket flag (l2_rust `709b628`), smoke-tested: login, create, enter world unencrypted.
16. `ipconfig.xml` still holds the 192.168.1.17 LAN setup.
17. `dist/login/config` is not converted (still `LoginServer.ini`; CT_0 splits it into five files).
18. Stun break roll still Classic's 1 in 14 (CT_0: 1 in 10).
19. `AltAllowAugmentTrade` is False (CT_0), `DelevelMinimum` removed, `PeaceZoneDeathNoPenalty` True.

Small cleanups found on the way:
20. Delete `scripts/den_of_evil.rs` (its NPCs are not in CT_0)?
21. Offline names in the hero fight history are lower-cased (`char_name_by_id`).
22. Enchant still sends a full ItemList at the end (CT_0: InventoryUpdate); crystallize/augment could reuse
    `crystal_count_at`; `hall_auction.rs` has its own MAX_ADENA 99.9 bn.
23. Config doc comments still quote some old dist values.

Schema changes since the CT_0 schema, for the v0 consolidation: `characters.isin7sdungeon`, CT_0 clan wars
(`m20261222_000002`), `olympiad_nobles` without `competitions_done_week` (`000010`), `item_variations`
dropped (`000011`), recommendations columns on `characters` and `character_reco_bonus` dropped (`000012`),
`characters.raidbossPoints` unused.

## Next steps
1. Full `cargo test --workspace` after the two fixes: 3650 passed, 15 failed, 94 ignored. 11 failures were
   `tests/char_persistence.rs` expecting CharacterCreated before CharactersLoaded (updated to CT_0's order:
   12/12 pass). 4 (dashboard_api CORS/sign-in, loginserver tracert/temp-ban) failed on `UNIQUE constraint
   failed: seaql_migrations.version` while migrating their test DB and pass on rerun: a flaky parallel-setup
   race in the test harness, worth fixing (each test should migrate its own DB file).
2. Play-test: use the `l2_rust` bot (see below) and/or a stock Interlude client (746). Bot can now drop its
   1 s select-after-create workaround (server fixed). `dist/game/config` is CT_0's (branch `ct0-config`;
   the bot follows the KeyPacket encryption flag).
3. ~~Port follow-ups listed under "Current status" (isInBoat checks, augment gates).~~ done
   (branch `ct0-followups`).
4. Still not loaded: NoPvP/olympiad zones, ssq.
5. Combat rules: done (blow chance, MpConsumePerLevel, Lethal, absorb, basicProperty, no 0.7 speed floor; see
   `docs/PURE_INTERLUDE.md` "Combat and stat formulas", which lists the few "not modelled" points).
7. When the port is done (user, 2026-12-22): consolidate every migration into a single v0 schema.
6. Then the backlog below (fishing #8 is done: branch `ct0-fishing`).

## Current status (end of session 2026-12-18)
- Datapack merge `a5796b6c8`; clippy clean; boot smoke test OK (40847 NPCs, 189 raid bosses, 9 castles,
  44 clan halls, registers on login).
- Merged ports, each compiled clean: boats `f42d31aae` (engine driven by BoatData.xml, CT_0 BoatManager/Boat/
  Vehicle; `AllowBoat` removed), augmentation `c9bf15b89` (CT_0 AugmentationData roll, refine/cancel, single
  `augmentation_id`, `item_augmentations.augAttributes`; Classic VariationData removed), skill enchanting
  `f6764fdd4` (CT_0 RequestExEnchantSkill/Info, ExEnchantSkillList/Info, new SkillLearnData; Classic
  EnchantSkillGroups removed).
- Full `cargo test --workspace` after those merges: 3664 passed, 1 failed, 94 ignored. The failure
  (`items_tests::enchant::enchant_scroll_success_and_failure`) was a real server bug: the enchant request
  survived the enchant (Classic window behaviour) and CT_0 scrolls don't stack, so the next scroll was ignored.
  Fixed: request cleared after every enchant (CT_0 `setActiveEnchantItemId(ID_NONE)`); enchant tests 54/54.
- Server bug found by the bot, fixed: CharacterCreate now sends CharSelectionInfo (and caches it) BEFORE
  CharCreateOk, as CT_0 `initNewChar` does; before, a select right after create was silently dropped.
  Touched `db/commands/mod.rs`, `db/types/event.rs`, tests `game_loop/tests/mod.rs`, `tests/e2e_create.rs`.
- Follow-ups from the ports:
  - boats: other systems' `isInBoat` checks (attack SM 1129, fishing, duel SM 2027, self-buff exception, offline
    trade, DlgAnswer, isAllowedToEnchantSkills); check 1 s position steps look smooth in a client.
  - augmentation: expertise penalty disabling augment bonus; AltAllowAugmentTrade gate (CT_0 default False);
    transferItem bonus removal; drop Classic `item_variations` table (migration); OnPlayerAugment event;
    char-delete cleanup of item_augmentations.
  - ~~enchant skill: AltGameSkillLearn; passive skill stats on sub-level change; RequestAcquireSkill could use
    SkillLearnData canTeach~~ done (branch `npc-buffers-turek-enchant`, see "Skills" above).
- Test bot `l2_rust` (`/Users/alois/git/personal/l2_rust`, branch `ct0`, 6 commits, not pushed): ported to CT_0
  (protocol 746; login unchanged — CT_0 login = Classic's). Headless: `L2_HEADLESS=1 username=… password=…`,
  `L2_START_COMBAT_AFTER=<s>`. Smoke run against BattleCrab (account autocreate via
  `DIST_LOGIN_CONFIG_LOGINSERVER_AUTOCREATEACCOUNTS=True`): login → create → select → enter world → kills
  10 monsters, level 1→4, no server warnings. Not exercised: party, trade, buffs, soulshots, death.
  Bot follow-ups: `resources/Items.dat` is Classic (1381 CT_0 ids differ); 47 CT_0 skills missing from its
  skills XML; EtcStatusUpdate/ShortBuffStatusUpdate/QuestList not handled (skipped safely).
- Worktrees of the finished agents are in `.claude/worktrees/` (branches `worktree-agent-*`, all merged) —
  safe to remove with `git worktree remove`.
- Push blocked: this Mac's SSH key / gh login is `alois-matrixreq`, read-only on `alois-git/*`. All commits are
  local on `pure-interlude` (and `ct0` in l2_rust).

## Leftovers from the protocol phase
- ~~Test helpers `sysmsg_int` / `is_static_object_info`~~ both in use (falling_tests, zones_tests): kept.
  ~~zones_tests RelationChanged offsets~~ already CT_0's (object, relation, autoAttackable, karma, pvpFlag).
- ~~`data/enchant_data.rs` support/random-range data~~ removed (branch `core-followups`).

## Notes from phase 2
- `scripts/` quest ports are Classic throughout (rewards, drop rates, NpcString says, newbie rewards) —
  need re-port vs CT_0 `dist/game/data/scripts/quests`. 3 quest tests ignored "CT_0 port".
- bypass_verb_case_tests use Classic multisell ids (CT_0: 300974001…), will break with CT_0 dist.
- Session no longer sends LoginFail(LOGIN_SUCCESS) before char list (CT_0); ~~`login_success()` builder~~ removed.

## Backlog (task list)
- ~~#7 Karma model~~ done (see `docs/PURE_INTERLUDE.md` "Karma / PvP")
- ~~#8 CT_0 fishing minigame~~ done (branch `ct0-fishing`)
- ~~#9 CT_0 RequestEnchantItem flow~~ done (branch `core-followups`) · ~~#10 remove transformations~~ done
  (`0fbb13cee`; last clause removed on `core-followups`) · ~~#11 RequestEvaluate per-day list~~ done (CT_0
  Recommendations) · ~~#12 CT_0 clan wars~~ done · ~~#13 CT_0 skill enchanting~~ done (nothing left)
- #14 core follow-ups: ~~RequestActionUse~~ done (`e5a6c4699`); ~~ShortBuffStatusUpdate~~,
  ~~Die fixed-res~~, ~~boss records (CT_0 RaidBossPointsManager)~~ done (branch `core-followups`);
  ~~SkillCoolTime reuse key~~ nothing to do (CT_0 data has no reuseDelayGroup: key = skill id);
  ~~Classic NpcString screen msgs in scripts~~ (only `scripts/den_of_evil.rs` still speaks NpcString ids,
  and its NPCs 18807/22693-22697 do not exist in CT_0: delete it with the AI-script re-port)
- #15 commerce follow-ups: ~~max_adena default 2bn~~, ~~freight isCollectableAt~~ done (branch
  `core-followups`); ~~augment engine still Classic~~ done (`c9bf15b89`); ~~Manor Manager htmls~~ shipped
  (identical to CT_0's)
- #16 world/npc follow-ups: ~~PetStatusShow on click; PetInventoryUpdate~~; olympiad spelled info;
  ~~door event triggers~~ (no CT_0 door has an emitter; swamp `eventId` done); pet names;
  NpcString→text table in npc/say.rs (from Classic ids) to verify (only den_of_evil uses it)
- #17 Classic leftovers: ~~//playmovie+InMovie, //settruehero/true_hero~~ done (`0fbb13cee`; unused
  UserInfoType/NpcInfoType/InventorySlot enums removed on `core-followups`), ~~paged ave menu~~
  (`//ave_abnormal` serves CT_0's static page; CT_0's `//ave_special`/`//ave_event` are not ported: CT_0
  has no html for them and they toggle the same Interlude effects), ~~SkillCoolTime reuse key~~ (see #14).
- Known gaps from test agents: symbol NpcInfo title (CT_0 usingServerSideTitle); Lethal single roll; pet
  get-item out of control → ActionFailed only.
- Bigger later phases: skill engine parity (datapack branch started), AI scripts. ~~config keys~~ done
  (branch `ct0-config`); left: `dist/login/config` to CT_0's split files.


## How to resume
1. `cd /Users/alois/git/personal/BattleCrab && git status | head && git log --oneline -5`.
2. Read "Current status" above, then `cargo check --workspace --tests` and `cargo test --workspace`.
3. Commits: no Claude attribution trailers (user preference).
