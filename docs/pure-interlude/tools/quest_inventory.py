#!/usr/bin/env python3
"""Regenerate docs/pure-interlude/quest_inventory.{tsv,md}.

Usage (from the BattleCrab repo root):
    python3 -I docs/pure-interlude/tools/quest_inventory.py \
        /home/alo/git/lineage2/L2J_Mobius/L2J_Mobius_CT_0_Interlude

Scans every CT_0 quest folder (dist/game/data/scripts/quests/Q*) and the Rust
scripts (crates/gameserver/src/scripts/*.rs) and writes:
  - quest_inventory.tsv : one row per CT_0 quest
  - quest_inventory.md  : summary, stale Rust files, batches, engine gaps
A Rust quest counts as "ported" when its file's first doc line says
"CT_0 port of" (the reference-port header convention).
"""
import collections
import glob
import os
import re
import sys

CT0_ROOT = sys.argv[1] if len(sys.argv) > 1 else \
    "/home/alo/git/lineage2/L2J_Mobius/L2J_Mobius_CT_0_Interlude"
CT0 = os.path.join(CT0_ROOT, "dist/game/data/scripts/quests")
RS = "crates/gameserver/src/scripts"
OUT = "docs/pure-interlude"
N_BATCHES = 5

FEATURES = [
    ("kill", r"addKillId\("), ("attack", r"addAttackId\("),
    ("party", r"getRandomPartyMember"), ("dropRandomly", r"giveItemRandomly\("),
    ("timer", r"startScriptTimer\("), ("spawn", r"addSpawn\("),
    ("firstTalk", r"addFirstTalkId\("), ("skillSee", r"addSkillSeeId\("),
    ("spawnId", r"addSpawnId\("), ("aggro", r"addAggroRangeEnterId\("),
    ("spellFin", r"addSpellFinishedId\("), ("zone", r"addEnterZoneId\("),
    ("death", r"onDeath\(|addNotifyOfDeath\("), ("htmReplace", r"getHtm\("),
    ("say", r"broadcastSay\(|NpcSay\("),
    ("classChange", r"setPlayerClass\(|setBaseClass\("),
    ("subclass", r"isSubClassActive\(|getSubClasses"),
    ("noble", r"setNoble\(|isNoble\("), ("sevenSigns", r"SevenSigns"),
    ("fishing", r"[Ff]ishing"), ("cursedWpn", r"CursedWeapon"),
    ("clan", r"getClan\(|isClanLeader\(|getClanLeaderQuestState|addReputationScore"),
    ("memo", r"MemoState"),
    ("tutorial", r"showQuestionMark\(|playTutorialVoice\(|showTutorialHTML\(|onTutorialClientEvent"),
    ("saga", r"extends AbstractSagaQuest"), ("playerVars", r"getVariables\(\)"),
    ("cast", r"doCast\(|castSkill\(|MagicSkillUse"),
    ("teleport", r"teleToLocation\(|teleportPlayer\("), ("radar", r"addRadar\("),
    ("pet", r"getPet\(\)|getSummon\(\)|PetData|getControlObjectId"),
    ("siege", r"getSiege\(|SiegableHall|ClanHall"),
    ("instance", r"InstanceManager|getInstanceId"),
    ("forEach", r"executeForEachPlayer"),
    ("soulCrystal", r"levelCrystal|getSCForPlayer|AbsorbCrystal"),
    ("multisell", r"MultisellData"), ("doors", r"openDoor|closeDoor"),
    ("olympiad", r"Olympiad|isHero\(|setHero\("), ("bingo", r"[Bb]ingo"),
    ("sponsor", r"getSponsor|getApprentice"), ("newbie", r"isNewbie\(\)"),
]

# Features whose engine side needs checking / work before the quest can be
# faithful. Value: (label, status in the Rust engine).
ENGINE = {
    "sevenSigns": ("Seven Signs", "MISSING — no SevenSigns manager (period, seal owner, cabal)"),
    "subclass": ("sub-class", "present — expose via QuestCtx if missing"),
    "noble": ("noblesse", "present — `is_noble()`; `setNoble` needs a ctx helper"),
    "fishing": ("fishing", "present, Classic tables; CT_0 fishing data not wired"),
    "cursedWpn": ("cursed weapons", "present"),
    "siege": ("sieges / clan halls", "present (sieges); CT_0 clan-hall functions not ported"),
    "instance": ("instances", "present"),
    "olympiad": ("olympiad / hero", "present"),
    "soulCrystal": ("soul crystal absorb", "present (`ctx_npc` soul-crystal hooks)"),
    "bingo": ("bingo mini-game", "quest-local logic only; port as script state"),
    "tutorial": ("tutorial packets", "present (question mark / tutorial html / voice)"),
    "pet": ("pets", "present"),
    "classChange": ("class change from a quest", "present — `set_class_id`"),
    "newbie": ("newbie flag (first char on account)",
               "MISSING column — `ctx.is_newbie()` is always true for now"),
}

REFERENCE = {1, 37, 300, 370, 401, 641, 652}


