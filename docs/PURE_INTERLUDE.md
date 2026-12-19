# Pure Interlude — migration ledger

The `pure-interlude` line turns this Classic Interlude port (protocol 110, a
modded Classic client) into a **pure Interlude** server for the stock client
(protocol 746). Its specification is **L2J Mobius CT_0_Interlude**: its
datapack, its Java, its installer SQL.

This file records what that move changed, what it knowingly left behind, and
the tests that were adjusted on the way. It is the place to look before
"fixing" something that behaves differently from the Classic port.

## Datapack

`dist/game/data/` is CT_0_Interlude's `dist/game/data/`, **unmodified**
(BattleCrab's `geodata/` is kept; CT_0 ships none). The Classic-era operator
data edits recorded in `CUSTOM_DIST_DEVIATIONS.md` no longer apply to the
data; see that file. `dist/game/config/` is still BattleCrab's (converting it
is a later step).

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
| ActionData | compiled from CT_0 `RequestActionUse` | 68 rows | CT_0 has no `ActionData.xml` |
| EnchantSkillTreeData (new) | `EnchantSkillGroups.xml`, `EnchantSkillTreeData.xml` | 2 groups, 14551 rows | drives skill enchanting (`game_loop/skills/enchant.rs`); the Classic `EnchantSkillGroups` loader is removed |
| SkillLearnData (new) | `SkillLearn.xml` | 217 trainers | `canTeach` for the enchant window and requests |
| AugmentationData (new) | `stats/augmentation/*` | 22640 chances, 1780 skills | drives the refine flow (`game_loop::items::augment`); replaced the Classic `VariationData`. Augments persist in `item_augmentations` |
| InterludeFishingData (new) | `stats/fishing/*` | 278 fish, 6 rods, 8 monsters | not wired to fishing yet |
| BoatData (new) | `BoatData.xml` | 5 boats (24/37/50/38/12 stations) | drives the boat engine (CT_0 `BoatManager`) |
| ClanHallData | `zones/clan_hall.xml` + DoorData `clanhallId` + SQL `clanhall` | 44 halls | agents attached by location |
| CastleSiegeGuards / merc tickets | CT_0 `MercTicketManager` tables | 468 tickets | compiled in, as in CT_0 |
| ArmorSetData | `stats/armorsets/*` | 51 sets | CT_0 slot format |
| NpcData | `stats/npcs/**` | 6543 templates | absent `isAggressive` on a monster = aggressive (CT_0 default) |
| ItemData | `stats/items/*` | | `<conditions>` (CT_0) read like `<cond>`; `critRate`; CT_0 scroll types |
| ItemConditions | `<conditions>` | 495 of 501 blocks | `academy`, `isNoble`, `isPvpFlagged` attributes not ported |
| DoorData | `DoorData.xml` | 547 | |
| ZoneData | `zones/*` | 1178 | `BossZone` read as an id-addressable script zone |
| SpawnData | `spawns/**` | 19252 lines | 12 CT_0 NPC types made spawnable (was 519 skipped lines) |
| BuyListData | `buylists/*` | 619 | |
| HennaData | `stats/hennaList.xml` | 180 | |
| CubicData | `stats/cubics/*` | 67 | |
| RecipeData | `Recipes.xml` | 871 | |
| SellBuffData | `SellBuffData.xml` | 102 | |
| StaticObjectData | `StaticObjects.xml` | 29 | |
| RouteData | `routes/*` | 13 routes, 14 NPCs | |

A boot on this datapack against a freshly migrated SQLite database spawns
40847 NPCs with **0 spawn lines skipped** (519 before the 12 CT_0 NPC types
were made spawnable), 189 raid bosses, 9 grand bosses, 9 castles with 3689
siege guards and 44 clan halls. The Classic loaders whose files CT_0 does not
ship load nothing: `FishingData` (warns that `Fishing.xml` is missing),
`TransformData`, `ItemAuctionData`.

