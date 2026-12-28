# Festival of Darkness like official C4: specification

Nothing was changed, built or run. In "(…)", plain numbers are lines of `~/Documents/lineage2off/analysis/vanganth_work/ai.obj.txt`, and `0x…` are functions in `dec_l2server`.
- **C** = CONFIRMED: I read the code or data.
- **P** = PLAUSIBLE: I say what is missing.

**Not readable:** `AddPartyToEventRoom`, `ClearEventRoom` and `GetPartyFromEventRoom` live in L2NPC.EXE. The database side lives in CacheD. Neither is decompiled.

## Main result

- In C4 each of the 10 rooms runs alone, driven by the wall clock. It opens at minute 0, 20 and 40. There is no manager, no sign-up list and no waiting loop. That is why C4 cannot open an arena twice.
- BattleCrab already ships the C4 room data. The `<parameters>` of NPCs 31127-31146 in `dist/game/data/stats/npcs/31100-31199.xml` hold every position, exit and monster id. `spawns.rs` can be deleted, not rewritten.
- Our present arenas (copied from CT_0) are mixed up:
  - several parties are not in the hall next to their guide;
  - the witch ids are reversed;
  - the Dawn arenas use Dusk monsters.

## 0. Rooms and ids (C)

| Room | Max level | Blue / green / red stones | Fee added to the pool (Ancient Adena) | Side points | Dawn guide / witch | Dusk guide / witch | Pad MP regen |
|---|---|---|---|---|---|---|---|
| 1 | 31 | 900 / 540 / 270 | 2700 | 60 | 31127 / 31136 | 31137 / 31146 | +4 |
| 2 | 42 | 1500 / 900 / 450 | 4500 | 70 | 31128 / 31135 | 31138 / 31145 | +3 |
| 3 | 53 | 3000 / 1800 / 900 | 9000 | 100 | 31129 / 31134 | 31139 / 31144 | +3 |
| 4 | 64 | 4500 / 2700 / 1350 | 13500 | 120 | 31130 / 31133 | 31140 / 31143 | +2 |
| 5 | none | 6000 / 3600 / 1800 | 18000 | 150 | 31131 / 31132 | 31141 / 31142 | +2 |

Witch room = 31137 − id (Dawn) or 31147 − id (Dusk). The guide parameter `SibylSilhouette` gives the witch directly.

**Parameters to read from our XML**
- Guide: `RoomIndex`, `SibylSilhouette`, `SibylPosX/Y/Z`, `part_type`, `ShoutSysMsg`.
- Witch:
  - `escape_x/y`: exit. Always take it from the witch, because some guides lack it.
  - `coord_z`: −4895 Dawn, −5151 Dusk.
  - `battle1_1..4`: the four corner leaders.
  - `battle1_N1` and `battle1_N2`: archer positions a and b of corner N. `battle1_N3` exists, but I found no use of it.
  - `stair_1..4`: middle archers.
  - `battle2_1..4`: heavy and light troops.
  - `battle1_npc_name`, `battle1_archer_name`, `battle_slow_type_name(_ex)`, `battle_fast_type_name(_ex)`, `battle_sniper_name`, `battle_supporter_name(_ex)`, `battle_present_name`, `battle_bomb_man_name`: NPC ids. `_ex` = strong version.
- I checked the 31127 and 31136 dumps against the C4 values for room 1. A test should check that all ten are complete.

**Monster ids.** r = room; base = 18059 + 10(r−1) for Dawn, 18009 + 10(r−1) for Dusk.

| Id | Monster | C4 class |
|---|---|---|
| +0 | corner leader | party_leader |
| +1 | its 2 privates | party_private |
| +2 | corner archer | backup_archer |
| +3 / +5 | heavy weak / strong | slow_type |
| +4 | light weak | fast_type_wizard |
| +6 | light strong | fast_type |
| +7 | middle archer | archer |
| +8 / +9 | supporter weak / strong | supporter |
| 18113+r Dawn, 18108+r Dusk | chest | present_npc |
| 18307+2r Dawn, 18297+2r Dusk | flame (bomb) | bomb |
| 18308+2r Dawn, 18298+2r Dusk | evoked spirit | fast_type_private |

