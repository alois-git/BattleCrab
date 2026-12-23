//! `QuestCtx` item and reward primitives (`AbstractScript` ports): give,
//! take, drop-rate rolls, and the quest-flow combinators built on them.

use super::QuestCtx;
use super::add_quest_exp_and_sp;
use crate::data::item_data::ADENA_ID;
use crate::game_loop::character::inventory::give_item_with_earned_message;
use crate::game_loop::character::inventory::take_exactly;
use crate::game_loop::character::inventory::take_items;
use crate::model::inventory::Inventory;
use crate::network::server_packets;
use crate::network::server_packets::quest_sounds;
use tracing::warn;

impl<'w> QuestCtx<'w> {
    // --- item / reward primitives (AbstractScript ports) ------------------

    /// `getQuestItemsCount`.
    pub fn quest_items_count(&self, item_id: i32) -> i64 {
        self.world
            .objects
            .get_component::<Inventory>(&self.player)
            .map(|inv| inv.count_of(item_id))
            .unwrap_or(0)
    }

    /// CT_0 `Quest.giveItems(player, id, count)` — no rate, except that a
    /// **quest item** is scaled by `QuestItemDropAmountMultiplier` (truncated
    /// like Java's `(int)` cast). Unknown ids give nothing (Java returns on a
    /// null template).
    pub fn give_items(&mut self, item_id: i32, count: i64) {
        self.give_items_enchanted(item_id, count, 0);
    }

    /// CT_0 `Quest.giveItems(player, id, count, enchantLevel)` — the enchant
    /// is stamped on the created item unless it is adena.
    pub fn give_items_enchanted(&mut self, item_id: i32, count: i64, enchant: i32) {
        if self.simulated || count <= 0 {
            return;
        }
        let Some(template) = self.world.data.item_data.get(item_id) else {
            warn!("Invalid ItemId ({item_id}) requested by quest give_items");
            return;
        };
        let count = if template.is_quest_item {
            (count as f64 * self.world.cfg.rates.quest_item_drop_amount_multiplier) as i64
        } else {
            count
        };
        if count <= 0 {
            return;
        }
        let enchant = if item_id == ADENA_ID { 0 } else { enchant };
        crate::game_loop::character::inventory::give_item_with_earned_message_enchanted(
            self.world,
            self.client_id,
            self.player,
            item_id,
            count,
            enchant,
        );
    }

    /// CT_0 `Quest.rewardItems(player, id, count)` — the turn-in variant with
    /// the reward rates: adena × `RateQuestRewardAdena`; otherwise, with
    /// `UseQuestRewardMultipliers` on, an EtcItem is scaled by its type's rate
    /// (potion / scroll / recipe / material, else `RateQuestReward`) and a
    /// non-Etc item is **not** scaled at all; with it off, × `RateQuestReward`.
    pub fn reward_items(&mut self, item_id: i32, count: i64) {
        use crate::data::item_data::kinds::{EtcItemType, ItemKind};
        if self.simulated || count <= 0 {
            return;
        }
        let Some(template) = self.world.data.item_data.get(item_id) else {
            return;
        };
        let rates = &self.world.cfg.rates;
        let rate = if item_id == ADENA_ID {
            rates.rate_quest_reward_adena
        } else if rates.use_quest_reward_multipliers {
            if template.kind == ItemKind::Etc {
                match template.etc_item_type {
                    EtcItemType::Potion => rates.rate_quest_reward_potion,
                    EtcItemType::ScrlEnchantWp | EtcItemType::ScrlEnchantAm | EtcItemType::Scroll => {
                        rates.rate_quest_reward_scroll
                    }
                    EtcItemType::Recipe => rates.rate_quest_reward_recipe,
                    EtcItemType::Material => rates.rate_quest_reward_material,
                    _ => rates.rate_quest_reward,
                }
            } else {
                1.0
            }
        } else {
            rates.rate_quest_reward
        };
        let count = (count as f64 * rate) as i64;
        if count <= 0 {
            return;
        }
        give_item_with_earned_message(self.world, self.client_id, self.player, item_id, count);
    }

    /// `Config.RATE_QUEST_DROP` — Classic only (CT_0 has no quest drop-chance
    /// rate). Kept for the Classic scripts still awaiting their CT_0 port;
    /// CT_0 ports must not call it.
    pub fn rate_quest_drop(&self) -> f64 {
        self.world.cfg.rates.rate_quest_drop
    }

