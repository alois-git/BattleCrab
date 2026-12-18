# HANDOFF — BattleCrab → pure Interlude (protocol 746)

Last updated: 2026-12-18 (after the datapack merge). Read this first when resuming (any account / session).

> Lives in git at `docs/pure-interlude/HANDOFF.md` on branch `pure-interlude`, with the agent briefs
> (`audit_brief.md`, `test_fix_brief.md`) and the protocol tools (`tools/`: `extract.py`, `gen_tables.py`,
> `apply_renames.py`, `drop_arms.py`, `rm.py`, `inventory.py`, `ct0_protocol.json`). The old `_work/` folder
> from the first machine is not needed.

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

## Done
- Opcode tables regenerated from CT_0 (271 server / 162 client / 46 client-ex); Classic-only packets removed.
- SystemMessageId regenerated from CT_0 (2083 msgs); CT_0 SM wire format (i32 id, i32 count, i32 type/param).
  Messages the Interlude client lacks → literal text via S1_2 (`helpers::send_message`).
- Login→world packets on CT_0 (KeyPacket, CharSelectionInfo, CharSelected, UserInfo, CharInfo, ItemList,
  SkillList, QuestList…), EnterWorld order per CT_0. Full packet audit of every builder/reader vs CT_0.
- `AllowedProtocolRevisions = 746` (dist/game/config/Server.ini + default in config/server.rs).
- CT_0 datapack shipped and loaded (see `docs/PURE_INTERLUDE.md` for the loader table and ignored-test ledger).