**Hall polygons**, corners x,y. They are not in our repository and must be added.

| Hall | z | Corners |
|---|---|---|
| Dawn 1 | −4944..−4744 | -80270,112110; -78103,112104; -78102,114242; -80244,114241 |
| Dawn 2 | −4936..−4736 | -77253,112709; -75111,112708; -75105,114849; -77243,114846 |
| Dawn 3 | −4942..−4742 | -74924,110871; -72691,110878; -72680,113134; -74917,113137 |
| Dawn 4 | −4930..−4730 | -77019,109073; -74876,109073; -74877,111213; -77022,111240 |
| Dawn 5 | −4940..−4740 | -79959,108433; -77835,108438; -77781,110609; -79968,110586 |
| Dusk 1 | −5188..−4988 | -81238,87263; -79149,87266; -79153,89422; -81239,89412 |
| Dusk 2 | −5194..−4994 | -78234,87871; -76168,87870; -76153,89989; -78224,89997 |
| Dusk 3 | −5195..−4995 | -75913,86060; -73841,86086; -73802,88185; -75910,88182 |
| Dusk 4 | −5204..−5004 | -77995,84262; -75893,84260; -75903,86366; -77992,86384 |
| Dusk 5 | −5195..−4995 | -81025,83608; -78909,83606; -78914,85780; -81036,85777 |

**Witch position / exit** (also in the XML, for checking)

| Room | Dawn witch / exit | Dusk witch / exit |
|---|---|---|
| 1 | -79182,113194 / -78936,111274 | -80208,88355 / -79946,86443 |
| 2 | -76175,113801 / -75936,111887 | -77199,88969 / -76944,87050 |
| 3 | -73829,111967 / -75267,111968 | -74862,87136 / -76290,87136 |
| 4 | -75920,110134 / -76178,112053 | -76944,85309 / -77208,87220 |
| 5 | -78930,109525 / -79179,111450 | -79957,84699 / -80208,86615 |

The MP pads in the arena centres already exist and are correct in `dist/game/data/zones/ssq.xml:217-317` (messages 1054 on entering, 1055 on leaving).

## 1. Schedule (C, guide timer 368851-369409)

Each guide tests the clock every 7 s, only while the Seven Signs competition is running. `left` = seconds until the competition ends. Each action happens once per matching minute.

| Clock minute | Condition | Action |
|---|---|---|
| 18, 38, 58 | left ≥ 1080 | Shout 1000317 "The main event will start in 2 minutes. Please register now." |
| 0, 20, 40 | left ≥ 1080 | Shout 1000318 "The main event is now starting." and spawn this room's witch, even if the room is empty |
| 13, 33, 53 | none | Shout 1000319 "The main event will close in 5 minutes." |
| 16, 36, 56 | left ≥ 1200 | Shout 1000320 "The main event will finish in 2 minutes. Please prepare for the next game." |
| 16, 36, 56 | left < 1200 | Shout 1000453 "2 minutes later, the end of the dark ceremonies" |

- **Who shouts:** only 31127 and 31137.
- **Last slot**, when the competition ends at 18:00: the 17:40 opening is the last. 17:56 gives the "end" text. Entry at 17:58 is refused.
- **Server started in mid-slot:** each hall is emptied to its exit when the guide is created (366753). Nothing opens until the next 0/20/40. Started during minute 0/20/40, it opens at once.
- **C4 gap:** entry tests left > 120 s but opening needs 1080 s. If the competition does not end on a slot boundary, a party could pay for a run that never opens. Recommended: refuse entry unless the next opening will have ≥ 1080 s left.
- **Guide's waiting time** (366810-367090): minutes 18-19, 38-39, 58-59 show "Registration possible." Otherwise show (18, 38 or 58 − minute) + " Minute".

## 2. Entry (C, 3294669-3297829)

Page names are `ssq_main_event_acolyte_q0505_NN.htm`.

**Step A: the menu, "take part"**
1. Status is not competition → page 02.
2. Not minute 18-19 / 38-39 / 58-59, or left ≤ 120 → page 22.
3. Otherwise the fee page: Dawn rooms 1-5 = 20f, 20g, 20h, 20i, 20j. Dusk = 20a, 20b, 20c, 20d, 20e.

