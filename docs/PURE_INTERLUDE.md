# Pure Interlude — migration ledger

The `pure-interlude` line turns this Classic Interlude port (protocol 110, a
modded Classic client) into a **pure Interlude** server for the stock client
(protocol 746). The move was made from **L2J Mobius CT_0_Interlude**: its
datapack, its Java, its installer SQL. Since 2026-12-29 CT_0 is no longer the
reference; see "Sources".

This file records what that move changed, what it knowingly left behind, and
the tests that were adjusted on the way. It is the place to look before
"fixing" something that behaves differently from the Classic port.

## Sources

BattleCrab is based on **aCis**, an emulator made only for Interlude
(<https://gitlab.com/Tryskell/acis>), and checked against the **official C4
server**. For every rule, read both:

1. **They agree:** follow them, also where CT_0 differs.
2. **They differ a little:** follow aCis, unless a rule is already decided.
3. **They differ a lot:** the project owner decides. Until then the last decided
   rule stays, and the question goes on a list, such as
   [`review_6_questions.md`](pure-interlude/review_6_questions.md).

C4 is official but older than Interlude; aCis is made for Interlude but not
official. Rules the owner has already decided stay as they are, also where they
differ from aCis.

**L2J Mobius CT_0** is where most of the code, the datapack, the config and the
database schema come from. It is now only the fallback for what neither aCis nor
C4 answers.

Only combat has been compared with aCis so far (review 6). Sections below that
name CT_0 as their source describe what was ported at the time: they are correct
about the code, but no proof that the rule is right for Interlude.

## Datapack

`dist/game/data/` started as CT_0_Interlude's `dist/game/data/`, unmodified; the
reviews against C4 and aCis have corrected values in it since, as listed below
(BattleCrab's `geodata/` is kept; CT_0 ships none). The Classic-era operator
data edits recorded in `CUSTOM_DIST_DEVIATIONS.md` no longer apply to the
data; see that file. `dist/game/config/` is CT_0's too (see "Config" below).

### Loaders

Every loader reads CT_0's layout. Counts below are what the loader yields on
CT_0's datapack; each is pinned by a test next to the loader and was derived
independently from the XML (comments stripped) and CT_0's Java loader.

| Loader | CT_0 file(s) | Loaded | Notes |
|---|---|---|---|
| ExperienceData | `stats/players/experience.xml` | 81 rows, max level 80 | was a hard failure (old path) |
| PlayerTemplateData | `stats/players/templates/**` | 89 templates | was a hard failure (old path) |
| InitialEquipment / InitialShortcut | `stats/players/initialEquipment.xml`, `initialShortcuts.xml` | 9 classes / 41 items; 5 global + 4 class lists | was 0 |
| SkillTreeData | `stats/players/skillTrees/**` | 89 classes, 13777 levels; 5 hero, 8 noble; no common tree in CT_0 | was 0 |
| PledgeSkillTree | `stats/players/skillTrees/pledgeSkillTree.xml` | 64 levels, no sub-pledge tree | `<item>` costs now charged; was 0 |
| KarmaData / XpLost | `stats/players/karmaLoss.xml`, `experienceLoss.xml` | 80 / 80 levels | |
| PetSkillData (new) | `PetSkillData.xml` | servitor/pet skill rows | CT_0 has no `ActionData.xml`: `RequestActionUse` is ported as CT_0's action-id switch (`game_loop/client/actions.rs`); summon skill buttons resolve by AI parameter name or by id through this table |
| EnchantSkillTreeData (new) | `EnchantSkillGroups.xml`, `EnchantSkillTreeData.xml` | 2 groups, 14551 rows | drives skill enchanting (`game_loop/skills/enchant.rs`); the Classic `EnchantSkillGroups` loader is removed |
| SkillLearnData (new) | `SkillLearn.xml` | 217 trainers | `canTeach` for the trainer's skill and enchant windows and requests, the `AltGameSkillLearn` class picker |
| AugmentationData (new) | `stats/augmentation/*` | 22640 chances, 1780 skills | drives the refine flow (`game_loop::items::augment`); replaced the Classic `VariationData`. Augments persist in `item_augmentations` |
| InterludeFishingData (new) | `stats/fishing/*` | 278 fish, 6 rods, 8 monsters | drives fishing (`game_loop::activities::fishing`); the Classic `FishingData` loader is removed |
| BoatData (new) | `BoatData.xml` | 5 boats (24/37/50/38/12 stations) | drives the boat engine (CT_0 `BoatManager`) |
| ClanHallData | `zones/clan_hall.xml` + DoorData `clanhallId` + SQL `clanhall` | 44 halls | agents attached by location |
| CastleSiegeGuards / merc tickets | CT_0 `MercTicketManager` tables | 468 tickets | compiled in, as in CT_0 |
| ArmorSetData | `stats/armorsets/*` | 51 sets | CT_0 slot format |
| NpcData | `stats/npcs/**` | 6543 templates | absent `isAggressive` on a monster = aggressive (CT_0 default) |
| ItemData | `stats/items/*` | | `<conditions>` (CT_0) read like `<cond>`; `critRate`; CT_0 scroll types |
| ItemConditions | `<conditions>` | 501 blocks | |
| DoorData | `DoorData.xml` | 547 | |
| ZoneData | `zones/*` | 1178 | `BossZone` read as an id-addressable script zone |
| SpawnData | `spawns/**` | 19252 lines | 12 CT_0 NPC types made spawnable (was 519 skipped lines) |
| BuyListData | `buylists/*` | 619 | |
| HennaData | `stats/hennaList.xml` | 180 | |
| CubicData | `stats/cubics/*` | 68 | 67 in CT_0; the C4 Life Cubic for Beginners is added |
| RecipeData | `Recipes.xml` | 871 | |
| SellBuffData | `SellBuffData.xml` | 102 | |
| StaticObjectData | `StaticObjects.xml` | 29 | |
| RouteData | `routes/*` | 13 routes, 14 NPCs | |

A boot on this datapack against a freshly migrated SQLite database spawns
40847 NPCs with **0 spawn lines skipped** (519 before the 12 CT_0 NPC types
were made spawnable), 189 raid bosses, 9 grand bosses, 9 castles with 3689
siege guards and 44 clan halls. The Classic loaders whose files CT_0 does not
ship load nothing: `ItemAuctionData`. The Classic `TransformData` loader is removed together with
the transformation system (CT_0 has none).

CT_0-only files with no loader (their system does not exist here yet):
`stats/players/classList.xml`, and the Seven Signs data
(html under `html/seven_signs`, festival/status tables in SQL).

ZoneData does not load these CT_0 zone files, because their zone kinds are not
ported here: `peace_zone`-style `NoPvPZone`s, the
olympiad stadiums, the clan-hall teleport zones and
`ssq.xml` (Seven Signs). CT_0's grand-boss lairs (`BossZone` in
`custom_boss.xml`) load as id-addressable script zones.

### Skill data

The skill parser maps CT_0's effect handlers onto the engine effects that
already exist (`data/skill_data/build/ct0.rs`; e.g. `StatModify` →
stat modifiers, `PhysicalDamage` → `PhysicalAttack`, `PhysicalAttack` → a
P.Atk pump, `Stun`/`Sleep`/`Paralyze` → `BlockActions`, `FatalBlow`/`Backstab`
→ `Blow` with the skill's `<power>` and `<baseCritRate>`), plus the skill-level
fields CT_0 renamed (`irreplaceableBuff`, `ignoreShld`, `overHit`, `RUN`/`WALK`
move types, enchant sub-levels 101+/141+).

What has **no engine equivalent** is listed in
`data::skill_data::RECORDED_OUT_OF_SCOPE` (learnable skills) and pinned by
`crates/tools/tests/coverage_census.rs`. The list is empty: the last entries,
CT_0's fishing skills 1312–1315 (`Fishing`, `Pumping`, `Reeling`,
`StatModify/fishingExpertise`), are ported (see "Fishing").

The CT_0 handlers that used to be on that list are ported
(`game_loop::tests::skill_gap_ct0_tests`):

| CT_0 handler | Kind | Learnable skills | Engine |
|---|---|---|---|
| `PARTY_PLEDGE_ALLY` | affect scope | 1004, 1005, 1008, 1249, 1250, 1256, 1260, 1261, 1305, 1364, 1365 | `AffectScope::PartyPledgeAlly`: party, clan or alliance |
| `OpElementSeed` / `ElementSeed` | condition / effect | 1288–1294, 1326, 1327 / 1285–1287 | `effects::ct0::ElementSeeds`: per-element counts, 5 s window |
| `OpInZoneList` | condition | 1050, 1255, 1403, 1429 | `SkillCondition::InZoneList` (zone ids from `zone_data`) |
| `OpSweeper` | condition | 42 | `SkillCondition::Sweeper`; the `NPC_BODY` spoil gate keys off it |
| `TargetNotAffectedBySkill` | condition | 1013 | buff or known skill on the target, optional level floor |
| `ConsumeBody`, `SummonNpc` in `startEffects` | effect scope | 1129, 1154 / 1419–1421, 1423 | `Skill::start_effects`, run when the cast begins (`SkillCaster.startCasting`); the corpse decays after the cast time |
| `CpDamPercent` | effect | 320, 342 | % of current CP; breaks fake death and casts |
| `Distrust` | effect | 1163 | `DistrustTarget`: the monster attacks a random monster within 1100 for 20 s, on a roll of its own (see "Combat review 6: buffs and PvP") |
| `MpByLevel` | effect | 42 (enchant route) | flat MP restore on the caster |
| `ChangeFishingMastery` | effect | 2274 (Fisherman's Potions) | the buff itself: fishing caps the fish level with it |
| `Debuff` | effect | 4382, 4547, 5145 | only makes the debuff land and show |
| `ClanGate` | effect | 3632 | message 1923 to the other online clan members |
| `StaticDamage` | effect | 3260, 3262 | takes exactly `power` HP |
| `RunAway` | effect | 405, 450, 1381, 1400, 65, 1092, 1169 | the monster flees for 20 s, on a roll by level and INT (see "Combat review 6: buffs and PvP") |
| `StatModify/debuffVuln/PER` | effect | 1355–1357, 1363 | CT_0 reads `1 + getValue(DEBUFF_VULN, 1)/100`, so PER scales a base of 1: PER −10 is worth 0.1 %. Ported as is |
| `StatModify/reduceDeathPenaltyBy{Raid,Mob,Pvp}` | effect | 1325, 390 | the Death Penalty chance (below) |
| `StatModify/shieldDefAngle` | effect | 316, 318 | `calcShldUse` `degreeside`: 360 blocks from every side |
| `StatModify/skillCritical` | effect | 330, 331 | `calcSkillMastery` selector: 1 = STR, 4 = INT. CT_0 writes 2 on both, so Skill Mastery never procs there; our data has 1 and 4 (see "Combat review 6: skills") |
| `StatModify/skillCriticalProbability` | effect | 334 | `SkillMasteryRate` |
| `StatModify/freightLimit` | effect | 1371 | parsed to nothing: in CT_0 only an owner-ful `PlayerFreight.validateCapacity` reads it, and `RequestPackageSend` builds the freight with a null owner, so the stat is dead |

`Ride` has no code. Its only skills are the mounts of the custom option
`Custom/FreeMounts.ini`, which the server does not read, and the one of the
custom item Gold Wyvern (50000), which no shop, drop or quest gives.

Found by the same census, in handlers the parser already knew:

- `CubicMastery` (143): CT_0 reads `cubicCount` and `SummonCubic` honours it
  (`getMaxCubicCount`), dropping the oldest cubic at the cap. It is now the
  player's cubic allowance (`Stat::MaxCubic`); Classic parsed it to nothing.
- `SilentMove` (221): CT_0's handler also charges `power` MP per tick and
  drops the toggle when MP runs out. It now carries a `ManaDamOverTime`.
- `Recovery` (Scroll: Recovery 2286): CT_0 lowers the Death Penalty one level
  (the Classic handler was empty).

**Death Penalty** (CT_0 `DeathPenalty`, new): `Player.doDie` →
`death_penalty::calculate`. No penalty with an auto-resurrect, Lucky, on an
event, in a PvP or siege zone, for a GM, or when a player or his servitor kills
(aCis). Otherwise the chance is
`DeathPenaltyChance` (Character.ini, default 20) × the victim's
`reduceDeathPenaltyBy*` for the killer's kind; karma always takes it. Each level up to 15 swaps
skill 5076's pump, sends `YOUR_DEATH_PENALTY_IS_NOW_LEVEL_S1` and an
`EtcStatusUpdate` whose last int is now the level. The Black Judge (30981,
`scripts/black_judge.rs`) sells levels off by expertise grade. Deviations: the
level is stored in `PlayerVariables` (`DEATH_PENALTY_LEVEL`), not CT_0's
`characters.death_penalty_level` column, and 5076 is not added to the client
skill list.

## Config (branch `ct0-config`)

`dist/game/config/` is CT_0's `dist/game/config/` (LF line endings), and the
loaders read CT_0's files and key names; every code fallback equals CT_0's
shipped value, so a missing key behaves like the shipped file
(`tests/config_boot_warnings.rs` now loads every loader and fails on any
missing key).

- **Kept from BattleCrab** (no CT_0 equivalent, read by the Rust server):
  `Dashboard.ini` (dashboard_api), `Logging.ini` and `Monitor.ini` (commons),
  `Security.ini` (transport flood limits), `hexid.txt` (per server, not
  CT_0's) and `ipconfig.xml` (the operator's network; CT_0's
  `default-ipconfig.xml` template ships beside it).
- **Removed** (Classic systems, nothing reads them): `AttendanceRewards.ini`,
  `AttributeSystem.ini`, `BotReportPunishments.xml`, `ClanReward.xml`,
  `FortSiege.ini`, `GraciaSeeds.ini`, `MentorCoins.xml`, `SecondaryAuth.xml`,
  `TrainingCamp.ini`, `Custom/CustomDepositableItems.ini`, `Custom/PcCafe.ini`
  (CT_0 keeps the PC-cafe keys in `PremiumSystem.ini`),
  `Custom/SayuneForAll.ini`.
- **Moved / renamed:** `Character.ini` → `Player.ini` (same key names; env
  prefix `CONFIG_PLAYER_`). Server.ini's database keys → `Database.ini`
  (`URL` is overridden with `CONFIG_DATABASE_URL`; the shipped URL stays
  SQLite, since MySQL is not supported) and thread-pool keys → `Threads.ini`;
  `DeadLockDetector`/`DeadLockCheckInterval` → CT_0's
  `DeadlockWatcher`/`DeadlockCheckInterval`. General.ini's developer keys →
  `Development.ini` (`AltDevNoQuests` → `NoQuests`, `AltDevNoSpawns` →
  `NoSpawns`, `AltDevShowQuestsLoadInLogs` → `ShowQuestLoadInLogs`,
  `AltDevShowScriptsLoadInLogs` → `ShowScriptLoadInLogs`, the packet-debug
  keys and `HtmlActionCacheDebug`); `DatabaseCleanUp` → `IdManager.ini`.
  `AdminCommands.xml` is CT_0's format: commands without the `admin_` prefix
  (the loader adds it, as CT_0 `AccessRight` does) and a default access
  level of 100.
- **Classic keys CT_0 does not have**, now fixed in code at CT_0's behaviour
  (fields kept where tests drive them): grids wake/freeze with no delay
  (`GridsAlwaysOn`, `GridNeighborTurnOn/OffTime` → off/0/0), no `-h` bypass
  stripping (`HideBypassRemoval` → false), `DefaultAccessLevel` → 0, quest
  list sorted by id (CT_0 order is a `HashSet`'s), no masterwork craft, no
  rare-craft bonus, retail delevel grace (`StrictDelevelSkillRemoval` →
  false), no summon speed cap, no buy-list grade filter
  (`MaxEquipableItemGrade` → EVENT), stun break always on, no armour-set
  equip reuse, no clan reputation per member level-up, no raid-boss chaos
  (`RaidChaosTime`), `RateQuestDrop` → 1, Classic vitality constants. Unused
  fields dropped: birthday mail, `AllowMail`/`AllowAttachments`,
  `ClanVariablesStoreInterval`, `MaximumSlotsForQuestItems`,
  `CraftMasterworkChance`, `AltClanMembersTimeForBonus`,
  `ItemEquipActiveSkillReuse`, `StoreCharUiSettings`,
  `InitialEquipmentEvent`, `BaseDualclassLevel`, `VitalityMaxItemsAllowed`.
- **Stun break** follows CT_0 `CreatureStatus.reduceHp`: always on, but the
  roll is still the Classic 1-in-14 (CT_0: 1-in-10) — not changed here.
- **Community teleports:** `CommunityTeleportList` (name → x,y,z) replaces
  the html scan; `_bbsteleport;Giran` now resolves (the two ignored tests
  run again).
- **Notable value changes** (BattleCrab's old file → CT_0): rates ×10/×15 →
  ×1 (`RateXp`, `RateSp`, `RatePartyXp/Sp`, the adena/seal-stone drop
  multipliers), `DropMaxOccurrences*` (removed since, see "Monster rewards"),
  player karma drops 0, `MaxAdena` 9 999 999 999 999 → 2 000 000 000,
  `MaxSp` 50 bn → 2 bn, `AutoLoot` off, `EnableVitality` off, `AutoLearnSkills`
  off, `AltSubClassWithoutQuests` off, `AltSubclassEverywhere` off,
  `MaxSubclass` 5 → 3, `MaxBuffAmount` 24 → 20, `MaxDanceAmount` 16 → 12 (removed
  since, see "Combat review 6: buffs and PvP"),
  `PartyXpCutoffMethod` highfive → level, `AltWeightLimit` 3 → 1, recipe
  limits 100 → 50, clan dissolve 1 → 7 days, ally re-create 1 → 10 days,
  raid loot rights 900 s/45 → 300 s/18, `MaxExpBonus`/`MaxSpBonus` 3.5,
  every custom feature off (champions, auto play, auto potions, premium,
  banking, sell buffs, custom community board, PvP rewards/title colours,
  boss announcements, custom mail, `.online`, noblesse master, walker
  protection), manor/lottery/race track on, `AltAttackableNpcs` on, NPC
  level/aggression display and random enchant glow off, `GrandChaosTime`
  10 → 30, `MinionChaosTime` 10 → 60, GM hero aura/silence off,
  `HtmCache` True → False (lazy html reads), `PacketEncryption` True →
  False (the stock client honours the KeyPacket flag), `ServerListType`
  Classic → Free, `AcceptAlternateID` on, `LoginHost` 127.0.0.1,
  `DropPackets` off (threshold 250), flood protector bypass 5 → 3.
- **Not converted:** `dist/login/config` (the login server still reads
  BattleCrab's `LoginServer.ini`; CT_0 splits it into `Server.ini`,
  `Database.ini`, `Network.ini`, `Interface.ini`, `Threads.ini`). CT_0 keys
  no Rust code reads (e.g. `DynamicExpRates.xml`, `Scripts.xml`, most of
  `Siege.ini`, new Custom files such as `Wedding.ini`) ship unread.

### Personal fame removed

CT_0 still carries the fame system of later chronicles, switched off by
`EnableFameSystem = False`. BattleCrab has none of it: no siege payments, no
`//setfame`, no fame settings, no fame entry in multisell 103, and no
`characters.fame` column (`m20261228_000002_drop_fame`). Clan reputation is a
different system and is unchanged.

## Static database data

CT_0's installer seed rows are migrated (`docs/DATABASE.md`, "CT_0 Interlude
static data"). Tables exist for systems not yet ported: `seven_signs*`,
`siegable_hall_flagwar_attackers*`,
`rainbowsprings_attacker_list`, `auction`, `clanhall_functions`,
`random_spawn*`, `herb_droplist_groups`, `grandboss_list`,
`character_raid_points`, `character_recommends`,
`bbs_mail`. `fishing_championship` is used by the Fishing Championship. Not created (CT_0 custom/mod tables):
`auction_watch`, `character_offline_play[_group]`, `character_transmogs`,
`mods_wedding`, `pin_security`, `rebirth_system`. `item_augmentations` is in
use (augmentations); the Classic `item_variations` table it replaced is still
created by the baseline but no longer read or written.

## Behaviour ported with the data

Places where CT_0's data only works with CT_0's rule, so the rule was ported
along with the loader:

- **Skill targeting** — CT_0 writes its attack skills as `TARGET` (992 of
  them); a harmful skill on a monster no longer needs Ctrl, and is refused
  across a peace zone like an `ENEMY` skill (`Player.useMagic`).
- **Freight** — CT_0 gates freight on tradeable / not a quest item
  (`RequestPackageSend`), not on Classic's `is_freightable` (which no CT_0 item
  sets). A package is collected at the warehouse it was sent from
  (`PlayerFreight.isCollectableAt`: the keeper's town id, else its NPC id,
  kept in `items.loc_data`); elsewhere `THE_PACKAGE_THAT_ARRIVED_IS_IN_ANOTHER_WAREHOUSE`.
- **Enchanting** — CT_0 `RequestEnchantItem`: scroll groups from the item
  XML (`EnchantItemData`), chance per CT_0 (`EnchantItemGroupsData`), the
  success/failure messages, +6 armour / +7 and +15 weapon announce with the
  firework (skill 2024), blessed reset to 0, crystals on failure =
  `getCrystalCount(enchant)` minus half the base count. A second scroll
  replaces the pending one; restart, logout and trade-done are refused while
  a scroll is picked. Classic support items, safe/min/random ranges and
  TargetGates are gone. Not done: the final InventoryUpdate (a full ItemList
  is sent).
- **ShortBuffStatusUpdate** — HP_RECOVER buffs (healing potions) show in the
  short-buff slot, not in the AbnormalStatusUpdate.
- **Die** — the fixed-resurrection flag (access level `allowFixedRes`);
  restart point 4 revives a GM in place with all XP back.
- **Raid points** (aCis) — each boss is worth a number of points (`raidPoints` in
  the NPC data). They are shared by damage, and within a party or command channel
  among the members near the boss, by the square of the level. Players of a much
  higher level than the boss earn less. ExGetBossRecord shows rank, total and per-boss points. On the 1st of the
  month at 05:00, server time, the top 100 earn reputation (Feature.ini) for a clan
  of level 5 or more, and the points are wiped. The `characters.raidbossPoints`
  column is unused. Hero diary entry on a raid kill (`Hero.setRBkilled`) not ported.
- **MaxAdena** — CT_0 reads it as an int: default 2 000 000 000.
- **SkillCoolTime** — CT_0's reuse key hashes skill id and level; no CT_0
  skill has `reuseDelayGroup`, so the written id is always right.
- **Cursed weapons** — `giveSkill` grants Void Burst / Void Flow (3630/3631)
  as plain skills; `removeSkill` takes them back.
- **Over-enchant ceilings** — accessory ceiling falls back to armour, all + 1
  (16/16/16 on CT_0 data).
- **Armour-type conditions** — CT_0 `ConditionUsingItemType`; shields with no
  `armor_type` load as SHIELD (`Armor.set`).
- **Initial skills** — only level-1 auto-get entries (`CharacterCreate`).
- **Quest pages** — a Classic script's `.html` page falls back to CT_0's `.htm`
  twin; quest/script bypasses accept CT_0's `Script` verb.
- **NPC aggression** — a monster with no `isAggressive` is aggressive (CT_0
  `NpcTemplate` default).
- **Boats** — CT_0 `BoatManager` sails the five `BoatData.xml` routes (Classic's
  four hard-coded ferry scripts are gone, and so is the Classic `AllowBoat`
  key): per-station announcement actions with their horns, departure delays,
  busy-dock waits, the fare taken on leaving a ticket station, and a
  `VehicleStarted`/`VehicleInfo` stop at every station. Passengers are the
  riders `payForRide` registered; a rider's `CharInfo` carries the boat and
  deck position and is followed by `GetOnVehicle`; aboard counts as a peace
  zone. Not ported: `VehicleTaskManager` (stuck-boat monitor; the leg here is
  computed, it cannot stall) and the NPC-dialog movement block
  (`PLAYER_MOVEMENT_BLOCK_TIME`) in `RequestMoveToLocationInVehicle`.

- **RequestActionUse** — CT_0's action-id switch replaces the Classic
  `ActionData` shim: sit/stand (queued sit on arrival, castle-lord throne
  `ChairSit`), run/walk, private stores and manufacture (10/28/37/51),
  pet/servitor follow/attack/stop/move/
  unsummon (CT_0 `validateSummon`, uncontrollable/betrayed, level-gap
  `canControl`), mount/dismount (38, CT_0 `mountPlayer`), social actions,
  siege-weapon and summon skills (by AI parameter name or by id via
  `PetSkillData`). Unknown ids are silent. Not ported: siege-golem mode (32),
  the baby-pet aux mode, and `Summon.canAttack`'s olympiad/siege-friend/
  locked-target legs.
- **No transformations** — CT_0 has no transformation system: the
  `Transformation` effect, `CanTransform`/`CanUntransform`/
  `CannotUseInTransform` conditions, `TransformData`, `//transform*`,
  `//ride_horse|bike|wolf`, transform stat/speed overrides, the water/siege
  untransform legs and the TvT/sell-buff/mount transform refusals are gone.
  Cursed weapons grant their skill plus Void Burst/Flow (CT_0). The
  `characters.transform_id` column is left in the schema (unused).
  `AltTransformationWithoutQuest` is dropped from `Character.ini`.
- **Classic admin leftovers removed** — `//playmovie` (Interlude has no scene
  player) with its `InMovie` state, `//settruehero` and `Player.true_hero`
  (no `isTrueHero` in CT_0). `//ave_abnormal` follows CT_0: a toggle that
  re-serves the static `html/admin/ave_abnormal.htm` (no generated, paged
  list).

- **Skill trainer** — the `SkillList` bypass opens CT_0's `Folk.showSkillList`
  (no-teach page, `AcquireSkillList`, next-level message);
  `RequestAcquireSkill(Info)` act through the last folk NPC within reach and
  learn from the learning class. Different from CT_0: a class skill is
  learned one level at a time. CT_0 has no check, so a forged request could
  skip levels (and their SP and books) or learn a lower level over a higher
  or enchanted one; the port refuses both (the user's decision, 2026-12-22).
  `AltGameSkillLearn` (`Character.ini`, default False) adds the class picker,
  other classes' skills at 2x/3x SP, and lets an unavailable enchant step
  through at 10M SP / 100k XP with a 0 % rate. Enchanted passives (Boost HP,
  Blunt Mastery) give their sub-level's stats.
- **Script engine hooks** — `on_move_finished` (NPC arrival),
  `on_event_received` / `QuestCtx::broadcast_event` (CT_0
  `Npc.broadcastEvent`) and `disable_core_ai` (a hit no longer turns the NPC
  on its attacker), for TurekOrcs. NpcBuffers (Christmas tree and the
  `EffectPoint` totems) is a script with its table compiled in.

## Karma / PvP (backlog #7)

Classic's signed *reputation* is gone; the CT_0 karma model replaces it end to
end (`Player.karma`, never negative, > 0 = PK):

- **Storage** — `characters.reputation` → `karma` and
  `cursed_weapons.playerReputation` → `playerKarma`, values converted to
  `max(0, -reputation)` (migration `m20261219_000001_ct0_karma`). Packets
  (UserInfo, CharInfo, CharSelectionInfo, RelationChanged, GMViewCharacterInfo,
  summon/pet info) carry the stored karma; the dashboard JSON key is `karma`.
- **`Player.setKarma`** (`combat::pvp::set_karma`) — clamp at 0,
  `StatusUpdate(KARMA)` to self, per-viewer `RelationChanged`, UserInfo when it
  drops to 0. Guards are not woken explicitly: their PK scan runs every think.
- **Kills** (`onKillUpdatePvPKarma`) — cursed weapon kill / olympiad / duel /
  siege zone or siege enemies / PVP zone bail out; flagged victim = pvp kill;
  victim with karma = nothing (`AwardPKKillPVPPoint`); mutual war = pvp kill;
  clean victim = karma (C4 amounts) + PK. Summon deaths run
  the same path (karma, no PK). Classic's "first offence" reset and
  `MaxReputation` / `ReputationIncrease` are removed.
- **Karma decay** — exp gain (`PlayerStat.addExp`, no GM arena exception, SM
  `YOUR_KARMA_HAS_BEEN_CHANGED_TO_S1`); death, by the exp it costs (C4).
- **Death drop** (`combat::death::item_drop`) — the chances of C4, see "Combat
  review 6: buffs and PvP"; not inside a Festival of Darkness hall for a clean
  player; no drop to a cursed-weapon killer.
- **Config** — PVP.ini mirrors CT_0 (`AwardPKKillPVPPoint`,
  `MinimumPKRequiredToDrop = 6`, CT_0 non-droppable list);
  `AltKarmaPlayerCanShop = True` (CT_0 Player.ini).
- **Admin** — `//setkarma <n>` (refuses negatives) / `//nokarma` as CT_0
  `AdminEditChar`; `%karma%` in charinfo/charedit/petinfo pages.
- Not ported: `FriendlyMob` aggression on karma players (5 quest NPCs), the
  clan siege kill/death counters a siege kill moves.
- **`checkIfPvP`** (branch `ct0-followups`) — false when either side is not a
  player (summons resolve to their owner), or on a self target; else true when the target is clean and flagged.
- **Death exp penalty** (`Player.doDie` gate + `calculateDeathExpPenalty`) —
  skipped only for a cursed-weapon holder or killer, on an event, in a PvP zone
  that is not a siege zone, and in a peace zone when the new
  `PeaceZoneDeathNoPenalty` (Character.ini, CT_0 default True) is on; applied in
  siege zones and quartered there or when the victim's clan declared war on the
  killer's. The loss is capped at a tenth of the level's exp span and can take
  several levels (Classic's `DelevelMinimum` key is removed). Charm of Courage
  is not modelled.
- **`checkPvpSkill`** (`combat::pvp::check_pvp_skill`) — a bad (debuff or
  `isBad`) single-target skill on a player, cast by a player or by a summon for
  its owner, is refused with `THAT_IS_THE_INCORRECT_TARGET` unless one of
  CT_0's legs allows it: duel, same olympiad game, both in an arena, a war
  fought both ways, a flagged or karma target; refused in a peace zone, on a
  siege friend (attackers until the castle's first mid-victory or while it has
  no owner, defenders always), and for `isPvPOnly` skills on a clean target
  outside a PvP or siege zone. Skipped for GMs with `allowPeaceAttack`.
  - **Fixed CT_0 bug:** the party, clan/ally and "peaceful target" legs ask
    `isCtrlPressed()` of `Player._currentSkill`, which CT_0 never sets. The port
    reads the Ctrl key of the request, for a summon's skill too.
  - **Different:** for a summon, the port checks the summon's cast target;
    CT_0 checks the summon's `getTarget()` and refuses when it has none. The
    `STEAL_ABNORMAL` leg is left out: no CT_0 skill has that effect.

## Clan wars (backlog #12)

CT_0's one-way declarations replace Classic's war objects
(`game_loop/clans/wars.rs`, `model::clan::ClanWarDeclaration`).

- **Model** — `world.clan_wars`: one entry per declaration (`clan1` has
  declared war on `clan2`), CT_0 `Clan._atWarWith` / `_atWarAttackers`. A war
  is fought both ways when the reverse entry exists. No state, timeout, kill
  count or history. Loaded at boot (`restoreClanWars`, rows naming a missing
  clan skipped); a destroyed clan's declarations go with it (memory and DB).
- **Schema** — migration `m20261222_000002_ct0_clan_wars`: deletes ended
  Classic wars (`endTime <> 0` or state WIN/LOSS/TIE), adds the reverse row
  of each MUTUAL war, drops `clan1Kill`, `clan2Kill`, `winnerClan`,
  `startTime`, `endTime`, `state`, adds `wantspeace1`, `wantspeace2`
  (`decimal(1,0) NOT NULL DEFAULT 0`, always 0). Key `(clan1, clan2)`
  unchanged. Final shape = CT_0 `clan_wars.sql`.
- **Packets** — `RequestStartPledgeWar` (CT_0's checks and order; a clan that
  declared first can be answered even if small; at most 30 declarations),
  `RequestStopPledgeWar` (own declaration only, free, not while an online
  member has an attack stance), `RequestSurrenderPledgeWar`,
  `RequestPledgeWarList` (tab 0 declared, tab 1 declared on us). Messages and
  `broadcastClanStatus` as `storeClanWars` / `deleteClanWars`; declare and
  stop send user info to both clans.
- **Engine** — relation bits (one fist when the viewer's clan declared, both
  when the subject's declared back); `isAutoAttackable` has no war leg any more
  (an enemy needs Ctrl, see "Combat review 6: buffs and PvP"); `characters.
  wantspeace` is loaded, never written, as in CT_0 nothing sets it; kill = PvP kill in a war fought
  both ways, else the normal PK/karma rules (`checkIfPvP` lost its Classic
  war leg); clan reputation `ReputationScorePerKill` on a both-ways war or
  siege kill (not in a non-siege PvP zone, no academy member, no cursed
  weapon involved); death penalty quartered when the victim's clan declared
  on the killer's (`Player.isAtWarWith`, one-way); no item drop for a clean
  victim of a clan that declared on them; affect `NotFriend` mutual leg; ally
  invite blocked by a declaration either way; dissolve blocked by our own
  declaration; NPC buffers' `isAtWarWith`; `/clanwarlist` user commands.
- **Kept from CT_0** — surrender has no privilege or combat check, puts the
  clan name as typed in its message, sends no user info; on a kill the
  victim's clan loses reputation only if the killer's clan, read after its
  gain, is above 0; `PledgeReceiveWarList` writes `tab` twice per row.
- **Different** — `RequestReplyStartPledgeWar`/`Stop`/`Surrender` stay
  ignored: CT_0 runs `storeClanWars`/`deleteClanWars` on whatever request is
  pending (a party or trade invite too) with no checks, and throws for a
  clanless player; the server never asks the question these answer. The
  AntiFeed check of the reputation block is not ported (`AntiFeedEnable` is
  off on this dist).
- **`checkPvpSkill` war leg** — ported with `checkPvpSkill` (see "Karma /
  PvP"): a mutual war allows a bad single-target skill on the enemy, with Ctrl.
- **Not ported** — `checkSurrender` is dead in CT_0 and not ported.

## Boats (follow-ups, branch `ct0-followups`)

CT_0's `isInBoat()` callers, `space::boats::is_in_boat` (`InVehicle`):

- attack request: refused with `THIS_IS_NOT_ALLOWED_WHILE_RIDING_A_FERRY_OR_BOAT`
  (1129); duel (`canDuel`, now in CT_0's full order: jailed, olympiad,
  chaotic, siege, private store, mounted or on a boat (2027), fishing, PvP /
  peace / siege / no-restart zones); a continuous self buff does not stop a
  passenger's movement (`RequestMagicSkillUse`, only the halt is ported);
  offline trade refuses a passenger. Fishing already had it.
- Not needed: CT_0's private-store packets have no boat check;
  `isAllowedToEnchantSkills` has no callers in CT_0; OfflinePlay is not in
  BattleCrab; the `moveStep` geodata skip is not ported.

## Festival of Darkness (2026-12-28)

The festival follows the official C4 server instead of CT_0. All rules and
their sources are in `docs/pure-interlude/c4_festival_spec.md`. What differs
from CT_0:

- **Clock** — the halls open at minutes 0, 20 and 40 of every hour (UTC, like
  the Seven Signs periods), with or without a party. CT_0 runs a cycle that
  starts with the server. The last festival opens at least 18 minutes before
  the competition ends.
- **Entering** — a party enters during the two minutes before an opening. The
  leader pays and the party is in the hall at once, without its buffs, pets or
  old offerings. The fees are those of C4. CT_0 has a sign-up list and
  teleports the parties when the festival starts.
- **Monsters** — C4's waves, corner leaders, archers, flames, chests and
  behaviour replace CT_0's spawn tables and its two "swarms". The witch can
  call one more monster every ten seconds, six at most; CT_0 allows one
  increase per festival.
- **Offerings** — each kind of monster has its own value, with bonuses for a
  leader close to the corpse. A stranger's help makes a monster worth less.
- **Scores** — one point per offering; CT_0 counts five. The migration divides
  the saved scores by five. A score is registered within 40 minutes, with the
  guide of the same hall, by the leader who paid. A tie gives neither side the
  points of the level range.
- **Fees** — when the competition ends, the fees of the level ranges the winner
  lost move to those it won. Each member of a winning party receives an equal
  share in Ancient Adena, once. CT_0 never pays.
- **Rift** — a party with 3000 offerings (3500 for levels below 54) may go to
  the Dimensional Rift, or receive 20 Dimensional Fragments for each member.
- **Leaving** — players may log out inside a hall. Whoever logs in there
  appears beside the guide.
- **Settings** — eight `AltFestival...` times are gone from `Feature.ini`. Only
  `AltFestivalMinPlayer` and `FestivalOfDarknessWin` remain.
- **Q505** — the witches no longer send players to the oracle of the other
  side.

The clan reputation for the best party is CT_0's; C4 has none. The texts of the
guides and witches are rewritten in clear English.

Where C4 itself is wrong, this server differs from it:

- Every link of a page is checked again when it is clicked, and the fragments
  are given only once, to members who took part.
- Nobody pays for a festival that will not open, and a member who is not the
  leader cannot destroy the leader's offerings.
- Monsters 18015 and 18024 count as strong.

## Review fixes (2026-12-28)

Deliberate differences, where CT_0 has the same hole:

- `RequestMoveToLocationInVehicle` puts a player ashore on a boat only where
  `RequestGetOnVehicle` would (stopped, within 1000 units), and is refused for
  another boat than the one they ride. CT_0's `setVehicle` is unchecked.
- Harvesting follows the official C4 server (0x7d3860) in two rules: a failed
  roll destroys the crop, and the members of the sower's party may harvest too.
  CT_0 lets the sower try again and refuses everyone else. The party message
  `S1_HARVESTED_S3_S2_S` also has the C4 order (name, item, count); CT_0 swaps
  the item and the count.

Brought in line with CT_0:

- Buffs still expire and can be removed inside an olympiad match; only the
  `ResurrectionSpecial` revive is skipped there.
- A private store is checked again when it is confirmed (attack stance, duel,
  no-store zone), and the buy-store window has the same checks as the sell one.
- A clan leader keeps the siege skills after an olympiad match.
- A trade request expires after 15 seconds (`REQUEST_TIMEOUT`); a late "yes"
  counts as a refusal.
- Town maps, thrones and arena signboards can be clicked. A far map or signboard
  is walked to and opens on the next click, as in CT_0.
- Beast shots can be used by hand, and Blessed Beast Spiritshots (6647) multiply
  the M. Atk. of the pet's spell by 4 instead of 2.
- A pet can be named (`RequestChangePetName`). The name is saved with the pet
  and the collar is marked (`custom_type2 = 1`). The server used to save the
  species as the name of every pet, so the migration
  `m20261228_000010_unnamed_pets` clears those names.

A sale into a buy store that wants one item at two prices fills the line at the
price named (CT_0 looks at the first line of the item only).

## Movement, doors and falls (2026-12-28)

Deliberate differences from CT_0. Where the official C4 server is named, its
rule is used instead.

- **Fall damage** follows C4. A walking player follows the ground, and what they
  go down in 800 ms counts as one fall. The damage is `(excess / 10)²`, where the
  excess is the height over the class's `baseSafeFall`. CT_0 takes a share of the
  maximum HP. The damage is ten times lower in water, and a fall never kills.
  Acrobatics makes the fall less high; in CT_0 it reduces the damage.
- **The client's position** follows C4. The server never moves a walking player to
  the position that the client reports. A gap under 500 units is ignored, a
  larger one is corrected, and over 1024 the player is teleported back. CT_0
  copies the reported position.
- **`CannotMoveAnymore`** ends the walk at the reported point only when it is
  within 100 units of the server's position and reachable. CT_0 accepts any point.
- **Closed doors stop a walk step by step**, for players, pets and monsters.
  Neither CT_0 nor C4 does this for monsters. Flying creatures pass.
- **The height at which a door blocks a walk** follows C4: from 100 below its
  lowest point to 40 below its top. Line of sight keeps the CT_0 test.
- **Without a path, monsters stop at the wall too.** CT_0 lets them walk straight
  through it. In CT_0 only players and their pets stop.
- **A far click** (over 3000 units) walks to the first obstacle without a path
  search.
- **A door is also seen when the ground just in front of it is seen.** CT_0
  looks at one point only, which our geodata hides for 70 of the 547 doors.
- **Skills check the line of sight again at launch**, and are cancelled when the
  target is hidden. CT_0 checks at the start only.

## Raid bosses (2026-12-28)

Deliberate differences from CT_0. Where the official C4 server is named, its
rule is used instead (scripts `raid_boss_standard`, `raid_boss_party`,
`ai_boss01_queen_ant` and Orfen's).

- **The raid curse and the damage** follow C4: the hit that brings the curse
  still counts. CT_0 cancels its damage. The boss and its minions then forget the
  cursed attacker, but the damage still counts for the loot.
- **Hinder Strider (4258)** is cast by every raid boss, Queen Ant, Orfen and the
  Gigantic Chaos Golem on a strider rider who hits them, as in C4. In CT_0 only
  Antharas, Baium, Valakas and Zaken do it.
- **No safe spots** follows C4, for every `RaidBoss` except Benom and Master
  Anays, which have another script there, and for their minions. CT_0 has none
  of this. Ordinary monsters have a simpler rule, see "Combat review 6: monsters":
  - A boss that is hit after more than 10 path searches in a row that found no
    way (about 8 seconds) teleports onto the attacker. C4 first teleports it onto
    its top target and at once again onto the attacker. It keeps its hate.
  - A minion that is hit after more than 10 failed searches teleports onto its top
    target within 1000 units. When the top target is farther away, the minion
    forgets everyone and teleports onto the attacker. Without a top target it
    stays. The boss and the other minions answer in the same way, with a random
    limit of 8 to 20 for each. Only Ixion does not answer for his minions.
  - The minion healers (C4 script `raid_healer`, here the minions that know one of
    the skills 4209 to 4214) never jump.
  - A wounded minion also jumps onto its top target when it sees them cast a
    spell. The C4 script asks for a monster that has a leader, so the boss does
    not do it.
  - As in C4, a closed door, the edge of a lair, a peace zone or the curse for too
    high a level does not stop a jump. The target only has to be alive and in the
    same instance. The monster lands on the ground at the target's place. C4 uses
    the exact height of the target.
  - A jump ends the swing, the cast and the walk of the monster and keeps its
    heading. The players around it keep it as their target. The count of failed
    searches goes on until the AI finds its target in reach, finds a way, or
    cannot move.
  - C4 searches for a way every 0.8 seconds and our AI every second, so the count
    is converted.
  - A monster that is in a peace zone when it or a member of its pack is hit goes
    home. All forget the fight, except a boss without minions.
  - Every minute, a minion that is not fighting and is more than 500 units away
    from its living boss is teleported to it.
  - The master of a servitor that hits the boss gets a tenth of the servitor's
    hate, and is teleported to the boss from more than 1500 units away.
  - Every minute, a boss that is not fighting and is farther from its spawn than
    `MaxDriftRange` has 1 chance in 2 to be teleported home. C4 uses the boss's
    spawn territory, which our spawn data does not have.
- **Queen Ant's Brandish, Strike and Sprinkle** (4017 to 4019) have the C4
  chances. CT_0 never uses these skills. Their power and duration are the ones of
  the Interlude datapack.
- **Orfen's area paralysis** (4064) is her answer to 1 hit in 5 that did not pull
  the attacker, as in C4. CT_0 never uses it. A harmful area skill that an NPC
  casts on itself spares that NPC.
- **Valakas** is also stored at once when his fight begins or is given up, so a
  crash does not bring him back at the wrong place.

## Raid bosses against aCis (2026-12-29)

aCis and C4 agree on most of this. Where they differ, the source is named.

- **Raid bosses**
  - A death is stored at once and not when the corpse disappears.
  - Lilith, Anakim (36 ± 24 h) and Eilhalder (at night, 3 ± 1 h) are raid bosses
    of `RaidbossSpawns.xml` with a stored respawn time.
  - Bosses appear at a random place of their territory. Cerberon (25280) and
    Kenishee (25481) keep their fixed place, because the aCis territory does not
    fit our geodata.
  - The four Shadows of Halisha in the Four Sepulchers are raid bosses.
  - Killed minions return after 270 to 329 s (C4; aCis has 100 to 149 s). Ixion's
    return after 30 s, at most 32 times. The guards of Queen Ant and Core return
    after 280 to 319 s.
  - A harmful spell near a fighting boss silences a player of too high a level (4215).
- **Loot rights** (aCis) — a command channel needs 18 members for an ordinary boss,
  36 for Queen Ant, Core, Orfen and Zaken, 55 for Baium, 99 for Valakas and 225 for
  Antharas. For the last three the members are counted at entry or at the wake-up.
  Frintezza's loot belongs to the channel that was let in. Only the party of the
  channel leader may pick the loot up.
- **Grand bosses** — 23 of them have the stats of aCis. Respawn: Antharas and
  Valakas 264 ± 72 h, Frintezza 48 ± 24 h, Sailren 36 ± 24 h (aCis), Baium
  120 ± 8 h (C4).
- **Antharas** has three strengths (aCis): fewer than 300 players in the lair when
  he wakes up, fewer than 400, and more. Each player still enters alone; in aCis the
  leader of a command channel brings everybody in.
- **Valakas** has the fight that aCis and C4 share: he remembers his three biggest
  threats, chooses his skills by the quarter of his health, strikes back at those
  behind him, answers players above him and flies to a nearby point. Hits from
  outside the lair throw the attacker out. CT_0 killed him.
- **Baium** — two or three of his five archangels attack him while his damage and
  that of the players are balanced.
- **Sailren** — the nest is free again 10 minutes after the last hit.
- **High Priestess van Halter** (aCis) goes to an altar at 60, 30 and 10 % of her
  health and calls nine guards at the first two. She recovers 30 minutes after the
  last hit.
- **Benom** (aCis) goes to the throne room when the first tower falls. His prison is
  open whenever there is no siege.
- **Frintezza** (aCis) — Scarlet changes at 60 and 20 % of her health. The chance of
  each song depends on her form, and for the last form on her health. aCis tests
  the health limits in an order that never reaches the lower ones; here each limit
  counts. Three of the four alarm devices may call helpers
  instead of opening the way.
- **Zaken** answers spells cast near him, and at night comes to a crew member who is
  hit lightly.
- **Not taken over:** Core's extra guards behind door 20210001. aCis has them only
  while the door is open; here they always stand there.

## Augmentation (follow-ups, branch `ct0-followups`)

- **Grade penalty** — the penalty itself follows C4, see "Combat review 6:
  attacks, combat stats and equipment skills". Each refresh turns the augment bonus of every equipped item above the
  character's expertise off, and back on once in grade
  (`refreshExpertisePenalty`); apply/remove are guarded like
  `AugmentationStatBoni._active`.
- **Hand-over** — `AltAllowAugmentTrade` (CT_0 default **False**, was True)
  gates augmented items out of trade, private stores, freight, NPC sell, drop
  (`THE_AUGMENTED_ITEM_CANNOT_BE_DISCARDED`) and death drop; a pet refuses
  them silently. Warehouse moves keep the augmentation (it was lost before)
  and a deposit removes the bonus (`transferItem`).
- **Character delete** — `deleteCharByObjId`: every row of the character
  goes, its items' augmentations and pets included (`mods_wedding` does not
  exist here).
- **Schema** — Classic's `item_variations` is dropped
  (`m20261222_000011_drop_item_variations`).
- Not ported: the `OnPlayerAugment` event (no listener in CT_0).

## Recommendations (backlog #11, branch `ct0-followups`)

CT_0 `Recommendations` replaces Classic's reco bonus:

- **Schema** — `m20261222_000012_ct0_recommendations`: `characters` gets
  `last_recom_date BIGINT`, `rec_have TINYINT`, `rec_left TINYINT` (NOT NULL
  DEFAULT 0), the values of `character_reco_bonus` are copied over and that
  table is dropped. `character_recommends (charId, target_id)` holds the day's
  list.
- **Give** — `RequestEvaluate` refuses a character already recommended today
  (`THAT_CHARACTER_HAS_ALREADY_BEEN_RECOMMENDED`) unless `AltRecommend`
  (Character.ini, default False; with it on the list is neither saved nor
  restored).
- **Restart** — at login when the day began over 24 h ago (level 10+), and
  for every online player at 13:00: list cleared, `rec_left` 0/3/6/9 for level
  <10/<20/<40/40+, `rec_have` down by 0/1/2/3. A new character has nothing to
  give until then. Classic's `RecoGiveTask` (10 after 2 h, then 1 an hour) and
  the 06:30 decay of offline rows are removed.
- **Kept from CT_0** — the stamp keeps the minutes of the moment of the
  restart (`Calendar.set(HOUR_OF_DAY, 13)`); a character away for days gets
  one restart, not one per day; offline characters are not touched at 13:00.
- **Different** — 13:00 is UTC (as the port's other daily resets), CT_0 uses
  the server's local time.

## Pets and zones (backlog #16, branch `ct0-followups`)

- `PetStatusShow` when the owner talks to their own summon (`PetClick` walks
  to a pet farther than 150 first; `SummonClick` opens from anywhere).
- `PetInventoryUpdate` (1 added, 2 modified, 3 removed) for feeding, giving
  to and taking from the pet, and pet pickups, as CT_0; the full
  `PetItemList` stays for summon, equip and decay.
- `OnEventTrigger`: CT_0's swamp castle traps carry an `eventId`, switched on
  for a player the trap slows and off when they leave. Door emitters: no CT_0
  door has an `emitter_id`, so there is nothing to port.

## Fishing (backlog #8)

CT_0's fishing replaces the Classic auto-fish (`ExRequestAutoFish`, its
`FishingData`/`Fishing.xml`, the `fishing_available` zone flag and
`PremiumOnlyFishing` are removed). Code: `game_loop::activities::fishing`
(`mod.rs` cast + bite, `combat.rs` the fight, `championship.rs`,
`fisherman.rs`) and `scripts/warrior_fishing_block.rs`; tests
`game_loop::tests::fishing_tests`.

- **Cast** (`Fishing` effect, skill 1312) — `AllowFishing`/GM check, a second
  cast cancels, rod/lure/boat/store/water checks with CT_0's messages, the bob
  90–250 units ahead (then 250 → 90 retried) on a Fishing + Water zone at the
  water's surface (line of sight and geo height when geodata is loaded), one
  lure spent, `ExFishingStart`, the player immobilized. A lure is hooked by
  using it with a rod in hand; taking the rod off unhooks it.
- **Bite** (`LookingForFishTask`) — fish level/grade/group from the lure (CT_0
  lure lists and night lures, hot-springs lure 8548, Fishing Potion 2274 read
  from the buff level), a check every `waitTime` after the first 10 s,
  `guts > roll` starts the fight; the timeout ends the fishing.
- **Fight** — `ExFishingStartCombat`, a 1 s tick (`ExFishingHpRegen`, mode
  switches, deceptive fish for upper-grade lures), Pumping 1313 / Reeling 1314
  damage `(rod damage + fishingExpertise + power) × level × 0.1`, doubled by a
  fishing shot (6535–6540, grade-checked, consumed per move), the 5 % penalty
  when Fishing Expertise 1315 is more than two levels below the move. Win → the
  fish (with the championship hook) or, by `fishingMonsters.xml`, a monster
  that attacks the fisher (WarriorFishingBlock); time out / hp doubled → lost.
- **Refused while fishing** — non-fishing skills, items other than fishing
  shots, duel, sit/stand, private stores, sell buffs, pick up, augment,
  olympiad registration, user commands, the actions CT_0 refuses.
- **Fisherman** — `FishSkillList` (fishing skill tree, `RequestAcquireSkill`
  type FISHING with its SP/item costs, `ExStorageMaxCount` for 1368–1372) and
  the championship pages.
- **Fishing Championship** — `FishingChampionshipManager` with its General.ini
  keys (`AltFishChampionshipEnabled` and rewards, CT_0 defaults), the weekly
  end on Tuesday 19:00, `RequestExFishRanking`, persistence in
  `fishing_championship` and the `fishChampionshipEnd` global var (saved at the
  end of a week and at shutdown).
- Kept CT_0 bugs: the lure factor lists keep CT_0's order (8507/8510/8513 in
  the ×100 list); below level 6 a won fight brings in nothing (the fish is given
  only in the monster-table branch); WarriorFishingBlock replaces `$s1!` (not
  `$s1`) and keys its despawn cancel on the killer; the championship table text
  starts with `null`; the champion screen is sent with object id 0; fishing
  does not end on death, logout or teleport; a duplicate name in the saved
  ranking aborts the rest of the save; rewards claimed are persisted only at
  the next save.
- Different: a FISHING learn must be the next level of the skill and allowed
  for the race (CT_0 checks neither; a lower level could replace a higher one);
  the fishing skill list is in document order (Java: hash order); the
  championship calendar is UTC; Pumping/Reeling with a rod that has no
  `fishingRods.xml` row does nothing (Java NPE); the Fishing Potion's
  `ChangeFishingMastery` effect is not a handler (its level is read from the
  buff); arrows/bolts are not part of the lure unhook.

## Combat and stat formulas (CT_0)

Ported from CT_0 `Formulas`, the stat finalizers, `IStatFunction` and the
damage effect handlers; `crates/tools/tests/formula_parity.rs` sweeps each
against a transcription of the CT_0 source.

- **Finalizers** — CT_0 P/M attack, defence, speed (no Classic 0.7 floor),
  accuracy/evasion/crit, enchant bonus (`enchant ≤ 3` + 3× overenchant), max
  HP (enchanted-armour bonus after the modifiers, no `MaxHP` cap — the key is
  gone) and max MP (the items' `maxMp` is added last, as in C4); regen per
  `calcHp/Mp/CpRegen` (config, residence and movement multipliers applied
  after `REGENERATE_*_RATE`, floor of 1 on the base).
- **Damage** — normal hits, physical skills and blows follow aCis, and spells
  (91·√mAtk, ×4 crit) take the resist of official C4: see "Combat review 6",
  attacks and skills. `calcManaDam`, `Lethal` (one roll against full/half
  thresholds), `Heal` (no magic crit; see below). Traits use
  CT_0's clamps (general/attack `[0.05, 2]`, weapon `1 − defence` with no
  floor); Classic `calcWeaknessBonus`, `calculatePvpPveBonus` and the NPC
  level-gap damage/land penalties (and their `NPC.ini` keys) are gone.
- **Rolls** — `calcCrit` of a skill (`baseCritRate·10·STR`, defender
  `DEFENCE_CRITICAL_RATE`); hits and criticals of normal attacks and the chance
  of a blow follow aCis (review 6). The shield roll (official C4, not CT_0 — see
  below), `calcPhysicalSkillEvasion` (`pSkillEvas`, never for magic or debuffs),
  `calcMagicSuccess`, `calcMagicAffected`, `calcEffectSuccess`
  (`<basicProperty>` as the target's base stat, `debuffVuln`, mAtk mod; C4 limits
  and spiritshots, see "Combat review 6: buffs and PvP"), `calcProbability`
  (target INT). Cancel, Bane and Skill Mastery follow C4.
- **Timing** — cast times, the time to hit and the bow reload follow C4
  (review 6).
- **On-hit** — reflect and HP/MP absorb only on an auto-attack hit, never with
  a bow, no chance roll (the Classic vampiric chance, `VampiricAttack*` and
  `*ReflectPercentLimit` keys are gone).
- **MP** — the upkeep of fighter toggles follows official C4 (see "Combat review
  6: skills"); `DanceConsumeAdditionalMP` defaults to True; a static skill's MP cost takes
  the physical rate.
- `EquipArmor` delegates to `ConditionUsingItemType`.

- **Shield block — official C4 rules, a deliberate departure from CT_0.**
  CT_0's `calcShldUse` compares the bearing and the heading without wrapping
  at 360° (facing 10° with the attacker at 350° counted as "behind") and rolls
  a flat 10 % perfect block on every in-arc hit, block or not. The official
  server (`CAttackAction::CheckShieldDefense`, `CCreature::IsShieldDefend`)
  blocks within 45° each side of the facing (16-bit angle math, so it wraps),
  multiplies `SHIELD_RATE`×DEX by 3 against a bow and 3 on a crit (auto-attack),
  3 against a fatal blow and 1 for other skills, and only turns a successful
  block perfect, at `2 × DEX bonus` % (≈ 2 % at DEX 20, 2.4 % at DEX 40, which
  matches what PTS-based servers document). `SHIELD_DEFENCE_ANGLE` (Aegis)
  still widens the arc. `Player.ini`'s `AltPerfectShieldBlockRate` is no
  longer read.
- **Skill reuse scales with speed — official C4 rule, a deliberate departure
  from CT_0.** CT_0's `CreatureStat.getReuseTime` only applies the reuse-rate
  stat; it lost the speed term with Mobius' Classic code base. The official
  server (`CSkillAction2::OnStart`) and aCis, which is built from retail
  captures, both divide by speed: `reuse = reuseDelay × reuseRate × 333 /
  speed`, casting speed for magic skills and attack speed for everything
  else (dances and songs are physical in the official data). Static and
  `<staticReuse>` skills, potions included, stay unscaled. `MagicSkillUse`
  now carries the scaled cooldown, so the client's skill bar matches.
- **Cast interruption by a hit — official C4 rule, a deliberate departure
  from CT_0.** CT_0's `calcAtkBreak` starts at 15 % and adds
  `√(13 × damage)`, whatever the caster's max HP. The official server
  (`CSkillAction2::OnDamaged`, 0x6b0aa0) compares the hit with max HP: the
  chance is `200 × damage / max HP` %, at most 98 %. When
  `caster level + MEN / 8 − attacker level` is at least the share of max HP
  in %, the chance is a flat 5 %. Between equal levels with MEN 40, a hit for
  10 % of max HP interrupts 20 % of the time, and a hit for 4 % only 5 %.
  Concentration-type buffs (`cancel`) take their value off the damage that
  counts, so Concentration level 6 ignores 53 points of each hit. Magic and
  static skills can be interrupted until they launch, physical skills never.
  Monsters, summons and raid bosses are interrupted like players. Damage taken
  by CP counts; damage over time, falls, drowning and zone damage do not. C4
  turns a negative result (Concentration above the damage, attacker much
  higher level) into 98 % by an unsigned cast; the port uses 0 %.
  `AltGameCancelByHit` still turns the rule off. The `CpDamPercent` effect
  (Wrath, Touch of Death) keeps CT_0's `calcAtkBreak`.
- **Polearm sweep** — every swept target rolls its own `generateHit` (miss,
  crit, shield, damage against its own defences), as in CT_0; the port used
  to copy the main target's result onto each. A player or a summon sweeps
  everything it may attack without Ctrl outside peace zones, players included.
  Its angle and number of targets are in review 6.
- **Heal — official rule, a departure from CT_0.** CT_0's `Heal.instant` reaches
  its last `else` with no shot charged and doubles √MAtk there, and gives a
  summon the shot bonus with no shot. The official server (`CSkillEffect_i_heal`,
  0x7a7f70) multiplies √MAtk only for a charged shot (×2 spiritshot, ×4 blessed);
  without one the heal adds plain √MAtk. A shot also adds
  `0.0116 × level² + 0.6371 × level + 6.4512` HP by the magic level of the skill
  (2.4 times that when blessed), less a fifth of the magic attack the caster is
  missing for that level. CT_0 adds the MP cost, and nothing for a fighter.
- **Debuff land rate: the level gap is capped at 0 — official rule, a
  departure from CT_0.** `calcEffectSuccess` adds
  `(magicLevel − targetLevel + 3) × lvlBonusRate` uncapped, a bonus against
  lower-level targets (and +3 × rate at equal level). The official server
  (`CSkillInfo::ActivateSkill`) caps the term at 0, so the gap only lowers the
  chance. Its other constants are CT_0's, and its limits are 0 and 95 %.
- **Fan AoE angle wraps at 360°** (current CT_0 `Fan.java` and the official
  server; the CT_0 version first ported did not). Summons' hits on a player
  land on CP first (CT_0 `attacker.isPlayable()`; summons are NPC objects
  here, so the port's object-id test missed them), and a monster's HP drain
  heals from the HP it took (CT_0's `isPlayable()` CP condition in
  `HpDrain`; the drain is also capped at the HP the target had).
- **Periodic ticks** — a periodic effect's tick chain ends with the buff
  instance that armed it, as CT_0 cancels the task with its `BuffInfo`; the
  port used to leave the old chain ticking after a recast, a replacement or a
  quick toggle off and on, and armed one even for a refused recast.
- **NPC buff stacking** — NPCs and summons follow CT_0 `EffectList.addActive`
  like players (same abnormal type: equal or higher level replaces, lower is
  refused); the port used to replace an NPC's buff by skill id only.
- **A displaced buff is removed in full** — the buff a new one replaces (same
  abnormal type, or the same skill recast) and the oldest buff pushed out by
  a full `MaxBuffAmount` pool go through the full removal
  before the new buff starts, as in CT_0 `EffectList.addActive` → `remove`:
  their `onExit` (defence/attack traits, Grow, skill rates…) and END-scope
  skills run. The port used to drop the row only, so those side effects
  stayed on the bearer; a recast even stacked its trait resistance twice.

- **Herbs** — a buff herb (`abnormalInstant`, 2280-2285) hides another skill's
  buff of the same or a lower abnormal level. The time of the hidden buff runs
  on, and when the herb ends the buff comes back for what is left (aCis).
- **`DebuffOverridesBuff`** (Player.ini, True) is read: a buff cannot replace a
  debuff of the same abnormal type at an equal level (Might 3 against Curse of
  Nihil), as in CT_0 `EffectList.addActive`.
- **Soulshot grade per hit** — each hit of an `Attack` packet carries the
  weapon grade only if it used the soulshot, as in CT_0 `generateHit`; a swept
  hit that spent the shot after a missed main target used to show no grade.

- **Classic leftovers found by the official-server comparison** (fixed to
  CT_0, which matches official C4 on each): the exp/SP level-gap multiplier
  is CT_0's `(5/6)^(diff − 5)` above +5 levels, not Classic's "4gameforum"
  table; the party bonus ladder is CT_0's 1.0/1.30/1.39/1.50/1.54/1.58/1.63/
  1.67; raid and grand bosses lose 15 % item-drop chance per level from +3
  levels (none from +9); target switching follows CT_0 `thinkAttack` — grand
  bosses on the HP curve after `GrandChaosTime` thinks, raid minions one time
  in three every `MinionChaosTime` seconds, raid bosses and ordinary minions
  never. Not adopted: CT_0's `MonsterExpMaxLevelDifference` (11) cut-off,
  which the official server does not have.

Not modelled: the summon spiritshot ×0.6 in NPC cast timing, the
`ClassBalanceConfig` tables (all 1 on CT_0), `PVE_BOW_*` stats (no CT_0
carrier — the engine's PvE physical stats stand in), the servitor herb
half-duration and `DebuffDurationUsesResists` (False on CT_0).

## Quests (CT_0 re-port)

Decision: the Classic quest scripts are not updated; every CT_0 quest
(`dist/game/data/scripts/quests/*`, 344) is ported fresh from the CT_0 Java
and Classic-only quests are deleted. On 2026-12-19 every remaining Classic
quest script was deleted (the 79 Classic versions of CT_0 quests, the 32
Classic-only quests, `alliance.rs`, `newbie_chain.rs`) with their tests, so
each quest left is a new file ported from the CT_0 Java. Guide:
[`pure-interlude/quest_port_brief.md`](pure-interlude/quest_port_brief.md);
per-quest status, batches, stale files and engine gaps:
[`pure-interlude/quest_inventory.md`](pure-interlude/quest_inventory.md)
(regenerate with `python3 -I docs/pure-interlude/tools/quest_inventory.py`).

Framework brought to CT_0 (`game_loop/quests/`):

- `ScriptLink` quest link: description-labelled chooser with
  `(In Progress)/(Done)`, Q118/Q123 sponsor links, inventory (90 % / weight)
  and 25-active-quest gates, start condition only without a state;
  `showResult` plain text → `sendMessage`; echoed page names confined to the
  quest folder.
- Script timers (`startScriptTimer` family → `on_timer`), `on_load` boot
  hook, `onAttack` damage, `QuestSound` constants.
- Item rates: `giveItems` × `QuestItemDropAmountMultiplier` (new Rates.ini
  key) on quest items, `rewardItems` per-EtcItem-type rates (EtcItemType
  gained Potion/Scroll/Recipe/Material), CT_0 `giveItemRandomly`.
- Party pickers (`getRandomPartyMemberState`, `getRandomPartyMember` forms,
  `executeForEachPlayer`, `getClanLeaderQuestState`), NPC spawn/move/attack/
  say/cast helpers, memo-state gates, `exitQuest` FINISH sound when not
  started.

Ported (reference ports, tests in `quests_tests/ct0_reference.rs`): Q001,
Q037, Q300, Q370, Q401, Q641, Q652. Remaining: 337 quests in 5 batches.

Batch 1 (Q002–Q114, 93 quests) ported, tests in
`quests_tests/ct0_batch1{a,b,c,d,_sagas}.rs`: the 31 sagas run on
`scripts/saga.rs` (rules now from aCis, see "The third class sagas" below);
batch helpers in `game_loop/quests/ctx_batch1.rs`.
Fixed CT_0 bug: Q021's `31328-05.htm` checked cond 6 while Innocentin offers
it at cond 7, so Q021 (and the Q022/Q023 chain behind it) could never finish;
the port checks cond 7. Kept CT_0 quirk: Q008 returns `30144-03.htm`, which CT_0 does
not ship. Gap: Q024's
`getAttackByList().remove(player)` has no engine counterpart
(`TODO(attack-by-list)`).

**The third class sagas** follow aCis `ThirdClassQuest`, which agrees with C4
unless noted:

- The state of a fight is on its NPCs, not in quest variables, so a logout, a
  restart or a lost fight never blocks the player. The old variables (`spawned`,
  `Quest0`, `Quest1`, `Tab`, `Mob_2`) are not read any more: players they had
  locked can go on.
- The 3rd and 6th tablet serve one player at a time. The first duel lasts up to
  5 minutes, the last fight 1 minute. The 3rd tablet is free again when the
  monster dies (C4); aCis waits for its corpse to disappear.
- The first duel and the archon count for the player they were called for, by his
  own last hit, also in a party. Others may help with the archon.
- A monster of the Shrine of Loyalty gives one Halisha mark per kill for the whole
  party, whatever sagas its members are on. Marks go on while an archon lives.
- Archons 18212 to 18219 of the Four Sepulchers count for every party member at
  that step.
- Last fight: 16 hits drive the attacker off; neither it nor the defender can die.
  Without a talk to a defender after the win, the next fight starts from zero
  (aCis; C4 keeps the win).

`<status undying>` now works in combat: damage leaves such an NPC 1 HP. It is set
on the 62 NPCs of the last fights and on four that nobody can attack.

Batch 2 (Q115–Q221) ported, tests in `quests_tests/ct0_batch2.rs` and, for
the trials and testimonies Q211–Q221, `quests_tests/trials/{first_class,
testimonies}.rs`; batch helpers in `game_loop/quests/ctx_batch2.rs`.

Q222–Q263 (inventory batch 1 after the re-split, 26 quests) ported, tests in
`quests_tests/ct0_q222_q263.rs`; batch helpers in
`game_loop/quests/ctx_q222.rs`. New: Q241, Q242, Q246, Q247. Q260 and Q263
no longer share `orc_amulet_hunt.rs` (deleted). New config key
`AltVillagesRepQuestReward` (`General.ini`, CT_0 default False): on, the
starter villages' repeatable quests drop their +N adena for 10+ items.

Q255 Tutorial is a script (id -1) as in CT_0, so the chooser's `!= 255`
exclusion is gone. Its core plumbing is in: character creation stores the
STARTED state (`NewCharacter::started_quests`), enter-world sends `UC`,
tutorial links go to it when no handler owns them (`TEnn`),
`RequestTutorialClientEvent` is live (`CEn`), `TutorialEnableClientEvent`
is sent, and level-up (`CE40`), damage death (`CE30`), damage to 30 % HP or
less (`CE45`) and picking up adena or a Blue Gemstone notify it. Not
covered: CT_0 also sends `CE45` from regeneration and from any other HP set;
here only damage does. Its NPC half (helpers, grand masters, the gremlin)
is `Q00999_Tutorial` (`q00999_tutorial.rs`), and the Newbie Guides
(30598–30602) are CT_0's `ai/others/NewbieHelper` and `NewbieTravelToken`
(`newbie_helper.rs`, `newbie_travel_token.rs`); the Classic `NewbieGuide`
script is gone. Q999 leaves out the seven helpers CT_0 lists in its table
but never registers (30011, 30012, 30018, 30020, 30021, 30056, 30574), and
shows the chat window only when it has no page of its own, where Java shows
both and the page wins.

OracleTeleport (`scripts/oracle_teleport.rs`) does not set the Seven Signs
dungeon flag (`setIn7sDungeon`): the Seven Signs system is not ported. Its
`Festival` link keeps CT_0's slip of testing the stored teleporter index
against the priests' npc ids, so it always answers `oracle1.htm`.

The noblesse quests (Q241, Q242, Q246) follow the official C4 scripts where
CT_0 differs:

- Q241: Caradine gives the letter at cond 21, after Noel's errand. CT_0 gives it
  only at cond 19, so nobody can finish the quest there.
- Q241: the Malruk claws and the crimson moss drop at 10 % (CT_0 about 61 % and
  31 %). The C4 script of Malruk Succubus Turen says 12 %, but it looks edited by
  the makers of the server pack, and High Five has 10 % for it too.
- Q241, Q242, Q246: a drop goes to a random party member who is at the right step
  and on a subclass, whoever made the kill. It is lost when that member is too
  far away (here `AltPartyRange`, in C4 1500), or already has the Splendor item.
- Q246: Barakiel's Rain Song also needs the subclass.

From the comparison with aCis (2026-12-29):

- Q234: Baium shouts when the Pipette Knife hits him.
- Q241: Noel's links need cond 19 and 20. Without the check, a hand-made message
  skipped the whole quest. The monsters 20283 and 20284 count too; no spawn file
  has them.
- Q242: the unicorns change places on their own timers, and the Fallen Unicorn
  comes back by its normal respawn after a minute (aCis, C4). CT_0's timers belong
  to the player, so a logout at the wrong moment left the server without a unicorn.
  The Pure Unicorn stays until somebody at cond 10 talks to it, and there is never
  a second one. Kalis's and the Cornerstones' links check their step.
- Q242: 8 Restrainers of Glory (CT_0 6). The Mysterious Knight and the Angel Corpses
  stand where aCis has them; CT_0 and C4 have two other places, so this one is not
  certain.

**Subclasses** at the masters (`scripts/guild_master.rs`, `character/subclass.rs`):

- A new or replaced subclass knows every skill of its class up to level 40, free
  and without books (aCis, C4, CT_0). Older subclasses get what they miss at the
  next character select, once: the player variable `SUBCLASS_START_SKILLS_GIVEN_<slot>`
  marks it. A higher or enchanted level stays, and the base class is not touched.
  This is no migration because the skill trees are in the datapack, which a
  migration does not read.
- A master switches only to classes he teaches, the base class included, and adds
  only those, also when the message is made by hand.
- A third occupation (Duelist) gets the list of its second one (Gladiator).
- The level of the subclass being played counts at once for the next subclass. It
  used to count only after a switch or a new login.
- Schule (32094) and Marie (32095) of Schuttgart are masters of the second class
  change and of subclasses (aCis and the C4 pack), no longer of the first.

**Social rank** — a noble has at least rank 5 (Baron) and a hero 8 (Marquis), with or
without a clan (aCis `ClanMember.calculatePledgeClass`, CT_0). Clan skills, the
command channel and the Apella armour (rank 5, no clan needed) use it. The C4
server has no social rank: it has no function for it, and its item conditions know
only the clan level, the clan leader, noble and hero.

The class change quests are fixed where a player got stuck. Most fixes follow the
official C4 scripts. C4 has no Schuttgart, so its endings in Q414, Q417 and Q418
follow the texts of the pages.

- Q214: Casian also gives his list at cond 26, on the first visit.
- Q212: Isael talks from level 36 on (CT_0 35). Q220: Chianta's second task is
  for level 38 (CT_0 37).
- Q216: Norman takes the 30 keys together with giving his list, not one page
  earlier. The ants give beads only after Pinter has asked for them, also the Ant
  Overseer (20081). The berry also drops from Mandragora Sprout 20223. The
  Journeyman Ring also takes 1 Steel and 10 Varnish.
- Q218: the last piece of Talin's Spear ends the hunt, not the next kill.
- Q219: Kaira gives the second skull herself, so a player can miss the spirit.
- Q220: Voltar takes both heads even from a player who fetched a second glove.
- Q221: the box needs only the key, because crafting it uses up the recipe.
- Q223: the Leto lizardmen give fangs (CT_0: ratman heads).
- Q225: up to five chests at a time (CT_0: one for all players).
- Q226, Q227, Q229, Q232: an NPC that exists once for all players is called again
  as soon as it is dead or gone (`QuestCtx::spawn_unless_alive`). CT_0 relies on
  a timer that is lost when the player logs out.
- Q226: only a player who still has to see Gupu can skip his errand by a refusal.
  Two agents and a leader attack at Daurin's.
- Q227: the Betrayer stays 60 seconds (CT_0 40). There is a pilgrim with Kakan and
  with Nyakuri too, and the monsters there attack him first.
- Q229: Orim goes on without a hit on his Zeruel. Evert calls his one also at
  cond 7.
- Q230: Lara gives as many lists as needed, and a lost duel can be fought again.
  Any attacker other than the summon of the duelist, whoever it is, makes the duel
  a foul for the duelist. The opponent leaves after that, after two minutes, or
  when the summon is gone.
- Q231: both "Press the button" links of Toma teleport.
- Q232: Kakai accepts the Immortal Flame without the meeting with the First Orc.
  Tantus also wants the Neruga Axe Blade.
- Q409: Allana calls the lizardmen of a player again when they are gone. Perrin's
  Tamil comes back the same way, one per player at a time, also while lizardmen are
  left (aCis waits for those).
- Q414, Q417, Q418: the second endings (Tazeer, Yasheni, and Obi with Hitchi) can
  be finished.
- Q415: Aren repeats his last page.
- Q416: Umos's ritual works at the end of his own path, cond 11.
- Q417: Mion gives the next parcel after the first delivery already.

Dimensional Diamonds follow aCis: a character gets them with the first quest it
accepts of Q211 to Q216 (level 35), of Q217 to Q221 (level 37) and of Q222 to Q233
(level 39). The amounts depend on the class, for level 37 on the race
(`scripts/second_class_quest.rs`). The character variables `secondClassChange35`,
`37` and `39` remember it, so an abandoned quest gives no second ones. The quests
give none at their end (CT_0: 8 or 16). In all these quests a kill counts only
when the player is within `AltPartyRange` of the monster.

Official C4 drops: a Halisha mark drops one at a time (CT_0 gives 1 to 4, as High
Five does), and the report pieces of Q212 drop from half of the kills. The spirits
of Q212 never appear for the first kills (41 for Herod, 4 for Talianus), then get
more likely with each kill. Norman's materials in Q216 drop two at a time. Actea
and Luell of Q217 appear with a chance of 33 % at the first kill, then 66 % and
99 %. In Q216 an ant gives 5 beads, and 10 to the Scavenger who spoiled it. The
other drop chances, party rules and kill credit of these quests are still CT_0's,
except for the first class quests (next list).

First class quests (Q401 to Q418), from aCis and C4:

- The first holder of the quest who hits a monster gets its drop, whoever lands the
  last blow. If a second holder hits it, nobody gets anything. The mark is on the
  monster and shared by these quests; Q401 and Q403 use a second one. The killer must
  be within `AltPartyRange` of the monster, the paid player can be anywhere. A quest
  opts in with `mark_first_attacker` and `retarget_to_first_attacker`
  (`ctx_first_attacker.rs`); all other quests still pay the killer.
- The killer is paid for the skeletons of Q401, the Timora Orc (Q414), the Kasha
  spider teeth and Baar Dre Vanul (Q415), and the Black Leopard (Q416).
- Q401, Q403 and Q415 check the weapon at every hit of a holder. One hit with a wrong
  weapon spoils the monster; Q415 is no longer cancelled by it.
- Hits of a pet count as hits of its owner, as in C4, but not in Q401, Q403 and Q415.
- Q417: honey bears and tarantulas pay the first player who hit them, if anybody used
  Spoil on them, also without success. When that first one has no quest, or is a pet,
  nobody is paid.
- Every Spoil on a living monster now calls `on_attack`, with no damage, for all
  scripts. Scripts that answer any hit or any skill therefore answer a Spoil too, as
  in aCis (for example the monsters of the Frozen Labyrinth split).
- SP rewards and the 33 % bead chance of Q417 stay as in aCis, where C4 differs.

Quests Q355 to Q604, from aCis and C4:

- Q501: a second try after the poison ran out works, and so does a new clan leader who
  was a helper before. The chests stay five minutes and come again once at most two are
  left. The statue asks for the step of the leader only. A player who refuses the
  offering's death gets no symbol.
- Q503: each visit to a corpse with an egg calls two Blitz Wyrms again. The quest can be done
  again for another clan. Each of the three eggs is given once.
- Q356: the pouches in the bag decide, not the step, so the full reward can be reached.
  Asking for adena only pays 44,000 (20 %), 20,950 (50 %) or 10,400 (30 %), as in C4.
- Q420: a new Deluxe Fairy Stone can be made after the first one broke.
- Q604: the altar leaves with every summon and is back 36 hours later. It then calls
  Daimon again, for free, for a player who did not get his essence.
- In a party, every started member has the same chance to get the item. CT_0 counted the
  killer three times.
- Q355, Q357, Q360, Q370, Q372, Q376, Q377, Q386, Q504: drop chances of aCis. Q355 pays
  2,800 adena and 120 per bust.
- Q364: Swan ends the errand only when nothing is left to deliver.
- Q365: Randolf pays 400 per chest and 4,670 on top, as in C4. After a trapped chest,
  Collob opens no other until one more drops.
- Q367: any hit on Catherok can charge the lamp one step or break it (1 of 37 each).
- Q369: 50 shards of each kind first, for 12,500 adena, then 200 of each.
- Q373: the risky mixes make 3 and 5 products, with the chances of C4 (33 and 20 %).
- Q380: one jelly only, and the recipe is not lost when its page is closed.
- Q386: the 22 weapon parts of aCis.
- Q426: the monsters of aCis.
- Q504: the owner of a castle may try out.
- Q508, Q509: random clan points per boss, as in aCis. Kelone, Palatanos and the
  Flamestone Giant of Q509 are not in aCis and keep their fixed points.
- The musicians Kantabilon and Octavia put a music score into an echo crystal for
  200 adena (`echo_crystals.rs`). The player keeps the score.

Quests 1 to 103 and 605 to 688, from aCis unless noted (2026-12-29):

- Q021, Q022, Q023, Q025: the ghosts, the soul, Triol's Pawn and the coffin have a
  life of their own. They leave also when their caller logs out or gives the quest up.
- Q025: the three bookshelves count and the box is in the last one opened. The pawn
  and the coffin can be called again. The pawn cannot die: it gives its doll at 30 HP
  to the player who called it. CT_0 could not reach either of the two ends.
- Q022 gives no XP. Q025 gives 1,607,062 XP.
- Q610, Q616, Q625: the altar or table leaves with every summon and is back 36 hours
  after it, also when the boss was not killed. The time survives a restart (it does
  not in aCis). In Q625 a member who did not call the boss pays with his own food.
- Q605/Q606, Q611/Q612: a kill pays one nearby party member a badge or a trophy. When
  he can use both, a coin decides. aCis pays trophies only to who has the alliance
  quest; here the war quest is enough, as in C4.
- Killing an ally: only allied party members lose a mark level and the six quests of
  the tribe. They are enemies until they take Q605 or Q611 again. The raid bosses
  cost nothing.
- Q620: sealed boxes by monster, 0.58 to 4.5 per kill. Ghost of Wigoth 2 helps only
  after Halisha has died in this visit. Leaving the quest keeps the goblets.
- Q632, Q647: drops as in C4. Q647 gives every party member a roll.
- Q642 to Q645: drops of aCis (tissue 33 %, egg 1 %, bones 75 %, orc goods 50 %,
  cursed goods 75 %).
- Q651, Q652, Q653: the runaway is back after about one hour (`scripts/runaway.rs`).
- Q655 ends when the registration for the siege is over.
- Q662: 40 gem monsters, all at our 35 % (Blood Queen 50 %).

Kept CT_0 bugs:

- Q233: Orim checks the sum of the three trophies (>= 30) but takes 10 of
  each.
- Q335: Tor hands out any request id sent as a bypass, listed or not, as
  often as asked (pinned by a test). Java only accepts links of a page it
  served.
- Q348: one Angel Killer, Elberoth and Shadow Fang at a time, shared by every
  player, as in Java's fields.
- Q337: the jewels' "may call guardians" flags are static, shared by every
  player and every jewel of a kind, as in Java.
- Q255: `tutorial_newbie004a.htm` (fighters) names spiritshots and
  `tutorial_newbie004b.htm` (mystics) "Soulshot for Novice": the two pages
  are swapped in CT_0's data.
- Q627: choosing a reward without the Gem of Saints serves `31518-7.htm`,
  which CT_0 does not ship.

Deviations: Q225, Q226 and Q227 guard Java's null-dereference paths. Q230's
`onDeath` is not ported (no quest death hook; CT_0 throws there anyway, as
`killer.asPlayer()` is null right after it sets var 4).
Q235's Pure Silver comes only from Q373.
Q663 keeps CT_0's slips in its card arithmetic: Wilbert's same-suit draw
adds his suit, not his number, and the practice game's other-suit five
tests the held suit, not the held number.
Q624 checks the party member's own three counts for cond 2 (Java reads the
killer's other two). Q635 sends nothing for `TELEPORT` (Java sends the word
as a chat message). Q640 and Q642 ignore a reward index past their table
(Java throws, Q642 after taking the items). Q636's zone entry needed a quest
`on_enter_zone` hook (`QuestScript::enter_zones`, fired edge-triggered from
`revalidate_zone`).
Q501 refuses an offering while the clan leader is offline. Q503 gives the online
members a copy of the leader's quest state, where Java shares the one
object; the members' pages read the leader's cond, so nothing shows it. The
Q503 Imperial Gravekeeper times its Dark Heal on the game clock, not the wall
clock, and its other cast conditions are the NPC cast's own checks.
Q508–Q510 and Q503 skip Java's second "leader within 1500" check on kill,
which the leader lookup already makes.
Q421 moves the hatchling's pet row to the strider bugle in memory too
(`PlayerPets`), since this port keeps the rows loaded from login. Q422's
`Pk` bypass with the Penitent Manacles gone serves no page (Java throws).
Q432 is fixed the same way: Octavia pays at cond 2 (CT_0 checks cond 1, which the 50th crystal has left). Q380's jelly recipe link `30069-12` and Q383's pirate chest `31148-02` now check their step (the recipe is won, cond 2); CT_0 let them be sent at once. Q386 serves `30843-09.html` and `30843-09a.htm` where CT_0 swaps the extensions, naming files that do not exist. Q379 is fixed where CT_0 is broken: Harlan's wine page checks cond 1, but the last leaf or stone sets cond 2, so the quest could not be finished; the port checks cond 2. Q234 is fixed (on the user's word): the weapon-exchange links need cond 10; CT_0 checks no cond, so any quest state could trade a B-grade weapon for an A-grade one and a Star of Destiny. Q420 is fixed (on the user's word): Mimyu's hatching links (`30747-12/13/14`) need cond 7; CT_0 checks no step, so any player could send `30747-13` for a free Dragonflute. Q362 is fixed (on the user's word): Swan's `30957-7` reward link needs cond 5, like `30957-8`; CT_0's `a || b && c` let it pay in any state. Q347 is fixed too (on the user's word): Brunon pays at cond 6, when the calculator is actually held, not CT_0's unreachable cond 4. Q335 is fixed where CT_0 is broken: its script never creates a quest state
and tests the state numbers of an older L2J (1 = created, 2 = started; on
CT_0 they mean STARTED and COMPLETED), so CT_0's quest cannot be started.
The port creates the state on talk and reads 1 as CREATED and 2 as STARTED.

No open points: Q504 and Q655 read the Bandit Stronghold and Wild Beast
Reserve sieges since the flag wars were ported (see "Clan-hall sieges"),
and Q426 uses CT_0's fishing (see "Fishing").

### Quests 104 to 354 against aCis and C4 (2026-12-29)

aCis decides, C4 is the check. `quests_tests/quest_walks.rs` plays the quests that
nobody could finish the way a client does: open a page, click one of its links.

Finishable again:
- Q111: the fossils drop at step 4 and the trophies at step 10, 50 % each, to a random
  started party member near the monster (CT_0 tests a memo state nothing sets). Kirikashin
  takes the letter with the link, not when he is spoken to.
- Q114: the Starstone paths of Wendy's three answers all end. One guardian golem at a
  time for everybody, for five minutes, then it can be called again. No XP or SP.
- Q115: the first two sculptures searched, in any order, hide nothing, the third has the
  tablet, the fourth leads on. The reward stays ours.
- Q117: only the killer gets the star, and he moves on with it. 63,591 XP, no adena.
- Q120: the bookshelf gives the locked report, which the Key of Enigma opens. The reward
  is the earring only.
- Q126: a page that moves the quest on does so also when an NPC opens on it, so a closed
  window costs nothing. Each verse starts without the notes of the one before.
- Q330: 40 roots (20 mosses) of both kinds together are enough for the plain ingredient.
  Jonas pays aCis' adena and no XP.
- Q333: Redfoot gives tips again after new trophies. Delu Headhunters and Stakato
  Marquesses come now and then. A player keeps up to eight Lion's Eyes.

Closed windows cost nothing: Q116 and Q125 take their materials with the link, as C4.

Who gets the drop: the killer in Q125, Q154, Q171 (reports and contract), Q340, Q341,
Q343, Q345 and Q347. One member with the quest, everybody counted once and no roll when
there is only one, in Q298, Q300, Q350 and Q354 (`random_nearby_party_member`). Q118's
King of the Araneid also counts for a player in a party, Q158's tablet only at step 1.

Chances and monsters:
- Q264, Q266, Q334, Q345, Q351, Q354: drop and reward chances of aCis. Q326 and Q336
  (50 % for every coin) are C4's. Q111, Q118 and Q344 keep ours.
- Q171's support troop attacks and leaves after 200 s, Q334's wish monsters after 200 s
  (Rupina 120 s), Q337's after 180 s.
- Q334: a wish is kept in `wish` and pays once. Rupina only pays the one who wished.
- Q335: seven kinds of blood crystal lizardmen, several items per drop where C4 has them,
  five different offers at Tor's.
- Q348: 20830 instead of 20859 has fabric; the blood is done above 80,000 or 100,000.
- Q350: `killChancePerMille` in `LevelUpCrystalData.xml` is rolled once per kill: 16.4 %
  for the raid bosses and Sailren, 13 % for Anakazel, 1.8 % for Ember (both whole party).
  Tyrannosaurus 22216 always raises one member's crystal, 22215 and 22217 none.

Rewards: aCis in Q113 (no XP or SP), Q121 (10,000 XP), Q127 (no adena), Q264, Q266, Q293
(one bonus), Q296, Q300, Q306, Q328, Q331, Q351 (20 adena per barrel). C4 in Q167 (15,000
for refusing), Q263 (1,100 extra), Q299 and Q326. Q292 pays for a contract or memos alone.
Fighters get no beginner soulshots in Q104 and Q106.

## Castle sieges

The timetable is in `game_loop/siege/schedule.rs`, the battle in the rest of
`game_loop/siege/`. The end of a siege, or its cancellation, sets the next
date, opens the owner's 24 hours to choose the hour, and arms the next timer.

Deliberate differences (the first five are the official C4 server's rules):
- Resurrection on the battlefield: a defender needs two standing control
  towers (CT_0: one), an attacker their own clan's headquarters, and nobody
  else is resurrected there. Until the first capture of the siege, defenders
  who signed up with Dusk are refused (message 1328; CT_0 has no such rule).
  Mass Resurrection is checked on its caster when the cast starts, as on C4,
  and on every corpse, as on CT_0. Every castle has three control towers.
- At a capture, only people inside the castle zone who do not defend it are
  moved. Attackers land next to their clan's headquarters; without one, and
  for anyone else, a village of the castle's list, or a chaotic point with
  karma. CT_0 moves the whole siege field: attackers to their headquarters,
  spectators to town, allied defenders into the castle.
- At a capture, clans that were waiting for the owner's approval take a side
  like the others: with the captor's alliance or against it.
- At a capture, only the captor's headquarters is removed. CT_0 removes those
  of its allies too. C4 only hides the captor's, and shows it again if the
  castle changes hands once more; here it has to be planted again.
- A cancelled siege also clears the approved defenders (CT_0 keeps them
  registered for the next one).
- Pets damage the gates like servitors do. CT_0's `PetsCanDamageGates = False`
  is not read, and C4 has no such rule.
- `SiegeCycle = 2` is not read: the next siege is the first weekly slot that
  falls in a seal validation.

A siege that was running when the server stopped continues at the next boot
(`game_loop/siege/resume.rs`), as on C4 and unlike CT_0. It keeps the time it
had left, not counting the time the server was down. The state is saved in
`running_castle_sieges` every 10 seconds and at the start and at a capture, so a
crash loses 10 seconds at most. The row is removed when the siege ends.
- Restored: the sides, the first owner, whether the castle was already captured,
  the HP of gates and walls (a broken gate stays open, any other is closed), the
  HP of towers, guards and mercenaries (the fallen ones do not come back), and
  the headquarters with their HP.
- Not restored: where the guards were standing (they start at their posts) and
  Venom's fight in Rune Castle, which starts again.
- If the saved state cannot be used, the log says why, and the castle waits for
  its next siege date.
- C4 seems to cancel a resumed siege that has no attackers (`0x4ae400`, read from
  the code only). Here it continues if the castle was captured, because the
  captor may have been the only attacker.
- A player who logs in during a siege takes the side of their clan (CT_0
  `EnterWorld`).
- Nobody logs in on the field of a running castle siege, as on C4 (`0x823e80`,
  `0x4a19d0`). A defender appears inside the castle, an attacker next to their
  clan's headquarters, and anyone else in a village, or at a chaotic point with
  karma. CT_0 leaves defenders where they are and sends every attacker to town.
  Peace zones and game masters are left alone.

## Clan-hall sieges

The conquerable halls (`game_loop/hall_siege/`): Devastated Castle,
Fortress of Resistance and Fortress of the Dead are won on a boss; Bandit
Stronghold and Wild Beast Reserve in a flag war (`hall_siege/flag_war.rs`);
Rainbow Springs Château in an arena game (`hall_siege/rainbow_springs.rs`,
pages in `scripts/rainbow_springs_chateau.rs`). CT_0 `AdminCHSiege` is
`game_loop/admin/ch_siege.rs`.

Deliberate differences:
- Flag wars run their two rounds (user's decision). CT_0 declares
  `_firstPhase` but never sets it: every challenger's flag and warrior go to
  the same post, the first warrior killed ends the siege and hands the hall
  to whichever clan is left first in the list (possibly the owner, who never
  fought), and killing the last warrior throws. The port turns the first
  round on at the start: each challenger at its own post, the last one
  takes a free hall or meets the owner in a final round.
- **Flag war rounds — official C4 rules.** A final round that nobody wins
  within 40 minutes takes the hall from its owner and gives it to nobody
  (C4 0x7ee860; CT_0 has no limit). A round goes to the clan whose warrior is
  the last one standing, and a clan without a warrior does not count
  (0x7e8fc0). The owner stays on the list with its last warrior, so it fights
  with that one if it picks none for the next siege (0x7e9680). One challenger
  is enough for a battle (0x7ef150; CT_0 wants two clans, the owner included).
- One difference from C4 in the flag wars, chosen on purpose: C4 only looks for
  the last warrior standing when a warrior dies (`0x7e8fc0` is the only place
  that names a winner; the timer in `0x7ee860` only declares that nobody won), so a warrior without
  an opponent never wins, and an owner with a single challenger is always
  safe. The port also looks when a round begins: a lone challenger meets the
  owner in the final round, or takes a free hall, and a challenger wins the
  final round against an owner without a warrior.
- **Flag war registration checks the clan.** A clan below level 4, or with a
  castle or a hall, is refused when it registers, whichever way it pays. CT_0
  only checks this on the page before. C4 checks the level and the hall when the
  clan pays with adena, and leaves the trophy to the checks of its quest; the
  castle comes from CT_0's page. Nobody registers any more once the siege date
  has passed.
- **The owner of a boss hall keeps it until the siege starts, and keeps it for
  good if nobody registered — official C4 rule** (0x794210, 0x796380). CT_0
  takes the hall away when registration closes.
- **A cancelled siege is followed by the next one — official C4 rule**
  (0x796380, 0x7e8810). Registration opens again and the next siege is planned.
  CT_0 leaves the hall waiting until a restart. Rainbow Springs, which C4 does
  not have, does the same; a clan that registered for the cancelled game keeps
  its decrees for the next one.
- **A restart does not postpone a siege — official C4 rule** (0x7929a0,
  0x7e4fb0). CT_0 moves a siege less than an hour away by 14 days. The port
  keeps the date. If it passed while the server was down, or the siege was
  running, the siege starts one minute after the boot, at full length and with
  the same clans. No new state is stored for this. A final round of a flag war
  resumes as a final round: the clans that lost the first round
  are deleted when it ends, so the winner has no opponent left and reaches the
  final round again.
- **Logging in on a hall's battlefield — official C4 rule.** At Devastated Castle
  and Fortress of the Dead, an attacker appears next to their clan's
  headquarters, and anyone else in a village, or at a chaotic point with karma
  (0x793b90). In a flag war, everyone appears in a village, the fighters
  included (0x7e54e0). Fortress of Resistance has no such rule. CT_0 sends
  everyone to town.
- Hall guards use the generic aggro with CT_0's `Defender` rule, not
  CT_0's 3-second `checkGuardsAggro` task.
- The boss halls' attacker list is saved on every change (CT_0 at the end
  and on shutdown); headquarters flags are removed at the end; siege dates
  are computed in UTC.
- Rainbow Springs forgets its yetis when the game ends (for the user to
  confirm). CT_0 keeps the deleted yetis in its static array and spawns a
  yeti only into an empty slot, so after the first game since a restart no
  yeti comes: nobody can trade words for items, no gourd can be broken, and
  every later game is a draw that costs the owner the hall.
- Rainbow Springs keeps its list only in `rainbowsprings_attacker_list`.
  CT_0 also writes the clans that registered through the hall's attacker map
  into `clanhall_siege_attackers` at shutdown, and never reads them back; the
  port neither reads nor writes that table for hall 62.
- `//chsiege_startSiege` and `//chsiege_forwardSiege` replace the hall's
  pending step; CT_0 leaves an already scheduled `PrepareOwner` running, so it
  fires again later.
- Rainbow Springs' messenger shows the date in UTC (`HH:mm dd.MM.yyyy`), and
  `//chsiege_setSiegeDate` reads the date in UTC.

Kept from CT_0, Rainbow Springs:
- The owner loses the hall at the end of every game, a draw included; only a
  winner gets it back.
- The hall's status stays "waiting for battle" through the game and never
  becomes "running": the siege zone stays off, nobody gets a siege state,
  and `//chsiege_endsSiege` always answers "not in siege"
  (`//chsiege_forwardSiege` during the game starts it again).
- The War Decrees and the selected clans stay in memory after the game (the
  saved list is cleared): until a restart a clan that played is "already
  registered" and is selected again with its old decrees; the coordinator
  still sends last game's clans into the arenas on a hand-made bypass.
- "Cancel" deletes the saved row only: the clan stays listed with its
  decrees until it takes the refund ("Unregister", half the decrees, rounded
  down), which in turn leaves the saved row alone. Cancel shows the "five
  members" page to a member who is not the leader.
- "Unregister" while waiting, which includes the game itself, takes the clan
  out of the selection without a refund; during the game that shifts the
  other clans' arenas, and the last arena's gourd and yeti are not removed at
  the end.
- After a restart the attacker map starts empty, so the four-clan limit at
  registration counts only the clans registered since.
- Every yeti picks and shows its own word at the same moment; the last one
  picked is the one that counts, so the other arenas see a wrong word
  ("What's the problem?" shows the right one). Only the last yeti's word task
  stops at the end; the others keep picking words every five minutes for
  good.
- TRITON is checked for an O that is not taken.
- `getItem` before the first word shows nothing.
- Water (`moveGourds`) rewrites the array it walks: with two clans nothing
  moves; with more, one gourd lands on another's spot and the other is
  forgotten, standing in its arena after the game.
- Sulfur never curses anyone: CT_0 would curse the user's own party, and only
  if the arena picked were the user's own, which `rndEx` avoids.
- A treasure box broken by a player outside the game stays counted, so its
  arena gets one box fewer from then on.
- The fourth yeti stands at x 156657, 1000 off its arena.
- `//chsiege_setSiegeDate` counts the month from 0 in its checks: January
  is refused, March has 28 days, a 13th month is January of the next year;
  hour 0 is refused and hour 24 is the next midnight.
- The Enraged Yeti that Nectar may wake is never removed.

Note: the treasure boxes 35594 and 35595 are `Folk` in CT_0's data; with
this dist's `AltAttackableNpcs = False` players cannot hit them, so only the
mimic 35593 drops letters.

## Olympiad and heroes

Re-ported from CT_0; `docs/pure-interlude/olympiad_port.md` has the detail.
The `olympiad-gaps` branch added `OlympiadEnchantLimit`, the hero fight
history (`_match`), the rest of `Hero.java` (diary loading and reset, words
saved on shutdown, boss kills in the diary, all-time `heroes` rows, hero
items taken at the round end) and dropped `olympiad_nobles.competitions_done_week`.

Different from CT_0: the Monument of Heroes' `HeroReceive` re-checks the
`HeroClaim` conditions (crowned, unclaimed, main class, level 76). CT_0 claims
with no check, and its `receive_hero.htm` stays a valid page after the claim,
so every repeat added `HeroPoints` clan reputation.

## Item transfers

Every player-to-player, warehouse and pet transfer moves the giver's instance
by object id (`Inventory::split_off` + `receive`), keeping its enchant,
augmentation and mana; removal by object id refuses a count above what is held,
as CT_0's `checkItemManipulation` does. Where CT_0 itself loses items or adena
on a repeated line, the port refuses instead, on purpose:

- `RequestPrivateStoreBuy`: repeated lines for one store line are merged and
  capped to what the store offers. CT_0 prices every line, transfers the first
  and locks the store at the second, keeping the full price.
- `RequestPackageSend`: lines that together send more than the stack holds, or
  a line of 0, refuse the whole send. CT_0 sends the first and stops at the
  second, keeping the fee for both.
- `RequestProcureCropList`: a line whose crops are gone is skipped before the
  procurement is decreased and the fee taken. CT_0 decreases and charges first.
- `RequestGiveItemToPet` also keeps worn gear, quest items and pet collars with
  the owner.

## Trades, crystals and workshops (2026-12-28)

Deliberate differences from CT_0. Where the official C4 server is named, its
rule is used instead.

- **An open trade blocks the items** as in C4: using or wearing an item (message
  149), dropping, destroying and crystallizing (150), crafting and opening a
  workshop (1125). The warehouse, merchants and private stores refuse without a
  message. A multisell exchange or the player's death closes the trade. CT_0
  still lets a trading player use a pet collar, sell, buy, exchange and open a
  store.
- **The offer is checked again at the swap.** If an offered item is no longer
  held in full, has another enchant level or is worn, the trade is cancelled and
  nothing moves. C4 does not need this, because it takes the item out of the
  inventory when it is offered. CT_0 checks the count only, and leaves the two
  trade windows open when the check fails.
- **A package is refused during a trade**, as in CT_0. C4 has no such check.
- **A workshop price that changed is refused** with C4's message 1404, whether it
  went up or down. CT_0 charges the new price. C4 compares the price with the
  third number of `RequestRecipeShopMakeItem`. That the Interlude client sends
  the price there is not proven, so the server remembers the price list it last
  showed to each customer and compares with that.

- **One-piece armor gives fewer crystals from +4 up**, as in C4 (`0x8701f0`,
  `0x81bc10`): 4 times the grade's bonus at +4, 7 times at +5. CT_0 gives 6 and
  9 times, like any other armor. A failed enchant follows the same rule.

Brought in line with CT_0:

- Crystallizing gives the crystals of the enchant level too
  (`Item.getCrystalCount`), and is refused while the player's own store is open.
- `CraftingInCombat` (False) is read: a player in attack stance cannot craft
  from their own recipe book. As in CT_0, it does not concern the customers of a
  workshop. C4 has no such rule.
- A workshop cannot be opened during the whole attack stance (15 seconds after
  the last blow), and not only during a swing. C4 has the same rule.

## Sent-link validation

CT_0's html action cache is ported (`game_loop::helpers::html`): every page
records its `bypass` and `link` actions per window (npc, item, tutorial,
community board), and `RequestBypassToServer` / `RequestLinkHtml` accept only
an action of an open page, while the object that showed the page is within
`INTERACTION_DISTANCE`. Commands a client sends without a page
(`_possibleNonHtmlCommands`) skip the check. The tutorial packets are not
validated (as in CT_0), and their Classic `Quest <Name> <event>` path, which
ran any quest event with no NPC, is gone. `HtmlActionCacheDebug` logs the
recorded actions. The cache lives on the in-game session, so a relog starts
empty.

## Engine follow-ups (not done here)

Found while moving the tests; each is a CT_0 rule the engine does not have yet:

- Clan-hall functions and auction,
  clan-hall item buylists (`npcId + level*100000`),
  multisell `isTaxIngredient`, pets with several foods, 40 STR/CON/INT/MEN
  augment options (no engine stat).
- Ground items carry no augmentation: an augmented item dropped (or scattered
  on a PK death) while `AltAllowAugmentTrade` is on loses its augment.
  Freight rows written for an offline recipient carry none either.
- `RequestProcureCropList`'s weight and slot checks.
- Classic NPC scripts whose html folder does not exist in CT_0 (their NPCs are
  silent): OlyBuffer,
  ClanHallAuctioneer, ClanHallDoorManager, ClanHallManager, the Mammons,
  DenOfEvil, DragonValley, LairOfAntharas,
  Q10866, Q10993–Q11023.
- Admin pages missing in CT_0: castlemanage, cond_override, getbuffs,
  mobgroup, primepoints, skills.htm, tele/other.html.

## Datapack migration

Tests that pinned Classic content or Classic rules and cannot hold on CT_0's
data are `#[ignore = "pure-interlude: <reason>"]`. Every one is listed here
(regenerate the list with `grep -rn 'ignore = "pure-interlude' crates`).
Tests whose question CT_0 answers differently were updated in place, citing
the CT_0 source.

| Test | Reason | Follow-up |
|---|---|---|
| `data::item_data::tests::parses_extractable_pack_handler_and_capsules` | CT_0 ships no ExtractableItems item (no <capsuledItems> anywhere in stats/items) | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::abnormal_tests::gates::irreplacable_buffs_survive_death_like_stay_after_death_ones` | no CT_0 skill declares irreplaceableBuff (CT_0 Skill.java spelling) — the Transform Grail Apostle family is Classic-only | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::abnormal_tests::targeting::the_others_target_type_refuses_the_caster_with_its_own_message` | no CT_0 skill uses targetType OTHERS (CT_0 Battle Stance 426 is SELF, stats/skills/00400-00499.xml) | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::admin_tests::castle::admin_castlemanage_ownership_and_side` | CT_0 has no //castlemanage (Classic AdminCastle, castle sides) — no handler in scripts/handlers and no page in html/admin | port the CT_0 admin handler/page |
| `game_loop::tests::admin_tests::skills::admin_getbuffs_lists_active_buffs` | CT_0 AdminBuffs renders html/admin/getbuff_skills.htm / getbuff_effects.htm with its own pager; Classic getbuffs.htm does not exist in CT_0 — the handler still follows Classic and needs porting | port the CT_0 admin handler/page |
| `game_loop::tests::admin_tests::skills::admin_getbuffs_pages_at_three` | CT_0 AdminBuffs renders html/admin/getbuff_skills.htm / getbuff_effects.htm with its own pager; Classic getbuffs.htm does not exist in CT_0 — the handler still follows Classic and needs porting | port the CT_0 admin handler/page |
| `game_loop::tests::admin_tests::skills::getbuffs_follows_an_npc_target_and_a_name_argument` | CT_0 AdminBuffs renders html/admin/getbuff_skills.htm / getbuff_effects.htm with its own pager; Classic getbuffs.htm does not exist in CT_0 — the handler still follows Classic and needs porting | port the CT_0 admin handler/page |
| `game_loop::tests::area_scripts_tests::ketra_teleporter_serves_only_level_four_allies` | CT_0 KetraOrcSupport.java answers TELEPORT with TeleporterData list<allianceLevel> (Ketra.xml has list1/list2); the Classic script answers Teleport with 31376-04/05.html, which CT_0 does not ship | re-port `KetraOrcSupport` / `VarkaSilenosSupport` from CT_0 |
| `game_loop::tests::clan_hall_tests::a_function_id_is_found_by_its_type_name` | CT_0 ships no ResidenceFunctions.xml — its clan-hall functions are ClanHall config + ClanHallManager.java — so the Classic function catalogue loads empty | port CT_0 clan-hall functions (`ClanHallManager`) |
| `game_loop::tests::clan_hall_tests::a_member_in_their_own_hall_is_boosted` | CT_0 ships no ResidenceFunctions.xml — its clan-hall functions are ClanHall config + ClanHallManager.java — so the Classic function catalogue loads empty | port CT_0 clan-hall functions (`ClanHallManager`) |
| `game_loop::tests::clan_hall_tests::an_active_functions_value_is_reported` | CT_0 ships no ResidenceFunctions.xml — its clan-hall functions are ClanHall config + ClanHallManager.java — so the Classic function catalogue loads empty | port CT_0 clan-hall functions (`ClanHallManager`) |
| `game_loop::tests::clan_hall_tests::an_expired_function_renews_or_drops` | CT_0 ships no ResidenceFunctions.xml — its clan-hall functions are ClanHall config + ClanHallManager.java — so the Classic function catalogue loads empty | port CT_0 clan-hall functions (`ClanHallManager`) |
| `game_loop::tests::clan_hall_tests::buying_a_function_charges_and_activates` | CT_0 ships no ResidenceFunctions.xml — its clan-hall functions are ClanHall config + ClanHallManager.java — so the Classic function catalogue loads empty | port CT_0 clan-hall functions (`ClanHallManager`) |
| `game_loop::tests::clan_hall_tests::buying_without_the_price_is_refused` | CT_0 ships no ResidenceFunctions.xml — its clan-hall functions are ClanHall config + ClanHallManager.java — so the Classic function catalogue loads empty | port CT_0 clan-hall functions (`ClanHallManager`) |
| `game_loop::tests::clan_hall_tests::respawning_at_the_hall_restores_exp` | CT_0 ships no ResidenceFunctions.xml — its clan-hall functions are ClanHall config + ClanHallManager.java — so the Classic function catalogue loads empty | port CT_0 clan-hall functions (`ClanHallManager`) |
| `game_loop::tests::clan_hall_tests::the_bid_form_shows_clan_adena` | CT_0 has no ClanHallAuctioneer script html (data/scripts/ai/others/ClanHallAuctioneer); its Auctioneer NPC instance renders html/auction/Agit*.htm | port CT_0 `Auctioneer` instance + `html/auction` |
| `game_loop::tests::clan_hall_tests::the_bidder_list_orders_by_most_recent` | CT_0 has no ClanHallAuctioneer script html (data/scripts/ai/others/ClanHallAuctioneer); its Auctioneer NPC instance renders html/auction/Agit*.htm | port CT_0 `Auctioneer` instance + `html/auction` |
| `game_loop::tests::clan_hall_tests::the_function_catalogue_loads` | CT_0 ships no ResidenceFunctions.xml — its clan-hall functions are ClanHall config + ClanHallManager.java — so the Classic function catalogue loads empty | port CT_0 clan-hall functions (`ClanHallManager`) |
| `game_loop::tests::clan_hall_tests::the_hall_list_lists_free_halls_with_bids` | CT_0 has no ClanHallAuctioneer script html (data/scripts/ai/others/ClanHallAuctioneer); its Auctioneer NPC instance renders html/auction/Agit*.htm | port CT_0 `Auctioneer` instance + `html/auction` |
| `game_loop::tests::clan_hall_tests::the_info_page_fills_the_auction_fields` | CT_0 has no ClanHallAuctioneer script html (data/scripts/ai/others/ClanHallAuctioneer); its Auctioneer NPC instance renders html/auction/Agit*.htm | port CT_0 `Auctioneer` instance + `html/auction` |
| `game_loop::tests::clan_hall_tests::the_item_functions_map_to_the_managers_buylists` | CT_0 item-creation buylists are npcId + level*100000 (buylists/0135447..0335447.xml, ClanHallManager.java item_creation); the engine still computes the Classic npcId*100 + level-1 | port CT_0 clan-hall functions (`ClanHallManager`) |
| `game_loop::tests::clan_hall_tests::the_teleport_function_and_lists_load` | CT_0 ships no ResidenceFunctions.xml — its clan-hall functions are ClanHall config + ClanHallManager.java — so the Classic function catalogue loads empty | port CT_0 clan-hall functions (`ClanHallManager`) |
| `game_loop::tests::clans_tests::residence::residential_skills_load_per_castle` | CT_0 ships no residential skills — stats/players/skillTrees/pledgeSkillTree.xml has no residenceId rows and Residence Health 593 is not a CT_0 skill | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::community_board_tests::scheme_create_enforces_max_schemes` | CT_0 HomeBoard.java has no _bbs_buff_scheme_* commands and ships no CommunityBoard/Custom/buffer/schemes.html | none — CT_0 has no scheme buffer board |
| `game_loop::tests::community_board_tests::scheme_create_without_buffs_shows_error` | CT_0 HomeBoard.java has no _bbs_buff_scheme_* commands and ships no CommunityBoard/Custom/buffer/schemes.html | none — CT_0 has no scheme buffer board |
| `game_loop::tests::community_board_tests::scheme_execute_pet_without_pet_errors` | CT_0 HomeBoard.java has no _bbs_buff_scheme_* commands and ships no CommunityBoard/Custom/buffer/schemes.html | none — CT_0 has no scheme buffer board |
| `game_loop::tests::cruma_tower_tests::carsus_offers_only_the_third_basement_floor` | pins the Classic operator-trimmed Carsus/Ian/Rombel floor chain; CT_0 routes Cruma Tower through 30484-30487 (teleporters/others/3048x.xml) | none — Classic operator data deviation dropped |
| `game_loop::tests::cruma_tower_tests::ian_talk_and_teleport_reach_the_first_basement_floor` | pins the Classic operator-trimmed Carsus/Ian/Rombel floor chain; CT_0 routes Cruma Tower through 30484-30487 (teleporters/others/3048x.xml) | none — Classic operator data deviation dropped |
| `game_loop::tests::cruma_tower_tests::rombel_is_spawned_on_the_third_floor` | pins the Classic operator-trimmed Carsus/Ian/Rombel floor chain; CT_0 routes Cruma Tower through 30484-30487 (teleporters/others/3048x.xml) | none — Classic operator data deviation dropped |
| `game_loop::tests::cruma_tower_tests::the_entrance_list_is_the_third_floor_alone` | pins the Classic operator-trimmed Carsus/Ian/Rombel floor chain; CT_0 routes Cruma Tower through 30484-30487 (teleporters/others/3048x.xml) | none — Classic operator data deviation dropped |
| `game_loop::tests::defence_crit_tests::light_armor_mastery_is_armor_conditioned` | no CT_0 skill carries a defence-crit-rate stat (CT_0 Light Armor Mastery 233 is pDef/rEvas, The Eye of Pa'agrio 1364 is critDmg) — the formula stays covered by the synthetic tests above | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::defence_crit_tests::paagrios_eye_folds_unconditionally` | no CT_0 skill carries a defence-crit-rate stat (CT_0 Light Armor Mastery 233 is pDef/rEvas, The Eye of Pa'agrio 1364 is critDmg) — the formula stays covered by the synthetic tests above | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::defence_crit_tests::real_dist_carriers_parse` | no CT_0 skill carries a defence-crit-rate stat (CT_0 Light Armor Mastery 233 is pDef/rEvas, The Eye of Pa'agrio 1364 is critDmg) — the formula stays covered by the synthetic tests above | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::items_tests::enchant::a_scroll_with_a_random_range_rolls_its_enchant_step` | no CT_0 enchant scroll carries randomEnchantMin/Max (EnchantItemData.xml), and Giant's Scroll 33808 is not an item there | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::items_tests::enchant::enchant_support_item_bonus_and_consume` | CT_0 ships no enchant support items — EnchantItemData.xml has no <support>, and Lucky Enchant Stone 12362 is not an item there | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::magic_resist_tests::anti_magic_folds_a_raising_multiplier` | no CT_0 skill carries a magic-success-resist stat (CT_0 Anti Magic 146 and Magic Resistance 147 are plain mDef StatModify, stats/skills/00100-00199.xml) | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::magic_resist_tests::real_dist_carriers_parse` | no CT_0 skill carries a magic-success-resist stat (CT_0 Anti Magic 146 and Magic Resistance 147 are plain mDef StatModify, stats/skills/00100-00199.xml) | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::skills_tests::targeting::queued_far_retarget_with_real_datapack_timings` | CT_0 Wind Strike reuse is 6000 ms > its 4000 ms cast, and no CT_0 player TARGET magic skill reuses faster than it casts; the queue flow stays covered by the synthetic-timing test above | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::trigger_skill_tests::real_dist_carriers_parse` | CT_0 has no TriggerSkillByAttack carrier (205/209 carry none) and no skills 5603/5604 | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::trigger_skill_tests::the_triggered_skills_carry_real_effects` | skill 5603 (Dagger Mastery trigger buff) does not exist in CT_0 | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |

## Help for beginners

Follows aCis instead of CT_0, where only the first character of an account got help.

- **Newbie buffer** (`npc/support_magic.rs`, aCis `NewbieHelper` and `newbieBuffs.xml`):
  every character of level 8 to 25 before the second class change. Each buff has its own
  levels: Wind Walk from 8 to 24, Haste only from 15 to 19. Orc Mystics and Orc Shamans
  get the fighter buffs.
- **Beginner shots** of the starting quests (Q101, Q103 to Q108, Q257, Q260, Q265, Q273,
  Q293): every character of level 6 to 25 before the second class change, once per quest
  (`QuestCtx::reward_beginner_shots`).

The column `characters.newbie` is still written when a character is created, but nothing
reads it any more. The setting `AltNewCharAlwaysIsNewbie` is gone.

## Combat review 6: monsters

CT_0 has one AI for all monsters. These rules follow the C4 AI scripts instead
(`ai.obj`: `warrior*`, `wizard*`, `party_leader*`, `party_private*`, `guard*`).
They hold for **ordinary monsters** (`npc/ordinary.rs`): type `Monster`, no raid
minion, no servitor, no monster of a GM group, of the Festival of Darkness, of a
grand boss (29000 to 29999) or of a siege (35000 to 35999), and none whose AI a
script has switched off. Raid bosses, their minions and all others keep their
rules.

- **Escorts** of a dead ordinary leader leave at the next 20-second check at
  which they do not fight. CT_0 leaves them for ever.
- **The two-minute limit of a fight** starts again with every swing and cast of
  the monster. In CT_0 a long fight ended in full HP and no damage list. This
  one holds for every NPC, raid bosses included.
- **Summons** are attacked on sight like their masters. A monster that kills a
  summon gets 500 hate for its master.
- **Archers** back off two seconds after each hit from closer than 100, and
  shoot from 1100. The step of 120 units is that of aCis; the length in C4 is
  not known. CT_0 has a random step back and 850.
- **Escorts follow** within 200 of the leader and take over its walk or run. One
  that is lost for two minutes is teleported to it. In C4 the limit is the
  territory; here it is 1000 units.
- **More hate** for a race, class or class group (`SetHateRace`,
  `SetHateOccupation`, `SetHateGroup`), also for hits on others and for support
  skills.
- **A hit wakes** an idle monster on the next tick, not at its next one-second
  turn.
- **Wizards** (both `W_LongRangeDDMagic` and `W_ShortRangeDDMagic`) cast without
  a pause: the long spell beyond 100 units, else the short one. Without MP they
  fight hand to hand for the rest of their life, and while silenced as long as
  that lasts. Every ten seconds they forget everybody more than 1000 units away.
  C4 also uses the short spell in 20 % of the answers to a hit from
  far away; this is left out. NPCs 22000 to 22999 keep the CT_0 skill choice.
- **Clan help**: every hit gives the clan mates in range 30 % of the hate of a
  hit, also when they already fight, without a wall check. A monster helps from
  its eighth second on. The minions of a living leader do not. CT_0 makes one
  call per think and only idle mates listen.
- **Chase limits**: a target more than 2000 units away or 500 higher or lower is
  dropped. After 90 seconds of fight outside the territory the monster forgets
  everything and is teleported home with the HP it has. Spawn lines without a
  territory count 1000 units around the spawn point.
- **Changing target**: the first attack on a target adds 300 hate once
  (`Attack_BoostValue`), and every hate loses 6.6 per 5 seconds
  (`Attack_DecayRatio`). Sight gives 200 hate instead of 1.
- **No safe spots** for ordinary monsters either: after more than 10 failed path
  searches a wounded monster jumps onto its top target when that target hits it
  or a clan mate, or casts a spell. Wizards do not.
- **Packs**: a hit on one member gives all others `damage² / (level + 7) × 10`
  hate, ten times that when the leader is hit.
- **`ShoutTarget`**: a leader sends its escort after a player below 40 % HP, and
  5 % of the hits by its target make monsters within 300 units join.
- **Skills as answers to hits** (33 %, `PhysicalSpecial`, `DDMagic`, `DeBuff`,
  `SelfRangeDDMagic`, `MagicHeal`) replace the CT_0 dice roll each second. A
  leader uses its special attack once, below 20 % HP. Casters also try every 5
  seconds against a target that does not hit back.
- **A fresh monster** picks nobody by sight for 3 to 7 seconds
  (`SetAggressiveTime`), and later only inside its territory. It looks 450 units
  far, whatever `aggroRange` says; only bosses and scripted monsters use that
  value (`ordinary::sight_range`, C4 `LookNeighbor`, aCis). A wall or a floor
  does not hide a player (C4 and aCis); only guards need to see him.
- **Shots**: a hit taken can load a soulshot or a spiritshot (`SoulShotRate`,
  `SpiritShotRate` %, as often as `SoulShot`, `SpiritShot` say per life), which
  doubles the next hit or helps the next spell (aCis, with our own data).
- **Evasion** of every monster and boss is level + DEX, without the bonus of the
  template (aCis). The accuracy bonus stays.
- **Guards**: 2000 hate for each hit, 1500 for a chaotic player in sight at 450
  units, boost 500. A standing guard returns to its exact place.
- **Data**: 20118, 20217, 20367, 20751, 20939, 21036, 21408 and 21409 attack on
  sight, 21400 and 21424 do not.
- **Script parameters**: `HalfAggressive`, `RandomAggressive`, `AttackLowHP` and
  `SetCurse` work. Missing: `IsVs` (the duelling 21104, 21105, 21107), the
  monsters that run to their clan when they are weak (the flight points of C4
  are not in our data), and the buffs of the six `party_private_priest`.
- **Damage over time** on an NPC counts for the reward but gives no hate, wakes
  nobody, calls no pack or clan and does not renew the fight timer. This holds
  for every NPC. In CT_0 each tick is a hit. The landing of the poison keeps its
  hate.
- **A dead escort member** comes back to its living ordinary leader after its
  `respawnTime`; 0 means never. CT_0 reads this value for nobody. Times changed
  to those of C4 and aCis: Tanukia, Roko and Murtika 20 seconds, the four Fairy
  Trees 22, Talakin, Pytan and Sairon 0. Triol's High Priest (22163) had 1 and 2
  seconds and has 0 as in aCis; C4 has 30 seconds for another escort.

## Combat review 6: buffs and PvP

Differences from CT_0 found by comparing with the official C4 server
(2026-12-28). C4 is the source unless a line names aCis (Interlude emulator).

**Buffs and debuffs**

- **Places** — buffs, songs and dances share the `MaxBuffAmount` (20) places; the
  oldest one leaves when a new one does not fit. Debuffs, toggles and healing
  potions take none (aCis `EffectList.isLimitExceeded`). The four places of
  Divine Inspiration stay. Monsters and summons have the same limit.
  `MaxDanceAmount` and `MaxTriggeredBuffAmount` are removed.
- **Debuffs** land with 0 to 95 % (CT_0: 25 % at most), and a chance above 99 is
  rolled too. A skill above the level of the target gets a bonus (aCis; C4 has
  none). A normal spiritshot doubles the magic attack under the root, a
  blessed one multiplies it by four. A target without a resistance counts as
  1.00, not 1.01. A reflected debuff is rolled against the creature it was cast
  at. A saved debuff comes back at login without a roll.
- **Magic criticals** do not touch damage over time.
- **Cancel** removes at most 5 buffs, each with `2 × level gap + rate + full
  duration in s / 120` %, between 25 and 75 %. **Banes** remove each
  buff with the flat rate of the skill, 80 % or 40 % for the mass version (aCis).
  The Cancel Magic of monsters and bosses (`DispelAll`) takes a buff
  with `2 × level gap + 75` %, at least 20 %, and scans again after each success.
  A buff without a magic level is never cancelled.
- **Cancellation** (1056) has the rate 25 (aCis; CT_0 has 5, the original C4 value
  is not known).
- **Fake Death** fools every monster or none, with one 70 % roll per use, and on a
  success the monsters that already attack forget the player. A hit after the
  first 3 s makes him stand up. `PlayerFakeDeathUpProtection` is removed. For 3 s
  after standing up monsters ignore the player, until he attacks or casts (aCis).
- **Stun** breaks on a hit with 35 % when a player strikes and 14 % otherwise.
  One that lands on a raid boss stops his cast and his swing too.
- **Fear** also moves a player who sits or keeps a shop. Fear, Curse Fear and
  Horror get the abnormal levels 1 to 4 of the official data.
- **Running away** — Fear, Curse Fear, Horror, Banish Undead, Banish Seraph, Mass
  Fear and Turn Undead make a monster run for 20 s with a chance of `magic level +
  30 - target level + 30 - INT` % (C4 0x7ae4a0, aCis `IRunAway`), and the caster is
  told when it fails. For the first three this is a second roll next to the
  debuff. CT_0 has a flat 31 % and one run of 500 units. Raid bosses do not run.
- **Curse Discord** is no debuff but an effect with a roll of its own, 20 % with
  level and INT as above.
- **Skills of monsters** — the durations and paralysis chances on which the
  C4-format skill data and aCis agree: boss self-buffs (4173 to 4176, 4211 to
  4214) 60 s, clan buffs 120 s, NPC Might, Shield and Haste 1200 s, the
  weakening debuffs 5 to 15 s by level.
- **Data of 53 debuffs** below id 4000 — chance, time and level rate are those of
  aCis, also for the enchanted levels: Shackle 90 % and 10 s, Arrest 10 s, Seal of
  Despair 30 s, the Surrenders 15 s, the Block skills 120 s.
- **Aggression** and **Aura of Hate** always work, on monsters and on players (aCis
  `PTargetMe`); the 60 % in the skill data are not read.
- **Heals** do nothing on a dead or an invulnerable player. Bonuses raise a
  **Recharge** by 70 % at most.
- **Silence** stops only a running spell, a physical mute only a running physical
  skill. **Confusion** picks somebody within 500 units and tells the caster when
  it fails.

**PvP flag and karma**

- The flag lasts 40 s after an attack on a clean player and 20 s after any other
  act, and it stays long until it ends (`PvPVsNormalTime` 40000, `PvPVsPvPTime`
  20000). It blinks for the last 6 s.
- A red player is never flagged, and gaining karma ends the flag. Leaving a
  siege battlefield flags, unless into a peace zone; leaving an arena does not
  (aCis). Helping the pet or
  servitor of a flagged or red player flags, and a servitor that helps flags its
  owner.
- A PK costs `((PKs - 1) × 0.5 + 1) × 240` karma, counted with the new PK (240 for
  the first), `((PKs + 1) × 0.125 + 37.5) × 240` from 100 and 14400 from 180. A
  summon costs a quarter. CT_0 takes three times as much.
- Exp works karma off twice as fast as in CT_0 (divisor 15), and a death works off
  as much as the exp it costs. `karmaLoss.xml` has the C4 values for levels 71 to
  80.
- A red player who kills a flagged one gets a PvP point. A red victim gives none,
  in a war too.
- Allied attacker clans stay friends after a castle has changed hands.
- **Ctrl** lets a damage skill hit the selected clean player, party member or
  clanmate; a pure debuff still needs an enemy. A heal or a buff on an enemy
  needs Ctrl.
- The **enemies of a war** fought both ways are attacked with Ctrl, as anybody
  else who is neither flagged nor red. Ctrl then opens debuffs too.
- **Nobles** deal a tenth more, with hits and skills, to the players of a clan at
  war with theirs (declared by either side) and to their siege enemies.

**Death**

- **Items** (aCis) — a red player with `MinimumPKRequiredToDrop` (5) PKs loses
  something in `KarmaRateDrop` (40) % of his deaths. Then each item has its own
  chance: 50 % in the bag, 40 % for worn armour and jewels, 10 % for the worn
  weapon, ten items at most. The amount of karma does not matter. A monster kill
  follows the `Player*` keys, which are 0. Nothing drops in an arena or the
  Festival of Darkness, and in a siege only a red player loses items.
- **Lucky** (194) protects exp and items up to level 9.
- **Village** — a red player restarts at the chaotic points outside the town, and
  with 5 PKs or more at Floran instead of a starting region.
- **Resurrection** — the lost level comes back with the exp, HP and MP are not
  refilled by it. WIT adds at most 20 points. 70 % HP when the skill names no
  share. A second offer replaces the first when it gives back at least as much.
- A death forgets the exp lost in an earlier one, and the force charges.
- **Pets** lose exp by CT_0's formula, which aCis shares, and none in an arena.
  The loss can cost a level (aCis), which comes back with the exp.
- **Raid charms** — Fortune of Noblesse (1325) and Raid Blessing (2168) stop the
  Death Penalty and the loss of items when a raid boss kills. In CT_0 they do
  nothing, because the buffs leave before the penalties are worked out. Now they
  leave after them (aCis `Playable.doDie`), so any buff that lowers a penalty
  counts, and an auto-resurrection buff spares the Death Penalty.

**Servitors and pets**

- A servitor takes the share of exp its skill names (`expMultiplier`). Its owner
  keeps the full SP when hunting alone (aCis; C4 cuts both).
- A **starving pet** leaves for good: its collar is destroyed and what it carried
  goes to the owner (C4 and aCis).
- A new attack order ends the old one.
- A hit on a pet or a servitor puts its owner in combat, so it cannot be put away
  in a fight.
- **Transfer Pain** works for a servitor within 900 units, for all damage
  including damage over time, and leaves the servitor 1 HP (aCis).

## Combat review 6: attacks, combat stats and equipment skills

These rules follow the official C4 server where CT_0 differs.

Equipment skills

- A worn weapon, armour or jewel gives its passive skills. A weapon gives its
  +4 skill from enchant 4, and casts its other skill on a critical hit or with a
  spell. An item above the character's grade gives nothing. These skills are
  never saved.
- **Equipment above the grade** (CT_0: the skill Grade Penalty, -78 % attack
  speed for one item). A weapon costs 20 accuracy. Each piece of armour, shield
  or jewel divides the movement, attack and casting speed by 1.2 (by 2 at most)
  and costs 2 evasion (10 at most). C4 also doubles the failure rate of spells,
  which is not done.

Attacks

- **Bow**: the reload (`reuse_delay · 333 / attack speed`) starts when the swing
  ends, for players and monsters, and the red bar shows the sum. At 300 attack
  speed a normal bow shoots every 3.3 seconds.
- **Time to hit**: 0.98 of the swing for a bow, 0.6 for two swords or fists,
  0.73 for a two-handed weapon and 0.64 for the others. A monster uses the
  `<hitTime>` of its template. The first of two swords lands earlier, and a stun
  between the two stops the second one.
- **Soulshot**: spent when the first blow lands. A swing that misses or that is
  stopped keeps it.
- **Gates**: a normal hit can be critical, uses soulshots and arrows, and blunts
  and polearms do 5 times the damage. A gate has no side or back.
- **Range**: a height gap between the two bodies uses up a part of the range, and
  an attacker gets no 100 extra units at the end of a chase. Spells and other
  actions keep CT_0's 100 units.
- **Reflected damage** has no upper limit.

Monsters

- They use the weapon type, accuracy, evasion and shield of their template
  (`<attack type accuracy>`, `<defence evasion shield shieldRate>`). A shield
  blocks the arrows of a monster archer three times as often, and arrows are not
  reflected.
- DEX raises their movement speed and WIT their casting speed, raid bosses
  included. `NpcSpeedsWithoutStatBonus` is gone from `NPC.ini`.

Regeneration

- One step every 3.3 seconds (CT_0: 3).
- Monsters and pets: `template value · (level + 89) / 100 · CON or MEN bonus`,
  with their passive skills and buffs.
- A castle function of level 300 adds 300 %. CT_0 divides integers here, so its
  MP function stops the MP regeneration.
- 30 % more HP and MP within 125 units of the headquarters of the own clan.
- A tenth is left above the full weight limit.

Pets

- The weapon and armour of a pet join its base stats, so STR, MEN and the level
  raise them too.
- Below half its food a pet attacks and moves at half speed.

Left as they are: line of sight is checked for all weapons (C4: bows only), the
damage spread of monsters and bare hands, and the exact split of the damage
between two swords, which is always half and half here.

Riders (C4 and aCis)

- A player on a strider takes his base P. Atk. and M. Atk. from the level row of
  the strider (187 at level 60; CT_0: bare hands), and an attack speed of 350. A
  strider 5 levels above him gives half, one 10 levels above a quarter.
- A mount below its hunger limit (55 %) halves his attack and casting speed.
- An own strider keeps its own level when it is ridden.

Normal hits (aCis)

The hit chance, the critical chance and the damage of a normal hit follow the
current aCis source (`Formulas.java`), not CT_0.

- **Damage**: `70 · P. Atk. / P. Def.` (CT_0: 76). An attacker at the side adds
  5 % and one behind adds 20 % of the damage without a critical (CT_0: 10 and
  20 % of everything). A soulshot doubles it, or ×2.04 for a player with two
  swords or fists.
- **Hit chance**: `∛((accuracy − evasion + 0.8 · b) · 95³ / b)` %, with b = 26
  between players or summons and 29 otherwise: 88 % when both are equal (CT_0:
  80 %). ×1.2 from the side, ×1.3 from behind, less when the target is more than
  100 above or 300 below, and always between 30 and 98 %. The night no longer
  matters, so `hitConditionBonus.xml` is gone.
- **Critical chance**: at most 50 %, then ×1.1 from the side, ×1.3 from behind,
  and ×0.9 to ×1.3 for the height.
- **Front, side and back** stay 90 degrees wide each, as in C4 (aCis: front and
  back 120).
- **Polearm sweep**: only with a polearm, 60 degrees to each side of the
  attacker's heading (CT_0: 120). It hits 6 targets, 11 with Polearm Mastery 1
  to 8 and 16 from level 9, main target included (aCis; C4: 3, 8 and 13). Flagged players next to a monster are still swept
  (aCis: only when the main target is a player or a summon).

## Combat review 6: skills

Skill rules compared with the official C4 server on 2026-12-28. Each point says
where the port now differs from CT_0.

- **Damage of physical skills — aCis.** `(pAtk + power) × soulshot × 70 / pDef`,
  the same from every side, and a plain ×2 for a critical, without the critical
  damage buffs. The soulshot multiplies the power of every skill: ×2, or ×2.04
  for a player with dual swords or fist weapons. CT_0 has the constant 76, a
  position bonus, and doubles the power only with `<soulshotPowerBoost>`. Charge
  skills use the same formula without random spread, times 1 + 0.3 for each charge
  held before the cast after the first (C4: ×2.2 with 5; CT_0: constant 77).
- **Criticals of fighter skills** — Triple Slash, Power Strike, Power Shot, Stun
  Attack and 11 others have 15 % × STR bonus as in aCis (CT_0 and C4: none).
- **Chance of a blow — aCis.** Critical rate of the weapon alone (12 for a dagger)
  × (1 + 10 × `<blowChance>` %) × DEX bonus × `blowRate` × side (1.1 from the
  side, 1.3 from behind, times the positional `critRate`) × height (1.1 on level
  ground, 0.9 to 1.3 for 25 units below or above), at most 80 %. Backstab has no
  such cap, but lands with only 3 % from the front. CT_0 uses `<blowChance>` × DEX ×
  1 / 1.5 / 2 and refuses Backstab from the front.
- **Damage of a blow — aCis.** With `base = (pAtk × soulshot + power) × random ×
  traits × PvP`, the damage is `(base × critical damage + 6 × flat critical
  damage + base × 0.05 from the side or 0.2 from behind) × 70 / pDef`. A soulshot
  doubles the pAtk only, and adds half the power to a Backstab. A critical doubles
  the result. CT_0 has the constant 77, a soulshot of ×1.458 and ×1.1 / ×1.2 for
  the side.
- **Backstab goes straight to HP** — `<dmgDirectlyToHp>` (30 is the only
  learnable skill with it) is read, so the CP of the victim stays. The port used
  to ignore the tag.
- **Skill data where C4 and aCis agree against CT_0** — the power of Sting (223,
  CT_0 has half), NPC AE Strike (4232, no power in CT_0), 4709 levels 1 to 6,
  Antharas (4106, 4107, 4112, 4113), Zaken (4220, 4221) and Frintezza's demons
  (5014). Charge skills are critical with 20 % × STR bonus, Hurricane Assault with
  25 % as in aCis (CT_0: 15 %). A shield blocks Thunder Storm (48) and Fatal Strike
  (190). `<magicLevel>` was missing for Provoke, Body To Mind, 14 buffs (such as Focus,
  Haste and Resist Fire) and some levels of 3040, 3041, 3061, 3062, 3159, 7006 and
  7007.
- **Drains** — the `<power>` of a CT_0 `HpDrain` effect is the share that heals,
  and the damage uses the power of the skill. The port read the share as the
  power, so Vampiric Touch and every other drain dealt almost nothing and healed
  nothing. A port bug, not a difference. Curse Death Link (1159) did nothing at
  all for the same reason: its effect has no `<power>` and was dropped.
- **Charges** — every skill with a `<chargeConsume>` takes it, once per cast and
  after the last target, and is refused at the request with fewer charges. Sonic
  Storm (7), Sonic Buster (9), Force Burst (17) and Force Storm (35) need 2, 2, 1
  and 1 charges and spend none, as in aCis and CT_0 (C4: all). All charges
  disappear 10 minutes after the first one; in CT_0 each new charge restarts the
  time.
- **Fatal Counter and Death Link** — the damage is multiplied by
  `max(0, 1.8 − 2 × HP share of the caster)`. CT_0 uses `2 − 2 × share`, of the
  target for Fatal Counter, and applies it to the power only. A soulshot
  multiplies the pAtk of Fatal Counter but not its power, as in aCis.
- **After a cast** — a skill with `<nextActionAttack>` makes the caster attack
  the target, unless Ctrl was held. After any other skill the caster stops
  attacking. CT_0 reads none of the 51 tags and goes on attacking after a good
  skill.
- **Targets of an area skill** — chosen at the launch and not again at the
  effect. The limit counts monsters only, never players and summons, and one
  fewer than its number is hit besides the main target (C4 tests `n < limit`).
  A wall protects: a victim must be in sight of the main target, or of the caster
  for fans, squares and areas on the ground (aCis; in C4 walls do not matter).
  Fans and squares open towards the main target instead of the direction the
  caster faces, and always hit it.
- **Party skills reach the summons** — the servitor and the pet of every member
  in range get the buff or the heal. The CT_0 rule that copies each buff of a
  player to their servitor is gone (`<isSharedWithSummon>` only matters for the
  community board now).
- **Spell damage** — no random spread, and a shield does not block it. With
  `d` = target level − magic level of the skill, the spell deals 1 damage in
  `(7d − 130) × (WIT ratio)²` % of the cases, and otherwise half damage in
  `(7d − 100) × (WIT ratio)²` % (at least 1 %, 3 % for drains and Death Link; at
  most 95 %). From target level 78 on these are `(2.64d − 30)` and `2.64d`, times
  the square root of the WIT ratio (aCis). A weapon above the grade of the caster adds 160 to both. A resisted
  spell can still be a critical. The base chance of a magic critical is 0.5 % ×
  WIT bonus, armed or not; CT_0 has 1 %.
- **Spoil** — certain up to the magic level of the skill, then 5 % less for each
  level of the monster above it, at least 5 %.
- **Skill Mastery** — works again (330 by STR, 331 by INT, half as often for
  spells) for instant active skills. The skill is ready again at once.
- **Songs and dances** — the MP surcharge stays as in CT_0 and aCis: half the
  cost for each one already running, 210 MP for a sixth 60 MP song (C4: 360).
- **Cast time** — physical skills are measured against attack speed 333 (CT_0:
  300). A spiritshot divides hit, cool and cancel time by 1.4 (CT_0: ×0.6 on the
  hit time). The effect lands at least 500 ms after the launch (CT_0: 400).
- **Smaller rules** — a good skill on a flagged or red player needs Ctrl. An HP
  cost can be paid with the last HP and leaves 1. Reflected damage has no cap.
  Fighter toggles take `base × (0.0027 L² − 0.00002 L³ + 0.0203 L + 1.2171)` MP.
- **Cubics** — a cubic has the level of its skill; the port looked for level 0
  and summoned nothing. An attack cubic acts on the target of its owner, at each
  attack and at each harmful skill that is not cast all around the owner, with
  the `<cubicSkillChance>` of its skill and at most once per delay. In CT_0 it
  tries once per delay during a fight. It wants a target above 33 % or 1000 HP
  (aCis; C4 wants 80 % or 4000 for the cubics that weaken). The XML
  `<conditions>` of the cubics are not read. After `maxCount` uses the delay is 5
  times longer. A cubic with several skills picks one at random. Its damage is
  `91 × power / mDef`, with no critical, resist or random spread, and counts as
  the damage of the owner. The chance of a debuff uses the `power` of the cubic as
  magic attack (CT_0: a tenth of it). A Life Cubic looks every 10 s at the two most wounded
  party members, or at its owner alone, and heals the lowest with the three
  chances of its skill (at 90, 60 and 30 % HP). The Life Cubic for Beginners
  (4338) is the C4 cubic of level 20: 68 HP, one hour.
  Attractive Cubic is not in C4; it follows the debuff cubics.
- **Lethal strikes** — a target more than one level above the caster lowers both
  chances (aCis `IDeath`): ×0.41 at 5 levels, ×0.22 at 10.
- **Ranges and areas (C4 and aCis)** — Banish Undead 300 instead of 3000.
  Sanctuary and Holy Aura hit the undead around the caster, Sand Bomb everybody
  within 200 of the target. Valakas Meteor Storm (4690) drops ten meteors 350 to
  850 from him and hits within 300 of each.
- **Bosses (aCis)** — Antharas has 3260 P. Atk. (was 4900), Frintezza's Daemon
  Charge (5015) a power of 14397 (was 1000 to 3000).
- **Not adopted** — C4 lets damage over time tick every 3.3 s, which the 100 ms
  tick of the port cannot hold (3.33 s here). Three Valakas skills (4683, 4684,
  4689) have a height limit in C4 and other target rules in our data.

## Monster rewards (2026-12-29)

XP, SP, adena, drops, herbs and spoil of the monsters, raid bosses, rift
monsters, feedable beasts and chests are those of aCis. Against C4 most monsters
of level 20 to 69 give 20 % more XP, SP and adena, and raid bosses more XP and
drops; from level 60 the item drops are lower.

- **The roll** — a group is rolled once and gives at most one of its items, and
  every group of a kill can pay. The Mobius roll tested each line of a group
  against the sum of the chances before it, which paid the later lines too often,
  and `DropMaxOccurrencesNormal = 2` took earlier items such as adena back out.
  That setting is gone.
- **Not from aCis** — siege NPCs (35000 to 35999) and festival monsters keep our
  values. So does the loot of Zaken's Elite Guard (21625) and Tasaba Lizardman
  Shaman (21640), which have none in aCis although they are ordinary monsters.

## SP costs, recipes, prices and shops (2026-12-29)

These follow aCis, checked against two C4 packs.

- **SP** — the total per class stays within 3 % for most classes; Bounty Hunter
  and Warsmith pay 11 % less, Elven Elder 6 %. Not adopted, because C4 has our cost and
  aCis two or four times as much: Day of Doom, Gehenna, Victories of Pa'agrio,
  Pa'agrio's Fist and Summon Swoop Cannon.
- **Recipes** — the S-grade armor recipes ask for no Crafted Leather and fewer
  materials, Sword of Ipos (100 %) for 420 Synthetic Cokes instead of 234.
- **Prices** — crystals are worth 3000 (C), 9000 (B), 15000 (A) and 25000 (S).
  Ziggo's Gemstone, a prize of Q662, keeps our price: at the 200 million of aCis
  it could be sold for 100 million. So do Elrokian Trap and the hats 8560 to
  8565, which our exchanges sell for less than half the price of aCis.
- **Shops** — the goods of 89 merchants. Silver and Mithril Arrows, high-grade
  life stones and some enchant scrolls are no longer sold. The final price still
  uses the tax of `MerchantPriceConfig.xml`, which differs from the markups of
  aCis by 5 to 10 % for most merchants.
  Ten merchants far from any town add 50 % (`npcIds` in that file).
- **Mercenary tickets** — they cost their item price plus tax, and the window
  shows the price that is charged. Eldon (Aden) sold the Dawn tickets of another
  castle, and Gompus (Rune) had mixed-up prices.
- **Exchanges** — the Adventurers' Guildsmen trade life crystals for equipment, with
  another list in each town. The C-grade shadow coupon buys the weapons of aCis
  and C4. Shadow weapons and the goods of the Seven Signs priests pay the castle
  tax. The castle crop exchanges and the pet weapons keep our trades, which are
  exactly those of C4. The clan traders sell the sealed Apella armor, as in aCis; the
  Blacksmith of Mammon unseals it for ancient adena.

## Spawn groups and areas (2026-12-29)

- **Random groups** — a group marked `selection="random"` places one of its lines
  at a time and draws a new one for every respawn. Every line used to be placed,
  so there were about 4.6 times too many treasure boxes and 3 times too many
  monsters in the Wasteland.
- **Banned areas** — random spawn points avoid the `<banned_territory>` shapes.
- **Areas from aCis** — official C4 does not cover Primeval Isle, the Crypts of
  Disgrace, the Den of Evil, the Pavel Ruins and the Frozen Labyrinth, so their
  monsters, treasure boxes and leaders' followers come from the aCis spawn lists.
  So do those of the Pagan Temple, where a killed priest calls reinforcements
  (`ai="CallsReinforcements"`); only the guards of Andreas van Halter stay ours.
  Ketra, Varka and the Stakato Nest keep our numbers, which are those of C4. Left
  out: the extra Ragna Orcs that aCis places while the raid boss Baranka is dead.
