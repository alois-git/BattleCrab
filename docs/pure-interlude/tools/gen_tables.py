"""Write BattleCrab's opcode tables from Mobius CT_0_Interlude's enums."""
import json, os, re, sys

ct = json.load(open(sys.argv[1]))
net = sys.argv[2]

SERVER_RENAMES = {
    "CASTLE_SIEGE_ATTACKER_LIST": "SIEGE_ATTACKER_LIST", "CASTLE_SIEGE_DEFENDER_LIST": "SIEGE_DEFENDER_LIST",
    "CASTLE_SIEGE_INFO": "SIEGE_INFO", "CHARACTER_SELECTION_INFO": "CHAR_SELECT_INFO",
    "CHAR_CREATE_SUCCESS": "CHAR_CREATE_OK", "CHAR_DELETE_SUCCESS": "CHAR_DELETE_OK",
    "EX_PCCAFE_POINT_INFO": "EX_PC_CAFE_POINT_INFO",
    "EX_PLEDGE_POWER_GRADE_LIST": "PLEDGE_POWER_GRADE_LIST", "EX_PLEDGE_RECEIVE_MEMBER_INFO": "PLEDGE_RECEIVE_MEMBER_INFO",
    "EX_PLEDGE_RECEIVE_POWER_INFO": "PLEDGE_RECEIVE_POWER_INFO",
    "EX_PLEDGE_RECEIVE_SUB_PLEDGE_CREATED": "PLEDGE_RECEIVE_SUB_PLEDGE_CREATED",
    "EX_PLEDGE_RECEIVE_WAR_LIST": "PLEDGE_RECEIVE_WAR_LIST", "EX_PLEDGE_SKILL_LIST": "PLEDGE_SKILL_LIST",
    "EX_PLEDGE_SKILL_LIST_ADD": "PLEDGE_SKILL_LIST_ADD", "FINISH_ROTATING": "STOP_ROTATION",
    "START_ROTATING": "BEGIN_ROTATION", "FRIEND_ADD_REQUEST": "ASK_JOIN_FRIEND", "L2_FRIEND_SAY": "FRIEND_RECV_MSG",
    "L2_FRIEND_LIST": "FRIEND_LIST", "GM_HENNA_INFO": "GM_VIEW_HENNA_INFO", "GM_VIEW_QUEST_INFO": "GM_VIEW_QUEST_LIST",
    "HENNA_UNEQUIP_INFO": "HENNA_ITEM_REMOVE_INFO", "HENNA_UNEQUIP_LIST": "HENNA_REMOVE_LIST",
    "LIST_PARTY_WAITING": "PARTY_MATCH_LIST", "PARTY_ROOM_INFO": "PARTY_MATCH_DETAIL", "LOG_OUT_OK": "LEAVE_WORLD",
    "MACRO_LIST": "SEND_MACRO_LIST", "MAGIC_SKILL_CANCELED": "MAGIC_SKILL_CANCELD",
    "MOVE_TO_LOCATION": "CHAR_MOVE_TO_LOCATION", "NEW_CHARACTER_SUCCESS": "CHAR_TEMPLATES",
    "OBSERVER_START": "OBSERVATION_MODE", "OBSERVER_END": "OBSERVATION_RETURN",
    "PRIVATE_STORE_LIST": "PRIVATE_STORE_LIST_SELL", "PRIVATE_STORE_MANAGE_LIST": "PRIVATE_STORE_MANAGE_LIST_SELL",
    "PRIVATE_STORE_MSG": "PRIVATE_STORE_MSG_SELL", "SAY2": "CREATURE_SAY", "SUN_RISE": "SUNRISE",
    "SUN_SET": "SUNSET", "VERSION_CHECK": "KEY_PACKET",
}
CLIENT_RENAMES = {"MOVE_BACKWARD_TO_LOCATION": "MOVE_TO_LOCATION", "REQUEST_BBS_WRITE": "REQUEST_B_B_SWRITE",
                  "REQUEST_GM_COMMAND": "REQUEST_G_M_COMMAND"}
CLIENT_EX_RENAMES = {"REQUEST_AUTO_SOULSHOT": "REQUEST_AUTO_SOUL_SHOT", "REQUEST_CONFIRM_GEMSTONE": "REQUEST_CONFIRM_GEM_STONE"}

