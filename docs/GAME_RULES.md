# Game rules

Which source decides a rule, and every rule where this server differs from one of them.

## Sources

BattleCrab is based on **aCis**, an emulator made only for Interlude
(<https://gitlab.com/Tryskell/acis>), and checked against the **official C4 server**.
For every rule, read both:

1. **They agree:** follow them.
2. **They differ a little:** follow aCis, unless a rule below says otherwise.
3. **They differ a lot:** the project owner decides. Until then the last decided rule stays.

C4 is official but older than Interlude. aCis is made for Interlude but not official.

C4 means the original executables (`L2Server.exe`, `L2NPC.exe`) and the original C4 data. The
Vanganth pack adds Interlude to them with its own DLLs (`IlExt.dll`, `NpcExt.dll`) and its own
`SkillData.txt`. That part is not official: it is one more Interlude emulator, like L2J Mobius.

**CT_0** below means L2J Mobius CT_0 Interlude. The first version of the code, the datapack
and the settings came from it. It is only the fallback for what neither aCis nor C4 answers.

The datapack in `dist/game/data/` therefore looks like CT_0's, with corrected values. The
geodata is our own. An address such as `0x7d3860` is a function of the official C4 `L2Server.exe`.

## What this server does not have

- Anything of later chronicles: Kamael, Gracia, Hellbound, fortresses, territory wars, elemental
  attributes, transformations, vitality, fame, talismans, airships, mentoring, daily missions.
- Most of the optional `Custom` features of L2J Mobius, such as weddings, rebirth and
  fake players. The ones that exist are the files in `dist/game/config/Custom/`.
- Scripts that load while the server runs. Quests and NPC scripts are compiled in.
- A server window. It runs in a terminal and has a web dashboard ([DASHBOARD.md](DASHBOARD.md)).

Known gaps:

- An augmented item that is dropped while `AltAllowAugmentTrade` is on loses its augmentation.
- The duelling monsters 21104, 21105 and 21107, and monsters that run to their clan when weak.

## Combat and stats

- **Finalizers** — CT_0 P/M attack, defence, speed,
  accuracy/evasion/crit, enchant bonus (`enchant ≤ 3` + 3× overenchant), max
  HP (enchanted-armour bonus after the modifiers, no `MaxHP` cap — the key is
  gone) and max MP (the items' `maxMp` is added last, as in C4); regen per
  `calcHp/Mp/CpRegen` (config, residence and movement multipliers applied
  after `REGENERATE_*_RATE`, floor of 1 on the base).
- **Damage** — normal hits, physical skills and blows follow aCis, and spells
  (91·√mAtk, ×4 crit) take the resist of official C4: see below. `calcManaDam`, `Lethal` (one roll against full/half
  thresholds), `Heal` (no magic crit; see below). Traits use
  CT_0's clamps (general/attack `[0.05, 2]`, weapon `1 − defence` with no
  floor). Several resistances to the same trait multiply, as in aCis: 60 % and
  40 % give 76 %. A race skill (4416) makes a monster 15 % weaker to attacks
  against its own race only, so Detect Beast Weakness does nothing against
  other races. Every NPC has the resistances and weaknesses of its passive
  skills from the moment it appears (Resist Full Magic Attack, Resist Bow
  Weapons, Blunt Weapon Weak Point and others). The boss jewels only raise resistances, with the values of aCis
  (Antharas: stun 60 %); they do not raise the wearer's own chance.
- **Rolls** — `calcCrit` of a skill (`baseCritRate·10·STR`, defender
  `DEFENCE_CRITICAL_RATE`); hits and criticals of normal attacks and the chance
  of a blow follow aCis. The shield roll (official C4, not CT_0 — see
  below), `calcPhysicalSkillEvasion` (`pSkillEvas`, never for magic or debuffs),
  `calcMagicSuccess`, `calcMagicAffected`, `calcEffectSuccess`
  (`<basicProperty>` as the target's base stat, `debuffVuln`, mAtk mod; C4 limits
  and spiritshots, see the combat rules below), `calcProbability`
  (target INT). Cancel, Bane and Skill Mastery follow C4.
- **Timing** — cast times, the time to hit and the bow reload follow C4.
- **On-hit** — reflect and HP/MP absorb only on an auto-attack hit, never with
  a bow, no chance roll.
- **MP** — the upkeep of fighter toggles follows official C4 (see Skills); `DanceConsumeAdditionalMP` defaults to True; a static skill's MP cost takes
  the physical rate.
- `EquipArmor` delegates to `ConditionUsingItemType`.

- **Shield block — official C4 rules.**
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
- **Skill reuse scales with speed — official C4 rule.** CT_0's `CreatureStat.getReuseTime` only applies the reuse-rate
  stat. The official
  server (`CSkillAction2::OnStart`) and aCis, which is built from retail
  captures, both divide by speed: `reuse = reuseDelay × reuseRate × 333 /
  speed`, casting speed for magic skills and attack speed for everything
  else (dances and songs are physical in the official data). Static and
  `<staticReuse>` skills, potions included, stay unscaled.
  The reuse times themselves follow aCis. Exceptions are the skills where the web
  confirms another value (such as Aggression 3 s and Dodge 5 min), twelve where aCis
  has an extreme value (such as Summon Friend and Spirit of Sagittarius), and monster
  skills that have no reuse time in aCis.
- **Cast interruption by a hit — official C4 rule.** CT_0's `calcAtkBreak` starts at 15 % and adds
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
  higher level) into 98 % by an unsigned cast; this server uses 0 %.
  `AltGameCancelByHit` still turns the rule off. The `CpDamPercent` effect
  (Wrath, Touch of Death) keeps CT_0's `calcAtkBreak`.
- **Polearm sweep** — every swept target rolls its own `generateHit` (miss,
  crit, shield, damage against its own defences), as in CT_0. A player or a summon sweeps
  everything it may attack without Ctrl outside peace zones, players included.
  Its angle and number of targets are under "Normal hits".
- **Heal — official rule.** CT_0's `Heal.instant` reaches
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
  here, so this server's object-id test missed them), and a monster's HP drain
  heals from the HP it took (CT_0's `isPlayable()` CP condition in
  `HpDrain`; the drain is also capped at the HP the target had).