    /// CT_0 `Quest.giveAdena(player, count, applyRates)`.
    pub fn give_adena(&mut self, count: i64, apply_rates: bool) {
        if apply_rates {
            self.reward_items(ADENA_ID, count);
        } else {
            self.give_items(ADENA_ID, count);
        }
    }

    /// The champion arm of `giveItemRandomly` as a `(chance multiplier, amount
    /// multiplier)` pair — `(1.0, 1.0)` whenever the notifying NPC is absent,
    /// is not a champion, or the master gate is off. Adena and ancient adena
    /// take the `ADENAS_` pair, everything else the plain one.
    fn champion_quest_drop_mods(&self, item_id: i32) -> (f64, f64) {
        const ANCIENT_ADENA_ID: i32 = 5575;
        let cfg = &self.world.cfg.champion;
        let is_champion = cfg.enable
            && self
                .world
                .objects
                .get_component::<crate::model::npc::Npc>(&self.npc)
                .is_some_and(|n| n.champion);
        if !is_champion {
            return (1.0, 1.0);
        }
        if item_id == ADENA_ID || item_id == ANCIENT_ADENA_ID {
            (cfg.adenas_rewards_chance, cfg.adenas_rewards_amount)
        } else {
            (cfg.rewards_chance, cfg.rewards_amount)
        }
    }

    /// CT_0 `Quest.giveItemRandomly(player, npc, id, amount, limit, chance,
    /// playSound)` — see [`give_item_randomly_range`](Self::give_item_randomly_range).
    pub fn give_item_randomly(
        &mut self,
        item_id: i32,
        amount: i64,
        limit: i64,
        chance: f64,
        play_sound: bool,
    ) -> bool {
        self.give_item_randomly_range(item_id, amount, amount, limit, chance, play_sound)
    }

    /// CT_0 `Quest.giveItemRandomly(player, npc, id, min, max, limit, chance,
    /// playSound)`; the in-context NPC is Java's `npc` (champion bonus).
    ///
    /// - returns `true` at once when `limit > 0` is already reached;
    /// - amounts × `QuestItemDropAmountMultiplier` (truncated), **no** chance
    ///   rate (CT_0 has no `RateQuestDrop`); champion NPCs scale both;
    /// - `Rnd.nextDouble() <= chance` (forced by `world.force_roll`), and the
    ///   inventory must have room for the item;
    /// - capped at `limit`; reaching it plays `MIDDLE` and returns `true`,
    ///   otherwise `ITEMGET` and returns `limit <= 0`.
    pub fn give_item_randomly_range(
        &mut self,
        item_id: i32,
        min_amount: i64,
        max_amount: i64,
        limit: i64,
        chance: f64,
        play_sound: bool,
    ) -> bool {
        if self.simulated {
            return false;
        }
        let current = self.quest_items_count(item_id);
        if limit > 0 && current >= limit {
            return true;
        }
        let mult = self.world.cfg.rates.quest_item_drop_amount_multiplier;
        let mut min = (min_amount as f64 * mult) as i64;
        let mut max = (max_amount as f64 * mult) as i64;
        let (champ_chance, champ_amount) = self.champion_quest_drop_mods(item_id);
        let chance = chance * champ_chance;
        min = (min as f64 * champ_amount) as i64;
        max = (max as f64 * champ_amount) as i64;
        let mut amount = if min == max {
            min
        } else {
            min + i64::from(self.world.roll((max - min + 1) as i32))
        };
        let random = self.world.roll_f64();
        let has_room = self.world.data.item_data.get(item_id).is_none_or(|t| {
            t.is_quest_item
                || crate::game_loop::stats::weight::validate_capacity(
                    self.world,
                    self.player,
                    crate::game_loop::stats::weight::slots_needed(self.world, self.player, item_id, 1),
                )
        });
        if chance >= random && amount > 0 && has_room {
            if limit > 0 && current + amount > limit {
                amount = limit - current;
            }
            give_item_with_earned_message(self.world, self.client_id, self.player, item_id, amount);
            if current + amount == limit {
                if play_sound {
                    self.play_sound(quest_sounds::MIDDLE);
                }
                return true;
            }
            if play_sound {
                self.play_sound(quest_sounds::ITEMGET);
            }
            return limit <= 0;
        }
        false
    }

    /// CT_0 `Quest.hasQuestItems(player, ids...)` — holds **every** id.
    pub fn has_quest_items(&self, item_ids: &[i32]) -> bool {
        item_ids.iter().all(|&id| self.quest_items_count(id) > 0)
    }

