//! `QuestCtx` helpers for items and rewards: giving, taking, random drops and common steps
//! of quests.

use super::QuestCtx;
use super::add_quest_exp_and_sp;
use crate::data::item_data::ADENA_ID;
use crate::game_loop::character::inventory::count_of;
use crate::game_loop::character::inventory::give_item_with_earned_message;
use crate::game_loop::character::inventory::take_exactly;
use crate::game_loop::character::inventory::take_items;
use crate::game_loop::character::inventory::tell_items_are_gone;
use crate::model::inventory::Inventory;
use crate::network::server_packets;
use crate::network::server_packets::quest_sounds;
use tracing::warn;

impl<'w> QuestCtx<'w> {
    pub fn quest_items_count(&self, item_id: i32) -> i64 {
        self.world
            .objects
            .get_component::<Inventory>(&self.player)
            .map(|inv| inv.count_of(item_id))
            .unwrap_or(0)
    }

    /// Gives items without any rate, except that `QuestItemDropAmountMultiplier` applies to
    /// quest items. An unknown id gives nothing.
    pub fn give_items(&mut self, item_id: i32, count: i64) {
        self.give_items_enchanted(item_id, count, 0);
    }

    /// Like [`give_items`](Self::give_items), with an enchant level. Adena is never
    /// enchanted.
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

    /// Gives items as a quest reward, with the reward rates.
    ///
    /// Adena uses `RateQuestRewardAdena`. With `UseQuestRewardMultipliers` on, potions,
    /// scrolls, recipes and materials use the rate of their type, other EtcItems use
    /// `RateQuestReward`, and weapons and armor have no rate. With it off, everything uses
    /// `RateQuestReward`.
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
                    EtcItemType::ScrlEnchantWp
                    | EtcItemType::ScrlEnchantAm
                    | EtcItemType::Scroll => rates.rate_quest_reward_scroll,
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

    pub fn give_adena(&mut self, count: i64, apply_rates: bool) {
        if apply_rates {
            self.reward_items(ADENA_ID, count);
        } else {
            self.give_items(ADENA_ID, count);
        }
    }

    /// How much a champion monster raises the chance and the amount of a quest drop. Both
    /// are 1 for any other monster. Adena and ancient adena have their own settings.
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

    /// [`give_item_randomly_range`](Self::give_item_randomly_range) with a fixed amount.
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

    /// Gives a random amount of an item with a chance from 0 to 1, up to `limit`. A limit
    /// of 0 means no limit.
    ///
    /// `QuestItemDropAmountMultiplier` applies to the amount, and champion monsters raise
    /// both. Nothing is given if the inventory is full.
    ///
    /// Returns true if the limit is reached, before or after this drop. Without a limit it
    /// returns true after every drop.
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
                    crate::game_loop::stats::weight::slots_needed(
                        self.world,
                        self.player,
                        item_id,
                        1,
                    ),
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

    /// Whether the player has all of these items.
    pub fn has_quest_items(&self, item_ids: &[i32]) -> bool {
        item_ids.iter().all(|&id| self.quest_items_count(id) > 0)
    }

    pub fn has_at_least_one_quest_item(&self, item_ids: &[i32]) -> bool {
        item_ids.iter().any(|&id| self.quest_items_count(id) > 0)
    }

    pub fn quest_items_count_sum(&self, item_ids: &[i32]) -> i64 {
        item_ids.iter().map(|&id| self.quest_items_count(id)).sum()
    }

    pub fn take_items_multi(&mut self, count: i64, item_ids: &[i32]) {
        for &id in item_ids {
            self.take_items(id, count);
        }
    }

    /// The enchant level of the item, 0 if the player does not have it.
    pub fn enchant_level_of(&self, item_id: i32) -> i32 {
        self.item_enchant_level(item_id).unwrap_or(0)
    }

    /// Takes all if `count` is negative. Returns whether anything was taken.
    pub fn take_items(&mut self, item_id: i32, count: i64) -> bool {
        if self.simulated {
            return false;
        }
        let before = count_of(self.world, self.player, item_id);
        let is_taken = take_items(self.world, self.client_id, self.player, item_id, count);
        let taken = before - count_of(self.world, self.player, item_id);
        tell_items_are_gone(self.world, self.player, item_id, taken);
        is_taken
    }

