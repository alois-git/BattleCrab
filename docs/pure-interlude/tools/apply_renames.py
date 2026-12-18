import json, os, re, sys
ren = json.load(open(sys.argv[1]))
root = sys.argv[2]
changed = 0
for dp, _, fs in os.walk(root):
    for f in fs:
        if not f.endswith(".rs"):
            continue
        p = os.path.join(dp, f)
        s = open(p).read()
        o = s
        in_client = "/client_packets/" in p
        imports_client_op = re.search(r"client_packets::(?:\{[^}]*\bopcodes\b[^}]*\}|opcodes\b)(?! as)", s) is not None
        imports_server_op = re.search(r"server_packets::(?:\{[^}]*\bopcodes\b[^}]*\}|opcodes\b)(?! as)|super::opcodes|(?:^|\n)use [^;]*server_packets::opcodes;", s) is not None
        server_prefixes = [r"server_packets::opcodes::", r"sp::opcodes::"]
        if re.search(r"server_packets::opcodes as op\b", s):
            server_prefixes.append(r"\bop::")
        client_prefixes = [r"client_packets::opcodes::", r"cp::opcodes::", r"\bcop::"]
        ex_prefixes = [r"client_packets::ex_opcodes::", r"\bexop::", r"(?<![a-z_])ex_opcodes::"]
        bare = r"(?<![a-z_:])opcodes::"
        if in_client or (imports_client_op and not imports_server_op):
            client_prefixes.append(bare)
        elif imports_server_op or "/server_packets/" in p or p.endswith(("network/user_info.rs", "network/enter_world.rs", "network/trade.rs")):
            server_prefixes.append(bare)
        elif re.search(bare, s):
            print("AMBIGUOUS bare opcodes:: in", p)
        for prefixes, table in ((server_prefixes, ren["server"]), (client_prefixes, ren["client"]), (ex_prefixes, ren["client_ex"])):
            for old, new in table.items():
                for pre in prefixes:
                    s = re.sub(f"({pre}){old}\\b", lambda m: m.group(1) + new, s)
        if s != o:
            open(p, "w").write(s)
            changed += 1
print("files changed:", changed)
