# Review 6: the combat system, compared with C4

Date: 2026-12-28, on `fbed6587e`. Found by reading code only: nothing was reproduced in a test or in the game, and
nothing was fixed when this was written.

**Fixed and merged on 2026-12-29** into `interlude-ct0`, all automatic tests passing, not tried in the game. The rules
as they are now are in `../PURE_INTERLUDE.md` ("Combat review 6"); the later questions and their answers are in `review_6_questions.md`.

**Decided by the user on 2026-12-28:** fix all the bugs of section 1, and follow the suggestions for D1 to D20, except D10, D11, D12, D15 and the MP part of D14, which follow the current aCis source (gitlab.com/Tryskell/acis). D7 (items
dropped at death) follows C4. T22 (CP of dagger classes) stays as in CT_0. Interlude has no separate bar for songs and
dances: they share one limit with the buffs (E14). Also decided: charges have a fixed cost, and only skills 7, 9, 17 and 35 use all of them (K2); debuffs do not count in the
20 slots, as in aCis (E14); area skills hit one monster fewer than the limit, as in C4 (K9); monsters get their DEX speed bonus (T12);
mutual-war enemies need Ctrl (P24); Lucky protects up to level 9 (P5); Aggression always works, on monsters and on
players (E6); the small differences follow C4. Kept as they are: the wall check of monsters (N12), a
starving pet (P23) and the Interlude skill data (K21).

- **Checked**: the main claim was read a second time in the BattleCrab code. **Checked +C4**: the C4 code was read a
  second time too. **Reported**: found by one reviewer, not read again.
- Rule: follow C4; CT_0 only for features C4 does not have.
- Every finding, with files, lines, C4 addresses and examples, is in
  `~/Documents/lineage2off/analysis/combat_review/`: `1_attack_stats.md` (T), `2_skills.md` (K), `3_buffs.md` (E),
  `4_pvp_death.md` (P), `5_monster_ai.md` (N). The ids below are the same.

## 1. Bugs to fix

These are broken whatever the balance should be. "Also CT_0" means CT_0 has the same bug.

### High

| Id | Problem | Also CT_0 | Status |
|---|---|---|---|
| K1 | Cubic skills take MP and crystals, but no cubic appears. The level is read from `cubicLvl`, which no skill file has. | no | Checked |
| K8 | Once cubics appear, they ignore their activation chance, act on whatever the owner has selected (friends too), vanish after a number of uses, and heal at full HP. Fix with K1. | no | Checked in part |
| T1, K3 | Skills carried by equipment do nothing: weapon special abilities (passive, on critical, on magic), boss jewel effects, +4 dual sword bonuses. About 650 item entries. | no | Checked |
| K2 | Charges. Sonic/Force Barrier, Force Meditation, Sonic Move and Break Duress cost none and do not check that you have enough. Sonic Storm, Sonic Buster, Force Burst and Force Storm never spend any. C4 empties all charges after an energy attack. | second part | Checked |
| K4 | Fatal Counter grows with the target's missing HP. C4 uses the caster's (`0x7b3e30`). | yes | Checked +C4 |
| P2 | Ctrl + damage skill on a peaceful player is always refused (`is_ctrl_pressed = false`). | yes | Checked |
| P3 | Red players respawn in the middle of town. The loader drops the `isChaotic` points. | no | Checked |
| P1 | A servitor does not reduce its owner's exp. `expMultiplier` is never read. | no | Checked |
| T3 | Accuracy and evasion of monsters are not read. About 200 raid bosses should have -18 evasion. | no | Checked |
| T5 | The MP regeneration function of your own castle sets MP regeneration to 0 (`f.level / 100` in integers). | no | Checked |
| T6 | Hits on gates have no soulshot and no critical, and bows use no arrow, MP or reload there. C4 also gives blunts and polearms x5. | x5 only | Checked |
| E1 | Fake Death does not stop monsters that already attack. The 70 % success roll is missing too. Decide with E16: in C4 a hit after 3 seconds makes the player stand up. | no | Checked |
| E3 | Reconnecting clears most debuffs: the landing chance is rolled again at login. The code comment says the opposite. | yes | Checked |
| E4 | A magic critical on a poison or similar curse deals 10 ticks of power at once. | no | Checked |
| E2 | A debuff with an activation rate of 100 or more (21 skills at +30 Chance) cannot be resisted. | yes | Checked +C4 |
| N1 | Killing only the leader of an ordinary pack leaves the escort, and the leader comes back with a new one, without limit. C4 removes the escort. | no | Checked |