CT_0-only files with no loader (their system does not exist here yet):
`DimensionalRift.xml` (Dimensional Rift), `MerchantPriceConfig.xml`,
`stats/players/classList.xml`, and the Seven Signs data
(html under `html/seven_signs`, festival/status tables in SQL).

ZoneData does not load these CT_0 zone files, because their zone kinds are not
ported here: `town.xml` (TownZone), `peace_zone`-style `NoPvPZone`s, the
olympiad stadiums, the clan-hall teleport zones, the clan-hall siege files and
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
`crates/tools/tests/coverage_census.rs`. Only CT_0's fishing minigame is left:

| Gap | Kind | Learnable skills |
|---|---|---|
| `Fishing`, `Pumping`, `Reeling`, `StatModify/fishingExpertise` | effect | 1312–1315 (fishing tree) |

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
| `Distrust` | effect | 1163 | `DistrustTarget`: the monster attacks a random monster within 1100 until the debuff ends |
| `MpByLevel` | effect | 42 (enchant route) | flat MP restore on the caster |
| `RunAway` | effect | 405, 450, 1381, 1400 | `power`% chance of one `fearAction` flight |
| `StatModify/debuffVuln/PER` | effect | 1355–1357, 1363 | CT_0 reads `1 + getValue(DEBUFF_VULN, 1)/100`, so PER scales a base of 1: PER −10 is worth 0.1 %. Ported as is |
| `StatModify/reduceDeathPenaltyBy{Raid,Mob,Pvp}` | effect | 1325, 390 | the Death Penalty chance (below) |
| `StatModify/shieldDefAngle` | effect | 316, 318 | `calcShldUse` `degreeside`: 360 blocks from every side |
| `StatModify/skillCritical` | effect | 330, 331 | `calcSkillMastery` selector: 1 = STR, 4 = INT, anything else 0 %. CT_0 writes 2 on both, so **Skill Mastery never procs in CT_0**. Ported as is |
| `StatModify/skillCriticalProbability` | effect | 334 | `SkillMasteryRate` |
| `StatModify/freightLimit` | effect | 1371 | parsed to nothing: in CT_0 only an owner-ful `PlayerFreight.validateCapacity` reads it, and `RequestPackageSend` builds the freight with a null owner, so the stat is dead |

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
event, in a PvP or siege zone, or for a GM. Otherwise the chance is
`DeathPenaltyChance` (Character.ini, default 20) × the victim's
`reduceDeathPenaltyBy*` for the killer's kind; karma always takes it, and a
playable killer only penalises a player with karma. Each level up to 15 swaps
skill 5076's pump, sends `YOUR_DEATH_PENALTY_IS_NOW_LEVEL_S1` and an
`EtcStatusUpdate` whose last int is now the level. The Black Judge (30981,
`scripts/black_judge.rs`) sells levels off by expertise grade. Deviations: the
level is stored in `PlayerVariables` (`DEATH_PENALTY_LEVEL`), not CT_0's
`characters.death_penalty_level` column, and 5076 is not added to the client
skill list.

## Static database data

CT_0's installer seed rows are migrated (`docs/DATABASE.md`, "CT_0 Interlude
static data"). Tables exist for systems not yet ported: `seven_signs*`,
`dimensional_rift`, `siegable_clanhall`, `clanhall_siege_guards`,
`clanhall_siege_attackers`, `siegable_hall_flagwar_attackers*`,
`rainbowsprings_attacker_list`, `auction`, `clanhall_functions`,
`random_spawn*`, `herb_droplist_groups`, `grandboss_list`,
`character_raid_points`, `character_recommends`, `fishing_championship`,
`bbs_mail`. Not created (CT_0 custom/mod tables):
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
  sets).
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
  siege zone or siege enemies / PVP zone bail out; flagged victim or mutual war
  = pvp kill; victim with karma = nothing (`AwardPKKillPVPPoint`); clean victim
  = karma (`calculateKarmaGain`, summon arm included) + PK. Summon deaths run
  the same path (karma, no PK). Classic's "first offence" reset and
  `MaxReputation` / `ReputationIncrease` are removed.