- **Periodic ticks** — a periodic effect's tick chain ends with the buff
  instance that armed it, as CT_0 cancels the task with its `BuffInfo`.
- **NPC buff stacking** — NPCs and summons follow CT_0 `EffectList.addActive`
  like players (same abnormal type: equal or higher level replaces, lower is
  refused).
- **A displaced buff is removed in full** — the buff a new one replaces (same
  abnormal type, or the same skill recast) and the oldest buff pushed out by
  a full `MaxBuffAmount` pool go through the full removal
  before the new buff starts, as in CT_0 `EffectList.addActive` → `remove`:
  their `onExit` (defence/attack traits, Grow, skill rates…) and END-scope
  skills run.

- **Herbs** — a buff herb (`abnormalInstant`, 2280-2285) hides another skill's
  buff of the same or a lower abnormal level. The time of the hidden buff runs
  on, and when the herb ends the buff comes back for what is left (aCis).
- **`DebuffOverridesBuff`** (Player.ini, True) is read: a buff cannot replace a
  debuff of the same abnormal type at an equal level (Might 3 against Curse of
  Nihil), as in CT_0 `EffectList.addActive`.
- **Soulshot grade per hit** — each hit of an `Attack` packet carries the
  weapon grade only if it used the soulshot, as in CT_0 `generateHit`.

Not modelled: the summon spiritshot ×0.6 in NPC cast timing, the
`ClassBalanceConfig` tables (all 1 on CT_0), `PVE_BOW_*` stats (no CT_0
carrier — the engine's PvE physical stats stand in), the servitor herb
half-duration and `DebuffDurationUsesResists` (False on CT_0).

### Attacks and equipment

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
  included.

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
- A pet carries 34,500 × its CON bonus (aCis). From half of that on it recovers half as
  fast, from two thirds on it also walks at half speed, and at the limit it stands still.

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
  100 above or 300 below, and always between 30 and 98 %. The night does not matter.
- **Critical chance**: at most 50 %, then ×1.1 from the side, ×1.3 from behind,
  and ×0.9 to ×1.3 for the height.
- **Front, side and back** stay 90 degrees wide each, as in C4 (aCis: front and
  back 120).
- **Polearm sweep**: only with a polearm, 60 degrees to each side of the
  attacker's heading (CT_0: 120). It hits 6 targets, 11 with Polearm Mastery 1
  to 8 and 16 from level 9, main target included (aCis; C4: 3, 8 and 13). Flagged players next to a monster are still swept
  (aCis: only when the main target is a player or a summon).

### Skills

Each point says where this server differs from CT_0.

- **Damage of physical skills — aCis.** `(pAtk + power) × soulshot × 70 / pDef`,
  the same from every side, and a plain ×2 for a critical, without the critical
  damage buffs. The soulshot multiplies the power of every skill: ×2, or ×2.04
  for a player with dual swords or fist weapons. CT_0 has the constant 76, a
  position bonus, and doubles the power only with `<soulshotPowerBoost>`. Charge
  skills use the same formula without random spread, times 1 + 0.3 for each charge
  held before the cast after the first (C4: ×2.2 with 5; CT_0: constant 77).
- **Battle Force and Spell Force — aCis.** They are channeled into another member of the
  party: the first tick after 3 seconds, then one every 2. The number of channelers is the
  level of the force. The Symbols, Volcano, Day of Doom and the skills like them use the
  force up. The Symbols need level 2 as their client text says (aCis: 3).
- **A refused skill** always tells the player that it cannot be used (aCis). CT_0 says
  nothing when a harmful skill targets its own caster, as every skill cast on the ground does.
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
  learnable skill with it) is read, so the CP of the victim stays.
- **Skill data where C4 and aCis agree against CT_0** — the power of Sting (223,
  CT_0 has half), NPC AE Strike (4232, no power in CT_0), 4709 levels 1 to 6,
  Antharas (4106, 4107, 4112, 4113), Zaken (4220, 4221) and Frintezza's demons
  (5014). Charge skills are critical with 20 % × STR bonus, Hurricane Assault with
  25 % as in aCis (CT_0: 15 %). A shield blocks Thunder Storm (48) and Fatal Strike
  (190). `<magicLevel>` was missing for Provoke, Body To Mind, 14 buffs (such as Focus,
  Haste and Resist Fire) and some levels of 3040, 3041, 3061, 3062, 3159, 7006 and
  7007.
  The passives of strong monsters, HP Increase (4408) and MP Increase (4409), raise only the
  maximum and not the regeneration. Scroll of Death Whisper gives 50 % critical damage,
  Bleed does not slow, and mystics with a bow or a pole cast at the normal speed. The
  augmentation skill Paralyze (3088) paralyzes instead of slowing.
- **Elements** (aCis and C4) — a resistance is a direct factor: -43 means 43 % more damage
  from spells of that element, 30 means 30 % less. Several multiply each other, and the
  result stays between 0 and 2. It also changes the chance of debuffs with an element.
  Physical skills ignore elements (aCis). Holy Weapon and similar buffs give normal attacks
  an element, without a bonus of their own. The weak points of monsters (4275, 4279 to
  4282) and the resistances of Queen Ant, Orfen, Antharas and Valakas were empty in CT_0.
  CT_0 compares attack with defense instead and allows only 0.75 to 1.25.