    /// CT_0 `Quest.hasAtLeastOneQuestItem(player, ids...)`.
    pub fn has_at_least_one_quest_item(&self, item_ids: &[i32]) -> bool {
        item_ids.iter().any(|&id| self.quest_items_count(id) > 0)
    }

    /// CT_0 `Quest.getQuestItemsCount(player, ids...)` — the sum.
    pub fn quest_items_count_sum(&self, item_ids: &[i32]) -> i64 {
        item_ids.iter().map(|&id| self.quest_items_count(id)).sum()
    }

    /// CT_0 `Quest.takeItems(player, amount, ids...)` (negative = all).
    pub fn take_items_multi(&mut self, count: i64, item_ids: &[i32]) {
        for &id in item_ids {
            self.take_items(id, count);
        }
    }

    /// CT_0 `Quest.getEnchantLevel(player, itemId)` — 0 when not held.
    pub fn enchant_level_of(&self, item_id: i32) -> i32 {
        self.item_enchant_level(item_id).unwrap_or(0)
    }

    /// `AbstractScript.takeItems` (negative count = all). Returns whether
    /// anything was taken.
    pub fn take_items(&mut self, item_id: i32, count: i64) -> bool {
        if self.simulated {
            return false;
        }
        take_items(self.world, self.client_id, self.player, item_id, count)
    }

    /// A payment: takes exactly `count` of `item_id`, or nothing when the
    /// player holds fewer (a zero price is paid). CT_0 scripts write it as
    /// `if (getQuestItemsCount(…) >= cost) takeItems(…)`, because
    /// [`take_items`](Self::take_items) takes whatever is there and still
    /// returns true.
    pub fn take_exactly(&mut self, item_id: i32, count: i64) -> bool {
        if self.simulated {
            return false;
        }
        take_exactly(self.world, self.client_id, self.player, item_id, count)
    }

    /// `AbstractScript.addExpAndSp` — quest XP/SP with the
    /// `RateQuestRewardXP/SP` multipliers.
    pub fn add_exp_and_sp(&mut self, exp: i64, sp: i64) {
        if self.simulated {
            return;
        }
        add_quest_exp_and_sp(self.world, self.player, exp, sp);
    }

    // --- misc --------------------------------------------------------------

    pub fn play_sound(&mut self, sound: &str) {
        let pkt = server_packets::play_sound(sound);
        self.send(pkt);
    }

    /// `player.sendPacket(new SocialAction(player.getObjectId(), id))` — the
    /// victory animation the class-path quests play on completion. Java uses
    /// `sendPacket`, not a broadcast, so only the player sees it.
    pub fn social_action(&mut self, action_id: i32) {
        let pkt = server_packets::social_action(self.player, action_id);
        self.send(pkt);
    }

    /// `Rnd.get(bound)` through the world RNG (test-forceable).
    pub fn roll(&self, bound: i32) -> i32 {
        self.world.roll(bound)
    }

