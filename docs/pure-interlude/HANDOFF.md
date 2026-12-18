# HANDOFF — BattleCrab → pure Interlude (protocol 746)

Last updated: 2026-12-18. Read this first when resuming (any account / session).

> This file lives in git at `docs/pure-interlude/HANDOFF.md` on branch `pure-interlude` (with the agent
> briefs and the protocol tools in `docs/pure-interlude/tools/`). Paths under `/home/alo/git/lineage2/_work/`
> below refer to the original machine; the tools/briefs are copied here. The Classic Java reference tree can
> be recreated with `git archive 1ed8aa63f90^ L2J_Mobius_Classic_Interlude` in the L2J_Mobius repo.
> The WIP commit on `pure-interlude` contains ALL the port work so far (tests not fully green yet — see
> "In progress"). The datapack work is on branch `pure-interlude-datapack` (separate commits).

## Goal (user's words, condensed)
Adapt the Rust server **BattleCrab** (`/home/alo/git/lineage2/BattleCrab`, a port of Mobius *Classic* Interlude,
protocol 110) into a **pure Interlude** server for the stock Interlude client (protocol 746), as complete as
**L2J Mobius CT_0_Interlude** (`/home/alo/git/lineage2/L2J_Mobius/L2J_Mobius_CT_0_Interlude`) — CT_0 is the
source of truth (Java code + `dist/game/data`). Remove Classic-only systems. No Postgres needed for the port.
Current user request: branch `pure-interlude` supporting protocol 746, clean up unused (Classic) packets,
login crypto pinned to Mobius; datapack loaders in parallel.

## Repos / branches
- Main tree: `/home/alo/git/lineage2/BattleCrab`, branch **`pure-interlude`**.
  - Commit `595940430`: login CT_0 protocol + crypto golden tests (fixtures in
    `crates/commons/testdata/mobius_ct0_crypto/`). Everything after that is **UNCOMMITTED** in the work tree
    (~350 files: game protocol port).
  - Recovery snapshots (tracked changes only; untracked files in the tgz next to them):
    - `refs/checkpoints/pre-audit` + `_work/untracked-pre-audit.tgz`
    - `refs/checkpoints/post-audit` (c7b916d6) + `_work/untracked-post-audit.tgz` — library green, tests not.
    - `refs/checkpoints/latest` + `_work/untracked-latest.tgz` — most recent snapshot (refresh with `git stash create` + `git update-ref`).
    - Restore: `git stash apply <sha>` on a clean tree, then untar the tgz at the repo root.
- Datapack worktree: `/home/alo/git/lineage2/BattleCrab-datapack`, branch **`pure-interlude-datapack`**
  (based on 595940430). Commits: `2430b30ab` ship CT_0 datapack in dist, `66be9483c` skill_data maps CT_0
  effect handlers (StatModify etc.), `5066bbaeb` loaders ported to CT_0 layout. Still had uncommitted work +
  agents fixing data:: tests / SQL migrations at the time of writing. **To be merged into `pure-interlude`
  after both are green** (expect conflicts in game_loop/tests).
- Work folder (durable scratch): `/home/alo/git/lineage2/_work/`
  - `proto/`: `extract.py` (Java enums → `ct0_protocol.json`), `gen_tables.py` (opcode tables),
    `apply_renames.py`, `drop_arms.py`, `rm.py` (remove Rust items: `rm.py FILE fn:NAME item:REGEX ...`).
  - `ref/L2J_Mobius_Classic_Interlude/`: the Classic Java tree BattleCrab was ported from.
  - `audit_brief.md` (packet-audit agent brief), `test_fix_brief.md` (test-fix agent brief).

## Done (in the uncommitted tree)
- Opcode tables regenerated from CT_0 (271 server / 162 client / 46 client-ex); Classic-only packets removed.
- SystemMessageId regenerated from CT_0 (2083 msgs); CT_0 SM wire format (i32 id, i32 count, i32 type/param).
  Messages the Interlude client lacks → literal text via S1_2 (`helpers::send_message`).