- **Drains** — the `<power>` of a CT_0 `HpDrain` effect is the share that heals,
  and the damage uses the power of the skill.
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
  in range get the buff or the heal. CT_0 instead copies each buff of a
  player to their servitor (`<isSharedWithSummon>` only matters for the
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
  Their base is that of C4 and aCis: Guard Stance 1, Vicious Stance 0.4, and Fortitude,
  Parry Stance and Riposte Stance 0.5.
- **Cubics** — a cubic has the level of its skill; this server looked for level 0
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
  tick of this server cannot hold (3.33 s here). Three Valakas skills (4683, 4684,
  4689) have a height limit in C4 and other target rules in our data.

- **Area skills:** where aCis and official C4 agree on the target and the area of a skill, we
  use theirs. Sword Symphony (98) and Repose (1034), for example, hit everyone around the
  caster. The six Seals with a radius of 450 (1096, 1104, 1108, 1209, 1210, 1213) follow C4;
  aCis has 200.
- **Area skills of monsters:** a monster only uses a harmful skill around itself when its
  target stands inside the area.
- **Throws:** Antharas Shock (4107) and Valakas Shock (4688) throw their victims up to 600
  away, Dimensional Shock (5004, 5183) up to 300. If there is no free place, the throw gets
  shorter.
- **Charge:** Frintezza's demons (5015) charge 400, 500 or 700 towards the place where their
  target stood when the cast began.
- **Wyvern Breath (4289)** can only be aimed at another player. It also hits hostile players
  and their summons near the target. Everybody who rides a wyvern has it for the ride.
- **Damage by distance** (aCis) — Wyvern Breath, Boom Attack (4139) and the exploding servants
  of Antharas (5094, 5097) hit the middle of their area with full strength and its edge with 30 %.
- **Skills on a mount** (aCis) — spells, chants and potions can be used on a strider and on a
  wyvern. Most weapon skills, songs and dances only work on foot. The player gets no message.

- **Who an area skill reaches** (aCis, chosen by the owner) — wherever aCis and official C4
  differ, aCis decides. Examples: the Seals reach 200, Heroic Dread and Heroic Grandeur 1000,
  and Heroic Valor and Miracle also reach the alliance. Mass Resurrection only reaches the
  own clan, although its description speaks of the alliance.

### Buffs, PvP, death and servitors

C4 is the source unless a line names aCis.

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
- **NPCs refuse red players** (C4) — merchants, fishermen, gatekeepers and warehouse
  keepers with a page `<id>-pk.htm`. Those without one serve everybody: the wharf
  managers Firon, Clancy and Felton, some in remote places, such as Tyra, Siff, and Pano
  and Barder in Floran (C4 `merchant_for_chaotic`, `instant_teleporter`,
  `warehouse_keeper_for_chaotic`), and those in clan halls, castles and the camps of Ketra
  and Varka. In aCis the wharf managers, Pano, Sarien and Rolento refuse, with texts that
  C4 has but never shows. aCis lets red players use every warehouse.
  Quest dialogs stay open.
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
- A death also takes the target away, and the client is told (aCis).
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
- **Pets drink potions** that are marked `for_npc`, for example healing and haste potions
  (aCis `ItemSkill`). C4 allows this only to hatchlings. A dead pet, or the pet of a dead
  player, uses nothing (113).
- A **starving pet** leaves for good: its collar is destroyed and what it carried
  goes to the owner (C4 and aCis).
- A new attack order ends the old one.
- A hit on a pet or a servitor puts its owner in combat, so it cannot be put away
  in a fight.
- **Transfer Pain** works for a servitor within 900 units, for all damage
  including damage over time, and leaves the servitor 1 HP (aCis).

## Monsters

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
- **Seeing a cast**: every NPC within 1000 units of the caster, with the height,
  sees it. In aCis only NPCs that hate a player among the targets do.
- **Confusion, Switch** and the Potion of Critical Escape turn a monster only on
  somebody it already hates, at most 1500 units away: the two swap their hate, as
  in aCis. C4 shuffles the hate of all of them, so the target may stay the same.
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

### Rewards

XP, SP, adena, drops, herbs and spoil of the monsters, raid bosses, rift
monsters, feedable beasts and chests are those of aCis. Against C4 most monsters
of level 20 to 69 give 20 % more XP, SP and adena, and raid bosses more XP and
drops; from level 60 the item drops are lower.

- **The roll** — a group is rolled once and gives at most one of its items, and
  every group of a kill can pay. The Mobius roll tested each line of a group
  against the sum of the chances before it, which paid the later lines too often,
  and `DropMaxOccurrencesNormal = 2` took earlier items such as adena back out.
- **Party of nine** — the XP and SP bonus is 1.72 as in aCis and C4. CT_0 gives
  nine members the 1.67 of eight.
- **Dead party members** — the living members near the kill share all of its XP
  and SP. In aCis the share of a dead member is lost.
- **Not from aCis** — siege NPCs (35000 to 35999) and festival monsters keep our
  values. So does the loot of Zaken's Elite Guard (21625) and Tasaba Lizardman
  Shaman (21640), which have none in aCis although they are ordinary monsters.

### Spawns

- A random spawn point needs ground within the heights of its area and 100 units of free
  ground in four directions, as in aCis. After 100 tries the best point found is used.

- **Random groups** — a group marked `selection="random"` places one of its lines
  at a time and draws a new one for every respawn.
- **Banned areas** — random spawn points avoid the `<banned_territory>` shapes.
- **Areas from aCis** — official C4 does not cover Primeval Isle, the Crypts of
  Disgrace, the Den of Evil, the Pavel Ruins and the Frozen Labyrinth, so their
  monsters, treasure boxes and leaders' followers come from the aCis spawn lists.
  So do those of the Pagan Temple, where a killed priest calls reinforcements
  (`ai="CallsReinforcements"`); only the guards of Andreas van Halter stay ours.
  Ketra, Varka and the Stakato Nest keep our numbers, which are those of C4. Left
  out: the extra Ragna Orcs that aCis places while the raid boss Baranka is dead.

## Raid bosses

### Fights

Differences from CT_0. Where the official C4 server is named, its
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
  of this. Ordinary monsters have a simpler rule, see the combat rules below:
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

- **Logging out in a boss lair** (aCis) — a player who logs out in the lair of Antharas,
  Baium, Valakas, Zaken or Sailren, or in a similar area, can come back within 5 minutes.
  After that they wake up in town. For 30 minutes after a server start everyone can come
  back once. From some areas, such as the Dimensional Rift, a player always goes to town.

### Each boss

aCis and C4 agree on most of this. Where they differ, the source is named.

- **Raid bosses**
  - A death is stored at once and not when the corpse disappears.
  - Lilith, Anakim (36 ± 24 h) and Eilhalder (at night, 3 ± 1 h) are raid bosses
    of `RaidbossSpawns.xml` with a stored respawn time.
  - Bosses appear at a random place of their territory. Cerberon (25280) is in the
    aCis room near (-12700, -240450): the C4 place has no room in the Interlude world.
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

## Movement, doors and falls

Differences from CT_0. Where the official C4 server is named, its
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
  lowest point to 40 below its top. Line of sight keeps the CT_0 test,
  but a target within 64 units is also seen when one can walk straight to it. Otherwise
  nobody could hit it under a ceiling less than 100 units high (Cruma Tower).
- **Without a path, monsters stop at the wall too.** CT_0 lets them walk straight
  through it. In CT_0 only players and their pets stop.
- **The height of a click:** layers less than 64 units apart count as one floor. The Tower
  of Insolence has a hidden layer 48 units under its floor, and a click that hit it was
  answered with a bent path instead of a straight walk.
- **A far click** (over 3000 units) walks to the first obstacle without a path
  search.
- **A door is also seen when the ground just in front of it is seen.** CT_0
  looks at one point only, which our geodata hides for 70 of the 547 doors.
- **Skills check the line of sight again at launch**, and are cancelled when the
  target is hidden. CT_0 checks at the start only.

## Castle sieges

The timetable is in `game_loop/siege/schedule.rs`, the battle in the rest of
`game_loop/siege/`. The end of a siege, or its cancellation, sets the next
date and arms the next timer.

Rules of aCis:
- **Dates** — Saturday 20:00 or Sunday 16:00 on the server's clock
  (`SiegeSchedule.xml`), at most five castles at one time. The lord can change the
  time within the week until the registration closes, 24 hours before the siege.
- **Registration** — a clan can be in two sieges if there are 30 minutes between
  them. Clans of one alliance cannot be on both sides. While Dusk owns the Seal of
  Strife, only the owner's alliance keeps defending when the siege starts.
- **Towers, headquarters and traps** — 10,000 HP for a tower, 50,000 for a
  headquarters, twice that for the advanced one. The traps that the lord bought
  work from the start of the siege until their tower falls or the castle is taken.
- **Garrison** — a castle with a lord has 21 to 52 guards, and the mercenaries of
  the lord. Tickets are used up when the mercenaries appear. After a capture, the
  guards of the new lord take over.
- **Archers on the walls** — they shoot from 1100, as on C4, and never leave their post.
- **Upgrades** of gates, walls and traps end with every siege.
- **Capture** — a castle changes hands at most once in five minutes. The siege
  golems are gone and the former lord loses the Lord's Crown. The new lord leaves the
  other sieges he wanted to attack in.
- **Start and end** — only people inside the castle who do not defend it are moved.
- **Dismissing outsiders** — outside of a siege, the chamberlain sends everyone who is not in the lord's
  clan to a place at the edge of the castle.
- **After death** — a defender of Dusk who does not belong to the lord's clan goes to
  a village. While Dawn owns the Seal of Strife, "to village" is a village further
  away.
- **Headquarters** — 200 units apart, and the clan hears when its own is hit.
- **Reputation** — 1000 for taking a castle, 500 for keeping it, 2000 lost with it,
  for clans of level 5 or more.
- **Taxes and seeds** — the system takes its share first, then the parent castle. The
  rest reaches the treasury at midnight. A castle without a lord loses its money.
- **Certificates of the lord** — any member of Dawn with the clan right buys up to 30
  bundles of ten in a Seven Signs cycle.

Differences (the first five are the official C4 server's rules):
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
- `SiegeCycle = 2` is not read: the next siege is the first free time that falls in a
  seal validation.
- The registrations stay when the siege date passed while the server was down. aCis
  deletes them.
- A dead lord, or a member of his clan, always restarts in the castle if he asks for it,
  siege or not.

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

## Castle manor

The rules are those of aCis, with these differences:
- The state of the manor and the time of its last change are saved, as on C4. A step that
  was missed while the server was down is made up at the next boot, and only once.
- The plans are saved with each change of the lord and with each sale.
- The areas of the castles are those of C4.
- The adena reserved for crops that nobody sold comes back untaxed (aCis taxes it).

## Clan hall sieges

The conquerable halls (`game_loop/hall_siege/`): Devastated Castle,
Fortress of Resistance and Fortress of the Dead are won on a boss; Bandit
Stronghold and Wild Beast Reserve in a flag war (`hall_siege/flag_war.rs`);
Rainbow Springs Château in an arena game (`hall_siege/rainbow_springs.rs`,
pages in `scripts/rainbow_springs_chateau.rs`). CT_0 `AdminCHSiege` is
`game_loop/admin/ch_siege.rs`.

Differences:
- Flag wars run their two rounds. CT_0 declares
  `_firstPhase` but never sets it: every challenger's flag and warrior go to
  the same post, the first warrior killed ends the siege and hands the hall
  to whichever clan is left first in the list (possibly the owner, who never
  fought), and killing the last warrior throws. This server turns the first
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
  safe. This server also looks when a round begins: a lone challenger meets the
  owner in the final round, or takes a free hall, and a challenger wins the
  final round against an owner without a warrior.
- **Flag war registration checks the clan.** A clan below level 4, or with a
  castle or a hall, is refused when it registers, whichever way it pays. CT_0
  only checks this on the page before. C4 checks the level and the hall when the
  clan pays with adena, and leaves the trophy to the checks of its quest; the
  castle comes from CT_0's page. Registration is open only in the last hour before
  the battle, as in aCis.
- **The owner of a boss hall keeps it until the siege starts, and keeps it for
  good if nobody registered — official C4 rule** (0x794210, 0x796380). CT_0
  takes the hall away when registration closes.
- **A cancelled siege is followed by the next one — official C4 rule**
  (0x796380, 0x7e8810). Registration opens again and the next siege is planned.
  CT_0 leaves the hall waiting until a restart. Rainbow Springs, which C4 does
  not have, does the same; a clan that registered for the cancelled game keeps
  its decrees for the next one.
- **A restart does not postpone a siege — official C4 rule** (0x7929a0,
  0x7e4fb0). CT_0 moves a siege less than an hour away by 14 days. This server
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
- **The guards of the halls won on a boss are ordinary monsters that attack everybody
  they see, as in aCis.** In CT_0 those of Devastated Castle and Fortress of the Dead
  never attack the attackers of the hall. Unlike in aCis the guards also chase somebody they saw.
- **An attacker of a hall restarts at the headquarters of the clan, as in aCis.** CT_0
  sends the player to town.
- The boss halls' attacker list is saved on every change (CT_0 at the end
  and on shutdown); headquarters flags are removed at the end.
- Rainbow Springs keeps its list only in `rainbowsprings_attacker_list`.
  CT_0 also writes the clans that registered through the hall's attacker map
  into `clanhall_siege_attackers` at shutdown, and never reads them back; the
  port neither reads nor writes that table for hall 62.
- `//chsiege_startSiege` and `//chsiege_forwardSiege` replace the hall's
  pending step; CT_0 leaves an already scheduled `PrepareOwner` running, so it
  fires again later.

Rules of aCis:

- Every date and hour of the halls and their auctions is in the server's local
  time, on the pages, in `//chsiege_setSiegeDate` and in the calculations.
- 10 clans can attack a hall (`MaxAttackers`).
- A won hall gives 300 clan reputation, a lost one costs 300, for clans of level 5
  and up.
- Only Devastated Castle and Fortress of the Dead have a siege window, siege camps
  and doors to break.
- **Fortress of Resistance**: the clan that kills Nurka gets the hall. Outside of the
  siege another Nurka stands there and comes back three hours after its death. If a clan owns
  the hall, Nurka attacks it: he marches to the fortress after 30 minutes and into the hall
  after 60, with his court guards and healers around him (C4, aCis). In CT_0 he stays where he appeared. His followers attack on
  sight, come back 60 seconds after their death, and leave with him.
- **Flag wars**: the doors are open for five minutes while a countdown runs, the
  flags mark the posts, and the warriors come when the battle begins. A beaten
  clan's members leave the battlefield. Both halls let the players in one group at
  a time, with a minute between two groups.
- **Flag war warriors** (`hall_siege/warriors.rs`): they march to the middle and attack every
  player and warrior of another clan in sight, so that a battle can also end without players.
  The berserker and the leader use a skill at 10 % of the hits they take. The other three run
  away with less than 30 % of their health, now and then already below 50 %; the cleric then
  heals itself and the thief roots its attacker (in aCis it roots itself). In CT_0 the warriors
  only stand there.
- **Gatekeepers of a flag war** move everybody within 250 units. CT_0 asks zones whose
  heights are wrong at Bandit Stronghold, and moves nobody there.
- **Rainbow Springs** is the complete aCis game. The owner loses the hall when the
  game begins. All four arenas get a gourd, a yeti and treasure boxes, and share
  one word that changes every three minutes. Nectar, Mineral Water, Water and
  Sulfur work as in aCis. After the game yetis clean the arenas for five minutes, and
  the players leave after two. The treasure boxes never fight and have a quarter of the health.
  One mimic fights the player who hit it. The other stuns everybody around it at one of nine
  hits, and is gone. In CT_0 all of them attack on sight and call each other.

Differences from aCis in Rainbow Springs:

- The treasure boxes also drop the letter Y. In aCis they never do, so one word
  cannot be spelled.
- A cancelled game keeps the decrees for the next one.
- The owner's saved row holds no decrees, so that nobody can get back decrees that
  were never handed in.

## Clans

The rules and messages of aCis; the original C4 server sends the same messages for a
declaration of war.

- Only the clan leader moves members between the main clan, the royal guards and the orders
  of knights. A member can move alone if the unit has a free place, or change places with
  another member, and gets the usual rank of the new unit (6 in the main clan, 7 in a guard,
  8 in an order). The leader, the captains and the academy members stay in their unit.
- A sponsor is outside the academy and has one apprentice, who is in the academy.
- A new member gets the usual rank of the unit too, and rank 9 in the academy. An academy
  member is below level 40 on joining.
- A new clan leader joins the main clan and is no captain any more. The old leader gets rank 6.
- A player who blocks everyone cannot invite anyone, and nobody can invite a player who blocks
  them. A clan that is being dissolved takes no members and joins no alliance.
- Two clans that are on opposite sides of a siege, or one of which is fighting in a running
  siege, cannot form an alliance.
- Nobody can dismiss the clan leader, whatever their privileges.
- A title has at most 16 characters: letters, digits, spaces and a few signs.
- A clan that takes part in a running siege cannot leave its alliance or be expelled from it.

## Clan hall auctions, rent and functions

Ported from aCis, with its pages (`html/auction`, `html/clanHallManager`,
`html/clanHallDoorman`). The code is in `game_loop/clans/hall_*.rs` and
`game_loop/npc/clan_hall/`.

- The end of an auction is saved in `clanhall_auctions`, so a restart does not
  start it again. An auction that ended while the server was off is closed a minute
  after the start.
- A bid is taken from the clan warehouse. Raising it costs the difference. A losing
  or cancelled bid is paid back once, less the auctioneer's 10 %.
- The rent is due every week. A clan that cannot pay has one more day, then it
  loses the hall.
- The hall functions and their prices come from `data/ClanHallDeco.xml`.

## Olympiad and heroes

Different from CT_0: the Monument of Heroes' `HeroReceive` re-checks the
`HeroClaim` conditions (crowned, unclaimed, main class, level 76). CT_0 claims
with no check, and its `receive_hero.htm` stays a valid page after the claim,
so every repeat added `HeroPoints` clan reputation.

From aCis:

- **First pages** — the Olympiad Manager greets a noble with the page to take part, the
  Monument of Heroes a chosen hero with the page to claim the title. Others get a page
  without these links.
- **Season** — a month, from the 1st at 00:00 to the next 1st at 00:00 on the
  server's own clock. The next season starts at once; there is no validation
  period. Heroes need 9 matches.
- **Matches** — from 18:00 for 6 hours, 6 minutes each. When the time runs out
  the fighter who dealt more damage wins. A draw costs both a fifth of their
  points (a third in class matches). At least 1 point moves.
- **Places in the stadium** — for the two fighters and for the spectators. Those of CT_0
  were behind pillars in three stadiums, and the fighters could not reach each other.
- **No attack outside the fight** — nobody can be attacked during the countdown and
  after the end, not even with Ctrl.
- **Buffs** — fighters get Haste 2 and Wind Walk 1, mages Wind Walk 2. aCis gives Haste 1
  and Wind Walk 2 to fighters; the settings file for the C4 server agrees with CT_0.
- **Passes** — from 50 points, at most 1000, 300 more for a hero.
- **Dying in a match** is not an ordinary death: no way to town, no lost
  experience. Escape, summons to another place, trade, blessed spiritshots and
  cubics from others are refused or removed.
- Weekly points missed while the server was down are given at the next start.

## Festival of Darkness

The festival follows the official C4 server instead of CT_0. What differs from CT_0:

- **Clock** — the halls open at minutes 0, 20 and 40 of every hour (local
  time, like the Seven Signs periods), with or without a party. CT_0 runs a cycle that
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
- **Scores** — one point per offering; CT_0 counts five. A score is registered within 40 minutes, with the
  guide of the same hall, by the leader who paid. A tie gives neither side the
  points of the level range.
- **Fees** — when the competition ends, the fees of the level ranges the winner
  lost move to those it won. Each member of a winning party receives an equal
  share in Ancient Adena, once. CT_0 never pays.
- **Rift** — a party with 3000 offerings (3500 for levels below 54) may go to
  the Dimensional Rift, or receive 20 Dimensional Fragments for each member.
- **Leaving** — players may log out inside a hall. Whoever logs in there
  appears beside the guide.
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

## Quests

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

With `<status undying>`, damage leaves such an NPC 1 HP. It is set
on the 62 NPCs of the last fights and on four that nobody can attack.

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

From the comparison with aCis:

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
- The level of the subclass being played counts at once for the next subclass.
- Schule (32094) and Marie (32095) of Schuttgart are masters of the second class
  change and of subclasses (aCis and the C4 pack), no longer of the first.

**Social rank** — a noble has at least rank 5 (Baron) and a hero 8 (Marquis), with or
without a clan (aCis `ClanMember.calculatePledgeClass`, CT_0). Clan skills, the
command channel and the Apella armour (rank 5, no clan needed) use it. The C4
server has no social rank: it has no function for it, and its item conditions know
only the clan level, the clan leader, noble and hero.

The class change quests differ from CT_0 where a player got stuck there. Most of this follows the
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
- Q220: the chiefs call their guards to their side (CT_0 uses fixed places, and Kepra's
  is 7000 units away from him).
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
- Every Spoil on a living monster calls `on_attack`, with no damage, for all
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

Quests 1 to 103 and 605 to 688, from aCis unless noted:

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

Oddities of CT_0 that stay:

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

### Quests 104 to 354

aCis decides, C4 is the check. `quests_tests/quest_walks.rs` plays the quests that
nobody could finish the way a client does: open a page, click one of its links.

Where CT_0 cannot be finished:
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
reads it any more. 

- **Miss Queen (31760)** gives each character from level 6 to 25 without PK kills one weapon
  coupon before the first class change and one between the first and the second.

## Prices, shops and recipes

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

## Trades, crystals and workshops

Differences from CT_0. Where the official C4 server is named, its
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
- **A buying store takes only the wanted enchantment**, as in aCis. The owner must also have
  the weight and a slot for the item. CT_0 takes any enchantment for the price. An offline
  buying store that is restored after a restart no longer asks for its enchanted items,
  because the database has no place for the enchantment.
- **An item in use stays in the bag**: the collar of a pet that is summoned or ridden and
  the chosen enchant scroll cannot be traded, sold, stored, sent or dropped (aCis
  `checkItemManipulation`).
- A customer who asks a private store for more than it offers, or for a part of a package,
  gets "Incorrect item count" and buys nothing. A closed store answers with message 349.
- **Private stores tell both players** what changed hands (messages 378 to 380 and 559 to
  561), as in aCis.
- **A package is refused during a trade**, as in CT_0. C4 has no such check.
- **A workshop price that changed is refused** with C4's message 1404, whether it
  went up or down. CT_0 charges the new price. As in C4 and aCis, the recipe window
  (0xDA) carries the price and the client sends it back with the order.
- **Workshop rules of aCis and C4**: up to 20 recipes, each with a price
  of at least 1 adena, and no quest recipes. The list and prices stay until the
  logout. The recipe book cannot change while the workshop is open.
- **A craft is refused before anything is used up** when the product is too heavy or
  has no slot, when the crafter could not hold the fee, or when the crafter or the
  customer is dead, casting, in a duel or in combat.
- A workshop cannot be opened in a duel, with a PvP flag, while casting or while
  fishing.

- **One-piece armor gives fewer crystals from +4 up**, as in C4 (`0x8701f0`,
  `0x81bc10`): 4 times the grade's bonus at +4, 7 times at +5. CT_0 gives 6 and
  9 times, like any other armor. A failed enchant follows the same rule.

Brought in line with CT_0:

- Crystallizing gives the crystals of the enchant level too
  (`Item.getCrystalCount`), and is refused while the player's own store is open.
- `CraftingInCombat` (False) is read: a player in attack stance cannot craft.
  As in aCis, this also counts for a workshop's crafter and customer. C4 has no such
  rule.
- A workshop cannot be opened during the whole attack stance (15 seconds after
  the last blow), and not only during a swing. C4 has the same rule.

## Dyes

A dye is drawn or removed only next to the symbol maker the player talked to last, as in aCis.

## Command channels

As in aCis. The leader of a party forms a channel with the skill Clan Imperium, or by using a
Strategy Guide on a member of the other party. The guide is used up when the other party
accepts. C4 asks for a clan of level 5 instead. A channel has at most 50 parties.

## Destroying items

Nobody can destroy or drop items while dead, stunned, in fear or fishing, with an open
private store or during a trade. The collar of a pet that is summoned or ridden cannot be
destroyed. These are the rules of aCis.

## Item transfers

**Picking up from the ground — aCis.** In a party, adena is shared equally among the
members in range, and any other item follows the loot rule of the party. The same is true
for what a pet picks up for its owner. A herb works at once and never enters the bag.
Pickup is refused when the bag is full, the load is too heavy or a trade is open; the bag
does not matter if the party decides at random or by turn who gets the item.

Every player-to-player, warehouse and pet transfer moves the giver's instance
by object id (`Inventory::split_off` + `receive`), keeping its enchant,
augmentation and mana; removal by object id refuses a count above what is held,
as CT_0's `checkItemManipulation` does. Where CT_0 itself loses items or adena
on a repeated line, this server refuses instead, on purpose:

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

## Augmentation

- **Grade penalty** — the penalty itself follows C4, see "Attacks and equipment". Each refresh turns the augment bonus of every equipped item above the
  character's expertise off, and back on once in grade
  (`refreshExpertisePenalty`); apply/remove are guarded like
  `AugmentationStatBoni._active`.
- **Hand-over** — `AltAllowAugmentTrade` (CT_0 default **False**, was True)
  gates augmented items out of trade, private stores, freight, NPC sell, drop
  (`THE_AUGMENTED_ITEM_CANNOT_BE_DISCARDED`) and death drop; a pet refuses
  them silently. Warehouse moves keep the augmentation (it was lost before)
  and a deposit removes the bonus (`transferItem`).

From aCis:

- **Roll** — `RetailLikeAugmentation = False`: a skill comes with 15, 30, 45 or
  60 % by the grade of the life stone, else STR, CON, INT or MEN + 1 with 1 %.
- **Skills on being hit** (3207–3237, and the Apella armor sets) work: the
  wearer casts them, on itself or on the attacker, and they reload.
- **Skills on a hit or a cast** announce themselves (`S1_HAS_BEEN_ACTIVATED`)
  and reload. A critical hit rolls the attack skills as well.
- **Removal price** — by the crystals of the plain weapon; the enchant does not
  count.
- **Conditions** — the smith must be near, and a stunned, sleeping or fleeing
  player is refused.

## Fishing

- **Cast** (`Fishing` effect, skill 1312) — `AllowFishing`/GM check, a second
  cast cancels, rod/lure/boat/store/water checks with CT_0's messages, the bob
  300 units ahead on a Fishing + Water zone, 10 above the water's surface (line
  of sight and geo height when geodata is loaded), one
  lure spent, `ExFishingStart`, the player immobilized. A lure is hooked by
  using it with a rod in hand; taking the rod off unhooks it.
