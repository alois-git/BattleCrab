#!/usr/bin/env python3
"""Transcribe CT_0 Interlude's static SQL seed rows into a Rust module.

Usage: gen_ct0_seed.py <CT_0 dist/db_installer/sql/game> <out.rs>

Reads every INSERT/REPLACE statement of the seeded tables, skipping SQL
comments outside string literals, and emits one `SeedTable` per table: the
column list and each row as a portable SQL tuple literal (numbers bare,
strings single-quoted with '' escaping — MySQL's double-quoted strings and
backslash escapes are normalised so PostgreSQL reads them as values).
"""
import re
import sys

# table -> (file, full column list, text columns)
TABLES = {
    "castle": ("castle.sql",
               ["id", "name", "taxPercent", "treasury", "siegeDate", "regTimeOver",
                "regTimeEnd", "showNpcCrest", "ticketBuyCount"],
               {"name", "regTimeOver", "showNpcCrest"}),
    "clanhall": ("clanhall.sql",
                 ["id", "name", "ownerId", "lease", "desc", "location", "paidUntil",
                  "Grade", "paid"],
                 {"name", "desc", "location"}),
    "castle_siege_guards": ("castle_siege_guards.sql",
                            ["castleId", "id", "npcId", "x", "y", "z", "heading",
                             "respawnDelay", "isHired"], set()),
    "grandboss_data": ("grandboss_data.sql",
                       ["boss_id", "loc_x", "loc_y", "loc_z", "heading", "respawn_time",
                        "currentHP", "currentMP", "status"], set()),
    "announcements": ("announcements.sql",
                      ["type", "author", "content"], {"author", "content"}),
    "forums": ("forums.sql",
               ["forum_id", "forum_name", "forum_parent", "forum_post", "forum_type",
                "forum_perm", "forum_owner_id"], {"forum_name"}),
    "mdt_bets": ("mdt_bets.sql", ["lane_id", "bet"], set()),
    "siegable_clanhall": ("siegable_clanhall.sql",
                          ["clanHallId", "name", "ownerId", "desc", "location", "nextSiege",
                           "siegeLength", "schedule_config"],
                          {"name", "desc", "location", "schedule_config"}),
    "seven_signs_status": ("seven_signs_status.sql",
                           ["id", "current_cycle", "festival_cycle", "active_period", "date",
                            "previous_winner", "dawn_stone_score", "dawn_festival_score",
                            "dusk_stone_score", "dusk_festival_score", "avarice_owner",
                            "gnosis_owner", "strife_owner", "avarice_dawn_score",
                            "gnosis_dawn_score", "strife_dawn_score", "avarice_dusk_score",
                            "gnosis_dusk_score", "strife_dusk_score", "accumulated_bonus0",
                            "accumulated_bonus1", "accumulated_bonus2", "accumulated_bonus3",
                            "accumulated_bonus4"], set()),
    "seven_signs_festival": ("seven_signs_festival.sql",
                             ["festivalId", "cabal", "cycle", "date", "score", "members"],
                             {"cabal", "members"}),
    "dimensional_rift": ("dimensional_rift.sql",
                         ["type", "room_id", "xMin", "xMax", "yMin", "yMax", "zMin", "zMax",
                          "xT", "yT", "zT", "boss"], set()),
    "clanhall_siege_guards": ("clanhall_siege_guards.sql",
                              ["clanHallId", "npcId", "x", "y", "z", "heading", "respawnDelay",
                               "isSiegeBoss"], {"isSiegeBoss"}),
    "random_spawn": ("random_spawn.sql",
                     ["groupId", "npcId", "count", "initialDelay", "respawnDelay",
                      "despawnDelay", "broadcastSpawn", "randomSpawn"],
                     {"broadcastSpawn", "randomSpawn"}),
    "random_spawn_loc": ("random_spawn_loc.sql", ["groupId", "x", "y", "z", "heading"], set()),
    "herb_droplist_groups": ("herb_droplist_groups.sql",
                             ["groupId", "itemId", "min", "max", "category", "chance"], set()),
}

# Column defaults for statements that name fewer columns than the table has.
DEFAULTS = {"grandboss_data": {"respawn_time": "0", "status": "0"}}


