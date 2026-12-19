# Quest port brief — CT_0 Java → Rust

How to port L2J Mobius CT_0 quests
(`/home/alo/git/lineage2/L2J_Mobius/L2J_Mobius_CT_0_Interlude/dist/game/data/scripts/quests/QNNNNN_Name/QNNNNN_Name.java`)
to BattleCrab (`crates/gameserver/src/scripts/qNNNNN_snake_name.rs`). Written
so that an agent with no other context can port a batch of ~60 quests.

- What to port, and in which batch: [`quest_inventory.md`](quest_inventory.md)
  and [`quest_inventory.tsv`](quest_inventory.tsv). The `status` column says
  whether the Rust file is `new`, or `replace` (a Classic port exists — rewrite it).
- Reference ports to copy from (all in `crates/gameserver/src/scripts/`):

| Shape | Quest | File |
|---|---|---|
| plain talk chain, one-time | Q00001 Letters of Love | `q00001_letters_of_love.rs` |
| item craft (event guards, other quests' items) | Q00037 Make Formal Wear | `q00037_make_formal_wear.rs` |
| repeatable party kill-collect, random reward | Q00300 Hunting Leto Lizardman | `q00300_hunting_leto_lizardman.rs` |
| `giveItemRandomly`, both party pickers, unlimited collection | Q00370 An Elder Sows Seeds | `q00370_an_elder_sows_seeds.rs` |
| first class-change test (class/level gates, weapon gate, social action) | Q00401 Path to a Warrior | `q00401_path_of_the_warrior.rs` |
| other quest as a gate, party drop, NPC visual cast, `onEvent` returning null | Q00641 Attack Sailren! | `q00641_attack_sailren.rs` |
| constructor spawn, script timer, script-level mutable field | Q00652 An Aged Ex-Adventurer | `q00652_an_aged_ex_adventurer.rs` |

Their tests are in `crates/gameserver/src/game_loop/tests/quests_tests/ct0_reference.rs`.

## Ground rules

- **The CT_0 Java is the spec.** Port it line by line: same branches, same
  order of operations, same html file names, same constants. Don't "fix" it.
  Don't read the old Classic Rust file for behaviour: it comes from another
  code line (different pages, conds, rewards). Read it only for its file name.
- One quest = one file `scripts/qNNNNN_<snake_case>.rs`, struct
  `QNNNNN<CamelName>`, `name()` = the CT_0 folder name exactly
  (`"Q00037_MakeFormalWear"`). That name is the DB key, the bypass key
  (`Script Q00037_MakeFormalWear …`) and how other quests look it up. The file
  name is the snake case of the folder name; if a Classic file with that
  number already exists, keep its file name (and struct name) and replace the
  contents.
- Start the file with the header the inventory uses to detect finished ports:
  ```rust
  //! Make Formal Wear (37) — CT_0 port of
  //! `dist/game/data/scripts/quests/Q00037_MakeFormalWear/Q00037_MakeFormalWear.java`.
  ```
- Keep CT_0's names: constants named as in Java (`const ALEXIS: i32 = 30842;`),
  the Java's `// comments` where they explain something.
- Htmls ship already: `dist/game/data/scripts/quests/<Folder>/*.htm`. Never
  edit or add htmls. `html_dir()` returns `"quests/<Folder>"`.
- Touch only your batch's `scripts/q*.rs` files, their tests, your lines in
  `scripts/mod.rs`, and `docs/PURE_INTERLUDE.md`. If a quest needs an engine
  feature that is missing (see "Quests needing engine features" in the
  inventory), port everything else, leave a `// TODO(<topic>): <what>`
  marker where the call would be (lowercase topic tag, e.g.
  `TODO(seven-signs)`), register the tag and its count in the `expected`
  list of `crates/tools/tests/coverage_census.rs`
  (`deferral_markers_match_the_recorded_inventory` fails on unregistered
  markers), and list it in your report. Never write a parseable
  `TODO(<tag>)` in prose.
- **Missing helper?** If a Java call has no row in the mapping tables below
  and no `QuestCtx` method (`grep -n "pub fn" crates/gameserver/src/game_loop/quests/ctx*.rs`),
  add it in your batch's own file `game_loop/quests/ctx_batch<N>.rs`
  (`impl QuestCtx<'_> { … }`, declared `mod ctx_batch<N>;` in
  `game_loop/quests/mod.rs`), with a doc comment naming the CT_0 method and a
  test. Don't edit the shared `ctx*.rs` files, so parallel batches don't
  conflict. Writes must respect `self.simulated` (return early), as the
  existing helpers do.
- Same number, different quest: some Classic files share a number with an
  unrelated CT_0 quest (`q00127_fishing_specialists_request.rs` vs CT_0
  `Q00127_KamaelAWindowToTheFuture`). Delete the Classic file and its tests,
  and create the CT_0 one under its own name. The inventory's stale list
  names them.
- No `cargo fmt` on files you don't otherwise change. Run
  `cargo clippy --workspace --tests` (no new warnings) and
  `cargo nextest run -p gameserver` before committing.

## Per-quest checklist

1. Read the Java (and `AbstractSagaQuest.java` for sagas). List its NPCs,
   items, monsters, registration calls, events, pages.
2. Write/overwrite `scripts/qNNNNN_*.rs` from the skeleton below.
3. Register it in `scripts/mod.rs` (if new): `pub mod qNNNNN_x;` in the
   sorted module list and `Arc::new(qNNNNN_x::QNNNNNx),` in `build_registry`
   (keep number order). Scripts with fields use `QNNNNNx::new()`.
4. If it replaced a Classic file: delete the tests that pinned the Classic
   behaviour (grep the quest name and number in
   `crates/gameserver/src/game_loop/tests/`), and remove their rows from the
   ignored-test table in `docs/PURE_INTERLUDE.md`. Some Classic tests are
   `#[ignore = "pure-interlude: … re-port QNNN from CT_0"]`; delete them too.
5. Write at least one test per quest (see "Tests").
6. Cross-check every html name your code returns exists in the quest folder
   (`ls dist/game/data/scripts/quests/<Folder>/`).

## Skeleton

This is Q00001, complete. Every port has this shape.

```rust
//! Letters of Love (1) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00001_LettersOfLove/Q00001_LettersOfLove.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const DARIN: i32 = 30048;
const ROXXY: i32 = 30006;
const BAULRO: i32 = 30033;
// Items
const DARINS_LETTER: i32 = 687;
// …
const MIN_LEVEL: i32 = 2;

pub struct Q00001LettersOfLove;

impl QuestScript for Q00001LettersOfLove {
    fn id(&self) -> i32 { 1 }                                  // super(1, …)
    fn name(&self) -> &'static str { "Q00001_LettersOfLove" }  // folder name
    fn description(&self) -> &'static str { "Letters of Love" } // super(1, "…")
    fn html_dir(&self) -> &'static str { "quests/Q00001_LettersOfLove" }
    fn start_npcs(&self) -> &[i32] { &[DARIN] }                 // addStartNpc
    fn talk_npcs(&self) -> &[i32] { &[DARIN, ROXXY, BAULRO] }   // addTalkId
    fn quest_items(&self) -> &[i32] { &[DARINS_LETTER, /* … */] } // registerQuestItems

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();             // String htmltext = event;
        if !ctx.has_qs() {                            // getQuestState(player, false) == null
            return Some(htmltext);                    //   return htmltext;
        }
        match event {
            "30048-06.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.give_items(DARINS_LETTER, 1);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();       // getNoQuestMsg(player)
        ctx.ensure_qs();                              // getQuestState(player, true)
        match ctx.state() {
            state::CREATED => { /* … */ }
            state::STARTED => match ctx.npc_id { /* per-NPC branches */ _ => {} },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
```

Rules this encodes:

- **`onEvent` returns the event.** Every quest button is
  `bypass -h Script <Quest> <event>`; CT_0 quests start with
  `String htmltext = event;` and override it in some branches. Return
  `Some(event.to_string())` unless Java returns something else. A Java `return null`
  becomes `None` (nothing is shown; Q641 has one). The framework shows a
  result ending in `.htm`/`.html` as the quest's file, a result starting with
  `<html` inline, and any other text as a chat message (`sendMessage`). Page
  names that try to leave the quest folder are refused.
- **`getQuestState(player, false)` vs `true`.** `false` (onEvent, onKill)
  is `ctx.has_qs()`. The state exists only once the player has talked to the
  quest. `true` (onTalk) is `ctx.ensure_qs()`, which creates a CREATED state
  in memory. Call it in `on_talk` right after `no_quest_html()`, as Java does.
- **`switch (qs.getState())`** → `match ctx.state()` on `state::CREATED / STARTED / COMPLETED`.
- **`switch (npc.getId())`** → `match ctx.npc_id`.
- **`switch (event)` with `case "x": if (guard) {…} break;`** → a match arm with
  an `if` inside. Keep that shape. Clippy's `collapsible_match` is allowed in
  `scripts/` so ports stay diffable against the Java.
- **Fall-through `case`s** (`case A: case B:`) → `A | B =>`.
- Java `else if` chains assigning `htmltext` → keep them as `else if`
  chains, or an `if … { "a" } else { "b" }.into()` expression when it reads
  better (see Q401).

## Registration → trait methods

| Java (constructor) | Rust (`impl QuestScript`) |
|---|---|
| `super(id, "Description")` | `fn id()` + `fn description()` |
| class name `Q00037_MakeFormalWear` | `fn name()` (exact folder name) |
| — | `fn html_dir()` = `"quests/<Folder>"` |
| `addStartNpc(…)` | `fn start_npcs()` |
| `addTalkId(…)` | `fn talk_npcs()`. List the start NPCs too, as Java does. |
| `addKillId(…)` | `fn kill_npcs()` |
| `addAttackId(…)` | `fn attack_npcs()` |
| `addFirstTalkId(…)` | `fn first_talk_npcs()` |
| `addSpawnId(…)` | `fn spawn_npcs()` |
| `addAggroRangeEnterId(…)` | `fn aggro_enter_npcs()` |
| `addSkillSeeId(…)` | `fn skill_see_npcs()` |
| `addSpellFinishedId(…)` | `fn spell_finished_npcs()` |
| `registerQuestItems(…)` | `fn quest_items()`. `exitQuest` takes them all. |
| `addSpawn(…)` / other side effects in the constructor | `fn on_load(&self, ctx)`. Runs once at boot, after spawns; `ctx.player`/`ctx.npc` are 0. |
| Java instance fields (`private int _x`) | fields on the struct, made `Send + Sync`: `AtomicI32`/`AtomicUsize`/`Mutex<…>`, constructed in `fn new()` (see Q652) |
| `addCondMinLevel` / `addCondStart` etc. | none in CT_0's quests; ignore `start_condition_html` |

Hooks:

| Java | Rust | Notes |
|---|---|---|
| `onEvent(event, npc, player)` | `on_event(ctx, event) -> Option<String>` | `ctx.npc` = the last NPC talked to (0 if none) |
| `onTalk(npc, player)` | `on_talk(ctx) -> Option<String>` | |
| `onFirstTalk(npc, player)` | `on_first_talk(ctx) -> Option<String>` | |
| `onKill(npc, killer, isSummon)` | `on_kill(ctx)` | `ctx.player` = killer (summon owner resolved); `ctx.npc` = victim |
| `onAttack(npc, attacker, damage, isSummon[, skill])` | `on_attack(ctx)` | `ctx.attack_damage()`, `ctx.attack_is_summon()`, `ctx.attack_skill_id()` |
| `onSpawn(npc)` | `on_spawn(ctx)` | `ctx.player` = 0 |
| `onAggroRangeEnter(npc, player, isSummon)` | `on_aggro_range_enter(ctx)` | |
| `onSkillSee(npc, caster, skill, targets, isSummon)` | `on_skill_see(ctx, skill_id)` | |
| `onSpellFinished(npc, player, skill)` | `on_spell_finished(ctx, skill_id)` | |
| `onTimerEvent(event, params, npc, player)` (script timers) | `on_timer(ctx, name)` | returns nothing (Java ignores it) |
| `onTutorialClientEvent` / question mark / pickup | `on_tutorial_mark`, `on_item_pickup`, `on_login` + `handles_global_events() = true` | see `scripts/tutorial.rs` |

## API mapping

`ctx` is a `QuestCtx` bound to one player (`ctx.player`, oid), one NPC
(`ctx.npc` oid, `ctx.npc_id` template id) and this quest's state. `player`
and `qs` arguments in Java disappear: helpers act on `ctx.player`. To act on
another player (party member), call `ctx.retarget(oid)` first.

### Quest state

| Java | Rust |
|---|---|
| `getQuestState(player, false) == null` | `!ctx.has_qs()` |
| `getQuestState(player, true)` | `ctx.ensure_qs()` |
| `qs.getState()` / `State.CREATED` … | `ctx.state()` / `state::CREATED` … |
| `qs.isCreated()` / `isStarted()` / `isCompleted()` | `ctx.is_created()` / `is_started()` / `is_completed()` |
| `qs.startQuest()` | `ctx.start_quest()`. Sets STARTED + cond 1 and plays `quest_accept`. |
| `qs.getCond()` / `qs.isCond(n)` | `ctx.cond()` / `ctx.is_cond(n)` (0 / false unless STARTED) |
| `qs.setCond(n)` / `qs.setCond(n, true)` | `ctx.set_cond(n, false)` / `ctx.set_cond(n, true)` (true plays `quest_middle`) |
| `qs.exitQuest(true)` / `exitQuest(false)` | `ctx.exit_quest(true, false)` / `ctx.exit_quest(false, false)` |
| `qs.exitQuest(rep, true)` | `ctx.exit_quest(rep, true)` (plays `quest_finish`) |
| `exitQuest(QuestFinishType.REPEATABLE/ONE_TIME)` | `exit_quest(true/false, false)` |
| `qs.get("v")` / `getInt("v")` / `isSet("v")` | `ctx.get_var("v")` / `ctx.get_int("v")` / `ctx.is_set("v")` |
| `qs.set("v", x)` / `setInt` / `unset("v")` | `ctx.set_var("v", x.to_string())` / `ctx.set_int("v", n)` / `ctx.unset("v")` |
| `qs.setState(State.X)` | `ctx.set_state(state::X)` |
| `getMemoState()` / `setMemoState(n)` / `isMemoState(n)` | `ctx.memo_state()` / `set_memo_state(n)` / `is_memo_state(n)` |
| `getMemoStateEx(i)` / `setMemoStateEx(i, n)` / `isMemoStateEx(i, n)` | `ctx.memo_state_ex(i)` / `set_memo_state_ex(i, n)` / `is_memo_state_ex(i, n)` |
| `player.getQuestState(Q00126_X.class.getSimpleName())` then `.isCompleted()` | `ctx.other_quest_completed("Q00126_TheNameOfEvil2")` |
| … `.getCond()` / `.isCond(n)` / memo | `ctx.other_quest_cond(name)` / `ctx.other_quest_memo_state(name)` |
| other quest state `!= null` | `ctx.has_other_quest_state(name)` |
| other quest `.set(var, v)` | `ctx.set_other_quest_var(name, var, v)` |
| `getNoQuestMsg(player)` | `ctx.no_quest_html()` |
| `getAlreadyCompletedMsg(player)` | `ctx.already_completed_html()` |

### Items, rewards, sounds

| Java | Rust | CT_0 semantics |
|---|---|---|
| `getQuestItemsCount(player, id)` | `ctx.quest_items_count(id)` | i64 |
| `getQuestItemsCount(player, a, b, …)` | `ctx.quest_items_count_sum(&[a, b])` | |
| `hasQuestItems(player, a, b, …)` | `ctx.has_quest_items(&[a, b])` | all of them |
| `hasAtLeastOneQuestItem(player, a, b)` | `ctx.has_at_least_one_quest_item(&[a, b])` | |
| `giveItems(player, id, n)` | `ctx.give_items(id, n)` | quest items × `QuestItemDropAmountMultiplier` |
| `giveItems(player, id, n, enchant)` | `ctx.give_items_enchanted(id, n, enchant)` | |
| `rewardItems(player, id, n)` | `ctx.reward_items(id, n)` | per-EtcItem-type quest reward rates |
| `giveAdena(player, n, true/false)` | `ctx.give_adena(n, true/false)` | `true` applies the adena reward rate |
| `takeItems(player, id, n)` / `-1` | `ctx.take_items(id, n)` / `ctx.take_items(id, -1)` | `-1` = all |
| `takeItems(player, n, a, b, …)` | `ctx.take_items_multi(n, &[a, b])` | |
| `giveItemRandomly(player, npc, id, amount, limit, chance, sound)` | `ctx.give_item_randomly(id, amount, limit, chance, sound)` | `npc` = `ctx.npc`. Returns true when `limit` is reached. `limit` 0 = unlimited. Plays ITEMGET, or MIDDLE at the limit, when `sound`. |
| `giveItemRandomly(player, npc, id, min, max, limit, chance, sound)` | `ctx.give_item_randomly_range(id, min, max, limit, chance, sound)` | |
| `addExpAndSp(player, xp, sp)` | `ctx.add_exp_and_sp(xp, sp)` | quest XP/SP rates |
| `playSound(player, QuestSound.ITEMSOUND_QUEST_ITEMGET)` / `qs.playSound(…)` | `ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET)` | every CT_0 `QuestSound` constant exists under its Java name |
| `player.getInventory().getPaperdollItemId(RHAND)` / `getActiveWeaponItem().getId()` | `ctx.equipped_weapon_id()` | 0 when bare-handed |
| `getEnchantLevel` of an owned item | `ctx.enchant_level_of(id)` | |
| `ItemData.getTemplate(id).getName()` | `ctx.item_name(id)` | |

### Randomness

All randomness goes through `ctx.roll*` so tests can force it (`world.force_roll(v)`, `world.force_rolls([..])`, consumed in call order).

| Java | Rust |
|---|---|
| `getRandom(n)` | `ctx.roll(n)` (0..n-1) |
| `getRandom(min, max)` | `ctx.roll_range(min, max)` (inclusive) |
| `getRandomBoolean()` | `ctx.roll_bool()` |
| `getRandomEntry(list)` | `LIST[ctx.roll(LIST.len() as i32) as usize]` |
| `Rnd.nextDouble()` | `ctx.world.roll_f64()` (forced roll / 1e6) |

### Player

| Java | Rust |
|---|---|
| `player.getLevel()` | `ctx.player_level()` |
| `player.getRace()` (`Race.ELF` …) | `ctx.player_race()` (CT_0 `Race` ordinal: HUMAN 0, ELF 1, DARK_ELF 2, ORC 3, DWARF 4) |
| `player.getPlayerClass()` / `getClassId()` `== PlayerClass.X` | `ctx.player_class_id() == X` (define `const X: i32 = <ordinal>;` with the Java name) |
| `player.getPlayerClass().level()` / `isInCategory(CategoryType.X)` | `ctx.is_in_category("X")` |
| `player.isMageClass()` | `ctx.is_mage_class()` |
| `player.isSubClassActive()` | `ctx.is_subclass_active()` |
| `player.isNoble()` | `ctx.is_noble()` |
| `player.isNewbie()` | `ctx.is_newbie()` (see the deviation note) |
| `player.getPkKills()` | `ctx.pk_kills()` |
| `player.getClan() != null` / `isClanLeader()` | `ctx.has_clan()` / `ctx.is_clan_leader()` |
| `getClanLeaderQuestState(player, npc)` | `ctx.clan_leader_quest_holder()` → `Option<oid>`, then `retarget` |
| `player.setPlayerClass(id)` | `ctx.set_class_id(id)` |
| `player.teleToLocation(x, y, z)` | `ctx.teleport_to(x, y, z)` |
| `player.getVariables().getInt(k, d)` / `.set(k, n)` / `.remove(k)` | `ctx.player_var_int(k, d)` / `ctx.set_player_var_int(k, n)` / `ctx.unset_player_var(k)` |
| `player.sendMessage(text)` | `ctx.send_message(text)` |
| `player.sendPacket(new SystemMessage(SystemMessageId.X))` | `ctx.send_sm(id)` |
| `player.broadcastPacket(new SocialAction(player.getObjectId(), n))` | `let p = ctx.player; ctx.broadcast_social_action(p, n);` |
| `addRadar(player, x, y, z)` / `removeRadar` / `clearRadar` | `ctx.add_radar(x, y, z)` / `ctx.clear_radar()` |
| `showQuestionMark(n)` / `playTutorialVoice(v)` / `showTutorialHTML` / `closeTutorialHtml` | `ctx.tutorial_show_question_mark(n)` / `ctx.play_tutorial_voice(v)` / `ctx.tutorial_show_html_file(f)` / `ctx.tutorial_close_html()` |
| `player.getSummon()` / `getPet()` / pet control item | `ctx.has_summon()` / `ctx.owner_servitor()` / `ctx.pet_control_object_id()` |
| `getSponsor()/getApprentice()` | see the chooser's `apprentice_online` in `game_loop/quests/dispatch.rs`. Add a helper if your quest needs it. |

### NPCs, spawns, chat

| Java | Rust |
|---|---|
| `npc.getId()` / `npc.getObjectId()` | `ctx.npc_id` / `ctx.npc` |
| `addSpawn(id, x, y, z, heading, randomOffset, despawnMs)` | `ctx.add_spawn(id, x, y, z, heading, random_offset, despawn_ms)` → `Option<oid>` |
| `addSpawn(id, npc /*or player*/, randomOffset, despawnMs)` | `ctx.add_spawn_at_object(id, oid, random_offset, despawn_ms)` |
| `addSpawn(…, isSummonSpawn = true)` / `npc.getSummonedNpcs()` | `ctx.add_spawn_summoned(…)` / `ctx.summoned_npc_count()` |
| `npc.deleteMe()` | `ctx.delete_npc()` (the ctx NPC) or `ctx.delete_npc_oid(oid)` |
| `npc.getAI().setIntention(MOVE_TO, loc)` / `setIntentionMoveTo` | `ctx.npc_move_to(oid, x, y, z)` |
| `npc.setRunning()` | `ctx.npc_set_running(oid)` |
| `addAttackDesire` / `setIntentionAttack(target)` / `addDamageHate` | `ctx.npc_attack(npc_oid, target_oid)` |
| `npc.getCurrentHp()` / `getMaxHp()` | `ctx.npc_current_hp(oid)` / `ctx.npc_max_hp(oid)` |
| `npc.isDead()` | `ctx.is_oid_dead(oid)` |
| `npc.getScriptValue()` / `setScriptValue(n)` / `isScriptValue(n)` | `ctx.npc_script_value()` / `ctx.set_npc_script_value(n)` / `== n` |
| `npc.getVariables().getInt(k)` / `.set(k, n)` | `ctx.npc_var_int(k)` / `ctx.set_npc_var_int(k, n)` |
| `npc.broadcastSay(ChatType.GENERAL / NPC_GENERAL, "text")`, `npc.broadcastPacket(new NpcSay(npc, ChatType.NPC_GENERAL, "text"))` | `ctx.npc_say_text("text")`. Both chat types are 0 in CT_0. Build the text with `format!` where Java concatenates `player.getName()`. |
| `other.broadcastPacket(new NpcSay(other, …, "text"))` (a spawned NPC) | `ctx.broadcast_npc_text(other_oid, "text")` |
| `npc.broadcastPacket(new MagicSkillUse(npc, player, skill, lvl, hitTime, 0))` | `ctx.cast_visual_at(npc_oid, player_oid, skill, lvl, hit_time)` |
| `npc.doCast(skill)` / `castSkill` | `ctx.npc_cast(…)` |
| `LocationUtil.checkIfInRange(PlayerConfig.ALT_PARTY_RANGE, npc, player, z)` | `ctx.in_party_range(oid, z)` |
| `checkIfInRange(range, npc, other, z)` | `ctx.in_range_of_npc(other, range, z)` |

### Party

The Java helpers return a `Player`/`QuestState`; the Rust ones return an oid.
Point the ctx at it before using quest/item helpers:

```rust
fn on_kill(&self, ctx: &mut QuestCtx) {
    // final QuestState qs = getRandomPartyMemberState(killer, 1, 3, npc);
    let Some(member) = ctx.random_party_member_state(1, 3) else { return; };
    if ctx.roll(1_000_000) < chance(ctx.npc_id) {
        ctx.retarget(member);            // qs.getPlayer()
        ctx.give_items(BRACELET, 1);
        // …
    }
}
```

| Java | Rust |
|---|---|
| `getRandomPartyMemberState(player, cond, playerChance, npc)` (`cond == -1` = any STARTED) | `ctx.random_party_member_state(cond, chance)` |
| `getRandomPartyMember(player, npc)` (anyone near the NPC, quest or not) | `ctx.random_party_member_near_npc()` |
| `getRandomPartyMember(player, "cond", "1")` / `(player, var, value)` | `ctx.random_party_member_var(var, value)` |
| `getRandomPartyMember(player, cond)` | `ctx.random_party_member_cond(cond)` |
| `getRandomPartyMemberState(player, State.STARTED)` | `ctx.random_party_member_with_state(state::STARTED)` |
| `getRandomPartyMember(player)` | `ctx.random_party_member_any()` |
| `executeForEachPlayer(player, npc, isSummon, party, cc)` + `actionForEachPlayer(p, npc, isSummon)` | `for oid in ctx.for_each_player_targets(party, cc) { let prev = ctx.retarget(oid); /* body of actionForEachPlayer, incl. its own range check */ ctx.retarget(prev); }` |

The quest's state is reached from the retargeted player: after
`ctx.retarget(m)`, `ctx.has_qs()` / `ctx.cond()` / `ctx.give_items` all
apply to `m`.

### Timers

| Java | Rust |
|---|---|
| `startScriptTimer("n", ms, npc, player)` | `ctx.start_script_timer("n", ms, npc_oid, player_oid, false)` |
| `startScriptTimer("n", ms, npc, player, true)` (repeating) | `ctx.start_script_timer("n", ms, npc_oid, player_oid, true)` |
| `startScriptTimer("n", initial, period, npc, player)` | `ctx.start_script_timer_periodic("n", initial, period, npc, player)` |
| `hasScriptTimer("n", npc, player)` | `ctx.has_script_timer("n", npc, player)` |
| `cancelScriptTimer("n", npc, player)` / `cancelScriptTimers("n")` | `ctx.cancel_script_timer("n", npc, player)` / `ctx.cancel_script_timers("n")` |
| `onTimerEvent(event, params, npc, player)` | `on_timer(ctx, name)`. `ctx.npc` / `ctx.player` are the bound oids (0 = null). |

As in CT_0: a timer with the same (name, npc, player) as a live one is not
started again; a timer bound to an NPC that is gone or a player who is
offline is dropped without firing. Use `null` → `0`. The old
`startQuestTimer` / `ctx.start_quest_timer` style (event delivered to
`on_event`) is Classic. CT_0 quests use script timers only.

### HTML

- Return the file name; the framework loads `<html_dir>/<file>` and fills
  `%objectId%` (the NPC) and `%playername%`.
- `getHtm(player, "x.htm").replace("%foo%", v)` →
  `ctx.get_htm("x.htm").replace("%foo%", &v)`, returned as is (it starts
  with `<html>` and is sent inline).
- `.html` vs `.htm`: return exactly what the Java returns. CT_0 ships both
  extensions in some folders.

## Patterns by quest shape

- **Talk chain / delivery** (Q001): `on_talk` branches per NPC on `cond`,
  items are swapped in `on_talk` or in `on_event` guarded by `cond` +
  `has_quest_items`.
- **Event-guarded crafting** (Q037): each step's button event re-checks
  `cond` and items. A failed guard still shows the page (Java returns
  `htmltext` after `break`).
- **Kill collection**: `on_kill` → solo `if !ctx.has_qs() || !ctx.is_started() { return; }`,
  or a party helper + `retarget`. Then the Java's drop logic, and
  `set_cond(n, true)` at the target count or `play_sound(ITEMGET)` below it.
- **Repeatable**: final `exit_quest(true, true)`. The state is deleted and
  the player can take the quest again.
- **Class-change "path" quests** (Q401): the quest only hands out the proof
  item, XP/SP, social action 3 and exits **repeatable** (`exitQuest(true, true)`).
  The class change itself is the village master script's. Gates use
  `player_class_id()` against `PlayerClass` ordinals and `player_level()`.
- **Script spawns + timers** (Q652): constructor spawns in `on_load`. Spawned
  NPCs whose behaviour lives in the quest get their ids in
  `talk_npcs`/`kill_npcs` etc. like Java. Despawn with `despawn_ms` or a timer.
- **Sagas** (Q070–Q100): one shared implementation. Port
  `AbstractSagaQuest.java` into the existing `scripts/saga.rs` (`SagaQuest`)
  and each `Q000NN_SagaOf*.java`'s data into `q000NN_saga_*.rs`'s `saga()`.
  The Classic `_SagaShared` html folder doesn't exist in CT_0: each saga has
  its own pages.

## Tests

Tests live in `crates/gameserver/src/game_loop/tests/quests_tests/`. Add one
file per batch (e.g. `ct0_batch2.rs`, declared in `quests_tests/mod.rs`) or
per area; start it with `use super::*;`. The CT_0 test kit at the top of
`quests_tests/mod.rs`:

| Helper | Does |
|---|---|
| `world_with_player(level) -> (World, Rx)` | quest world with the real datapack, player `PLAYER` (3001) on client 1 at (0,0,0) |
| `add_test_npc(&mut w, oid, npc_id, "Folk"/"Monster", level, x, y, z)` | place an NPC (use `NPC_OID`, `NPC_OID + 1`, …; within 250 of the player to be talked to) |
| `talk(&mut w, &mut rx, npc_oid, "QName") -> Option<html>` | the chooser link `npc_<oid>_Script QName` → `on_talk` |
| `event(&mut w, &mut rx, "QName", "x.htm") -> Option<html>` | a page button `Script QName x.htm` → `on_event` (NPC = last talked) |
| `page("QName", "x.htm", npc_oid) -> String` | the shipped file as the client receives it. Compare with `assert_eq!`. |
| `last_html(&pkts)` | last `NpcHtmlMessage` in drained packets |
| `seed_started(&mut w, player, "QName", cond)` | jump into a stage |
| `set_class(&mut w, class_id)`, `world.objects.get_component_mut::<Player>(&PLAYER).unwrap().level = n` | player setup |
| `add_quest_items(&mut w, &[(id, "name", is_quest_item)])` | register item templates the test world lacks. Do it for every item given or taken. |
| `inventory::add_inventory_item(&mut w, PLAYER, id, n)` | give items |
| `kill_mob(&mut w, oid, npc_id, level, roll)` | spawn + kill for `PLAYER`, forcing one roll |
| `mob_killer(first_oid, level, killer, x, y)` | closure for repeated kills |
| `add_test_npc` + `world.force_rolls([..])` + `npc::npc_do_die(&mut w, oid, killer)` | kill with several forced rolls |
| `make_party(&mut w, &[a, b], LootRule::FindersKeepers)`, `ingame_player(&mut w, client, oid, x, y, z)` | party setups |
| `quest_cond`, `quest_state`, `quest_started`, `quest_completed`, `quest_of(..).is_none()`, `quest_var_int`, `item_count` | assertions |
| `sound_names(&pkts)`, `sysmsg_text(p)` | sounds / messages sent |
| `advance_ticks(&mut w, n)` | run the scheduler (100 ms ticks) for timers |
| `quests::notify_load(&mut w)`, `npcs_of(&mut w, npc_id)` | `on_load` spawns |
| `equip_weapon_row(&mut w, PLAYER, item_id)` | put an item in the right hand |

Forced rolls are consumed in call order. The party pickers roll only when
there are party candidates (solo: no roll). `give_item_randomly` rolls the
chance (forced value / 1e6 vs `chance`), plus an amount roll only when
`min != max`.

What to test, per quest, at least:

1. The happy path to the reward: pages served (`assert_eq!` against `page(..)`),
   conds, items given/taken, and the final state (`quest_completed`, or the
   state gone when repeatable).
2. The gates: low level / wrong class / missing items → the refusal page,
   nothing changes.
3. Every drop's chance boundary for one mob (forced roll just under / at the
   threshold) and the cond change at the target count.