- **Bite** (aCis) — `data/stats/fishing/fishingPlaces.xml` says which fish
  live at a place, `distributions.xml` how often each group bites by day and by
  night, `lures.xml` what a lure attracts and how fast. One bite after about
  20 s, faster with a better lure; 1 cast in 20 finds nothing. After 60 casts at
  one spot only 1 cast in 10 gets a bite.
- **Fight** (aCis) — `ExFishingStartCombat`, a 1 s tick (`ExFishingHpRegen`,
  mode switches, deceptive fish), Pumping 1313 / Reeling 1314, 1 in 20 resisted,
  half damage with a rod above the fisher's grade, doubled by a fishing shot
  (6535–6540, grade-checked, consumed per move). Win → the fish, or 1 in 20 a
  monster that attacks the fisher, never below level 6; time out / hp doubled →
  lost.
- **End** — death, a teleport, fear and logout end the fishing.
- **Refused while fishing** — non-fishing skills, items other than fishing
  shots, duel, sit/stand, private stores, sell buffs, pick up, augment,
  olympiad registration, user commands, the actions CT_0 refuses.
- **Fisherman** — `FishSkillList` (fishing skill tree, `RequestAcquireSkill`
  type FISHING with its SP/item costs, `ExStorageMaxCount` for 1368–1372) and
  the championship pages.