def strip_comments(sql):
    """Drop `-- …` and `/* … */` outside string literals."""
    out, i, n, quote = [], 0, len(sql), None
    while i < n:
        c = sql[i]
        if quote:
            out.append(c)
            if c == "\\":
                out.append(sql[i + 1])
                i += 2
                continue
            if c == quote:
                if i + 1 < n and sql[i + 1] == quote:
                    out.append(quote)
                    i += 2
                    continue
                quote = None
            i += 1
            continue
        if c in "'\"":
            quote = c
            out.append(c)
            i += 1
        elif sql.startswith("--", i):
            j = sql.find("\n", i)
            i = n if j < 0 else j
        elif sql.startswith("/*", i):
            i = sql.index("*/", i) + 2
        else:
            out.append(c)
            i += 1
    return "".join(out)


def parse_tuple_values(text, i):
    """Parse one `( … )` starting at text[i] == '('. Returns (values, next_i)."""
    assert text[i] == "(", text[i:i + 40]
    i += 1
    vals, n = [], len(text)
    while True:
        while text[i].isspace():
            i += 1
        c = text[i]
        if c in "'\"":
            q, i, buf = c, i + 1, []
            while True:
                d = text[i]
                if d == "\\":
                    buf.append(text[i + 1])
                    i += 2
                elif d == q:
                    if i + 1 < n and text[i + 1] == q:
                        buf.append(q)
                        i += 2
                    else:
                        i += 1
                        break
                else:
                    buf.append(d)
                    i += 1
            vals.append(("s", "".join(buf)))
        else:
            m = re.compile(r"[^,)\s]+").match(text, i)
            vals.append(("n", m.group(0)))
            i = m.end()
        while text[i].isspace():
            i += 1
        if text[i] == ",":
            i += 1
            continue
        assert text[i] == ")", text[i:i + 40]
        return vals, i + 1


def rows_of(path, table):
    sql = strip_comments(open(path, encoding="utf-8").read())
    stmt = re.compile(
        r"(?:INSERT(?:\s+IGNORE)?|REPLACE)\s+INTO\s+`?%s`?\s*(\(([^)]*)\))?\s*VALUES\s*" % table,
        re.I)
    rows = []
    for m in stmt.finditer(sql):
        cols = [c.strip(" `") for c in m.group(2).split(",")] if m.group(2) else None
        i = m.end()
        while True:
            vals, i = parse_tuple_values(sql, i)
            rows.append((cols, vals))
            while sql[i].isspace():
                i += 1
            if sql[i] == ",":
                i += 1
                while sql[i].isspace():
                    i += 1
                continue
            assert sql[i] == ";", sql[i:i + 40]
            break
    return rows


def literal(kind, raw, text_col):
    if raw.upper() == "NULL" and kind == "n":
        return "NULL"
    if text_col:
        return "'" + raw.replace("'", "''") + "'"
    assert re.fullmatch(r"-?\d+(\.\d+)?", raw), raw
    return raw


def main(src, out):
    lines = [
        "//! CT_0 Interlude's static seed rows, transcribed from",
        "//! `dist/db_installer/sql/game/*.sql` by",
        "//! `crates/migration/scripts/gen_ct0_seed.py` — @generated, do not edit by hand.",
        "//! Each row is a portable SQL tuple literal in [`SeedTable::columns`] order.",
        "",
        "/// One seeded table: its columns and its rows as SQL tuple literals.",
        "pub(crate) struct SeedTable {",
        "    pub table: &'static str,",
        "    pub columns: &'static [&'static str],",
        "    pub rows: &'static [&'static str],",
        "}",
        "",
    ]
    counts = {}
    for table, (fname, columns, text_cols) in TABLES.items():
        rows = []
        for cols, vals in rows_of(f"{src}/{fname}", table):
            cols = cols or columns
            assert len(cols) == len(vals), (table, cols, vals)
            by = dict(zip(cols, vals))
            out_vals = []
            for c in columns:
                if c in by:
                    kind, raw = by[c]
                else:
                    kind, raw = "n", DEFAULTS[table][c]
                out_vals.append(literal(kind, raw, c in text_cols))
            rows.append("(" + ",".join(out_vals) + ")")
        counts[table] = len(rows)
        const = table.upper()
        lines.append(f"pub(crate) const {const}: SeedTable = SeedTable {{")
        lines.append(f'    table: "{table}",')
        lines.append("    columns: &[" + ", ".join(f'"{c}"' for c in columns) + "],")
        lines.append("    rows: &[")
        for r in rows:
            esc = r.replace("\\", "\\\\").replace('"', '\\"')
            lines.append(f'        "{esc}",')
        lines.append("    ],")
        lines.append("};")
        lines.append("")
    open(out, "w", encoding="utf-8").write("\n".join(lines))
    for t, n in counts.items():
        print(f"{t} {n}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
