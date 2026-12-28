# Review 5: sieges, clan halls, raid bosses and crafting, compared with C4 and CT_0

Date: 2026-12-28, on `12a459d2f`. Found by reading code only: nothing was reproduced in a test or in the game.

- **Checked**: the main claim was read a second time in the BattleCrab code. **Reported**: found by the comparison, not read again.
- Paths are under `crates/gameserver/src/game_loop/` unless they start with `scripts/`, `data/` or `dist/`. Addresses such as `0x4ae400` are functions in the official C4 `L2Server.exe`.
- The user approved fixing all the bugs of section 1 and adding X1 to X3 on 2026-12-28.
- **Rule decided on 2026-12-28:** follow C4. Use CT_0 only for features C4 does not have. Discuss big bugs in C4 itself. The "Follow" column was written before this rule: read the C4 code of each bug first.

## 1. Bugs to fix first

### Crafting and trade

| Id | Problem | Where | Follow | Status |
|---|---|---|---|---|
| K1 | Goods offered in a trade can be crafted or crystallized away before the swap. The other player still pays in full. | `commerce/trade.rs:497` | CT_0: check the offer again at the swap, and refuse crafting and crystallizing during a trade | Checked |
| K2 | Crystallizing an enchanted item ignores the enchant bonus. | `items/handlers.rs` uses `crystal_count`, not `crystal_count_at()` | CT_0 | Checked |
| K3 | A workshop owner can raise the price while a customer looks at it. | `network/client_packets/commerce.rs:284` drops the third number. C4 compares it (`0x82c3f0`, message 1404). CT_0 has the same bug. That the Interlude client sends the price is not proven. | C4 | Checked |
| K4 | Crafting in combat is allowed, although `CraftingInCombat = False`. | `commerce/crafting.rs`, `Player.ini:537` | Read the setting. It stays `False`. C4 has no combat check (`0x868fd0`) | Checked |

### Castle sieges

| Id | Problem | Where | Follow | Status |
|---|---|---|---|---|
| S1 | Each castle gets one automatic siege, then none until a restart. | `siege/schedule.rs:239` arms the timer while the siege runs, and `end_siege` never arms it again | CT_0 | Checked |
| S2 | Sieges start with no attackers. | `siege/schedule.rs:232` | CT_0 | Checked |
| S3 | Registrations are never cleared after a siege. | `siege/mod.rs`, `end_siege` | CT_0 | Checked |
| S4 | A clan whose headquarters survived cannot plant one in the next siege. | `siege.flags` is not emptied | CT_0 | Checked |
| S5 | Single-target resurrection is always refused, and mass resurrection always works. | `combat/death/resurrect.rs:33-91` | **C4** (`0x815ed0`, `0x49d670`): attackers need a standing headquarters, defenders at least two standing control towers | Checked |
| S6 | Defenders can break their own gates, and players can break walls. | `siege/doors.rs:71`, `data/door_data.rs` (`isWall` not loaded) | CT_0 | Checked |
| S7 | A capture teleports online attackers to town from anywhere in the world. | `siege/capture.rs:324` | **C4, decided** (`0x4a5530`): only people inside the castle grounds who are not defenders are moved, attackers to their headquarters | Checked |
| S8 | The captor's allies stay enemies after a capture. | `siege/capture.rs:180` | CT_0 | Checked |
| S9 | A clan can cancel its registration at any time, even during the battle. | `siege/packets.rs:171` | CT_0 | Checked |

### Contested clan halls

| Id | Problem | Where | Follow | Status |
|---|---|---|---|---|
| H1 | The final round has no time limit. C4 ends it after 40 minutes without an owner (`0x7ee860`). | `hall_siege/flag_war.rs:580-614` | C4 | Checked |
| H2 | A clan without a warrior cannot be eliminated, so an owner who picks none cannot lose. | `hall_siege/flag_war.rs:441` | C4 (`0x7e8fc0`) | Checked |
| H3 | Registration skips the rules on clan level 4 and on owning a castle or hall. | `hall_siege/flag_war.rs:947-1006` | C4 | Checked |
| H4 | A restart near a siege postpones it by 14 days, after a boss-hall owner already lost the hall. | `hall_siege/mod.rs:82, 250` | C4 | Checked |
| H5 | A siege that too few clans join stops all later ones until a restart. | `hall_siege/mod.rs:353`, `flag_war.rs:321` | C4 | Checked |

### Raid bosses

| Id | Problem | Where | Follow | Status |
|---|---|---|---|---|
| B1 | Anyone can pick up raid loot at once when no command channel has the claim. `RaidDropProtectionTime = 300` is never read. | `combat/death/rewards.rs:183` | Read the setting. It stays at 300, the value from C5 on (C4: 15) | Checked |
| B2 | The servitor of a player who is too high-level is not cursed. | `npc/bosses/raid_curse.rs:78` | CT_0 | Checked |
| B3 | **Not a bug in C4**: the boss casts the curse after the hit (`ai.obj` 307866), so the damage stands. C4 also removes the cursed attacker from the hate list, which is still to add. | `combat/damage.rs:413` | C4 | Checked |
| B4 | Ordinary raid bosses do not slow strider riders. | only the lair bosses cast 4258 | CT_0 `RaidBoss.addDamage` | Checked |
| B5 | A monster that gives up a chase keeps its hate list, so it can attack again. | `npc/ai/think.rs:566` | CT_0 `AttackableAI.java:820` | Checked |
| B6 | Valakas' health and place are not saved, so a restart in the middle of the fight loses the progress. | `npc/bosses/grand_boss.rs:301` | CT_0 | Checked |