    /// Takes exactly `count` items, or nothing if the player has fewer. Returns whether it
    /// was paid. A price of 0 counts as paid.
    ///
    /// [`take_items`](Self::take_items) would take whatever is there and still return true.
    pub fn take_exactly(&mut self, item_id: i32, count: i64) -> bool {
        if self.simulated {
            return false;
        }
        let is_paid = take_exactly(self.world, self.client_id, self.player, item_id, count);
        if is_paid {
            tell_items_are_gone(self.world, self.player, item_id, count);
        }
        is_paid
    }

    /// Quest XP and SP, multiplied by `RateQuestRewardXP` and `RateQuestRewardSP`.
    pub fn add_exp_and_sp(&mut self, exp: i64, sp: i64) {
        if self.simulated {
            return;
        }
        add_quest_exp_and_sp(self.world, self.player, exp, sp);
    }

    // Other helpers

    pub fn play_sound(&mut self, sound: &str) {
        let pkt = server_packets::play_sound(sound);
        self.send(pkt);
    }

    /// Shows a social action, such as the victory pose at the end of a class quest, only to
    /// the player.
    pub fn social_action(&mut self, action_id: i32) {
        let pkt = server_packets::social_action(self.player, action_id);
        self.send(pkt);
    }

    /// A random number from 0 to `bound - 1`. Tests can force it.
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

    /// Gives one item. When the player has exactly `target`, the quest moves to
    /// `next_cond`.
    ///
    /// The pickup sound plays for every item but the last, because
    /// [`set_cond`](Self::set_cond) plays its own sound. A player who already has more than
    /// `target`, for example from another quest, does not move on here.
    pub fn collect_toward(&mut self, item_id: i32, target: i64, next_cond: i32) {
        self.give_items(item_id, 1);
        if self.quest_items_count(item_id) == target {
            self.set_cond(next_cond, true);
        } else {
            self.play_sound(quest_sounds::ITEMGET);
        }
    }

    /// [`collect_toward`](Self::collect_toward), but only while the quest is at `cond`.
    pub fn collect_toward_on_cond(&mut self, cond: i32, item_id: i32, target: i64, next_cond: i32) {
        if !self.has_qs() || !self.is_cond(cond) {
            return;
        }
        self.collect_toward(item_id, target, next_cond);
    }

    /// Gives one item unless the player already has `target`. The quest moves to
    /// `next_cond` once the player has at least `target`.
    ///
    /// Unlike [`collect_toward`](Self::collect_toward), this also works if the player got
    /// too many from another quest.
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

    /// Gives an item of which the player needs only one, with the sound for progress.
    /// Returns false and does nothing if the player already has it, so that callers do not
    /// advance the quest twice.
    pub fn award_once(&mut self, item_id: i32) -> bool {
        if self.quest_items_count(item_id) > 0 {
            return false;
        }
        self.give_items(item_id, 1);
        self.play_sound(quest_sounds::MIDDLE);
        true
    }

    /// Exchanges one quest item for the next and moves the quest on. Returns false and does
    /// nothing if the player does not have the item.
    pub fn swap_quest_item(&mut self, take: i32, give: i32, next_cond: i32) -> bool {
        if self.quest_items_count(take) == 0 {
            return false;
        }
        self.take_items(take, 1);
        self.give_items(give, 1);
        self.set_cond(next_cond, true);
        true
    }

    /// Starts the quest and gives its first item, unless the player still has it from an
    /// earlier try. Returns whether the quest could be started.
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

    /// Gives the item that the table lists for the killed NPC, or `fallback` if the NPC is
    /// not in the table.
    pub fn give_table_drop(&mut self, table: &[(i32, i32)], fallback: i32) {
        let item = table
            .iter()
            .find(|(id, _)| *id == self.npc_id)
            .map_or(fallback, |(_, item)| *item);
        self.give_items(item, 1);
        self.play_sound(quest_sounds::ITEMGET);
    }

    /// Returns the page to show if the player's level is not between `min` and `max`, both
    /// included.
    pub fn cond_level(&self, min: i32, max: i32, html: &str) -> Option<String> {
        let level = self.player_level();
        (level < min || level > max).then(|| html.to_string())
    }
}
