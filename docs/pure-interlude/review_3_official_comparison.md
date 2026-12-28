# Third CT_0 review compared with the official server

Compares the 23 findings of [`review_3_findings.md`](review_3_findings.md) with NCSoft's own server.
The comparison was made on BattleCrab at `4c2d2af12`, 2026-12-28.

**Status, 2026-12-28:** findings 1 to 6 and problems N1, N5 and N6 are fixed, each with tests. N3 was a mistake.
Everything else is still open.

## Result

- **All 23 findings are real.** The nine reproduction tests were run again on a scratch copy: all nine fail as the
  review describes. The findings marked [read] were checked in the Rust code.
- **Finding 20 (siege fame) needs a different fix.** Fame should be off; correcting the message is not enough.
- **Five more problems came out of the comparison and the fixes** (N1, N2, N4, N5 and N6 below). N1 could destroy a
  player's enchanted weapon; N6 could overwrite the level of a player's base class.
- For findings 4, 11, 22 and parts of 14, 16 and 17, the official server gives little or no answer, because
  the feature is newer than C4. CT_0 stays the reference there.

## What "official" means here

| Source | What it is | Trust |
|---|---|---|
| `L2Server.exe` | NCSoft's **C4** server, decompiled. Addresses below (`0x…`) are functions in it. | High, for C4 |
| `ai.obj`, Vanganth pack | NPC scripts. C4 plus community additions. | Good for C4 NPCs |
| Vanganth `ItemData`, `SkillData`, `multisell`, html | Extended to Interlude by the community. | A hint only, for anything newer than C4 |
| RaGEZONE pack | Older NCSoft data files, before the community additions. | Good, but incomplete |

**C4 is older than Interlude.** Augmentation, shadow items, the clan academy, Charm of Courage and Clan Gate do not
exist in the official program. When C4 and CT_0 disagree, C4 shows the original design; it does not prove what
Interlude did.

## Overview

"Same" means the official server supports the fix the review proposes.

| # | Finding | Official server | What to do |
|---|---|---|---|
| 1 | Passives stack across subclasses | Same | Fix as proposed |
| 2 | Subclass switch skips steps | Same, plus HP/MP kept per class | Fix as proposed |
| 3 | Selling over the adena limit | Same: whole sale refused | Fix as proposed |
| 4 | `noAugmented` multisells | No augmentation in C4 | Follow CT_0; fix with N1 |
| 5 | Clan warehouse deposits | Same for untradable items | Fix as proposed |
| 6 | Crafting without the recipe | Same: recipe required and consumed | Fix as proposed |
| 7 | Trainer and guildsman pages | Each NPC has its own page | Fix as proposed |
| 8 | Harvester | Item casts the harvest skill | Fix as proposed; see N2 |
| 9 | Golden and Crystal Spice | Item casts the skill, the beast reacts | Fix as proposed |
| 10 | Festival opens twice | Cannot happen: other design | Fix; details below |
| 11 | Closed enchant window blocks augmenting | No augmentation in C4 | Follow CT_0 |
| 12 | Siege golems and hall flags | Same flag type for castles and halls | Fix as proposed |
| 13 | Clicks on static objects | Thrones and signboards are real objects | Fix as proposed |
| 14 | Dead NPC buttons | Quest list: same. Shadow items: not in C4 | Fix as proposed |
| 15 | Beast shots by hand | Same: they charge the summon | Fix as proposed |
| 16 | Item restrictions | Noble: same. Academy, PvP flag: not in C4 | Fix as proposed |
| 17 | Items without a handler | Maps and calculator: client-side actions | Low priority |
| 18 | Pet rename | Exists, looser name rules | Follow CT_0 |
| 19 | Message to the castle owner | Same message (688) | Fix as proposed |
| 20 | **Siege fame** | **No fame at all** | **Turn fame off** |
| 21 | Servitor upkeep message | Same message (1143) | Fix as proposed |
| 22 | Unknown skill effects | Not in C4 | Follow CT_0 |
| 23 | Outdated doc | Not applicable | Fix the doc |

## New problems found by the comparison

### N1. Multisells can take the wrong weapon [read]

- **Where:** `game_loop/commerce/multisell.rs`, the "Commit" part, through `Inventory::remove_item`. The check just
  before it uses `count_of`.
- **Now:** on a list that does not keep enchantment, BattleCrab takes the **first** copy of the item it finds, even if
  it is worn or highly enchanted. Example: a player wears a +10 Stormbringer and has a +0 one in the bag. Crafting a
  dualsword can destroy the +10. A worn weapon also counts as available when it is the only copy.
- **Official:** `User::MultiSellChoose` (0x8489d0) looks for the copy with the **lowest** enchant
  (`GetMinEnchantedItemByClassID`, 0x614ed0) and skips worn items (`IsEquiped`).
- **CT_0:** same rule. `MultiSellChoose` takes the lowest enchant and never counts or takes worn items.
- 77 of the 90 multisell lists do not keep enchantment, including 1001, 1006 and 1007.
- The comment in the Rust code says CT_0 can take a worn item. That is wrong for this CT_0 version.

