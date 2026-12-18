"""Inventory BattleCrab's server packet builders: for each fn under network/
that creates a PacketWriter, the first opcode it writes (and Ex sub-opcode)."""
import json, os, re, sys
root = sys.argv[1]
consts = {}
for dp, _, fs in os.walk(root):
    for f in fs:
        if f.endswith(".rs"):
            for m in re.finditer(r"const ([A-Z0-9_]+): (?:u8|i16|u16) = (0x[0-9A-Fa-f]+|\d+)", open(os.path.join(dp, f)).read()):
                consts.setdefault(m.group(1), int(m.group(2), 0))
rows = []
for dp, _, fs in os.walk(root):
    for f in sorted(fs):
        if not f.endswith(".rs"):
            continue
        path = os.path.join(dp, f)
        src = open(path).read()
        cut = src.find("#[cfg(test)]")
        if cut >= 0:
            src = src[:cut]
        # split into fn chunks
        for m in re.finditer(r"\n\s*(?:pub(?:\([a-z]+\))?\s+)?fn\s+([a-z0-9_]+)", src):
            start = m.end()
            nxt = re.search(r"\n\s*(?:pub(?:\([a-z]+\))?\s+)?fn\s+[a-z0-9_]+", src[start:])
            body = src[start: start + nxt.start() if nxt else len(src)]
            if "PacketWriter" not in body:
                continue
            w = re.search(r"write_u8\(\s*([A-Za-z0-9_:]+)\s*\)", body)
            if not w:
                continue
            op = w.group(1)
            sub = None
            after = body[w.end(): w.end() + 120]
            s = re.match(r"\s*;?\s*(?://[^\n]*\n\s*)?\w+\.write_(?:i16|u16)\(\s*([A-Za-z0-9_:]+)", after)
            name = op.split("::")[-1]
            val = int(op, 0) if re.match(r"^(0x[0-9A-Fa-f]+|\d+)$", op) else consts.get(name)
            if val == 0xFE and s:
                sub = s.group(1)
            subval = None
            if sub:
                sn = sub.split("::")[-1]
                subval = int(sub, 0) if re.match(r"^(0x[0-9A-Fa-f]+|\d+)$", sub) else consts.get(sn)
            rows.append({"file": os.path.relpath(path, root), "fn": m.group(1), "op": op, "val": val, "sub": sub, "subval": subval})
json.dump(rows, open(sys.argv[2], "w"), indent=1)
print(len(rows), "builders;", sum(1 for r in rows if r["val"] is None), "unresolved")