def rust_index():
    name_files = collections.defaultdict(set)
    ported = set()
    for f in glob.glob(os.path.join(RS, "*.rs")):
        src = open(f, encoding="utf-8").read()
        base = os.path.basename(f)
        for m in re.finditer(r'"(Q\d{5}_[A-Za-z0-9_]+)"', src):
            name_files[m.group(1)].add(base)
        if "CT_0 port of" in "\n".join(src.splitlines()[:3]):
            ported.add(base)
    return name_files, ported


AI_SCRIPTS_READING_QUEST_STATE = {"four_sepulchers.rs", "tribe_support.rs"}


def main():
    quests = sorted(d for d in os.listdir(CT0)
                    if os.path.isdir(os.path.join(CT0, d)) and re.match(r"Q\d{5}_", d))
    saga_base = os.path.join(CT0, "AbstractSagaQuest.java")
    saga_base_loc = sum(1 for l in open(saga_base, encoding="utf-8") if l.strip()) \
        if os.path.exists(saga_base) else 0
    name_files, ported = rust_index()

    rows = []
    for q in quests:
        files = glob.glob(os.path.join(CT0, q, "*.java"))
        src = "".join(open(f, encoding="utf-8").read() for f in files)
        loc = sum(1 for l in src.splitlines() if l.strip())
        num = int(q[1:6])
        m = re.search(r'super\(\s*-?\d+\s*,\s*"([^"]*)"', src)
        desc = m.group(1) if m else ""
        feats = [n for n, rx in FEATURES if re.search(rx, src)]
        htm = len([f for f in os.listdir(os.path.join(CT0, q))
                   if f.endswith((".htm", ".html"))])
        # The owner is the `qNNNNN_*.rs` file; other files only mention the
        # name (a chain's PARENT, a start gate). Non-q files (saga.rs,
        # tutorial.rs …) own a name only when no q file does, and AI scripts
        # that only read a quest's state never own it.
        mentions = sorted(name_files.get(q, []))
        rust = [f for f in mentions if f.startswith(q[:6].lower())] or \
            [f for f in mentions
             if not re.match(r"q\d{5}_", f) and f not in AI_SCRIPTS_READING_QUEST_STATE]
        status = "ported" if any(f in ported for f in rust) else (
            "replace" if rust else "new")
        rows.append(dict(num=num, dir=q, desc=desc, loc=loc, htm=htm,
                         feats=feats, rust=rust, status=status))

    ct0_names = set(quests)
    stale = collections.defaultdict(set)
    for n, fs in name_files.items():
        if n not in ct0_names:
            for f in fs:
                stale[f].add(n)
    # A file is deletable only if it carries no CT_0 quest name at all.
    ct0_files = {f for n, fs in name_files.items() if n in ct0_names for f in fs}
    deletable = sorted(f for f in stale if f not in ct0_files)
    odd = sorted(f for f in stale if f in ct0_files)

    # TSV
    with open(os.path.join(OUT, "quest_inventory.tsv"), "w", encoding="utf-8") as out:
        out.write("num\tdir\tdescription\tjava_loc\thtm\tfeatures\trust_file\tstatus\tbatch\n")
        batches = make_batches(rows, saga_base_loc)
        batch_of = {r["dir"]: i + 1 for i, b in enumerate(batches) for r in b["rows"]}
        for r in rows:
            out.write(f"{r['num']}\t{r['dir']}\t{r['desc']}\t{r['loc']}\t{r['htm']}\t"
                      f"{','.join(r['feats'])}\t{','.join(r['rust'])}\t{r['status']}\t"
                      f"{batch_of.get(r['dir'], '-')}\n")

    write_md(rows, saga_base_loc, deletable, odd, stale, batches)


def make_batches(rows, saga_base_loc):
    """Contiguous quest-number ranges with ~equal Java LOC (reference ports
    excluded). The saga family (70-100) shares AbstractSagaQuest.java, whose
    LOC is charged to the batch holding Q00070, and is never split."""
    todo = [r for r in rows if r["status"] != "ported"]
    weight = {r["dir"]: r["loc"] for r in todo}
    sagas = [r for r in todo if "saga" in r["feats"]]
    if sagas:
        weight[sagas[0]["dir"]] += saga_base_loc
    total = sum(weight.values())
    target = total / N_BATCHES
    batches, cur, acc = [], [], 0
    i = 0
    while i < len(todo):
        r = todo[i]
        # keep the saga block whole
        if "saga" in r["feats"]:
            block = [x for x in todo[i:] if "saga" in x["feats"]]
            j = i
            while j < len(todo) and "saga" in todo[j]["feats"]:
                j += 1
            block = todo[i:j]
        else:
            block = [r]
        w = sum(weight[x["dir"]] for x in block)
        if cur and acc + w / 2 > target and len(batches) < N_BATCHES - 1:
            batches.append(dict(rows=cur, loc=acc))
            cur, acc = [], 0
        cur.extend(block)
        acc += w
        i += len(block)
    if cur:
        batches.append(dict(rows=cur, loc=acc))
    return batches