### N2. Harvesting gives no feedback, and a failed harvest can be repeated [read]

This will show up as soon as finding 8 is fixed. In `game_loop/skills/effects/gathering.rs`, `apply_harvesting`:

| Case | BattleCrab | CT_0 | Official (0x7d3860) |
|---|---|---|---|
| The roll fails | silent | message 892 | message 892, **and the crop is lost** |
| No seed was sown | silent | message 893 | message 893 |
| Harvest succeeds in a party | only the harvester is told | party is told | party is told |
| Who may harvest | the sower | the sower | the sower **and their party** |

Add the two messages and the party line. **Decided: use the official C4 rules** for the last two differences as well: a
failed roll destroys the crop, and the sower's party may harvest.
The success chance is the same in all three: 5 % less per level of difference beyond 5.

### N3. Withdrawn: changing class does not heal the player

An earlier version of this report said that a class change could refill HP, MP and CP. That was wrong. `set_active_class`
stores the new level before it calls `set_level`, so `set_level` sees no level gain and refills nothing. A test confirms
it on the old code. The review's "to check" note under finding 2 is answered by this too.

### N4. The fame setting is ignored (fixed: the fame system was removed)

This is the real cause of finding 20; see below.

### N5. Clan reputation was spent on a refused exchange (fixed)

An exchange paid with clan reputation and adena took the reputation first and checked the adena afterwards. A leader
without enough adena lost the reputation and got nothing. CT_0 checks everything before taking anything.

### N6. Logging out on a subclass overwrote the base class's progress (fixed)

- **Before:** the `characters` row stored the level, exp and SP of the class **being played**, and login loaded them as
  the **base** class's progress. A player with a level 78 base class who logged out on a level 45 subclass came back
  with a level 45 base class. A class transfer on a subclass also left the old class's row in `character_subclasses`,
  so a later login could load the old class.
- **Official C4:** `user_data` holds the class being played and `user_subjob` has one row per class, including slot 0
  for the base class. A switch saves the old class to its row and loads the new one from its own.
- **CT_0:** `characters` always holds the base class, and `character_subclasses` holds the subclasses.
- **Now:** as CT_0. Every save writes the base class and all subclasses in one transaction, and each slot has one row.
- **Existing characters:** migration `m20261228_000001_subclass_progress` copies the progress of the subclass being
  played to its own row and removes leftover rows. A base level that was already overwritten cannot be recovered.

## Findings where the comparison changes something

### 20. Siege fame should be off

- The review proposes to correct the message. But CT_0 ships `EnableFameSystem = False`, and `Player.startFameTask`
  stops there. **With the shipped config CT_0 never gives fame.**
- BattleCrab has the same line in `dist/game/config/Player.ini:533`, but no Rust code reads it. So it pays 125 fame
  every 5 minutes in a castle siege.
- CT_0 also requires level 40 and the second class. `arm_fame_task` checks neither.
- The official C4 program contains no fame text at all.
- **Fix:** read `EnableFameSystem` in `arm_fame_task`, add the two conditions, then correct the message for servers that
  turn fame on. `docs/PURE_INTERLUDE.md` line 195 says "fame on" and must change too.

### 10. Festival of Darkness

- **Official:** there is no chain of delayed steps to cancel. Each festival NPC checks the clock every 7 seconds and
  opens at fixed minutes (18, 38 and 58), only while the competition runs. A counter stops a second opening. The arena
  NPC removes itself after about 18 minutes.
- **Players are sent to a fixed exit point** (`escape_x`, `escape_y`), not to the place they came from. The bug with
  overwritten return positions therefore cannot exist.
- **Fix:** checking `generation` in every step, not only in `Run`, is enough. The official design confirms that one
  opening per slot is intended, so this difference from CT_0 is safe to record.

### 3. Selling too much

- **Official (0x879f60):** adds up the whole list first. If the total plus the adena held passes 2,147,483,647, nothing
  is sold and no message is shown.
- **CT_0:** the same check at 2,000,000,000, with a message. Keep the CT_0 limit and message, since `MaxAdena` is
  already 2,000,000,000 here.

### 1 and 2. Subclass switch

The official order is a useful checklist for the fix (0x851230, 0x5702b0, 0x854050, 0x851c70):

1. Stop moving; block the character until the switch is done.
2. Load level, exp, SP, HP, MP and hennas of the new class; reload its skills from the database.
3. Delete **all** buffs and debuffs.
4. Reset every skill bonus to zero, then rebuild from the new skills. This is what prevents finding 1.
5. Give back the clan leader's siege skills (246, 247; clan level 4 or more) and the noble skills.
6. Check hennas, armour set and weight again.
7. Lower HP, MP and CP to the new maximum.
8. Remove quest 422 and its pet, and dismiss the summon.
9. Update party and clan windows, skill cooldowns and shortcuts.

CT_0 can also restore the buffs saved for the new class, but only with `SubclassStoreSkillCooltime = True`. The shipped
value is `False`, so buffs are lost there too. BattleCrab supports only the shipped value.
I did not find an explicit "remove cubics" step in the official code; CT_0 has one.