- Login→world packets rewritten to CT_0 (KeyPacket, CharSelectionInfo, CharSelected, UserInfo, CharInfo,
  ItemList, SkillList, QuestList, etc.), EnterWorld order per CT_0.
- Full packet audit (4 agents) of every remaining builder/reader vs CT_0: core/dispatch, social, world/npc,
  commerce/items. `cargo clippy -p gameserver` clean.
- `AllowedProtocolRevisions = 746` (dist/game/config/Server.ini + default in config/server.rs).

## In progress (state at hand-off, 2026-12-18)
- Task #5 DONE: `cargo nextest run -p gameserver` → 3211 run, all pass (13 skipped/ignored: 8 skill-enchant
  "CT_0 port", 3 quests "CT_0 port", 1 abnormal-visual "CT_0 datapack", 1 pre-existing). Last check not
  re-run after the final commit: run `cargo clippy --workspace --tests` (5 warnings seen, unreviewed) and
  `cargo nextest run --workspace` first thing.
- Shared test helper cleanup (game_loop/tests/mod.rs): `char_info_object_id` should read 17..21 (local copies
  in lobby_tests.rs/npc_tests.rs); `friend_answer_body` writes a Classic leading byte (CT_0 reads one int);
  remove unused `sysmsg_int`, `add_shot_item`, `etc_status_mask`; rename `is_static_object_info`;
  zones_tests RelationChanged offsets are Classic.
- data/enchant_data.rs support/random-range data is now dead (enchant follows CT_0 RequestEnchantItem).
- community_board multisell tests use Classic list 600026 / item 13894 — move to a CT_0 list on dist swap.
- Datapack branch DONE (agent final report): HEAD `6f940d25f` boots on CT_0 data; workspace 3823 pass /
  95 skipped (89 ignored with a ledger in `docs/PURE_INTERLUDE.md` on that branch); migrations seed CT_0
  static SQL (Seven Signs, rift, siegable halls...). New loaders NOT yet wired: EnchantSkillTree, Augmentation,
  InterludeFishing, Boat. Not loaded: DimensionalRift.xml, MerchantPriceConfig.xml, Town/NoPvP/olympiad/
  clan-hall-siege zones, ssq. Engine rules not ported: blow chance, MpConsumePerLevel, Lethal, absorbDam,
  basicProperty, 0.7 speed floor. Skill gap table (PARTY_PLEDGE_ALLY scope, ElementSeed, RunAway, ...) in
  that doc. Known: `.htm` quest pages still go out as ExNpcQuestHtmlMessage on that branch (fixed on
  pure-interlude — CT_0 uses NpcHtmlMessage), dist/game/config still BattleCrab's.
- MERGE GUIDANCE: `git merge pure-interlude-datapack` from `pure-interlude`. Expect conflicts mostly in
  test files (both branches edited game_loop/tests/** and crates/gameserver/tests/**). Rules: protocol/packet
  code and packet-layout test expectations → keep the `pure-interlude` side (e.g. quest `.htm` pages must go
  out as NpcHtmlMessage, NOT ExNpcQuestHtmlMessage); data loaders, dist/, migrations and datapack-value test
  expectations → keep the `pure-interlude-datapack` side. Then run `cargo nextest run --workspace` and fix.
- NEXT BIG STEP: merge branch `pure-interlude-datapack` (worktree /home/alo/git/lineage2/BattleCrab-datapack,
  had uncommitted work + agents at hand-off) into `pure-interlude`, boot the server on CT_0 dist, play-test
  with a stock Interlude client. Then the backlog below.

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
1. `cd /home/alo/git/lineage2/BattleCrab && git status | head && cargo check -p gameserver`.
2. `cargo build -p gameserver --tests --message-format=short 2>&1 | grep -E '^crates.*error' | wc -l`
   → fix remaining compile errors (follow `_work/test_fix_brief.md` rules), then `cargo nextest run -p gameserver`.
3. Commit on `pure-interlude` (trailer: `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`).
4. Check the datapack worktree, finish its tests, merge into `pure-interlude`, boot against dist.
