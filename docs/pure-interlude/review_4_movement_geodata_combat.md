# Fourth review: movement, geodata and combat against official C4 and CT_0

Made on 2026-12-28 on `interlude-ct0` (`4c2d2af12` plus the uncommitted fixes of that day). **Everything below is
fixed on the same branch since then, except G12, which is left for later.** The tables describe the code before the
fixes.

Three reviewers read BattleCrab, the official C4 server (decompiled `L2Server.exe`) and CT_0. Nothing was reproduced in
a running server.

How to read the tables:

- **Checked** = the BattleCrab code was read a second time and the claim holds. **Reported** = found by one reviewer only.
- **Follow** says which server the fix should copy. "Both" means C4 and CT_0 agree.
- Paths start at `crates/gameserver/src/`. `GL` is `game_loop`.

Decided differently from the "Follow" column: M3 (fall damage), M8 (distance limit), G3 (door height) and C9 (cast
interruption) follow C4. The remaining differences from CT_0 are listed in `docs/PURE_INTERLUDE.md`. Nothing has been
tried in a real client yet.

## Movement (M)

| # | Finding | Where | Follow | Status |
|---|---|---|---|---|
| M1 | Root does not stop someone who is already moving | `GL/skills/effects/continuous.rs:391,465`, `model/movement.rs` | Both | Checked |
| M2 | Slow, haste and run/walk are ignored until the current move ends (`total_ticks` is fixed at the start) | `model/movement.rs:103` | Both | Checked |
| M3 | Walking across a valley can count as a fall and cost a third of max HP or more. The server moves in a straight line through the air and compares that height with the client's | `model/movement.rs:103`, `GL/space/falling.rs:135` | CT_0 `moveStep` | Checked; not seen in play |
| M4 | A feared player can click and walk back. The shove also happens before the resist roll, and does not end the attack or cast | `GL/skills/abnormal.rs:196`, `GL/space/position.rs:106`, `GL/skills/effects/mod.rs:886` | CT_0 | Control checked, rest reported |
| M5 | A pet or servitor stays at the corpse after killing its target | `GL/servitor/ai.rs:98` | CT_0 | Checked |
| M6 | NPCs and pets already walking look motionless when they come into view | `GL/space/visibility.rs:161,202` | Both | Checked |
| M7 | Pet Stop and Hold send no `StopMove`, so the pet keeps running on screen | `GL/servitor/ai.rs:107` | CT_0 | Checked |
| M8 | `CannotMoveAnymore` is trusted at any time, so a modified client can place itself anywhere | `GL/space/position.rs:809` | CT_0, plus a distance limit | Checked |

Smaller, reported: a queued move or late route can start after a stun; a move request to one's own position does not
stop the server move; arrow-key movement is treated as a click; slowed monsters keep their old speed on screen; pets
walk onto the owner's exact spot.

## Geodata (G)

| # | Finding | Where | Follow | Status |
|---|---|---|---|---|
| G1 | A player walking to a target goes through walls and closed doors | `GL/combat/intent.rs:790` | Both | Checked |
| G2 | The path search ignores closed doors, and a closing door does not stop walkers | `geo/path.rs`, `GL/space/position.rs:500` | CT_0 | Checked |
| G3 | Some closed doors block nothing, because their collision starts at or above the floor (57 of 522 doors measured) | `data/door_data.rs:69` | CT_0 `getZMin` | Code checked, count reported |
| G4 | Line of sight refuses about 2.5 % of the sampled targets that both references allow | `geo/mod.rs:358` | CT_0 | Reported |
| G5 | With no path found, nobody moves. The search also gives up early (13 % of sampled reachable targets) | `GL/space/position.rs:500`, `geo/path.rs:16` | CT_0 | No-move checked, count reported |
| G6 | Clicks beyond 3000 units skip the wall check | `GL/space/position.rs:443` | CT_0 | Reported |
| G7 | Arrows and spells are not re-checked against walls when they land. Do G4 first | `GL/combat/attack.rs:486` | CT_0 | Reported |
| G8 | The north-west diagonal checks the wrong cell | `geo/mod.rs:280` | Both | Checked |
| G9 | Scattered teleports can land behind a wall | `GL/combat/death/restart.rs:458` | CT_0 | Reported |
| G10 | Swimming and flying NPCs are put on the ground | `GL/npc/ai/movement.rs` | Both | Reported, not proven |
| G11 | Attacking some closed doors can answer "cannot see target" | `GL/combat/attack.rs:60` | CT_0 | Reported, not proven |
| G12 | A late path reply can restart an old move | `GL/space/position.rs:330,518,823` | - | Reported, rare |

BattleCrab's `geo/` is a port of an older Mobius engine. CT_0 has since rewritten its engine and path search, so
comments such as "same as Java" and "kept for parity" there are out of date.

## Combat (C)

| # | Finding | Where | Follow | Status |
|---|---|---|---|---|
| C1 | Auto-soulshots almost never boost physical skills: the swing spends the shot and nothing recharges it before the skill | `GL/skills/cast/start.rs:62` | Both | Checked |
| C2 | On an area skill only the first target gets the shot bonus | `GL/skills/cast/lifecycle.rs:255`, `GL/skills/effects/mod.rs:986` | Both | Checked |
| C3 | A monster that heals or buffs itself in a fight gains hate on itself and can attack itself | `GL/skills/cast/lifecycle.rs:290`, `GL/npc/minions.rs:377` | CT_0 | Checked |
| C4 | In a castle siege, area skills treat enemy players as friends | `GL/skills/affect.rs:1171` | Both (use `pvp::is_siege_friend`) | Checked |
| C5 | The peace zone is checked at the click only, so you can keep hitting a player who runs into town | `GL/combat/intent.rs:440`, `GL/combat/attack.rs:30` | Both | Checked |
| C6 | Peace zones ignore pets and servitors, as attackers and as targets | `GL/space/zones.rs:345` | Both | Checked |
| C7 | Attacking someone's pet or servitor never flags you | `GL/combat/pvp.rs:344` | Both | Checked |
| C8 | A flagged party, clan or alliance member is attackable without Ctrl | `GL/combat/pvp.rs:181` | CT_0 order | Checked |
| C9 | Damage never interrupts a monster's cast, but does interrupt physical skills | `GL/combat/damage.rs:672` | CT_0 | Checked |
| C10 | A polearm sweep hits monsters only, never players. Do C7 and C8 first | `GL/combat/attack.rs:435` | CT_0 | Checked |
| C11 | A reflected debuff skill also sends its damage back | `GL/skills/cast/lifecycle.rs:263` | CT_0 | Code checked, C4 not read |
| C12 | A hit never frees a monster from stun | `GL/combat/damage.rs:164` | Both | Checked |
| C13 | Cursed weapon hits do not empty CP | `GL/combat/attack.rs` | CT_0 | Reported |

## Suggested order

1. **Abuse and unfair damage:** M8, G1, C5, C6, C7, C8, M3.
2. **Skills that do not work:** M1, C1 with C2, C4, M2, M4, C3.
3. **Doors and paths:** G8, G3, G2, G5 with G6, then G4.
4. **Everyday behaviour:** M5, M6, M7, C9, C10, C12.
5. **The rest.**

M2 and M3 change the same function and should be done together.

## Not reviewed

Boats, swimming NPCs, death details of servitors, damage transferred to a servitor or party, resurrection, and most of
the duel code. The fixes of 2026-12-24 were found in place where checked. Not re-checked: reuse divided by speed, heal
without a shot, the land-rate limit, and the party bonus.