### 5. Clan warehouse

- **Official (0x8a6da0):** a deposit uses the same "can be traded" check as a player trade (`CTrade::CheckTradable`,
  0x7f2d90). The rule is simple: what cannot be traded cannot be stored.
- That supports refusing augmented items while `AltAllowAugmentTrade = False`. C4 applies the rule to the private
  warehouse too; CT_0 is more generous there. Keep CT_0.
- The missing `item_augmentations` write should be fixed even if deposits are refused, for servers that allow them.

### 6. Blacksmith recipes

In the C4 data the recipe is a normal ingredient: for example, one Braided Hemp costs 5 Stems, **1 recipe** and adena.
It is consumed on every craft, multiplied by the amount. This is what CT_0 does with `AltBlacksmithUseRecipes = True`.

### 9. Beast spices

In C4 the skill can be cast on any enemy, and only farm beasts react to it (`warrior_growth_step1` in `ai.obj`).
CT_0 refuses other targets before the cast, which saves the player a wasted spice. Keep CT_0.

### 12. Siege golems

- **Official (0x7ce000):** the Siege Hammer accepts doors, headquarters flags, control towers and one NPC race.
- Castles and clan halls use the same flag class (`CBattleCamp`), so there is no castle-only case. Using the existing
  `attackable_siege_flag` in `is_door_or_siege_flag` gives the same result.
- CT_0 does not allow control towers as a target; BattleCrab follows it.

### 13. Static objects

- **Thrones** (`CChair`): a player sits if the throne is the target, within 100 units and free. I found no castle-owner
  check in the functions I read. CT_0 has one (`isOwnThrone`); keep it.
- **Signboards** (`CSignBoard`): each has a page (`pvp_signboard001.htm`) and can also show a list of places to watch
  from. The CT_0 page is enough.
- **Town maps:** I did not find where the official server sends them.

### 14. NPC buttons

- **Quest Information:** the official guildsman sends packet `0xFE 0x19` (`NpcShowQuestInfo`, 0x6d6df0), the same
  feature as CT_0's `QuestList` handler.
- **Shadow items:** newer than C4. The community pack uses exchange lists 601 and up. Follow CT_0.

### 15. Beast shots

- **Official (0x7adda0):** using the shot charges the living pet or servitor at once, with message 1576 (pet) or
  1577 (servitor). Without a summon the player gets message 574.
- This confirms that the comment in `etc_item.rs` is wrong. The automatic path in `servitor/shots.rs` charges from the
  owner's auto-shot list and looks correct from reading, so only the manual path is missing.

### 16. Item restrictions

- **Noblesse Tiara:** `User::CanEquip` (0x815900) has a noble check, and the item data sets it.
- **Clan Oath:** no academy in C4. The community pack limits these items by class instead, which looks like a
  workaround. Follow CT_0.
- **Mana Drug:** no PvP-flag rule found in the official data. Follow CT_0.

### 17. Items without a handler

- World Map, Calculator and Token of Love are "open a window" actions in the item data (`action_map_open`,
  `action_calc`, `action_xmas_open`), with no skill. Low priority.
- Charm of Courage is newer than C4 and has a real effect in play, so do it first in this group.

### 18. Pet rename

The official server accepts names up to 16 characters, checks the characters, and leaves the rest to the database step.
CT_0 is stricter: 1 to 8 characters, unique, and only once per pet. Follow CT_0.

### 22. Unknown skill effects

| Skill | Used by | Effect of the gap |
|---|---|---|
| 3632 Clan Gate | The Lord's Crown (6841) | Clan members are not told that the gate is open |
| 3260, 3262 | Redemption Bow (9141) | No damage |
| 5145 Day of Doom | Not checked | The `Debuff` part is ignored; its stat penalties are separate effects |

BattleCrab already has a similar effect, `SendSystemMessageToClan`, which Clan Gate could reuse.

## Suggested order

1. **Exploits and lost items:** 1 to 6, N1, N5 and N6 are done.
2. **Quick fixes with a large effect:** 7 (220 NPCs), 20 with N4, 11, 12, 19, 21.
3. **Missing features:** 8 with N2, 9, 13, 14, 15, 10.
4. **The rest:** 16, 18, 17, 22, 23.

## Decisions (made by the user, 2026-12-28)

1. **Harvest: follow official C4.** A failed harvest destroys the crop, and the sower's party may harvest too. This is a
   deliberate difference from CT_0: record it in `docs/PURE_INTERLUDE.md` when it is implemented.
2. **HP and MP on a class change: follow CT_0.** Keep the current values and only lower them to the new maximum. They
   are not saved per class.

## Limits of this comparison

- The official code was read, not run. Decompiled code can hide details.
- "Not found" means not found in the parts I read. It does not prove that something is absent.
- N2 and N4 come from reading the code. They have no reproduction test yet.
- Recipe books are kept per class in CT_0 (`character_recipebook.classIndex`), but BattleCrab keeps one book for all
  classes. This was noticed during the fixes and not looked at further.
- The clan hall managers, auctioneers and doormen, listed as already known in the review, were not compared.