4. Anything special: party credit, timers (advance ticks), spawns,
   other-quest gates.

Look at `ct0_reference.rs` for one of each.

## Framework semantics (already in place; don't re-implement)

- **Quest link / chooser** (`dispatch.rs`, CT_0 `ScriptLink`): options are the
  NPC's talk quests the player already has a state for, plus its start
  quests. More than one → a chooser of `[<description> (In Progress)/(Done)]`
  links (`bypass npc_<oid>_Script <Name>`). Exactly one → straight into that
  quest's talk. None → the no-quest page. Talking to a quest is refused with
  a system message when the inventory is ≥ 90 % full or overweight, and with
  `fullquest.html` when the player already has 25 active quests and no state
  for this one. **`description()` is the chooser label, so always set it**
  (the Java `super(id, "…")` string).
- **Item rates**: `giveItems` multiplies only quest items, by
  `QuestItemDropAmountMultiplier` (Rates.ini). There is no quest drop *chance*
  rate in CT_0. `rewardItems` uses the `RateQuestReward*` per-type rates when
  `UseQuestRewardMultipliers` is on.
- **`exit_quest`** takes every registered quest item, deletes (repeatable)
  or completes the state, and updates the quest list. It does nothing unless
  STARTED (the FINISH sound still plays when asked), as in CT_0.

## Known deviations / open points

- `ctx.is_newbie()` is always true until the engine has the
  `characters.newbie` column (CT_0: first character on the account).
  Quests that give newbie rewards still cap them per character with player
  variables.
- The chooser lists quests in registry order with duplicates removed (CT_0
  iterates a `HashSet`, so its order is arbitrary anyway).
  `OrderQuestListByQuestId` sorts by id.
- Seven Signs is missing (Q505), and the CT_0 fishing tables aren't wired
  (Q426). See the inventory's engine table.
- Quest id 255 (Tutorial) is excluded from the chooser (`dispatch.rs`,
  `real`): the Classic `scripts/tutorial.rs` registers talk NPCs that CT_0's
  Q00255 does not. CT_0 has no such exclusion. Remove the `!= 255` when Q255
  is re-ported (batch 3).