- **Fishing Championship** — `FishingChampionshipManager` with its General.ini
  keys (`AltFishChampionshipEnabled` and rewards, CT_0 defaults), the weekly
  end on Monday 12:00 on the server's own clock, `RequestExFishRanking`,
  persistence in `fishing_championship` and the `fishChampionshipEnd` global
  var. About 1 fish in 10 counts, 3 in 10 with a prize lure, and one player can
  win several places. A claimed prize is saved at once, with the player.
- Different: a FISHING learn must be the next level of the skill and allowed
  for the race (CT_0 checks neither; a lower level could replace a higher one);
  the fishing skill list is in document order (Java: hash order);
  Pumping/Reeling with a rod that has no
  `fishingRods.xml` row does nothing (Java NPE); the Fishing Potion's
  `ChangeFishingMastery` effect is not a handler (its level is read from the
  buff); arrows/bolts are not part of the lure unhook.

## Smaller rules

- **Taken items are reported** (aCis): "S1 adena disappeared" or "S1 has disappeared" for
  everything a quest, an exchange, a skill, a gatekeeper or another paid service takes, and
  for destroyed items. A merchant's price is not reported.
- **Advanced headquarters** take half damage. CT_0 gives them one and a half times the
  damage by mistake.
- **Death Penalty** — a death can raise it by one level, up to 15. The chance is
  `DeathPenaltyChance` times the bonuses of the victim, and a red player always gets it. There is
  none on an event, in a PvP or siege zone, with an auto-resurrection, for a GM, or when a player or
  their servitor kills (aCis). The Black Judge (30981) removes one
  level for adena, and its effect ends at once (aCis; in CT_0 at the next login).