## 2. C4 features that BattleCrab and CT_0 both lack

| Id | C4 behaviour | Status |
|---|---|---|
| X1 | **No safe spots.** A raid boss that fails to reach its target more than 10 times teleports onto it (`ai.obj` 308195-308432). | The teleport was checked, the exact numbers are reported |
| X2 | **Queen Ant uses skills**: Strike 4018, Sprinkle 4019 and Brandish 4017 (214620-216541). In BattleCrab she only has normal attacks. | Skill use checked, ids and chances reported |
| X3 | **Orfen's area paralysis** 4064, 20 % chance (218720-218795). | Skill checked, chance reported |
| X4 | **A siege resumes after a restart**, with its time, headquarters, towers and doors (`0x5262c0`, `0x5251e0`, `0x52d500`, `0x527260`). | Reported |
| X5 | A castle cannot change hands again within 300 seconds (`0x4a7aa0`). | Reported |

## 3. Medium and small findings

**Castle sieges**
- S10: hired mercenaries stay for later sieges for free (`siege/mod.rs`, `end_siege`). Reported.
- S11: player-owned castles also get the free NPC guards. Reported.
- S12: castle trap upgrades are sold but do nothing (`siege/treasury.rs:647`). Checked.
- S13: no early end when the only attacker takes an unowned castle. CT_0 only. Reported.
- S14: Goddard and Schuttgart fall after one altar. CT_0 needs both, C4 seems to need one. Reported.
- S15: leaving the siege zone flags registered fighters too (`combat/pvp.rs:466`). CT_0 flags only outsiders. Reported.
- S16: missing countdown, "base under attack" and "gate broken" messages, and no 400-unit distance between headquarters. Reported.
- S17: doors that are open by default stay closed after a siege. Reported.

**Clan halls**
- H6: a boss-hall owner loses the hall before the siege even when nobody registers (CT_0). In C4 the owner keeps it. Reported.
- H7: Fortress of Resistance counts damage from earlier sieges (`hall_siege/halls.rs:89, 139`). C4 does not. Reported.
- H8: Bandit Stronghold registration is open for almost two weeks. C4 opens it one hour before. Reported.
- H9: auctions and hall functions do not work, because their pages and data are missing. Known.
- H10: **the unused bidding code can duplicate adena**: an outbid clan is refunded but keeps its bid (`clans/hall_auction.rs:207`). Replace it with CT_0's model before turning auctions on. Checked.
- H11: rent starts 7 days late, and a lost hall keeps its functions. Reported.

**Raid bosses**
- B7: the raid leash switch is only read when the normal monster switch is on. Both are off today. Reported.
- B8: Antharas' regeneration does not start again after a wipe. A CT_0 bug, kept. Reported.
- B9: C4 raids use skills when they are hit, so bigger groups trigger more of them. CT_0 uses a fixed chance. Keep CT_0. Reported.
- B10: C4 raid minions have roles (healers, archers, wizards). Reported.
- B11: healing draws far more hate than in C4. Keep CT_0. Reported.
- Respawn times: Antharas 11 days (C4: 8). Queen Ant, Orfen, Core, Zaken and Baium match C4.

**Crafting**
- K5: a workshop can be opened during a duel, and a dead character can craft. Reported.
- K6: crystallizing works while the player's own store is open (checked), and its success messages are missing (reported).
- K7: a deleted recipe leaves its shortcut on the bar. Reported.
- K8: the workshop setup window forgets the list and prices. Reported.
- K9: no weight or slot check before crafting. C4 refuses, CT_0 does not. Reported.
- K10: a crafter's adena can pass 2,000,000,000. C4 refuses. Reported.
- K11: C4 workshops allow 20 recipes at 250 distance, CT_0 10 at 150. Keep CT_0. Reported.

## 4. What matches

- **Crafting**: 871 recipes have the same product, level, MP cost and success rate as C4. Materials differ on 28; ours are CT_0's. No way to duplicate items or adena was found.
- **Castle sieges**: two hours, every two weeks, clan level 4, registration closing 24 hours before.
- **Clan halls**: 14-day cycle, 5 challengers, 18 members, 200,000 adena.
- **Raid bosses**: base health, regeneration and attack of the seven C4 grand bosses; Zaken's rooms; Baium's angels; Queen Ant's nurses; experience sharing.

## 5. Not checked

Dr. Chaos, Ice Queen's Castle, Frintezza's songs, castle function and door upgrade prices, C4's mercenary limits, function renewal and rights in clan halls, and the inside of `rainbow_springs.rs`.