def old_docs(path, renames):
    """Doc comment block per surviving constant name in the old table."""
    docs, buf = {}, []
    for line in open(path):
        s = line.strip()
        if s.startswith("///"):
            buf.append(s)
            continue
        m = re.match(r"pub(?:\(crate\))? const ([A-Z0-9_]+):", s)
        if m:
            n = renames.get(m.group(1), m.group(1))
            if buf:
                docs[n] = buf
        buf = [] if not s.startswith("///") else buf
    return docs

def cls_of(e):
    if e.get("class"):
        return e["class"]
    return ", ".join(os.path.basename(f)[:-5] for f in e.get("files", []))

def emit(path, header, entries, ty, docs, removed_note):
    old = old_docs(path, {}) if False else None
    out = [header, ""]
    for e in entries:
        c = cls_of(e)
        d = docs.get(e["name"])
        if d:
            out.extend(d)
            if c and not any(c.split(",")[0] in x for x in d):
                out.append(f"/// (Java `{c}`.)")
        else:
            out.append(f"/// `{c}`." if c else "/// No packet class in CT_0 (registered, never sent/handled).")
        if e.get("states"):
            out.append(f"/// States: {', '.join(e['states'])}.")
        val = e["sub"] if e.get("sub") is not None else e["opcode"]
        out.append(f"pub const {e['name']}: {ty(e)} = {val:#04X};".replace("0X", "0x"))
    open(path, "w").write("\n".join(out) + "\n")

# ---- server ----
sp = f"{net}/server_packets/opcodes.rs"
docs = old_docs(sp, SERVER_RENAMES)
server = sorted(ct["server"], key=lambda e: (e["sub"] is not None, e["sub"] if e["sub"] is not None else e["opcode"]))
hdr = """//! `ServerPackets` opcodes — L2J Mobius **CT_0_Interlude** (protocol 746).
//!
//! Generated from Mobius's `ServerPackets` enum: one constant per enum entry,
//! named exactly as in Java so the two can be diffed. Base packets are the
//! single-byte `_id1` (`u8`); extended packets are written as [`EX`] followed
//! by their sub-opcode (`i16`). A packet with no constant here does not exist
//! in the Interlude client.

/// The extended-packet prefix: `0xFE` + a little-endian `i16` sub-opcode.
pub const EX: u8 = 0xFE;"""
emit(sp, hdr, [e for e in server if e["name"] != "EX_MAX"],
     lambda e: "i16" if e["sub"] is not None else "u8", docs, None)

# ---- client base ----
cp = f"{net}/client_packets/opcodes.rs"
docs = old_docs(cp, CLIENT_RENAMES)
hdr = """//! `ClientPackets` opcodes (single-byte `_id`) — L2J Mobius **CT_0_Interlude**
//! (protocol 746).
//!
//! Generated from Mobius's `ClientPackets` enum, names exactly as in Java.
//! Each entry lists the `ConnectionState`s Java accepts it in.

/// Extended client packets: `0xD0` + a little-endian `u16` sub-opcode
/// (`client_packets::ex_opcodes`).
pub const EX_PACKET: u8 = 0xD0;"""
emit(cp, hdr, sorted(ct["client"], key=lambda e: e["opcode"]), lambda e: "u8", docs, None)

# ---- client ex ----
ep = f"{net}/client_packets/ex_opcodes.rs"
docs = old_docs(ep, CLIENT_EX_RENAMES)
hdr = """//! Extended (`0xD0`) client sub-opcodes — L2J Mobius **CT_0_Interlude**
//! `ExClientPackets` (protocol 746), names exactly as in Java."""
emit(ep, hdr, sorted([e for e in ct["client_ex"] if e["name"] != "EX_MAX"], key=lambda e: e["opcode"]),
     lambda e: "u16", docs, None)

json.dump({"server": SERVER_RENAMES, "client": CLIENT_RENAMES, "client_ex": CLIENT_EX_RENAMES},
          open(os.path.join(os.path.dirname(sys.argv[1]), "renames.json"), "w"), indent=1)
print("ok")