- **Charm of Courage** — the next death in a siege costs no exp (aCis). The charm ends with that
  death, with a resurrection or at logout. Unlike aCis, the item is used up.
- **Exp lost at death** is at most a tenth of the level. It is lost in a siege zone too, and only
  a quarter there or in a war.
- **Clan wars** are declared by one clan at a time. Only when both have declared it is a kill
  free of karma. A clan that stops a war has to wait 5 days before it declares war on the
  same clan again (`DaysBeforeSameClanWar`, aCis). The other clan does not have to wait.
- **Raid points** (aCis) — each boss is worth a number of points (`raidPoints` in the NPC data).
  They are shared by damage, and within a party or command channel by the square of the level.
  Players far above the level of the boss earn less, and `RateXp` multiplies the points. On the 1st of the month at 05:00 the top 100
  earn reputation for a clan of level 5 or more, and the points start again.
- **Skill trainers** teach one level at a time. CT_0 has no check, so a hand-made message could
  skip levels.
- **Freight** can be collected only at the warehouse it was sent from.
- **Boats** — a passenger cannot attack, duel or keep an offline shop, and is safe as in a peace zone.
- **Teleports** — a pet or servitor stops what it was doing and arrives together with its owner.
- **Pets** — talking to a pet opens its window. The owner walks to a pet that is farther than 150.
- `RequestMoveToLocationInVehicle` puts a player ashore on a boat only where
  `RequestGetOnVehicle` would (stopped, within 1000 units), and is refused for
  another boat than the one they ride. CT_0's `setVehicle` is unchecked.