## Next steps
1. Wire the new CT_0 loaders in place of the Classic systems that now load empty (see "Current status"):
   InterludeFishing (#8), EnchantSkillTree (#13), Augmentation (#15), Boat. Load what is still skipped:
   DimensionalRift.xml, MerchantPriceConfig.xml, Town/NoPvP/olympiad/clan-hall-siege zones, ssq.
2. After that step, run the workspace tests (`cargo test --workspace`; user asked: tests once per finished step,
   not repeatedly) and fix the merge fallout.
3. Play-test with a stock Interlude client (746). `dist/game/config` is still BattleCrab's.
4. Engine rules not ported: blow chance, MpConsumePerLevel, Lethal, absorbDam, basicProperty, 0.7 speed floor.
   Skill gap table (PARTY_PLEDGE_ALLY scope, ElementSeed, RunAway…) in `docs/PURE_INTERLUDE.md`.
5. Then the backlog below.

## Current status
- Merge `a5796b6c8` committed. Merged workspace tests NOT run yet (deferred to after step 1).
- `cargo clippy --workspace --tests`: clean (only build-script notes: dashboard SPA not built, no launcher .env).
- Boot smoke test (debug build, fresh SQLite from `l2r-migrate up`, login + game server): boots, registers on
  login as Server 1, 40847 NPCs spawned (0 spawn lines skipped), 189 raid bosses, 9 castles, 44 clan halls.
  Classic systems still loading empty next to their unwired CT_0 replacements: FishingData (WARN: no
  `data/Fishing.xml`) vs InterludeFishingData; EnchantSkillGroups (0) vs EnchantSkillGroupsData (2 groups,
  60 routes); VariationData (0 variations) vs AugmentationData (22640); TransformData (0, to remove, #10).
- Merged (2026-12-18), each compiled clean before the next: boats `f42d31aae` (engine driven by BoatData.xml,
  CT_0 BoatManager/Boat/Vehicle; `AllowBoat` key removed), augmentation `c9bf15b89` (CT_0 AugmentationData roll,
  refine/cancel flow, single `augmentation_id`, `item_augmentations.augAttributes`; Classic VariationData removed),
  skill enchanting `f6764fdd4` (CT_0 RequestExEnchantSkill/Info, ExEnchantSkillList/Info, new SkillLearnData for
  canTeach; Classic EnchantSkillGroups removed). Fishing minigame (#8) dropped by the user as low priority.
  Full `cargo test --workspace` run once after these merges — see result below.
- Follow-ups from those ports:
  - boats: other systems' `isInBoat` checks (attack SM 1129, fishing, duel SM 2027, self-buff exception, offline
    trade, DlgAnswer, isAllowedToEnchantSkills); check 1 s position steps look smooth in a client.
  - augmentation: expertise penalty disabling augment bonus; AltAllowAugmentTrade gate (CT_0 default False);
    transferItem bonus removal; drop Classic `item_variations` table (migration); OnPlayerAugment event;
    char-delete cleanup of item_augmentations.
  - enchant skill: AltGameSkillLearn; passive skill stats on sub-level change; RequestAcquireSkill could use
    SkillLearnData canTeach.
- Test bot: the user's `l2_rust` (`/Users/alois/git/personal/l2_rust`, GTK + headless, written for Classic
  protocol 110) is being ported to CT_0 login + protocol 746 on its branch `ct0`, then used to smoke-test
  BattleCrab (login → create → enter world → act).
- Push blocked: this Mac's SSH key is `alois-matrixreq`, read-only on `alois-git/BattleCrab`. Commits are local.

## Leftovers from the protocol phase
- Test helpers in `game_loop/tests/mod.rs`: `sysmsg_int` and `is_static_object_info` still there (check use);
  zones_tests RelationChanged offsets are Classic.
- `data/enchant_data.rs` support/random-range data is dead (enchant follows CT_0 RequestEnchantItem).

## Notes from phase 2
- `scripts/` quest ports are Classic throughout (rewards, drop rates, NpcString says, newbie rewards) —
  need re-port vs CT_0 `dist/game/data/scripts/quests`. 3 quest tests ignored "CT_0 port".
- bypass_verb_case_tests use Classic multisell ids (CT_0: 300974001…), will break with CT_0 dist.
- Session no longer sends LoginFail(LOGIN_SUCCESS) before char list (CT_0); `login_success()` builder unused.

## Backlog (task list)
- #7 Karma model (Classic reputation → Interlude karma; `Player::karma()` = max(0,-reputation) for now)
- #8 CT_0 fishing minigame (ExFishingStartCombat/HpRegen; Classic fishing toggle removed)
- #9 CT_0 RequestEnchantItem flow  · #10 remove transformations · #11 RequestEvaluate (handler exists,
  no per-day list) · #12 CT_0 clan wars · #13 CT_0 skill enchanting (currently a stub)
- #14 core follow-ups: RequestActionUse still on Classic ActionData; ShortBuffStatusUpdate; tutorial client
  events → Q255; Classic NpcString screen msgs in scripts; SkillCoolTime reuse key; Die fixed-res; boss records
- #15 commerce follow-ups: max_adena default 2bn; MerchantPriceConfig tax; augment engine still Classic;
  freight isCollectableAt; Manor Manager htmls missing
- #16 world/npc follow-ups: PetStatusShow on click; PetInventoryUpdate; olympiad spelled info; door
  event triggers; pet names; NpcString→text table in npc/say.rs (from Classic ids) to verify
- #17 Classic leftovers: //playmovie+InMovie, //settruehero/true_hero, paged ave menu, SkillCoolTime reuse key.
- Known gaps from test agents: symbol NpcInfo title (CT_0 usingServerSideTitle); Lethal single roll; pet
  get-item out of control → ActionFailed only.
- Bigger later phases: skill engine parity (datapack branch started), Seven Signs, clan-hall sieges
  (6 conquerable halls), Dimensional Rift, 182 missing CT_0 quests + 163 to re-verify, AI scripts, config keys.


## How to resume
1. `cd /Users/alois/git/personal/BattleCrab && git status | head && git log --oneline -5`.
2. Read "Current status" above, then `cargo check --workspace --tests` and `cargo test --workspace`.
3. Commits: no Claude attribution trailers (user preference).
