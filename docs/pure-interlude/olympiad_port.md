# Olympiad re-port from CT_0

The Olympiad in `game_loop/olympiad/` was ported from Mobius Classic. CT_0
(`java/org/l2jmobius/gameserver/mechanics/olympiad/`, `Hero.java`, the
`OlympiadManager` NPC type in `entity/actor/instance/`) differs in rules,
config and pages. This file records the re-port, done on the
`olympiad-ct0` branch, and what is still missing.

## What CT_0 does differently

- **Config** (`config/Olympiad.ini`, keys `Olympiad*`, not `AltOly*`): start
  20:00, 4 h window, 3 min battles, start points 18, weekly +3, classed list
  needs 5, non-classed 9, battle reward item 6651 (50 classed / 30
  non-classed), gate passes 6651 at 1000 per point, hero bonus 100 points,
  max 10 points per fight, wait time 30 s, period MONTH ×1. No marks per
  point, rank points, dividers or weekly match cap.
- **Registration** (`Olympiad.registerNoble`): classed (by class id) and
  non-classed lists; gates in this order: in comp period, fishing, noble,
  not on a subclass, cursed weapon, inventory 80 % / weight penalty 3, 10
  minutes before the window ends, events, already registered (classed /
  non-classed messages); then a new noble gets 18 points; classed needs 3
  points, non-classed 5.
- **Unregister**: comp period, noble, registered, not already picked for a
  game.
- **Points**: loaded clamped to `[0, 10 × done + 12]`; weekly adds 3 with
  the same clamp.
- **Season**: the round ends on the 1st of next month at 12:00; validation
  24 h; heroes per class from `olympiad_nobles` with done ≥ 5 and won > 0,
  ordered by points, won, ratio, and a tie with the next row means no hero;
  Soul Hounds 132/133 share one crown (not in Interlude data, harmless).
- **Ranks / passes** (`loadNoblesRank`, `getNoblessePasses`): eom nobles
  with done ≥ 9 ranked by points; top 1 %/10 %/25 %/50 %/rest = rank 1–5;
  a ranked noble's passes are their points (+100 for a hero), stored as the
  `UNCLAIMED_OLYMPIAD_POINTS` variable; the noble's points go to 0.
- **Leader board** (`getClassLeaderBoard`): eom (ShowMonthlyWinners) nobles
  of the class with done ≥ 4, by points, done, won; at least 10 names,
  more while the points tie; sorted by name.
- **Manager NPC** (`OlympiadManager` instance): `OlympiadDesc <n><suffix>`
  (noble_desc pages, `0` = noble_main), `OlympiadNoble 1–10`
  (unregister, waiting list, points, register non-classed / classed,
  settle passes page, multisell 102 / 103, last points, take passes),
  `Olympiad 1` (observe list with arena titles), `Olympiad 2_<class>`
  (ranking), `Olympiad 3_<arena>` (spectate), `Olympiad 4` (hero list).
  A subclass gets `noble_desc5.htm`, a non-noble or below 3rd class
  `noble_desc6.htm`.
- **Monument** pages are `html/olympiad/hero_main.htm` (done, see
  `scripts/monument_of_heroes.rs`).

## Parts

1. [x] Config: CT_0 keys and values, `dist/game/config/Olympiad.ini` from CT_0.
2. [x] Registration, unregistration, waiting list, points clamp, weekly points.
3. [x] Manager NPC bypasses (`game_loop/olympiad/manager.rs`);
       `scripts/oly_manager.rs` deleted.
4. [x] Matches (`game_loop/olympiad/matches.rs`): pairing, the 22 stadiums,
       the countdowns, buffs, the fight, the result, points, rewards, the
       fight log (`olympiad_fights`).
5. [x] Season: end, validation, heroes, eom, passes.
6. [x] Observers and the arena list.

## Not ported, or not like CT_0

- **The stadium zone** (`OlympiadStadiumZone`) is loaded as a PvP zone. Its
  other rules are missing: no restart point inside, no bookmark teleport, no
  landing, no Summon Friend, and outsiders are not sent away.
- **On the port** CT_0 also takes away clan, castle and hero skills for the
  match, removes cubics, unequips the restricted items
  (`OlympiadRestrictedItems`) and the over-enchanted ones
  (`OlympiadEnchantLimit`), and resets soulshots. None of this is done yet.
- **Dualbox / anti-feed** checks are not ported.
- **The `_match` link** (a hero's fight history, `Hero.showHeroFights`) is
  not ported; `_diary` is.
- **CT_0 bug fixed**: `OlympiadGameManager` picks the second fighter with an
  index from the list before the first was removed, which can go out of
  range; the port draws from the list as it is after the first removal.
- **As in CT_0**: no damage tie-break (`addDamage` is never called), so a
  fight that runs out with both alive is a draw; the hero bonus on gate
  passes only counts claimed heroes, and at the round end a new crown is not
  claimed yet, so it never applies.
- **The gate-pass message** says "earned" where CT_0 says "obtained".
- **Database**: the `comp_done_week` column is still written, always 0.