- Harvesting follows the official C4 server (0x7d3860) in two rules: a failed
  roll destroys the crop, and the members of the sower's party may harvest too.
  CT_0 lets the sower try again and refuses everyone else. The party message
  `S1_HARVESTED_S3_S2_S` also has the C4 order (name, item, count); CT_0 swaps
  the item and the count.
- Buffs still expire and can be removed inside an olympiad match; only the
  `ResurrectionSpecial` revive is skipped there.
- A private store is checked again when it is confirmed (attack stance, duel,
  prison), and the buy-store window has the same checks as the sell one. Stores can be
  opened everywhere else, as in aCis and C4; CT_0's custom no-store areas in Giran, Aden
  and Giran Harbor were removed.
- A clan leader keeps the siege skills after an olympiad match.
- A trade request expires after 15 seconds (`REQUEST_TIMEOUT`); a late "yes"
  counts as a refusal.
- Town maps, thrones and arena signboards can be clicked. A far map or signboard
  is walked to and opens on the next click, as in CT_0.
- Beast shots can be used by hand, and Blessed Beast Spiritshots (6647) multiply
  the M. Atk. of the pet's spell by 4 instead of 2.
- A pet can be named (`RequestChangePetName`). The name is saved with the pet
  and the collar is marked (`custom_type2 = 1`). A pet without a name of
  its own is saved with an empty name.