### Medium and low

| Id | Problem | Also CT_0 | Status |
|---|---|---|---|
| P4 | Resurrection gives back the exp but not the lost level, until the next exp gain. | no | Checked |
| P5 | Lucky never protects new players at death. C4: below level 5. CT_0: up to level 9. | no | Checked |
| P6 | A servitor returns to its previous target by itself after a kill. | no | Reported |
| P7 | A pet can be recalled in the middle of a fight. | no | Checked in part |
| E5 | An unanswered resurrection offer blocks later ones. | no | Checked |
| K5 | After a physical skill nobody starts to auto-attack, and after a spell a mage walks in to hit. C4 does the reverse. | first part | Reported |
| K6 | Area targets are chosen about 400 ms after the launch, not at the launch. | no | Reported |
| K7 | Skill Mastery (330, 331) never works. Level 77 skills, so not in C4. | yes | Reported |
| T13 | Both hits of dual weapons land together. | no | Checked |
| T14 | The weapon of a pet adds no P.Atk, and hunger does not slow it. | no | Reported |
| T15 | The weapon type of monsters is ignored: shields do not get x3 against monster archers. | no | Reported |
| N6 | A monster gives up after 120 seconds even while it is hitting someone. This also clears the damage list for exp and loot. | no | Checked |
| N7 | Aggressive monsters never notice servitors and pets. | no | Checked |
| N8 | The retreat of monster archers is cut off after about 1 second. | no | Reported |
| N10a | An escort does not follow its leader. | no | Reported |
| E6 | Aggression and Aura of Hate ignore the 60 % in the data. C4's own effect has no chance: discuss. | no | Reported |
| Low | P8, P9, P10, E7, E8, E9, T19, T21, N13, N17 | mostly no | Reported |

## 2. Rules that differ, to decide

BattleCrab follows CT_0 here and works as CT_0 intended. Changing them changes the balance of the game.