**Step B: choosing a stone colour.** Tests in this order:
1. Every member on the guide's side, else 01 (names the member).
2. Level within the band, else 04a / 04b / 04c / 04d for rooms 1-4. Room 5 has no test.
3. Status is competition, else 02.
4. Speaker is the leader, else 03.
5. Remember the amount and show page 06 with "Teleport".

**Step C: "Teleport".** Tests in this order:
1. Weight or slots ≥ 80% → system message 1118.
2. For each member in order: **delete all his Blood Offerings**, then:
   - side → 01
   - level → 04a-d
   - highest learned magic level above the band → 26
   - more than 26 quests → 04e
   - pet or servitor out → 31
   - The first failure stops. Offerings already deleted stay deleted.
3. Clock test again → 22.
4. No party or fewer than 5 members → 30.
5. Leader has ≥ 26 quests → `fullquest.htm`.
6. Not leader, wrong side or wrong status → nothing. Better: show 03, 01 or 02.
7. Not enough stones → 21a (Dawn) / 21b (Dusk).
8. Room already holds a party → 05 "Other group members are already participating…".
9. Success, in this order:
   - Take the stones from the leader only.
   - Give every member the festival memo stamped with the entry time. The leader also gets the room number.
   - Skill 4334 removes **all buffs from the party** (range 2000).
   - Teleport the party.
   - Add the fee to this room's pool.
   - Play "ItemSound.quest_accept".

**Placement** (0x438de0): everybody lands exactly on the witch position. The 300 in the script is the **maximum 3D distance from the leader**, not a scatter. The leader always goes and members farther away stay behind. They wait up to 2 minutes in an empty hall.

**When entry closes:** at the end of minute 19 / 39 / 59.

**Do not copy:** hitting a guide while holding exactly 1980 adena opens the arena (367094), and GM item 214 skips the party-size test.

## 3. The run (C unless marked, 369493-376072)

t = seconds since the witch appeared. The witch ticks every 3 s.

### 3.1 Waves
- **Corner leaders, t > 10:** one per corner, with 2 privates each.
  - Until t < 270 a dead leader returns after 8-15 s.
  - The first time a leader falls below 50% HP he calls corner archers: 50% one (position a), 50% two (a and b).
  - At t = 300 idle leaders and all corner archers vanish. Leaders in combat stay.
  - When a leader dies, his idle archers and idle privates vanish.
- **Slot groups.** Each group has 4 slots and a wanted number:

| t greater than | Middle archers (`stair`) | Heavy (`battle2`) | Light set A | Light set B |
|---|---|---|---|---|
| 0 | 1 | - | - | - |
| 300 | 1 | 1 | 1 | 1 |
| 360 | 2 | 2 | 2 | 2 |
| 480 | 3 | 4 | 3 | 3 |
| 600 | 2 | 3 | 2 | 2 |
| 720 | 3 | 3 | 2 | 2 |
| 780 | 3 | 3 | 3 | 3 |
| 840 | 4 | 3 | 3 | 3 |
| 900 | 4 | 4 | 3 | 3 |
| 960 | 4 | 4 | 4 | 4 |

- **Slot rule:** on each tick, if used slots < wanted, take one random free slot (else the next free one). Spawn after `3000 + (1080 − t) × 10` ms. The slot is freed when that monster dies. A lower wanted number removes nobody.
- **Position:** heavy and light spawn at `battle2_N` ± 80.
- **Weak or strong:** heavy and light are strong when `t / 1200 × 100 ≥ rand(0..99)`. Middle archers have one version.
- **Flame, t > 300:** 10% per tick until the first. Later ones need more than 260 s since the last, then 30% per tick.
  - First at witch + (250 + rand100, 250 + rand100). Later at witch − (250 + rand100) on both axes.
  - It walks to the witch, casts Death Bomb 4614 on itself (range 300) and dies.
