//! What happens when a creature dies: the corpse, the rewards, the losses, and the way back
//! to life.
//!
//! - `rewards`: XP and SP shares, drops and spoil.
//! - `item_drop`: what a dead player leaves on the ground.
//! - `progression`: gaining and losing XP and SP, level changes and the skills that come
//!   with them.
//! - `player_death`: the death of a player and the XP penalty.
//! - `restart`: the choice where to return, and teleports in general.
//! - `resurrect`: resurrection by another player.

pub(crate) mod charm_of_courage;
pub(crate) mod death_penalty;
mod item_drop;
mod player_death;
mod progression;
pub(crate) mod restart;
mod resurrect;
mod rewards;

#[cfg(test)]
pub(crate) use player_death::apply_death_exp_penalty_ex;

#[cfg(test)]
pub(crate) use player_death::stop_effects_on_death_for_test;
pub(crate) use player_death::{apply_death_exp_penalty, is_lucky, player_do_die};

#[cfg(test)]
pub(crate) use progression::check_player_skills;
pub(crate) use progression::{
    add_exp_and_sp, cap_level, give_all_available_skills, level_for_exp,
    maybe_skill_remove_on_delevel, overhit_bonus, remove_exp_and_sp, reward_skill_grants,
    reward_skills, set_level,
};
pub(crate) use restart::{
    TELEPORT_WATCHDOG_PERIOD, die_options, handle_appearing, handle_request_restart_point,
    teleport_player, teleport_player_scattered, teleport_player_within, teleport_to_object,
    teleport_to_town, teleport_watchdog_tick,
};
#[cfg(test)]
pub(crate) use resurrect::do_revive_with;

pub(crate) use resurrect::{
    do_revive, handle_revive_answer, revive_request, siege_resurrection_refusal,
};

#[cfg(test)]
pub(crate) use rewards::{PremiumDropRate, premium_drop_mult};

#[cfg(test)]
pub(crate) use item_drop::drop_player_items;
#[cfg(test)]
pub(crate) use rewards::{
    auto_loots_for_test, chest_drop_template_for_test, roll_champion_drops_for_test,
    roll_drops_for_test, roll_spoil_drops_for_test,
};
pub(crate) use rewards::{calculate_rewards, give_item, is_herb};