| # | Subject | C4 | BattleCrab now | Suggestion |
|---|---|---|---|---|
| D1 | Bow reload (T2), Checked +C4 | after the swing: 3.4 s per arrow at speed 293 | together with the swing: 1.7 s | C4, monsters too |
| D2 | Debuffs (E10, E11), Checked +C4 | at most 95 %; any spiritshot helps | at most 25 %; blessed only | C4, together with E2 |
| D3 | Cancel (E12), Warrior and Mage Bane (E13) | 25 to 75 % per buff; Bane 40 to 95 % by level | about 5 % per buff, at most 5; Bane fixed 80 or 40 % | C4 chances, keep the limit of 5. C4's original base rate is unknown |
| D4 | Hit breaks stun (E15), Checked +C4 | 14 %, 35 % between players | 7 % | C4 |
| D5 | PvP flag (P13), Checked +C4 | 20 / 40 s | 60 / 120 s | C4 |
| D6 | Karma (P11, P12), gain Checked +C4 | first PK 240; work off exp/15 | first PK 720; exp/30 | C4, both together |
| D7 | Items dropped at death (P14) | normal players 1 % per item when a monster kills them; red players by karma, at most 5 | normal players never; red players fixed rates, at most 10 | **C4, decided** |
| D8 | Equipment above your grade (T4), Checked +C4 | weapon: -20 accuracy. Each armor piece: speeds / 1.2, evasion -2 | any one piece: -78 % speed, evasion, regeneration and exp | C4 |
| D9 | Area skill limit (K9), Checked +C4 | counts only monsters, all players in range are hit | counts everybody | C4 |
| D10 | Normal hits (T7, T8, T9, T10), formulas Checked +C4 | constant 70, no damage bonus by position, 91 % to hit at equal values, critical x1.3 from behind, polearm cone 120 degrees | constant 76, +10 / +20 % side / back, 80 %, no position bonus on criticals, 240 degrees | **aCis, decided**: constant 70, +5 / +20 % side / back, 88 % to hit at equal values, critical x1.3 from behind, 120 degrees |
| D11 | Physical skills (K10), Checked +C4 | Triple Slash example 413 | 680 in front, 816 behind | **aCis, decided**: soulshot doubles P.Atk and power for all skills, constant 70, no position bonus |
| D12 | Blows, Backstab, energy skills (K13, K14) | other chance and damage model | `blowChance` model | **aCis, decided**: C4 chance; aCis damage (Backstab example 1,170). Backstab skips CP: our code never read `dmgDirectlyToHp` |
| D13 | Magic on higher levels (K11), spoil (K12) | +15 levels: 5 % half damage; spoil at +10: 50 % | 51 % failure; 86 % | C4 |
| D14 | Song and dance MP (K15), cast time (K16) | sixth 60 MP song: 360 MP | 210 MP | **Decided**: MP as in aCis (210), cast time as in C4 |
| D15 | Pet death (P15) | 8 % of a level at level 50, bag items can drop | 3 %, nothing drops | **aCis, decided**: 3 %, nothing drops |
| D16 | Nobles +10 % damage on war and siege enemies (P16), Checked +C4 | yes; that the field means "noble" is inferred | no | C4 |
| D17 | Monster wizards (N2) | cast until their MP is gone | 128 of 135 fight mostly in melee | C4 |
| D18 | Clan help (N3), chase limit (N4), switching target (N5), jump when the target cannot be reached (N9) | 30 % of the hate per hit; 2000 distance; +300 for the current target; yes | 1 hate; far; no; raids only | C4 |
| D19 | Pack hate (N10b), skills in answer to a hit (N11) | strong; 33 % per hit | 1 or 10; a roll each second | C4, later: more work |
| D20 | Regeneration of monsters (T11) | with CON and level bonus: raid 25001 has 14 HP/s | 5.8 HP/s | C4, but test one raid first |

Suggested to **keep as it is**, although C4 differs: CP of dagger classes (T22, decided), monsters that see through walls (N12), a starving pet that is lost for good (P23), mutual-war
enemies that need Ctrl (P24d), the DEX bonus on monster speed (T12: our monster data is from Interlude, and a raid boss
could get +62 %), and the skill data differences (K21: the C4 data pack was edited).

Small rule differences, all Reported: T16 to T18, T20, T23, K17 to K20, E17 to E19, P19 to P22, P24, N12, N14 to N16.

## 3. Suggested order

1. Section 1, high, then the rest of section 1.
2. D1, D2 to D4, D5 and D6, D8, D9: small changes with a big effect.
3. D10 to D14 in one step, because they change damage together.
4. D17 to D20, the monsters.

## 4. What this review cannot prove

- Our C4 server is from 2005. Where Interlude changed a rule, C4 is not proof. No such evidence was found for D1, D5,
  D8, D9 and D10. For D2 the only hint is a comment in the CT_0 config that calls 25 % the Interlude value.
- The C4 data files were edited by the makers of the pack. Findings that rest on data are marked in the detail reports.

## 5. Not reviewed

Duels, olympiad, cursed weapons and raid bosses (review 5). Mana burn, Sweeper and CP effects, herbs, seeds and over-hit
exp in C4; C4's logout and restart rules; mounted and transformed stats; weapon and race resistance values.