def write_md(rows, saga_base_loc, deletable, odd, stale, batches):
    todo = [r for r in rows if r["status"] != "ported"]
    feat_count = collections.Counter(f for r in rows for f in r["feats"])
    L = []
    w = L.append
    w("# CT_0 quest inventory")
    w("")
    w("Generated by `docs/pure-interlude/tools/quest_inventory.py` — do not edit by "
      "hand, rerun it. Per-quest rows (number, folder, description, Java LOC, html "
      "count, features, matching Rust file, status, batch) are in "
      "[`quest_inventory.tsv`](quest_inventory.tsv). How to port one: "
      "[`quest_port_brief.md`](quest_port_brief.md).")
    w("")
    w("## Summary")
    w("")
    w(f"- CT_0 quests: **{len(rows)}** folders, {sum(r['loc'] for r in rows)} non-blank "
      f"Java lines (+ `AbstractSagaQuest.java`, {saga_base_loc} lines).")
    st = collections.Counter(r["status"] for r in rows)
    w(f"- Status: **{st['ported']}** ported from CT_0 (reference ports), "
      f"**{st['replace']}** have a Classic Rust script under the same name "
      f"(replace it), **{st['new']}** have no Rust script (new file).")
    w(f"- Left to port: {len(todo)} quests, "
      f"{sum(r['loc'] for r in todo) + saga_base_loc} Java lines.")
    w("- Feature counts (quests using it): " +
      ", ".join(f"{k} {v}" for k, v in feat_count.most_common()) + ".")
    w("")
    w("Status column: `ported` = the Rust file starts with the `CT_0 port of` header; "
      "`replace` = a Rust file registers this quest name but is a Classic port "
      "(rewrite it from the CT_0 Java, keep the file name); `new` = create "
      "`scripts/qNNNNN_<snake>.rs`.")
    w("")
    w("## Batches for parallel porting")
    w("")
    w("Contiguous number ranges balanced by Java LOC; the reference ports are "
      "excluded. Each batch only adds/rewrites its own `scripts/q*.rs` files, "
      "their tests, and its lines in `scripts/mod.rs` (the only shared file — "
      "add `pub mod` / `Arc::new` lines in number order to keep merges trivial).")
    w("")
    w("| Batch | Range | Quests | Java LOC | replace / new | Notable |")
    w("|---|---|---|---|---|---|")
    for i, b in enumerate(batches):
        rs = b["rows"]
        c = collections.Counter(r["status"] for r in rs)
        notable = collections.Counter(f for r in rs for f in r["feats"]
                                      if f in ENGINE or f in ("timer", "spawn", "saga"))
        w(f"| {i + 1} | Q{rs[0]['num']:05d}–Q{rs[-1]['num']:05d} | {len(rs)} | "
          f"{b['loc']} | {c['replace']} / {c['new']} | "
          + ", ".join(f"{k} {v}" for k, v in notable.most_common()) + " |")
    w("")
    for i, b in enumerate(batches):
        w(f"<details><summary>Batch {i + 1} quests</summary>")
        w("")
        w(", ".join(f"{r['dir']} ({r['loc']}{'' if r['status'] == 'replace' else ', new'})"
                    for r in b["rows"]))
        w("")
        w("</details>")
        w("")
    w("## Quests needing engine features")
    w("")
    w("Detected by grepping the Java; check each before porting. `MISSING` means "
      "the quest cannot be faithful until the engine work lands — port the rest "
      "of the quest, stub the missing call behind a `// TODO(<topic>): …` marker "
      "registered in `crates/tools/tests/coverage_census.rs`, and list it in "
      "`docs/PURE_INTERLUDE.md`.")
    w("")
    w("| Feature | Engine | Quests |")
    w("|---|---|---|")
    for key, (label, status) in ENGINE.items():
        qs = [r["dir"] for r in rows if key in r["feats"]]
        if qs:
            w(f"| {label} | {status} | {', '.join(qs)} |")
    w("")
    w("## Rust quest files with no CT_0 counterpart (delete)")
    w("")
    if deletable:
        w("Every quest name these files register is absent from CT_0. Delete the "
          "file, its `pub mod` + `Arc::new` lines in `scripts/mod.rs`, and its tests "
          "(and their ignored-test ledger rows).")
        w("")
        for f in deletable:
            w(f"- `{f}` — {', '.join(sorted(stale[f]))}")
    else:
        w("None: the Classic quest scripts were deleted on 2026-12-19.")
    if odd:
        w("")
        w("Files that register a CT_0 quest **and** a non-CT_0 name (a stray "
          "literal or a Classic chain reference — fix when re-porting):")
        w("")
        for f in odd:
            w(f"- `{f}` — {', '.join(sorted(stale[f]))}")
    w("")
    w("Quest code outside `q*.rs`: `saga.rs` (`SagaQuest`, the CT_0 port of "
      "Q070–Q100, with data in `q000NN_saga_*.rs`). The AI scripts "
      "`tribe_support.rs` and `four_sepulchers.rs` only read the state of "
      "Q605/Q611 and Q620.")
    w("")
    with open(os.path.join(OUT, "quest_inventory.md"), "w", encoding="utf-8") as out:
        out.write("\n".join(L))


if __name__ == "__main__":
    main()
