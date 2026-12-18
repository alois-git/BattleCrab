"""Extract Mobius CT_0_Interlude's game protocol map: opcode, enum name, Java
class, connection states and source file, for both directions."""
import json, os, re, sys

ROOT = sys.argv[1] + "/java/org/l2jmobius/gameserver/network"
out = {"client": [], "client_ex": [], "server": []}

def parse_client(fname, key, ex):
    src = open(f"{ROOT}/{fname}").read()
    for m in re.finditer(r"^\s+([A-Z0-9_]+)\((0x[0-9A-Fa-f]+),\s*([A-Za-z0-9_]+::new|null)((?:,\s*ConnectionState\.[A-Z_]+)*)\)", src, re.M):
        name, op, ctor, states = m.groups()
        cls = None if ctor == "null" else ctor[:-5]
        path = None
        if cls:
            for dp, _, fs in os.walk(f"{ROOT}/clientpackets"):
                if cls + ".java" in fs:
                    path = os.path.relpath(os.path.join(dp, cls + ".java"), sys.argv[1])
        out[key].append({"name": name, "opcode": int(op, 16), "class": cls, "file": path,
                         "states": re.findall(r"ConnectionState\.([A-Z_]+)", states)})

parse_client("ClientPackets.java", "client", False)
parse_client("ExClientPackets.java", "client_ex", True)

src = open(f"{ROOT}/ServerPackets.java").read()
users = {}
for dp, _, fs in os.walk(f"{ROOT}/serverpackets"):
    for f in fs:
        if f.endswith(".java"):
            p = os.path.join(dp, f)
            for n in set(re.findall(r"ServerPackets\.([A-Z0-9_]+)\.writeId", open(p).read())):
                users.setdefault(n, []).append(os.path.relpath(p, sys.argv[1]))
for m in re.finditer(r"^\s+([A-Z0-9_]+)\((0x[0-9A-Fa-f]+)(?:,\s*(0x[0-9A-Fa-f]+))?\)", src, re.M):
    name, op, sub = m.groups()
    out["server"].append({"name": name, "opcode": int(op, 16), "sub": int(sub, 16) if sub else None,
                          "files": sorted(users.get(name, []))})
json.dump(out, open(sys.argv[2], "w"), indent=1)
for k, v in out.items():
    print(k, len(v), "unhandled/unused:", sum(1 for e in v if not (e.get("class") or e.get("files"))))
