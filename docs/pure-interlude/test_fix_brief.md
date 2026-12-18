# Brief: get BattleCrab's gameserver tests compiling on the pure-interlude branch

## Context
`/home/alo/git/lineage2/BattleCrab`, branch `pure-interlude` (uncommitted work in tree — DO NOT run any git
command that changes state: no checkout/stash/reset/commit/add/rm. `git diff`/`git show` read-only are fine).

BattleCrab was a Rust L2 server for the *Classic* client (protocol 110). We are converting it into a pure
**Interlude** server (protocol 746) whose source of truth is L2J Mobius CT_0:
`/home/alo/git/lineage2/L2J_Mobius/L2J_Mobius_CT_0_Interlude/` (Java; `java/org/l2jmobius/gameserver/...`,
datapack `dist/game/data`). The Classic reference is in `/home/alo/git/lineage2/_work/ref/L2J_Mobius_Classic_Interlude/`.

The **library** (`cargo check -p gameserver`) is green. All packet builders/readers, opcodes
(`network/server_packets/opcodes.rs`, `network/client_packets/opcodes.rs` + `ex_opcodes`), and system
message ids (`network/server_packets/system_message.rs` `sm_ids`, generated from CT_0's SystemMessageId)
now follow CT_0. Classic-only features were removed: refund, vitality, MPCC matching rooms, key mapping,
UI settings, fly-to-location/charge, mail, item auction, bot report, world chat, tactical signs,
Classic enchant window (try-put/support items), quest-item tab, ExUserInfoAbnormalVisualEffect,
ExNpcQuestHtmlMessage, SummonInfo (servitors use CT_0 PetInfo), dispel request, petition feedback,
HWID, ExSubjobInfo, Classic fishing toggle, etc.

Key CT_0 wire facts tests trip on:
- SystemMessage: opcode, **i32 id**, **i32 count**, per param **i32 type** + payload. Use the helpers in
  `game_loop/tests/mod.rs`: `decode_sm`, `decode_sm_packet(pkt, confirm)`, `sm_id`, `sysmsg_id`,
  `sysmsg_text`, `sysmsg_int`, `has_sm`, `has_system_message`, `system_message_text`.
  Messages the Interlude client lacks are sent as literal text through `S1_2` (read with `sysmsg_text`).
- CreatureSay: oid, type, name, text (no NpcString slot, no whisper tail) — `parse_creature_say`.
- NpcSay: oid, type, 1_000_000+npcId, text. NPC_GENERAL=0, NPC_SHOUT=1.
- Counts/prices/adena are **i32** in almost every Interlude packet (not i64).
- Doors spawn with DoorInfo (opcode DOOR_INFO), StaticObjectInfo is 2 ints.
- ConfirmDlg uses the same param encoding as SystemMessage.

## Your job (phase 1: compile only)
Make every file in **your partition** (listed below) compile under
`cargo build -p gameserver --tests --message-format=short 2>&1 | grep -E '^crates.*error' | grep -E '<your paths>'`.
Other agents fix other files in parallel, so the crate-wide build will keep showing their errors: filter to
yours. Get the current error list by running that build (it takes a few minutes; don't run it more often
than needed — batch your fixes).

For each failing test, decide:
1. **The test exercises a removed Classic-only feature / packet / message that has no CT_0 equivalent**
   → delete the test (or the whole file, then remove its `mod` line from the parent `mod.rs` — that edit to
   a parent mod.rs is allowed). Check CT_0's Java first: if CT_0 has the feature, it is NOT removable.
2. **The feature exists in CT_0 but the API/message/opcode changed** → update the test to the current
   library API and to CT_0 semantics (CT_0 Java is the spec: what message id it sends, what packet).
   Find the new names by reading the library code (grep). A missing `sm_ids::X` usually means the code now
   sends a CT_0 message under another name or sends literal text — read the library call site to see what
   it sends now, and assert that.
3. **A library function was removed that the test needs and CT_0 has the behaviour** → don't re-add it in
   the library; note it in your report as a gap and delete/`#[ignore = "CT_0 port: <what>"]` the test.

Rules:
- Edit ONLY files in your partition (+ removing `mod` lines in parent `mod.rs` for files you delete).
  Do NOT edit library code (anything outside test files), `game_loop/tests/mod.rs` (shared helpers — if
  a helper is wrong or missing, write a local helper in your file and mention it in the report), or
  other partitions' files.
- Don't weaken tests into nothing: keep the assertion's intent when the feature still exists.
- No `cargo fmt`, no `cargo fix`, no git state changes. Do not run the test suite (phase 2 comes later).
- Prefer Bash + python/sed for edits when convenient.

## Report (final message, concise)
- Files deleted, tests deleted (with one-line reason each group), tests ignored (+ why).
- Library gaps found (behaviour CT_0 has that the library lacks or does differently).
- Confirm your partition compiles with zero errors (paste the filtered grep count).

---------------------------------------------------------------------------------------------------
# PHASE 2 (now): make the failing tests pass

The whole test build compiles. `cargo nextest run -p gameserver` → 3033 passed, 196 failed, 2 timed out.
Full failure output of that run: `/home/alo/git/lineage2/_work/nt1_full.txt` (grep your test names; each
failure block starts with `FAIL [` and shows the panic). List of failing test names: `_work/nt1_fail.txt`.

Run only your tests: `cargo nextest run -p gameserver --no-fail-fast -E '<filter>'` (filter given in your
prompt; nextest filterset syntax, e.g. `test(/items_tests::/)`). Batch fixes; builds take minutes.

For each failure decide, with CT_0 Java as the spec:
1. **Test expectation is Classic** (wrong opcode/layout/message for Interlude) → fix the test to CT_0.
2. **Library is wrong vs CT_0** (a real bug, or leftover Classic behaviour) → fix the LIBRARY, in the
   subsystem file(s) your failing tests exercise. Keep `cargo clippy -p gameserver` warning-free for your
   changes. Do NOT edit these shared files (report instead): `network/server_packets/opcodes.rs`,
   `network/client_packets/opcodes.rs`, `network/user_info.rs`, `network/server_packets/char_info.rs`,
   `network/server_packets/system_message.rs`, `game_loop/client/dispatch.rs`, `game_loop/tests/mod.rs`,
   `crates/commons/**`, `game_loop/character/player_info.rs`. Another agent may be editing a library file
   you need: keep library edits small and local; if a fix needs a big change, `#[ignore = "CT_0 port: …"]`
   the test and report it instead.
3. **Test depends on Classic datapack content** (an item/NPC/multisell/skill id that does not exist in
   CT_0's data, which will replace dist/ later) → if the behaviour is still valid, switch to an id that
   exists in BOTH current dist and CT_0 (`/home/alo/git/lineage2/L2J_Mobius/L2J_Mobius_CT_0_Interlude/dist/game/data`),
   else `#[ignore = "CT_0 datapack: …"]`.
4. **Feature not in Interlude** → delete the test (and dead library code only if it is clearly yours to own).
   Skill enchanting is a known stub (task: port CT_0 skill enchant) → `#[ignore = "CT_0 port: skill enchanting"]`.

Same rules as phase 1 otherwise: no git state changes, no cargo fmt/fix over the whole tree (you may
`rustfmt` individual files you edited), stay in your partition.

Final report: counts (fixed-in-test / fixed-in-library / ignored / deleted), each library change in one
line (file + what + CT_0 reference), and anything left failing.
