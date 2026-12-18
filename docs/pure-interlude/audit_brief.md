# Packet audit brief (shared by all audit agents)

## Goal
BattleCrab (Rust L2 server, `/home/alo/git/lineage2/BattleCrab`, branch `pure-interlude`, uncommitted
work in progress) was written for the Classic client (protocol 110). We are converting it to serve the
**stock Interlude client, protocol 746**. The single source of truth is L2J Mobius CT_0 Interlude:
`/home/alo/git/lineage2/L2J_Mobius/L2J_Mobius_CT_0_Interlude/`
- server packets: `java/org/l2jmobius/gameserver/network/serverpackets/*.java` (`writeImpl`)
- client packets: `java/org/l2jmobius/gameserver/network/clientpackets/*.java` (`readImpl`, `runImpl`)
- opcode enums: `network/ServerPackets.java`, `network/ClientPackets.java`, `network/ExClientPackets.java`
- extracted opcode table: `/home/alo/git/lineage2/_work/proto/ct0_protocol.json` (keys `server`,
  `client`, `client_ex`; each entry has `name`, `opcode`, `sub`, `files`).

Already done (do not redo): opcode tables in `crates/gameserver/src/network/server_packets/opcodes.rs`
and `network/client_packets/{opcodes,ex_opcodes}.rs` are regenerated from CT_0 (Rust names = CT_0 enum
names). SystemMessage/ConfirmDlg writers, StatusUpdate, RelationChanged writer, UserInfo, CharInfo,
NpcInfo/SummonInfo, CharSelectionInfo/CharSelected/KeyPacket/NewCharacterSuccess, the enter-world
burst (`game_loop/client/lobby.rs`), ItemList/InventoryUpdate/`write_item_entry`, SkillList,
EtcStatusUpdate, QuestList, AbnormalStatusUpdate, ExStorageMaxCount, ExAutoSoulShot, the
SystemMessage id table (`sm_ids`, CT_0 names) and the login server are already CT_0. Mail, item
auction, clan recruitment, MPCC matching rooms, world chat, bot report, tactical signs, loot voting,
vitality UI packets, transformation action lists are already removed.

## What to do, for every packet builder / reader in YOUR files
1. Find the CT_0 counterpart (by name; Rust opcode constant names equal CT_0 enum names).
2. **Server packet** (`pub fn ... -> Vec<u8>` writing a `PacketWriter`): make the bytes match CT_0
   `writeImpl` exactly — opcode constant from `opcodes::` (never a hex literal), field order, and
   field widths (`writeByte`=u8, `writeShort`=i16, `writeInt`=i32, `writeLong`=i64,
   `writeDouble`=f64, `writeString`=UTF-16LE NUL-terminated = `write_string`). Ex packets are
   `0xFE` + i16 sub-opcode. Interlude counts/amounts are mostly `int` where Classic used `long`.
3. **Client packet** reader: make the parse match CT_0 `readImpl` (field order and widths), and check
   the dispatch arm in `game_loop/client/dispatch.rs` routes the CT_0 opcode to it. Mirror any
   behaviour CT_0's `runImpl` has that changes what is sent back (e.g. which packets/system messages
   are answered).
4. If a builder/reader has **no CT_0 counterpart** (Classic-only), delete it and remove/adjust its
   call sites so behaviour matches CT_0 (if CT_0 sends nothing there, send nothing; if CT_0 sends a
   literal `player.sendMessage("...")`, use `helpers::send_message` / `send_message_to_player`).
5. If CT_0 has a packet in your area that BattleCrab lacks entirely and it is needed by the client flow
   you are touching, add it (builder + caller) when it is small; otherwise list it in your report.
6. Update doc comments you touch so they describe the CT_0 layout (no stale Classic notes).

## Rules
- Only edit your own files plus the **call sites** of the functions you change. Other agents are
  editing other `network/` files at the same time; the shared caller files under `game_loop/` may
  be touched by others too: re-read a file right before editing it, keep edits small and local, never
  rewrite whole caller files, never revert changes you did not make.
- Do NOT touch: `network/server_packets/opcodes.rs`, `network/client_packets/{opcodes,ex_opcodes}.rs`,
  `network/user_info.rs`, `network/server_packets/{char_info,system_message,status,lobby}.rs`,
  `network/enter_world.rs` (unless a function there is in your list), `crates/loginserver`,
  `crates/commons`, anything under `game_loop/tests/` or other test files, `dist/`.
- Keep `cargo check -p gameserver --message-format=short` (library only, not `--tests`) free of
  errors from your changes. Builds share one target dir; if the lock is busy just wait. Do not run
  the test suite, `cargo fmt --all`, `cargo fix`, or anything touching git (no commits, no stash, no
  checkout).
- Write idiomatic Rust consistent with the surrounding code. No placeholder hex literals for
  opcodes.
- Game logic beyond packets (combat formulas, skills data, etc.) is out of scope unless needed to fill
  a field CT_0 writes; if a field needs data the port does not model, write what CT_0 would write for
  the default case and note it in your report.

## Report (your final message)
Concise list: packets fixed (one line each with what changed), packets deleted (and what the callers
now do), CT_0 packets missing in your area that you did NOT add, any data the port lacks, and any
compile issue you could not resolve.