- **Karma decay** — exp gain (`PlayerStat.addExp`, no GM arena exception, SM
  `YOUR_KARMA_HAS_BEEN_CHANGED_TO_S1`); death (`< 200 → 0`, else `-karma/4`).
- **Death drop** (`onDieDropItem`) — karma rates for a PK past
  `MinimumPKRequiredToDrop` whoever killed them; player rates only for a
  monster kill above level 4; siege zones: only PKs drop, at a quarter rate;
  no drop to a cursed-weapon killer.
- **Config** — PVP.ini mirrors CT_0 (`AwardPKKillPVPPoint`,
  `MinimumPKRequiredToDrop = 6`, CT_0 non-droppable list);
  `AltKarmaPlayerCanShop = True` (CT_0 Player.ini).
- **Admin** — `//setkarma <n>` (refuses negatives) / `//nokarma` as CT_0
  `AdminEditChar`; `%karma%` in charinfo/charedit/petinfo pages.
- Not ported: `FriendlyMob` aggression on karma players (5 quest NPCs), the
  clan siege kill/death counters a siege kill moves, Java's festival-participant
  drop exemption (no festival yet). Death exp penalty still skips siege zones
  (CT_0 applies it there, quartered) — death-penalty work, not karma.

## Engine follow-ups (not done here)

Found while moving the tests; each is a CT_0 rule the engine does not have yet:

- Stat finalizers: Classic's 0.7 floor on attack/cast speed multipliers
  (`model/stat_finalize.rs::finalize_speed`), Classic accuracy formula.
- `MpConsumePerLevel` misses CT_0's `(level-1)/7.5` factor.
- Blow landing: CT_0 `calcBlowSuccess` is `blowChance × DEX bonus × side`
  (`<blowChance>` per skill); the engine keeps Classic's crit-rate-based roll.
- `Lethal` rolls; `absorbDam` vampiric chance; `basicProperty` as a BaseStat
  in `calcEffectSuccess`.
- `wears_armor_of` (the `EquipArmor` skill condition) still requires the chest
  type to match.
- Raid points (CT_0 `RaidBossPointsManager`), clan-hall functions and auction,
  clan-hall item buylists (`npcId + level*100000`), fishing,
  multisell `isTaxIngredient`, pets with several foods, 40 STR/CON/INT/MEN
  augment options (no engine stat).
- Classic NPC scripts whose html folder does not exist in CT_0 (their NPCs are
  silent): NewbieGuide, OlyManager, OlyBuffer, CastleDoorManager,
  ClanHallAuctioneer, ClanHallDoorManager, ClanHallManager, the Mammons,
  DenOfEvil, DragonValley, LairOfAntharas, `_SagaShared`, Q00127, Q00210,
  Q10866, Q10993–Q11023. Ketra/Varka teleport answers `Teleport`, CT_0 sends
  `TELEPORT`.
- Admin pages missing in CT_0: castlemanage, cond_override, getbuffs,
  mobgroup, primepoints, skills.htm, tele/other.html, transform.

## Datapack migration

Tests that pinned Classic content or Classic rules and cannot hold on CT_0's
data are `#[ignore = "pure-interlude: <reason>"]`. Every one is listed here
(regenerate the list with `grep -rn 'ignore = "pure-interlude' crates`).
Tests whose question CT_0 answers differently were updated in place, citing
the CT_0 source.

