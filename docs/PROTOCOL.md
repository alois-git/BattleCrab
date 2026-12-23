# Protocol

BattleCrab speaks the Lineage 2 **Interlude** protocol of L2J Mobius CT_0
Interlude: game protocol revision **746**, the revision of the stock Interlude
client. The packet layouts and opcodes are CT_0's; the earlier Classic protocol
(revision 110) is gone.

## Login server

The login protocol is CT_0's (the same as Mobius Classic's): RSA for the
password, Blowfish for the session, and the usual Init, GGAuth, LoginOk,
ServerList and PlayOk exchange. The crypto is checked byte for byte against the
Java classes with golden vectors in `crates/commons/testdata/mobius_ct0_crypto/`
(`crates/commons/src/crypt/`).

## Game server

**Connection.** The client sends `ProtocolVersion` first. The server accepts the
revisions listed in `AllowedProtocolRevisions` (`dist/game/config/Server.ini`,
default `746`) and answers with `KeyPacket`: result 1 and the 8-byte key, or
result 0 and the connection closes.

**Encryption.** `KeyPacket` also carries the `PacketEncryption` flag
(`Server.ini`, CT_0 ships `False`). When it is on, both sides XOR every packet
body with a rolling 16-byte key (8 random bytes from `KeyPacket` and 8 fixed
bytes); the config calls it Blowfish, but it is not. When it is off, the
packets after `KeyPacket` travel unencrypted. The stock client follows the
flag, and so does the `l2_rust` test bot. The cipher is
`crates/gameserver/src/network/cipher.rs`, checked against the Java class by
`crates/gameserver/tests/cipher_vectors.rs`.

**Framing.** Every packet is a 2-byte little-endian length (counting itself),
then the opcode, then the body. Strings are UTF-16LE, ended by a 0 character.

**Opcodes.** The tables follow CT_0's `ServerPackets`, `ClientPackets` and
`ExClientPackets` enums, with Java's names:

| Table | File |
|---|---|
| Server packets | `crates/gameserver/src/network/server_packets/opcodes.rs` |
| Client packets | `crates/gameserver/src/network/client_packets/opcodes.rs` |
| Client `0xD0` sub-opcodes | `crates/gameserver/src/network/client_packets/ex_opcodes.rs` |

They were generated from the CT_0 Java sources by the scripts in
`docs/pure-interlude/tools/` (`extract.py` writes `ct0_protocol.json`,
`gen_tables.py` writes the tables). Each packet builder and reader was then
checked against its CT_0 class.

**System messages.** The message ids are CT_0's `SystemMessageId` table
(`crates/commons/src/system_messages/`). A CT_0 message has an `int` id and
typed parameters. For a message the Interlude client does not have, the server
sends the text itself in the plain `S1` message (`S1_2`).

## Not in the protocol

Classic-only packets (attendance, mentoring, transformations and the like) were
removed with their systems. A client packet the server does not know is
logged and ignored.