A sale into a buy store that wants one item at two prices fills the line at the
price named (CT_0 looks at the first line of the item only).

- **Raid boss information:** the Adventure Guildsmen mark the spawn point of a living raid
  boss on the map.
- **Online time:** the total time in the game is saved with the character, and the dashboard
  shows it.

- **Seven Signs areas** (aCis) — in the festival halls, the Dimensional Rift and the Four
  Sepulchers everyone outside the own party can be attacked without Ctrl. A player who dies
  there drops no items, and nobody can be summoned. aCis also gives no HP and MP for a level
  gained there; this server still does.
- **Seal stones** (aCis and C4) — a blue or green stone adds 1 point to the score of a side,
  a red one 10. Their price in Ancient Adena is 3, 5 and 10. A player can hand in as many as
  they like, but only during the competition and to a priest of their own side. Stones are
  kept for each side: the winners get Ancient Adena for them, and those of a side that lost
  count again when the player joins that side in a later cycle.
- **Castle owners in the Seven Signs** (aCis) — the members of a clan with a castle, and of the
  clans allied with it, join Dawn for free and cannot join Dusk. What counts is the clan they
  were in when the competition began.
- **Mammon's merchant and blacksmith** (aCis and C4) — they trade only with the side that owns
  the Seal of Avarice or the Seal of Gnosis.
- **A new round of the Seven Signs** (aCis) — sides, scores and festival records are cleared
  when the competition starts, not already at the end of the seal validation. Every change of
  the period plays music. In the seal validation the sky has the colour of the winning side.
- **Monsters of the catacombs and necropolises** (aCis) — during the competition the monsters
  of both sides stand there. In the seal validation they follow the owner of the seal (Gnosis
  for catacombs, Avarice for necropolises): Lilim and Lith for Dawn, Nephilim and Gigants for
  Dusk, only undead and beasts if nobody owns it. In the 15 minutes between two periods the
  dungeons are empty. In CT_0 the monsters never change. The C4 server has the events for it,
  but the C4 data that we have do not use them.
- **Treasure chests and mimics** (aCis) — their places, numbers and respawn times. In CT_0
  about a tenth more stand in the world and they come back in two thirds of the time. C4 has
  other chests.
- **Where Mammon's people stand** (aCis) — in the seal validation there are two merchants and
  two blacksmiths, each in its own four or three dungeons. Every 30 minutes they move to one
  of these places.
- **Teleports of the Dawn and Dusk priests** (aCis, prices as in C4) — a priest sends only the
  members of its own side to the hunting grounds. In the seal validation every priest serves
  only the winning side, for less Ancient Adena.
- **Clan skills** (aCis) — they work only while the clan has more than 0 reputation. The clan
  window shows the clan's place by reputation, for the first 99 clans. aCis computes the
  places once a day, this server at once.
- **Mounts** (aCis) — a hungry mount is half as fast, and the mount button does not work while
  it is hungry. It eats food from the rider's bag. A wyvern without food brings its rider to
  town.
- **Taking items off** (aCis) — not possible while casting, fishing, stunned or dead.

### Recommendations

- **Give** — `RequestEvaluate` refuses a character already recommended today
  (`THAT_CHARACTER_HAS_ALREADY_BEEN_RECOMMENDED`) unless `AltRecommend`
  (Character.ini, default False; with it on the list is neither saved nor
  restored).
- **Restart** — at login when the day began over 24 h ago (level 10+), and
  for every online player at 13:00: list cleared, `rec_left` 0/3/6/9 for level
  <10/<20/<40/40+, `rec_have` down by 0/1/2/3. A new character has nothing to
  give until then.
- **Kept from CT_0** — the stamp keeps the minutes of the moment of the
  restart (`Calendar.set(HOUR_OF_DAY, 13)`); a character away for days gets
  one restart, not one per day; offline characters are not touched at 13:00.

### Links of pages

Every page (`game_loop::helpers::html`)
records its `bypass` and `link` actions per window (npc, item, tutorial,
community board), and `RequestBypassToServer` / `RequestLinkHtml` accept only
an action of an open page, while the object that showed the page is within
`INTERACTION_DISTANCE`. Commands a client sends without a page
(`_possibleNonHtmlCommands`) skip the check. The tutorial packets are not
validated (as in CT_0). `HtmlActionCacheDebug` logs the
recorded actions. The cache lives on the in-game session, so a relog starts
empty.

### Clock

Everything with a time of day follows the server's local time, as in aCis: Seven Signs and
the festival, the scheduled restart, the 06:30 and 13:00 resets, the lottery, the events and
the cheaper teleports on Monday and Tuesday evening. The zone is the one of the operating
system or of the `TZ` variable. A server that ran in UTC before shifts these times by its
offset. Moments are still stored in UTC. The helpers are in `game_loop/time.rs`; unit tests
run in UTC unless they call `set_test_zone_offset`.