- **Chests, t > 600:** 10 around the witch, at ±200 + 50 − rand100 on both axes. They live 2 minutes. They flee from any skill hit, and from 30% of normal hits.
- **Swarm:** there is no special swarm moment. At every tick, idle heavy, light, spirits and flames within 2000 are sent to the witch.

### 3.2 Monster behaviour
- All look for players and servitors within 500-600 every 3-5 s. They ignore attackers standing outside the hall. All vanish when t > 1070.
- **Leader:** casts `DDMagic` 10% when the attacker is farther than 100.
- **Heavy:** casts `DDMagic` 3% (strong 40%).
  - When hit by a player: 10% (3% when a clan mate is hit), at most once per 90-150 s per room, it shouts one of three lines. All light troops within 800 then switch to that player.
  - 1000291 "The whole staff concentrates attacks %s!"
  - 1000398 "First %s! Is defeated!"
  - 1000399 "Converging attack! Goal %s!"
- **Light weak:** `W_LongRangeDDMagic` beyond 100, else `W_ShortRangeDDMagic`.
- **Light strong:** `PhysicalSpecial` 3% (strong 20%).
- **Light, both, when attacked from ≥ 200:** 5% (25% if the attacker is a wizard class) it swaps places with the attacker and summons 2 evoked spirits beside him, attacking him. Spirits cast 25%.
- **Supporter:** 3%, strong 20%.
- **Archers:** hold their post and drop targets farther than 500. If put to sleep they vanish after 3-5 s.
- "Strong" is the `IsStrong` parameter. Two data slips leave it off 18015 and 18024. I suggest treating both as strong.

