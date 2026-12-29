//! Small functions that many handlers share. Only functions of the modules below are
//! exported here.

mod html;
mod lookup;
mod send;
mod vitals;

#[cfg(test)]
pub(crate) use html::allow_html_action_for_test;
pub(crate) use html::{
    record_html_actions, send_item_html, send_npc_html, send_npc_html_to_player,
    send_npc_html_unvalidated, send_tutorial_close, send_tutorial_html, validate_html_action,
};
pub(crate) use lookup::{
    class_level, client_for_player, format_amount, instance_of, is_gm, is_playable, level_of,
    maybe_object_name, nth_arg, object_name, player, player_name, player_name_or_empty, player_of,
    player_race, player_race_or_human, player_var, player_var_int, reuses_mut, set_player_var,
    set_player_var_int, unset_player_var, update_admin_flags,
};
pub(crate) use send::{
    announce_to_all_online, disconnect_player, kick_client, send_action_failed,
    send_etc_status_update, send_message, send_message_to_player, send_sm_and_action_failed,
    send_sm_bare_to_client, send_sm_bare_to_player, send_sm_to_client, send_sm_to_player,
    send_to_client, send_to_player, skill_list_packet,
};
pub(crate) use vitals::{
    absorb_into_hp, hp_fraction, hp_pair, in_zone, is_dead, is_friend, recalculate_player_stats,
    recalculate_player_stats_and_vitals, restore_hp_mp, spend_mp, stat_add, stat_mul, stat_value,
    vitals_pair,
};