    pub fn player_level(&self) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .map(|p| p.level)
            .unwrap_or(0)
    }

    /// Hand over one `item_id` and advance to `next_cond` once `target` of them
    /// have been collected — the body of every "kill things until you have N"
    /// quest's `onKill`.
    ///
    /// The sound is the tell that this is one pattern rather than a dozen
    /// similar ones: `ITEMGET` plays on every drop **except** the last, because
    /// [`set_cond`](Self::set_cond) plays `MIDDLE` itself and Java never stacks
    /// the two. A hand-written copy that plays `ITEMGET` unconditionally is
    /// audibly wrong at exactly one moment per quest, which is precisely the
    /// kind of thing that survives review.
    ///
    /// The `==` is Java's, not a `>=`: an inventory already over the target
    /// (a second quest that shares the item, a GM `//give`) does not advance
    /// the condition here.
    pub fn collect_toward(&mut self, item_id: i32, target: i64, next_cond: i32) {
        self.give_items(item_id, 1);
        if self.quest_items_count(item_id) == target {
            self.set_cond(next_cond, true);
        } else {
            self.play_sound(quest_sounds::ITEMGET);
        }
    }

    /// [`collect_toward`](Self::collect_toward) behind the guard every farming
    /// `onKill` opens with: a live state sitting on exactly `cond`. The whole
    /// body of the Pet Ticket trio's (42/43/44) `onKill`, where the item id is
    /// the only thing that differs between them.
    pub fn collect_toward_on_cond(&mut self, cond: i32, item_id: i32, target: i64, next_cond: i32) {
        if !self.has_qs() || !self.is_cond(cond) {
            return;
        }
        self.collect_toward(item_id, target, next_cond);
    }

    /// [`collect_toward`](Self::collect_toward) with a cap: nothing is handed
    /// over once the player already holds `target`, and the condition advances
    /// on `>=` rather than `==`.
    ///
    /// The two differences travel together, which is why this is a separate
    /// method rather than a flag. Java writes these quests with the cap test in
    /// the `onKill` guard itself; that makes an exact `==` the wrong
    /// comparison, because a player who arrived over the target — a shared drop
    /// from another quest — would never see the count *land* on it.
    pub fn collect_capped(&mut self, item_id: i32, target: i64, next_cond: i32) {
        if self.quest_items_count(item_id) >= target {
            return;
        }
        self.give_items(item_id, 1);
        if self.quest_items_count(item_id) >= target {
            self.set_cond(next_cond, true);
        } else {
            self.play_sound(quest_sounds::ITEMGET);
        }
    }

    /// The one-shot drop the trial/testimony chains hang their set-collection
    /// legs off: `if (!hasQuestItems(player, item)) { giveItems(item, 1);
    /// playSound(MIDDLE); }`. A single copy is ever owed, so a second kill of
    /// the same named monster hands out nothing and stays silent.
    ///
    /// The sound is `MIDDLE`, not `ITEMGET`, precisely because there is no
    /// count to tick towards — every drop of a one-shot item *is* the
    /// milestone. Returns whether the item was newly awarded, which is what the
    /// set legs test before advancing their condition: a re-kill must not
    /// re-fire `setCond`.
    pub fn award_once(&mut self, item_id: i32) -> bool {
        if self.quest_items_count(item_id) > 0 {
            return false;
        }
        self.give_items(item_id, 1);
        self.play_sound(quest_sounds::MIDDLE);
        true
    }

    /// The stock hand-in: give up one quest item for the next one and advance
    /// the condition, but only if the player is actually holding it.
    ///
    /// Returns whether the swap happened — the page named by the bypass is the
    /// answer only then, which is Java's "fall through to `null`" for a player
    /// who clicked a link for an item they no longer have.
    pub fn swap_quest_item(&mut self, take: i32, give: i32, next_cond: i32) -> bool {
        if self.quest_items_count(take) == 0 {
            return false;
        }
        self.take_items(take, 1);
        self.give_items(give, 1);
        self.set_cond(next_cond, true);
        true
    }

    /// The trial/testimony `"ACCEPT"` body: start the quest and hand over its
    /// starting letter/sigil, with `MIDDLE` on top of the `ACCEPT` sound
    /// [`start_quest`](Self::start_quest) already played — both sounds, in that
    /// order, as Java's accept blocks do.
    ///
    /// The "only if they don't already hold it" guard is Java's own: an item
    /// left over from an earlier run of the quest is not doubled.
    ///
    /// Returns whether the quest was CREATED, i.e. whether anything happened —
    /// the accept page is only the answer when it was.
    pub fn accept_with_item(&mut self, item_id: i32) -> bool {
        if !self.is_created() {
            return false;
        }
        self.start_quest();
        if self.quest_items_count(item_id) == 0 {
            self.give_items(item_id, 1);
        }
        self.play_sound(quest_sounds::MIDDLE);
        true
    }

    /// Give one of whatever a `(npc_id, item_id)` table yields for the NPC that
    /// just died, then play the pickup sound.
    ///
    /// `fallback` is Java's `else` branch: these quests register more kill
    /// targets than they tabulate drops for, and every untabled one yields the
    /// quest's staple item.
    pub fn give_table_drop(&mut self, table: &[(i32, i32)], fallback: i32) {
        let item = table
            .iter()
            .find(|(id, _)| *id == self.npc_id)
            .map_or(fallback, |(_, item)| *item);
        self.give_items(item, 1);
        self.play_sound(quest_sounds::ITEMGET);
    }

    /// Java `addCondLevel(min, max, html)` — a two-sided level gate, shaped as
    /// the `Some(html)` a `start_condition_html` returns when the gate refuses.
    ///
    /// Both bounds are inclusive, matching Java.
    pub fn cond_level(&self, min: i32, max: i32, html: &str) -> Option<String> {
        let level = self.player_level();
        (level < min || level > max).then(|| html.to_string())
    }
}