| Test | Reason | Follow-up |
|---|---|---|
| `config::community_board::scans_gatekeeper_teleports_from_dist` | CT_0 gatekeeper board bypasses are name-keyed (`_bbsteleport;Giran`) and resolved from the CommunityTeleportList config, not scanned from html; ported with the config conversion | port CT_0 community teleports with the config conversion |
| `data::fishing_data::loads_the_real_dist_file` | Classic data/Fishing.xml does not exist in CT_0; CT_0 fishing tables load via interlude_fishing_data | wire `data::interlude_fishing_data` into fishing |
| `data::item_data::tests::parses_extractable_pack_handler_and_capsules` | CT_0 ships no ExtractableItems item (no <capsuledItems> anywhere in stats/items) | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::abnormal_tests::gates::irreplacable_buffs_survive_death_like_stay_after_death_ones` | no CT_0 skill declares irreplaceableBuff (CT_0 Skill.java spelling) — the Transform Grail Apostle family is Classic-only | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::abnormal_tests::lifecycle::a_next_action_attack_skill_leaves_the_caster_swinging` | no CT_0 skill declares <nextAction> (CT_0 Skill.java reads only nextAction; the 51 <nextActionAttack> tags are read by no CT_0 code), so the parse has no real carrier — the behaviour stays covered by finishing_a_next_action_cast_starts_the_attack_intent | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::abnormal_tests::targeting::the_others_target_type_refuses_the_caster_with_its_own_message` | no CT_0 skill uses targetType OTHERS (CT_0 Battle Stance 426 is SELF, stats/skills/00400-00499.xml) | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::admin_tests::castle::admin_castlemanage_ownership_and_side` | CT_0 has no //castlemanage (Classic AdminCastle, castle sides) — no handler in scripts/handlers and no page in html/admin | port the CT_0 admin handler/page |
| `game_loop::tests::admin_tests::effects::ave_abnormal_without_args_serves_the_paged_effect_list` | CT_0 AdminEffects answers a bare //ave_abnormal with a usage line and serves a static html/admin/ave_abnormal.htm (named buttons, no PageBuilder list) — the handler still follows Classic and needs porting | port the CT_0 admin handler/page |
| `game_loop::tests::admin_tests::effects::ave_menu_pager_is_the_numbered_default_handler` | CT_0 AdminEffects answers a bare //ave_abnormal with a usage line and serves a static html/admin/ave_abnormal.htm (named buttons, no PageBuilder list) — the handler still follows Classic and needs porting | port the CT_0 admin handler/page |
| `game_loop::tests::admin_tests::skills::admin_getbuffs_lists_active_buffs` | CT_0 AdminBuffs renders html/admin/getbuff_skills.htm / getbuff_effects.htm with its own pager; Classic getbuffs.htm does not exist in CT_0 — the handler still follows Classic and needs porting | port the CT_0 admin handler/page |
| `game_loop::tests::admin_tests::skills::admin_getbuffs_pages_at_three` | CT_0 AdminBuffs renders html/admin/getbuff_skills.htm / getbuff_effects.htm with its own pager; Classic getbuffs.htm does not exist in CT_0 — the handler still follows Classic and needs porting | port the CT_0 admin handler/page |
| `game_loop::tests::admin_tests::skills::getbuffs_follows_an_npc_target_and_a_name_argument` | CT_0 AdminBuffs renders html/admin/getbuff_skills.htm / getbuff_effects.htm with its own pager; Classic getbuffs.htm does not exist in CT_0 — the handler still follows Classic and needs porting | port the CT_0 admin handler/page |
| `game_loop::tests::admin_tests::transforms::admin_ride_bike_transforms_and_reverts` | CT_0 Interlude has no transformation system (no stats/transformations, no Transformation effect in its skills) | none — Classic-only system; drop with the Classic-feature cleanup |
| `game_loop::tests::admin_tests::transforms::admin_transform_refused_in_water` | CT_0 Interlude has no transformation system (no stats/transformations, no Transformation effect in its skills) | none — Classic-only system; drop with the Classic-feature cleanup |
| `game_loop::tests::admin_tests::transforms::admin_transform_swaps_and_restores_the_action_bar` | CT_0 Interlude has no transformation system (no stats/transformations, no Transformation effect in its skills) | none — Classic-only system; drop with the Classic-feature cleanup |
| `game_loop::tests::admin_tests::transforms::dismount_skill_reverts_gm_ride_transform` | CT_0 Interlude has no transformation system (no stats/transformations, no Transformation effect in its skills) | none — Classic-only system; drop with the Classic-feature cleanup |
| `game_loop::tests::admin_tests::transforms::transform_base_replaces_the_weapon_only_for_non_combat_forms` | CT_0 Interlude has no transformation system (no stats/transformations, no Transformation effect in its skills) | none — Classic-only system; drop with the Classic-feature cleanup |
| `game_loop::tests::admin_tests::transforms::transform_skills_never_persist` | CT_0 Interlude has no transformation system (no stats/transformations, no Transformation effect in its skills) | none — Classic-only system; drop with the Classic-feature cleanup |
| `game_loop::tests::area_scripts_tests::ketra_teleporter_serves_only_level_four_allies` | CT_0 KetraOrcSupport.java answers TELEPORT with TeleporterData list<allianceLevel> (Ketra.xml has list1/list2); the Classic script answers Teleport with 31376-04/05.html, which CT_0 does not ship | re-port `KetraOrcSupport` / `VarkaSilenosSupport` from CT_0 |
| `game_loop::tests::basic_property_tests::a_landed_stun_accrues_and_a_resisted_one_does_not` | CT_0 has no basic-property resist accrual, and its <basicProperty> is a BaseStat (CON/MEN/WIT/DEX) feeding Formulas.calcEffectSuccess, not Classic PHYSICAL/MAGIC — Stun Attack 100 is CON (stats/skills/00100-00199.xml) | port CT_0 `Formulas.calcEffectSuccess` |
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
| `game_loop::tests::community_board_tests::teleport_action_moves_player_and_hides_board` | CT_0 gatekeeper board bypasses are name-keyed (`_bbsteleport;Giran`) and resolved from the CommunityTeleportList config, so the html-scanned coordinate whitelist is empty; ported with the config conversion | port CT_0 community teleports with the config conversion |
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
| `game_loop::tests::olympiad_tests::monument_non_hero_is_refused` | CT_0 MonumentOfHeroes.java uses different events (HeroClaim/HeroWeapon/HeroCirclet) and pages (not_a_hero.htm …) than the Classic script | port CT_0 `OlympiadManager` / `MonumentOfHeroes` |
| `game_loop::tests::olympiad_tests::oly_manager_dialog_registers_via_bypass` | CT_0 has no OlyManager script: the Grand Olympiad Manager is the `OlympiadManager` instance class serving `html/olympiad/noble_*.htm` | port CT_0 `OlympiadManager` / `MonumentOfHeroes` |
| `game_loop::tests::olympiad_tests::oly_manager_rejects_subclass` | CT_0 has no OlyManager script: the Grand Olympiad Manager is the `OlympiadManager` instance class serving `html/olympiad/noble_*.htm` | port CT_0 `OlympiadManager` / `MonumentOfHeroes` |
| `game_loop::tests::others_scripts_tests::arena_manager_sells_the_buff_package` | CT_0 ArenaManager.java has no Buff package (CPrecovery only) and the arena buff skills 6804-6812 do not ship | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::others_scripts_tests::castle_teleporter_serves_defenders_during_a_siege` | CT_0 CastleTeleporter.java only drives the mass teleporters (teleporter-01..03.html); 35092-35546 are `CastleDoorman` npcs in CT_0, so the Classic siege-post teleporter flow does not exist | port CT_0 `CastleDoorman` / `CastleTeleporter` |
| `game_loop::tests::others_scripts_tests::castle_warehouse_pays_out_blood_alliances_once` | CT_0 ships no Blood Alliance item 9911 (no stats/items/09900-09999.xml), so the payout has nothing to give | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::others_scripts_tests::doorman_first_talk_needs_the_open_door_privilege` | CT_0 has no CastleDoorManager script: castle doormen are the `CastleDoorman` instance class serving `html/doorman/*.htm` | port CT_0 `CastleDoorman` / `CastleTeleporter` |
| `game_loop::tests::player_actions_tests::the_real_action_data_binds_all_eight_tactical_rows` | CT_0's RequestActionUse has no tactical-sign actions (ids 78..=85) — a post-Interlude feature | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::quests_tests::class_quests::dwarf::artisan_dead_branch_is_dead_at_both_ends` | CT_0 Q00418_PathOfTheArtisan.java registers 31956, so the Classic dead branch is live; re-port Q00418 from CT_0 | re-port the quest script from CT_0 Java |
| `game_loop::tests::quests_tests::class_quests::elf::elven_wizard_quest_pages_exist_in_dist` | Q00408 script returns 30414-12, which CT_0 neither ships nor names; re-port Q00408 from CT_0 | re-port the quest script from CT_0 Java |
| `game_loop::tests::quests_tests::class_quests::human_fighter::warrior_rogue_quest_pages_exist_in_dist` | Q00401 script returns 30010-02a.htm, which CT_0 neither ships nor names; re-port Q00401 from CT_0 | re-port the quest script from CT_0 Java |
| `game_loop::tests::quests_tests::class_quests::human_mystic::wizard_cleric_quest_pages_exist_in_dist` | Q00404 script returns 30391-07, which CT_0 neither ships nor names; re-port Q00404 from CT_0 | re-port the quest script from CT_0 Java |
| `game_loop::tests::quests_tests::class_quests::orc::orc_monk_alternate_ending_is_dead_at_both_ends` | CT_0 Q00415_PathOfTheOrcMonk.java registers 31979, so the Classic dead ending is live; re-port Q00415 from CT_0 | re-port the quest script from CT_0 Java |
| `game_loop::tests::quests_tests::class_quests::orc::orc_monk_quest_pages_exist_in_dist` | Q00415 script returns 30587-09c, which CT_0 neither ships nor names; re-port Q00415 from CT_0 | re-port the quest script from CT_0 Java |
| `game_loop::tests::quests_tests::class_quests::orc::orc_raider_dead_branch_is_dead_at_both_ends` | CT_0 offers 30570-07b (Q00414_PathOfTheOrcRaider.java), so the Classic dead branch is live; re-port Q00414 from CT_0 | re-port the quest script from CT_0 Java |
| `game_loop::tests::quests_tests::class_quests::orc::orc_shaman_dead_branch_is_dead_at_both_ends` | CT_0 Q00416_PathOfTheOrcShaman.java registers 31979, so the Classic dead branch is live; re-port Q00416 from CT_0 | re-port the quest script from CT_0 Java |
| `game_loop::tests::quests_tests::class_quests::orc::orc_shaman_quest_pages_exist_in_dist` | Q00416 script returns 30585-14, which CT_0 neither ships nor names; re-port Q00416 from CT_0 | re-port the quest script from CT_0 Java |
| `game_loop::tests::quests_tests::high_level::quest_q00641_attack_sailren` | CT_0 Q00641 has different pages (32109-1..8.htm; the Classic script returns 32109-0/0a/0b/1a/2a) | re-port the quest script from CT_0 Java |
| `game_loop::tests::quests_tests::high_level::quest_q11000_moon_knight_stalls_where_java_does` | Q11000_MoonKnight is a Classic-only quest; CT_0 ships no scripts/quests/Q11000_MoonKnight | remove with the Classic-only quest scripts |
| `game_loop::tests::quests_tests::sagas::saga_shared_htmls_substitute_questname` | CT_0 ships no quests/_SagaShared; each saga has its own htmls with the quest name written in (no %questname%) | re-port the saga quests from CT_0 Java |
| `game_loop::tests::quests_tests::story::quest_q00037_make_formal_wear` | CT_0 Q00037 has different pages (30842-0.htm, 31520-0..7.htm; the Classic script returns 30842-01..04, 31520-01...) | re-port the quest script from CT_0 Java |
| `game_loop::tests::quests_tests::trials::pet_quest::quest_q00210_refused_below_level_15` | Q00210_ObtainAWolfPet is Classic-only; CT_0's wolf-pet quest is Q00419_GetAPet | remove with the Classic-only quest scripts |
| `game_loop::tests::quests_tests::tutorial::newbie_guide_advice_pages_follow_the_class_suffix` | CT_0 has no NewbieGuide script; 30598-30602 are driven by ai/others/NewbieHelper (different flow and pages) | port CT_0 `ai/others/NewbieHelper` |
| `game_loop::tests::quests_tests::tutorial::newbie_guide_first_talk_replaces_the_default_chat_window` | CT_0 has no NewbieGuide script; 30598-30602 are driven by ai/others/NewbieHelper (different flow and pages) | port CT_0 `ai/others/NewbieHelper` |
| `game_loop::tests::quests_tests::tutorial::newbie_guide_turns_away_other_races` | CT_0 has no NewbieGuide script; 30598-30602 are driven by ai/others/NewbieHelper (different flow and pages) | port CT_0 `ai/others/NewbieHelper` |
| `game_loop::tests::skills_tests::buffs::mp_consume_per_level_toggle_drains_mp_and_self_deactivates` | CT_0 MpConsumePerLevel drains power x ticksMultiplier x (level-1)/7.5; the engine drains Classic's power x ticksMultiplier | port CT_0 `MpConsumePerLevel` formula |
| `game_loop::tests::skills_tests::buffs::transformation_skill_polymorphs_and_reverts_on_expiry` | CT_0 Interlude has no transformation system (no stats/transformations, no Transformation effect in its skills) | none — Classic-only system; drop with the Classic-feature cleanup |
| `game_loop::tests::skills_tests::cast::a_non_combat_transform_is_refused_a_walk_to_cast` | CT_0 Interlude has no transformation system (no stats/transformations, no Transformation effect in its skills) | none — Classic-only system; drop with the Classic-feature cleanup |
| `game_loop::tests::skills_tests::learning::delevel_filter_on_select_keeps_passive_stats` | asserts Spellcraft -50% casting speed (166); the engine keeps Classic's 0.7 MAttackSpeed floor (233), CT_0 has none | port CT_0 stat finalizers (`MAttackSpeedFinalizer`, `PAccuracyFinalizer`, …) |
| `game_loop::tests::skills_tests::learning::live_delevel_removes_passive_and_recomputes_stats` | asserts Spellcraft -50% casting speed (166); the engine keeps Classic's 0.7 MAttackSpeed floor (233), CT_0 has none | port CT_0 stat finalizers (`MAttackSpeedFinalizer`, `PAccuracyFinalizer`, …) |
| `game_loop::tests::skills_tests::passives::human_mystic_lvl1_full_loadout_matches_java_client` | the panel numbers are Classic finalizer outputs; CT_0's finalizers differ (PAccuracyFinalizer is sqrt(DEX)*6 + level, and CT_0 Spellcraft 163 is a -50% non-robe penalty, not a robe bonus) — re-derive once the stat finalizers are ported | port CT_0 stat finalizers (`MAttackSpeedFinalizer`, `PAccuracyFinalizer`, …) |
| `game_loop::tests::skills_tests::passives::spellcraft_penalises_mystic_cast_speed_out_of_a_robe` | CT_0 MAttackSpeedFinalizer uses Stat.defaultValue with no 0.7 floor on the multiplier; the engine keeps Classic's floor, so Spellcraft -50% yields 233 not 166 | port CT_0 stat finalizers (`MAttackSpeedFinalizer`, `PAccuracyFinalizer`, …) |
| `game_loop::tests::skills_tests::targeting::queued_far_retarget_with_real_datapack_timings` | CT_0 Wind Strike reuse is 6000 ms > its 4000 ms cast, and no CT_0 player TARGET magic skill reuses faster than it casts; the queue flow stays covered by the synthetic-timing test above | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::trigger_skill_tests::real_dist_carriers_parse` | CT_0 has no TriggerSkillByAttack carrier (205/209 carry none) and no skills 5603/5604 | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
| `game_loop::tests::trigger_skill_tests::the_triggered_skills_carry_real_effects` | skill 5603 (Dagger Mastery trigger buff) does not exist in CT_0 | none — the content does not exist in CT_0; the mechanism stays covered by synthetic tests where they exist |