### 3.3 Blood Offerings (item 5901)
Given to the **party leader**, only if the killer (or the servitor's owner) is in this room's party and the leader holds the memo. The party gets system message 1381 (item 5901, amount).

Amount, truncating at each step:
1. n = base
2. n += n × 25 / 100
3. If the leader is within 80 of the corpse (40 for wizard classes): n += n × 30 / 100
4. 50/50: +15% or −7% (wizard: +7% or −15%)

"Spoiled" = a pet, a player outside the party, or somebody outside the hall touched the monster.

| Monster | Base | Spoiled | Normal result, non-wizard leader: far / near |
|---|---|---|---|
| Corner leader | 15 | 3 | 20 or 17 / 26 or 22 |
| Private | 8 | 3 | 11 or 10 / 14 or 13 |
| Corner archer | 3 | - | 3 / 3 |
| Middle archer | 6 | 2 | 8 or 7 / 10 or 9 |
| Heavy weak / strong | 10 / 15 | 3 | 13 or 12, 20 or 17 / 17 or 14, 26 or 22 |
| Light weak (id +4) | 7 | 1 | 9 or 8 / 11 or 10 |
| Light strong (id +6) | 8 | 2 | 11 or 10 / 14 or 13 |
| Supporter weak / strong | 3 / 6 | 2 | 3, 8 or 7 / 3, 10 or 9 |
| Chest | 30 | 3 | 42 or 35 / 55 or 45 |
| Flame killed before exploding | 30 | 3 | same as chest |
| Spirit | 0 | 0 | 0 |

18015 and 18024 have base 5 and 10 if the data slip is kept.

### 3.4 Witch menu (375617; pages `ssq_main_event_sibyl_q0505_01`-`05`)
- **"I think not." (leave)**
  - No party → that player alone is sent out at once.
  - Not leader → 04 "Only the party leader can do that."
  - Leader → 01, then confirm → page 05. Archers and wizards stop attacking. After 7 s everybody in the hall goes to the exit and the room is freed. Witch and monsters stay until 17:50.
- **"Make it harder."**
  - Leader → 02, then confirm → page 03 (refused) if used less than 10 s ago or already 6 extra monsters alive.
  - Otherwise **one supporter** appears within ±500 of the witch, 40% weak / 60% strong. This can be repeated for the whole run.
- C4 does not recheck the leader on the two confirm links. Ours must.

### 3.5 Death, disconnect, party changes
- **Death:** 25% of the normal experience loss, no item drop (areadata 1100-1137). There is no revive in place. "To village" goes to the oracle's own restart points, because the whole oracle is one restart area. Ours already exists: `respawn.xml:47` and `:58`. **C** for the data, **P** for the walk through the restart code.
- **Disconnect, party change:** no script reacts (I searched the witch, guide and monster handlers).
  - A member who leaves the party stays in the hall until the end or walks to the witch to be sent out.
  - A new leader receives later offerings but cannot register, because the room number is only on the first leader.
  - If the party is gone, kills give nothing.
- **Login inside a hall:** the no-restart zones have `restart_time=0` (areadata 1051-1082), so the player should be moved out. **P**.
- **Leaving the game** is not blocked in C4. Nothing in the scripts does it.
- **Music**, range 2000: B06_S01 at t ≈ 0, 120. B07_S01 at 300, 422, 544, 666. B06_F at 846, 966.

## 4. The end (C)

- **t > 1065 (17:45):** the witch shouts 1000380. Its text is badly translated. 1000429 reads better: "The sacrificial offering was enough! Now I deliver you outside for quick preparation!"
- **t > 1070 (17:50):** everybody inside the hall polygon and its z range is sent to the exit beside the guide, ±100 on x and y (0x6edaa0). The room is freed, and witch and monsters vanish. That the call picks only players, not NPCs, is **P** (class test through a virtual call).
- Nobody returns to where they came from, and there is no reward at this point.

## 5. Scores and rewards

### 5.1 Registering, at this room's guide (C, 3297829)
1. All members must have the same memo state as the speaker, else silence.
2. Wrong side → 08. Not competition → 02. Not leader → 10.
3. More than **40 minutes since entry** → 11.
4. Memo from another room → 28.
5. Score = number of offerings (**not ×5**).
6. Compare with the side's record for this room:
   - Not higher → page 12.
   - Higher → page 13, sound "SkillSound2.jewel.celebrate", record stored.
   - With ≥ 3000 offerings (3500 in room 3) → 12a / 13a, which also offer the Rift.
7. In both cases all offerings and memos are removed.
8. The guide shouts the result: fstring 50503 (name, 32/43/54/65, count), or 50504 for room 5 (name, count).

Rift extras on 12a / 13a: teleport the party to (-114796, -179334, -6752), or give each member 20 dimension fragments (item 7079). C4 does not recheck the second one. Ours must.

### 5.2 Records and side points (C, 0x6511d0, 0x5a40b0, 0x650500, 0x7d8300)
- Server guards: competition running, all members on the right side, else message 1367.
- A record is replaced only by a strictly higher score. There is one per side and room, plus one overall per room.
- Side festival points = sum of the room points where that side is **strictly ahead**. A tie gives nobody points. Always recompute the sum, never move points.

### 5.3 End of the competition (C, 0x7d93b0, 0x650a20)
- **Draw:** nothing.
- **Otherwise:** pools of rooms the winning side did not win go to 0. They are shared among the rooms it won, weighted 3, 5, 10, 15, 20 for rooms 1-5. If it won no room, or there is nothing to move, nothing changes.

### 5.4 Claim, during seal validation (C, 3298655, 0x64ff40)
1. Not seal validation → 23. Player not on this guide's side → 08. Side did not win → 24.
2. Not in this room's record party → 17. Already claimed → 19.
3. Pay **pool ÷ number of recorded members** in Ancient Adena (5575), mark this member as paid, page 18. The pool is not reduced, and each member claims for himself.

### 5.5 Other pages (C)
14 top scores (Dawn, Dusk, overall), 15 state of the five rooms, 27 pools, 16 / 16a / 25 / 29 texts.

### 5.6 Database
C4 keeps, per round, room and type (overall / side 1 / side 2): side, score, record time, elapsed time, member count, names, **character ids**, **reward flags**, fee. Fields **C** from the server's cache, exact columns **P** (CacheD). We have score, date, side, cycle and names. We lack ids, claimed flags and elapsed time.

## 6. Per room or shared (C; room occupancy P)

- **Per room and side:** clock counter, witch, monsters, party. Records are per room and side, plus the overall one. The fee pool is one per room.
- **Shared:** the clock, the competition status, side points, and the shouts of the two room-1 guides.
- **A second opening cannot happen:** openings are 20 minutes apart, each fires once, and a run lasts 17:50. Entry exists only in the 2 minutes before, and a room holds one party.

## 7. Differences a player notices

| Subject | BattleCrab now (CT_0) | C4 | Size |
|---|---|---|---|
| Schedule | Timer from server start, long cycles, can open twice | Clock 0/20/40, never twice | medium |
| Empty rooms | Wait a cycle | Open anyway | small |
| Hall, witch, Dawn monsters | Mixed up | Each guide's own hall and monsters | small, data exists |
| Entry | Sign up early, teleported later | 2-minute window, teleport at once | medium |
| Refusals | Few | Pets, learned magic level, weight, distance 300 | small |
| Waves | Fixed times, 60 s respawn | Growing slot groups, strong versions, flames | large |
| Monster behaviour | Ordinary aggressive monster | Focused attack, place swap, fleeing chests, bombs | large |
| "Harder" | Once, a full wave | One supporter, repeatable, 6 alive at most | small |
| Offerings | 1, 2 or 5 per kill | 3 to 55 by monster and leader position | small |
| Score | Offerings × 5, last run's leader | Raw count, within 40 min of entry | small |
| Side points | Moved | Recomputed, tie = none | small |
| Pool reward | Never paid | Paid to each recorded member | medium |
| Leaving the party | Sent out | Stays in the hall | small |
| Death | Revive in place | Oracle restart point | small |
| Logout / restart | Blocked | Allowed | small |
| After the run | Back to origin | Beside the guide | small |
| MP regen | By distance from the centre | Only the pad (already there) | small |

**Settings that lose their meaning:** `AltFestivalManagerStart`, `AltFestivalLength`, `AltFestivalCycleLength`, `AltFestivalFirstSpawn`, `AltFestivalFirstSwarm`, `AltFestivalSecondSpawn`, `AltFestivalSecondSwarm`, `AltFestivalChestSpawn`.
**Kept:** `AltFestivalMinPlayer` (5) and `FestivalOfDarknessWin`. That clan reputation (message 1775) comes from CT_0/Interlude, not C4. I recommend keeping it.

## 8. What cannot be copied directly

- **HTML:** the 78 C4 pages are neither in our data nor in CT_0. English UTF-16 copies are in `~/Documents/lineage2off/extracted/vanganth/ReleaseVanganth_02_11_16_Null/HTML/`. Their links (`menu_select?ask=…`, `quest_accept?…`, `<?name?>`) must be rewritten as our bypasses. Page 04e says 15 quests while the script allows 26.
- **Shout texts:** I found none of the four ids I searched (1000317, 1000380, 1000453, 1000291) in our source or data. Send them as plain text with `npc_shout_text`. 50503 is "[%s in rite has obtained the %s minute below %s.]" and 50504 "[%s founded a %s minute record in non-rank limit rite.]". Both need rewording, for example "%s has obtained %s offerings in the rite for levels below %s."
- **NPCs:** all ids exist with their parameters. But 18299-18318 (flames and spirits) are type `Folk`, so they cannot be attacked. They must become `FestivalMonster`.
- **System messages** 1054, 1055, 1118, 1367, 1381: all present in our `sm_ids`.
- **Music:** B06_S01, B07_S01 and B06_F are not in CT_0 or our data. Check the client's music folder. A missing file should only mean silence.
- **Group-only visibility** (PrivateID): C4 marks party members with a group id. With one party per hall it can be skipped.
- **Existing quest 505** (`crates/gameserver/src/scripts/q00505_blood_offering.rs`): its witch links teleport to the *other* side's oracle, and 31135 has z = +5153. C4 witches have no such link. Remove the witch part, keep the guide and Rift parts.

## 9. Implementation plan

Folder: `crates/gameserver/src/game_loop/seven_signs/festival/`. Each step can be tested alone.

1. **Rooms from data.** New `rooms.rs`: 10 rooms built from NPC parameters plus the polygons above. Fix `guide_of` for witches and the 20 `Folk` types. *Test:* all 10 complete, witch and exit match section 0, exit lies outside the polygon.
2. **Clock.** Replace `start_manager`, `schedule_step`, `handle_step`, `begin_unless_nobody`, `minutes_to_next_*`, `finish_run` and `FestivalStep` by one periodic check using `world.now_millis()` in **server local time**. Keep a "last slot handled" value per room. *Test:* each minute, last slot, start in mid-slot, two checks in the same minute open once.
3. **Entry.** Rewrite `sign_up`, `pay_stones` and `place_is_taken` in the order of section 2. Keep `max_class_skill_magic_level` and `strip_effects`. Keep the memo on the player (entry time, room), saved so it survives a relog. Convert the pages. *Test:* one per refusal, plus success.
4. **Run.** Replace `open_arena`, `spawn_monsters`, `move_monsters_to_center`, `handle_respawn`, `SpawnKind` and `spawns.rs` by the 3 s tick and slot groups. Rewrite `increase_challenge`, `leave` and `end_arena`. *Test:* wanted numbers at each time, freed slots, empty hall at 17:50, a late delayed spawn never appears after the end.
5. **Offerings.** Rewrite `on_monster_killed`. *Test:* table 3.3.
6. **Monster behaviour.** In this order: hall limit, archers, chests, flames, focused attack, place swap. This is the only step that can wait without breaking the rest.
7. **Records.** Rewrite `register_score`, `set_final_score` and `add_festival_score` (recompute, no ×5). New migration: member ids, claimed flags, elapsed time. **Old scores are ×5**, so divide them by 5 or start at a new period.
8. **Pools.** Rewrite `add_accumulated_bonus`, `take_accumulated_bonus` and `pay_bonus`. Distribute at the end of the competition. Mark paid and give the item together, so a crash cannot pay twice.
9. **Remove CT_0 parts:**
   - functions: `set_participants`, `update_participants`, `festival_of`, `on_left_party`, `may_leave_world`, `regen_multiplier`, the return to origin in `relocate_player`
   - callers: `net/session.rs:127,141`, `restart.rs:47`, `party/membership.rs:273,356`, `stats/regen.rs:62`
   - the eight settings
   - `rewards.rs:1114` and `player_death.rs:320` keep their effect, but must test "inside a hall" instead of "is a participant"
   - `summoning.rs:218` and `client/bypass.rs:370` also call the festival code and need review

**Keep:** `apply_loaded`, `save`, `reset`, `reward_highest_ranked`, `reward_member_clan`, the high-score packet, `date` handling (but show the month from 1).

**Tests in `seven_signs_festival_tests.rs`**
- **Keep:** `the_record_window_shows_the_festival_high_scores`, `the_best_party_ever_earns_its_clans_reputation`, `festival_monsters_are_always_aggressive`.
- **Rewrite:** `the_leader_signs_the_party_up_by_paying_seal_stones`, `a_paid_place_cannot_be_taken_over`, `the_fee_is_refused_once_the_festival_has_started`, `only_a_full_party_of_the_guides_side_and_level_can_sign_up`, `a_festival_takes_the_party_into_the_arena_and_back`, `a_kill_gives_the_party_leader_blood_offerings_and_the_spot_refills`, `the_increased_challenge_spawns_more_monsters_once`, `the_best_score_gives_the_side_the_level_ranges_points`, `a_member_who_was_not_the_leader_cannot_register`, `the_points_move_from_the_side_that_loses_the_lead`, `a_member_who_leaves_the_party_is_sent_out_of_the_arena`, `the_bonus_share_leaves_the_pool_without_being_paid`, `the_high_scores_page_counts_months_from_zero`, `the_seven_signs_periods_start_stop_and_reset_the_festival`.
- **Delete:** `nobody_signed_up_means_waiting_a_cycle`, `participants_cannot_leave_the_game_once_sign_ups_close`, `ct0_finds_dusk_participants_one_level_range_off`.

## 10. Decided on 2026-12-28

1. Correct C4's own mistakes: the unguarded confirm links and fragment gift, a payment for a run that never opens, and
   the missing strong flag on 18015 and 18024.
2. Rewrite the badly translated texts in clear English.
3. Keep the Interlude clan reputation reward for the best party.
4. Divide the saved scores by 5.
