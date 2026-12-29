//! The compiled-in scripts — the Rust counterpart of
//! `dist/game/data/scripts/**.java` (which Java compiles at boot; here each
//! script is a module registering a `QuestScript` trait object in
//! [`build_registry`]). Framework in `game_loop/quests.rs`; this module is
//! only the content.
//!
//! `collapsible_match` is allowed tree-wide: quest ports mirror CT_0's
//! `case X: if (guard) { … } break;` one-to-one (a match arm holding an
//! `if`), which keeps them diffable against the Java.
#![allow(clippy::collapsible_match)]


/// The 90 village masters that the clan and alliance dialogs both attach to —
/// Java's identical `NPCS` array in `ClanMaster` and `AllianceMaster`.
///
/// One list, because it is one fact: these are *the village masters*. Both
/// scripts serve every one of them from a single page set numbered against a
/// virtual npc id (`9000-NN` / `9001-NN`), so a master present in one list and
/// absent from the other would answer one dialog and silently ignore the other.
pub(crate) const VILLAGE_MASTERS: [i32; 90] = [
    30026, 30031, 30037, 30066, 30070, 30109, 30115, 30120, 30154, 30174, //
    30175, 30176, 30187, 30191, 30195, 30288, 30289, 30290, 30297, 30358, //
    30373, 30462, 30474, 30498, 30499, 30500, 30503, 30504, 30505, 30508, //
    30511, 30512, 30513, 30520, 30525, 30565, 30594, 30595, 30676, 30677, //
    30681, 30685, 30687, 30689, 30694, 30699, 30704, 30845, 30847, 30849, //
    30854, 30857, 30862, 30865, 30894, 30897, 30900, 30905, 30910, 30913, //
    31269, 31272, 31276, 31279, 31285, 31288, 31314, 31317, 31321, 31324, //
    31326, 31328, 31331, 31334, 31336, 31755, 31958, 31961, 31965, 31968, //
    31974, 31977, 31996, 32092, 32093, 32094, 32095, 32096, 32097, 32098,
];
pub mod alliance_master;
pub mod antharas;
pub mod baby_pets;
pub mod baium;
pub mod castle_chamberlain;
mod castle_court_magician;
mod castle_services;
mod cave_maiden;
pub mod clan_hall_auctioneer;
pub mod clan_hall_door_manager;
pub mod clan_hall_manager;
pub mod clan_master;
pub mod class_master;
mod den_of_evil;
pub(crate) mod core_boss;
pub(crate) mod dr_chaos;
pub(crate) mod orfen;
pub(crate) mod queen_ant;
pub(crate) mod zaken;
mod elroki_teleporters;
pub mod feedable_beasts;
mod forge_of_the_gods;
pub mod four_sepulchers;
pub mod frintezza;
mod frozen_labyrinth;
mod healer_trainer;
mod manor_manager;
mod rafforty;
mod rooney;
mod conquerable_halls;
mod rainbow_springs_chateau;
mod siege_guards;
mod andreas_van_halter;
mod imperial_tomb_rooms;
mod ice_queens_castle;
mod monastery_of_silence;
mod venom;
mod vervato;
mod hot_springs;
mod misc_npcs;
mod mob_behaviours;
pub mod monument_of_heroes;
pub mod abercrombie;
pub mod area_ais;
pub mod area_spawn_ais;
pub mod asamah;
pub mod chests;
pub mod clan_trader;
pub mod cruma_tower;
pub mod dorian;
pub mod guild_master;
pub mod kier;
pub mod monster_ais;
pub mod oracle_teleport;
mod cabale_buffer;
pub(crate) mod npc_buffers;
mod turek_orcs;
mod gatekeeper_spirit;
mod hunting_grounds_teleport;
mod seven_signs_dungeon_guard;
pub mod selina;
pub mod town_pets;
pub mod varka_ketra;
pub mod village_master;
pub mod newbie_helper;
pub mod newbie_travel_token;
pub mod nobless_master;
pub mod npc_location_info;
pub mod oly_buffer;
mod pagan_keys;
mod pagan_teleporters;
mod plains_of_dion;
pub mod primeval_isle;
mod pytan;
pub mod q00001_letters_of_love;
pub mod q00002_what_women_want;
pub mod q00003_will_the_seal_be_broken;
pub mod q00004_long_live_the_paagrio_lord;
pub mod q00005_miners_favor;
pub mod q00006_step_into_the_future;
pub mod q00007_a_trip_begins;
pub mod q00008_an_adventure_begins;
pub mod q00009_into_the_city_of_humans;
pub mod q00010_into_the_world;
pub mod q00011_secret_meeting_with_ketra_orcs;
pub mod q00012_secret_meeting_with_varka_silenos;
pub mod q00013_parcel_delivery;
pub mod q00014_whereabouts_of_the_archaeologist;
pub mod q00015_sweet_whispers;
pub mod q00016_the_coming_darkness;
pub mod q00017_light_and_darkness;
pub mod q00018_meeting_with_the_golden_ram;
pub mod q00019_go_to_the_pastureland;
pub mod q00020_bring_up_with_love;
pub mod q00021_hidden_truth;
pub mod q00022_tragedy_in_von_hellmann_forest;
pub mod q00023_lidias_heart;
pub mod q00024_inhabitants_of_the_forest_of_the_dead;
pub mod q00025_hiding_behind_the_truth;
pub mod q00027_chest_caught_with_a_bait_of_wind;
pub mod q00028_chest_caught_with_a_bait_of_icy_air;
pub mod q00029_chest_caught_with_a_bait_of_earth;
pub mod q00030_chest_caught_with_a_bait_of_fire;
pub mod q00031_secret_buried_in_the_swamp;
pub mod q00032_an_obvious_lie;
pub mod q00033_make_a_pair_of_dress_shoes;
pub mod q00034_in_search_of_cloth;
pub mod q00035_find_glittering_jewelry;
pub mod q00036_make_a_sewing_kit;
pub mod q00037_make_formal_wear;
pub mod q00038_dragon_fangs;
pub mod q00039_red_eyed_invaders;
pub mod q00042_help_the_uncle;
pub mod q00043_help_the_sister;
pub mod q00044_help_the_son;
pub mod q00045_to_talking_island;
pub mod q00046_once_more_in_the_arms_of_the_mother_tree;
pub mod q00047_into_the_dark_elven_forest;
pub mod q00048_to_the_immortal_plateau;
pub mod q00049_the_road_home;
pub mod q00050_lanoscos_special_bait;
pub mod q00051_o_fulles_special_bait;
pub mod q00052_willies_special_bait;
pub mod q00053_linnaeus_special_bait;
pub mod q00070_saga_of_the_phoenix_knight;
pub mod q00071_saga_of_evas_templar;
pub mod q00072_saga_of_the_sword_muse;
pub mod q00073_saga_of_the_duelist;
pub mod q00074_saga_of_the_dreadnought;
pub mod q00075_saga_of_the_titan;
pub mod q00076_saga_of_the_grand_khavatari;
pub mod q00077_saga_of_the_dominator;
pub mod q00078_saga_of_the_doomcryer;
pub mod q00079_saga_of_the_adventurer;
pub mod q00080_saga_of_the_wind_rider;
pub mod q00081_saga_of_the_ghost_hunter;
pub mod q00082_saga_of_the_sagittarius;
pub mod q00083_saga_of_the_moonlight_sentinel;
pub mod q00084_saga_of_the_ghost_sentinel;
pub mod q00085_saga_of_the_cardinal;
pub mod q00086_saga_of_the_hierophant;
pub mod q00087_saga_of_evas_saint;
pub mod q00088_saga_of_the_archmage;
pub mod q00089_saga_of_the_mystic_muse;
pub mod q00090_saga_of_the_storm_screamer;
pub mod q00091_saga_of_the_arcana_lord;
pub mod q00092_saga_of_the_elemental_master;
pub mod q00093_saga_of_the_spectral_master;
pub mod q00094_saga_of_the_soultaker;
pub mod q00095_saga_of_the_hell_knight;
pub mod q00096_saga_of_the_spectral_dancer;
pub mod q00097_saga_of_the_shillien_templar;
pub mod q00098_saga_of_the_shillien_saint;
pub mod q00099_saga_of_the_fortune_seeker;
pub mod q00100_saga_of_the_maestro;
pub mod q00101_sword_of_solidarity;
pub mod q00102_sea_of_spores_fever;
pub mod q00103_spirit_of_craftsman;
pub mod q00104_spirit_of_mirrors;
pub mod q00105_skirmish_with_orcs;
pub mod q00106_forgotten_truth;
pub mod q00107_merciless_punishment;
pub mod q00108_jumble_tumble_diamond_fuss;
pub mod q00109_in_search_of_the_nest;
pub mod q00110_to_the_primeval_isle;
pub mod q00111_elrokian_hunters_proof;
pub mod q00112_walk_of_fate;
pub mod q00113_status_of_the_beacon_tower;
pub mod q00114_resurrection_of_an_old_manager;
pub mod q00115_the_other_side_of_truth;
pub mod q00116_beyond_the_hills_of_winter;
pub mod q00117_the_ocean_of_distant_stars;
pub mod q00118_to_lead_and_be_led;
pub mod q00119_last_imperial_prince;
pub mod q00120_pavels_last_research;
pub mod q00121_pavel_the_giant;
pub mod q00122_ominous_news;
pub mod q00123_the_leader_and_the_follower;
pub mod q00124_meeting_the_elroki;
pub mod q00125_the_name_of_evil_1;
pub mod q00126_the_name_of_evil_2;
pub mod q00127_kamael_a_window_to_the_future;
pub mod q00151_cure_for_fever;
pub mod q00152_shards_of_golem;
pub mod q00153_deliver_goods;
pub mod q00154_sacrifice_to_the_sea;
pub mod q00155_find_sir_windawood;
pub mod q00156_millennium_love;
pub mod q00157_recover_smuggled_goods;
pub mod q00158_seed_of_evil;
pub mod q00159_protect_the_water_source;
pub mod q00160_nerupas_request;
pub mod q00161_fruit_of_the_mother_tree;
pub mod q00162_curse_of_the_underground_fortress;
pub mod q00163_legacy_of_the_poet;
pub mod q00164_blood_fiend;
pub mod q00165_shilens_hunt;
pub mod q00166_mass_of_darkness;
pub mod q00167_dwarven_kinship;
pub mod q00168_deliver_supplies;
pub mod q00169_offspring_of_nightmares;
pub mod q00170_dangerous_seduction;
pub mod q00171_acts_of_evil;
pub mod q00211_trial_of_the_challenger;
pub mod q00212_trial_of_duty;
pub mod q00213_trial_of_the_seeker;
pub mod q00214_trial_of_the_scholar;
pub mod q00215_trial_of_the_pilgrim;
pub mod q00216_trial_of_the_guildsman;
pub mod q00217_testimony_of_trust;
pub mod q00218_testimony_of_life;
pub mod q00219_testimony_of_fate;
pub mod q00220_testimony_of_glory;
pub mod q00221_testimony_of_prosperity;
pub mod q00222_test_of_the_duelist;
pub mod q00223_test_of_the_champion;
pub mod q00224_test_of_sagittarius;
pub mod q00225_test_of_the_searcher;
pub mod q00226_test_of_the_healer;
pub mod q00227_test_of_the_reformer;
pub mod q00228_test_of_magus;
pub mod q00229_test_of_witchcraft;
pub mod q00230_test_of_the_summoner;
pub mod q00231_test_of_the_maestro;
pub mod q00232_test_of_the_lord;
pub mod q00233_test_of_the_war_spirit;
pub mod q00234_fates_whisper;
pub mod q00235_mimirs_elixir;
pub mod q00241_possessor_of_a_precious_soul_1;
pub mod q00242_possessor_of_a_precious_soul_2;
pub mod q00246_possessor_of_a_precious_soul_3;
pub mod q00247_possessor_of_a_precious_soul_4;
pub mod q00257_the_guard_is_busy;
pub mod q00258_bring_wolf_pelts;
pub mod q00259_request_from_the_farm_owner;
pub mod q00260_orc_hunting;
pub mod q00261_collectors_dream;
pub mod q00262_trade_with_the_ivory_tower;
pub mod q00263_orc_subjugation;
pub mod q00264_keen_claws;
pub mod q00265_bonds_of_slavery;
pub mod q00266_pleas_of_pixies;
pub mod q00267_wrath_of_verdure;
pub mod q00271_proof_of_valor;
pub mod q00272_wrath_of_ancestors;
pub mod q00273_invaders_of_the_holy_land;
pub mod q00274_skirmish_with_the_werewolves;
pub mod q00275_dark_winged_spies;
pub mod q00276_totem_of_the_hestui;
pub mod q00277_gatekeepers_offering;
pub mod q00291_revenge_of_the_redbonnet;
pub mod q00292_brigands_sweep;
pub mod q00293_the_hidden_veins;
pub mod q00294_covert_business;
pub mod q00295_dreaming_of_the_skies;
pub mod q00296_tarantulas_spider_silk;
pub mod q00297_gatekeepers_favor;
pub mod q00298_lizardmens_conspiracy;
pub mod q00299_gather_ingredients_for_pie;
pub mod q00300_hunting_leto_lizardman;
pub mod q00303_collect_arrowheads;
pub mod q00306_crystal_of_fire_and_ice;
pub mod q00313_collect_spores;
pub mod q00316_destroy_plague_carriers;
pub mod q00317_catch_the_wind;
pub mod q00319_scent_of_death;
pub mod q00320_bones_tell_the_future;
pub mod q00324_sweetest_venom;
pub mod q00325_grim_collector;
pub mod q00326_vanquish_remnants;
pub mod q00327_recover_the_farmland;
pub mod q00328_sense_for_business;
pub mod q00329_curiosity_of_a_dwarf;
pub mod q00330_adept_of_taste;
pub mod q00331_arrow_of_vengeance;
pub mod q00333_hunt_of_the_black_lion;
pub mod q00334_the_wishing_potion;
pub mod q00335_the_song_of_the_hunter;
pub mod q00336_coins_of_magic;
pub mod q00337_audience_with_the_land_dragon;
pub mod q00338_alligator_hunter;
pub mod q00340_subjugation_of_lizardmen;
pub mod q00341_hunting_for_wild_beasts;
pub mod q00343_under_the_shadow_of_the_ivory_tower;
pub mod q00344_1000_years_the_end_of_lamentation;
pub mod q00345_method_to_raise_the_dead;
pub mod q00347_go_get_the_calculator;
pub mod q00348_an_arrogant_search;
pub mod q00350_enhance_your_weapon;
pub mod q00351_black_swan;
pub mod q00352_help_rood_raise_a_new_pet;
pub mod q00353_power_of_darkness;
pub mod q00354_conquest_of_alligator_island;
pub mod q00355_family_honor;
pub mod q00356_dig_up_the_sea_of_spores;
pub mod q00357_warehouse_keepers_ambition;
pub mod q00358_illegitimate_child_of_the_goddess;
pub mod q00359_for_a_sleepless_deadman;
pub mod q00360_plunder_their_supplies;
pub mod q00362_bards_mandolin;
pub mod q00363_sorrowful_sound_of_flute;
pub mod q00364_jovial_accordion;
pub mod q00365_devils_legacy;
pub mod q00366_silver_haired_shaman;
pub mod q00367_electrifying_recharge;
pub mod q00368_trespassing_into_the_holy_ground;
pub mod q00369_collector_of_jewels;
pub mod q00370_an_elder_sows_seeds;
pub mod q00371_shrieks_of_ghosts;
pub mod q00372_legacy_of_insolence;
pub mod q00373_supplier_of_reagents;
pub mod q00374_whisper_of_dreams_part1;
pub mod q00375_whisper_of_dreams_part2;
pub mod q00376_exploration_of_the_giants_cave_part1;
pub mod q00377_exploration_of_the_giants_cave_part2;
pub mod q00378_grand_feast;
pub mod q00379_fantasy_wine;
pub mod q00380_bring_out_the_flavor_of_ingredients;
pub mod q00381_lets_become_a_royal_member;
pub mod q00382_kails_magic_coin;
pub mod q00383_treasure_hunt;
pub mod q00384_warehouse_keepers_pastime;
pub mod q00385_yoke_of_the_past;
pub mod q00386_stolen_dignity;
pub mod q00401_path_of_the_warrior;
pub mod q00402_path_of_the_human_knight;
pub mod q00403_path_of_the_rogue;
pub mod q00404_path_of_the_human_wizard;
pub mod q00405_path_of_the_cleric;
pub mod q00406_path_of_the_elven_knight;
pub mod q00407_path_of_the_elven_scout;
pub mod q00408_path_of_the_elven_wizard;
pub mod q00409_path_of_the_elven_oracle;
pub mod q00410_path_of_the_palus_knight;
pub mod q00411_path_of_the_assassin;
pub mod q00412_path_of_the_dark_wizard;
pub mod q00413_path_of_the_shillien_oracle;
pub mod q00414_path_of_the_orc_raider;
pub mod q00415_path_of_the_orc_monk;
pub mod q00416_path_of_the_orc_shaman;
pub mod q00417_path_of_the_scavenger;
pub mod q00418_path_of_the_artisan;
pub mod q00419_get_a_pet;
pub mod q00420_little_wing;
pub mod q00421_little_wings_big_adventure;
pub mod q00422_repent_your_sins;
pub mod q00426_quest_for_fishing_shot;
pub mod q00431_wedding_march;
pub mod q00432_birthday_party_song;
pub mod q00501_proof_of_clan_alliance;
pub mod q00503_pursuit_of_clan_ambition;
pub mod q00504_competition_for_the_bandit_stronghold;
pub mod q00505_blood_offering;
pub mod q00508_a_clans_reputation;
pub mod q00509_a_clans_fame;
pub mod q00510_a_clans_prestige;
pub mod q00601_watching_eyes;
pub mod q00602_shadow_of_light;
pub mod q00603_daimon_the_white_eyed_part1;
pub mod q00604_daimon_the_white_eyed_part2;
pub mod q00605_alliance_with_ketra_orcs;
pub mod q00606_battle_against_varka_silenos;
pub mod q00607_prove_your_courage_ketra;
pub mod q00608_slay_the_enemy_commander_ketra;
pub mod q00609_magical_power_of_water_part1;
pub mod q00610_magical_power_of_water_part2;
pub mod q00611_alliance_with_varka_silenos;
pub mod q00612_battle_against_ketra_orcs;
pub mod q00613_prove_your_courage_varka;
pub mod q00614_slay_the_enemy_commander_varka;
pub mod q00615_magical_power_of_fire_part1;
pub mod q00616_magical_power_of_fire_part2;
pub mod q00617_gather_the_flames;
pub mod q00618_into_the_flame;
pub mod q00619_relics_of_the_old_empire;
pub mod q00620_four_goblets;
pub mod q00621_egg_delivery;
pub mod q00622_specialty_liquor_delivery;
pub mod q00623_the_finest_food;
pub mod q00624_the_finest_ingredients_part1;
pub mod q00625_the_finest_ingredients_part2;
pub mod q00626_a_dark_twilight;
pub mod q00627_heart_in_search_of_power;
pub mod q00628_hunt_golden_ram;
pub mod q00629_clean_up_the_swamp_of_screams;
pub mod q00631_delicious_top_choice_meat;
pub mod q00632_necromancers_request;
pub mod q00633_in_the_forgotten_village;
pub mod q00634_in_search_of_fragments_of_dimension;
pub mod q00635_into_the_dimensional_rift;
pub mod q00636_truth_beyond_the_gate;
pub mod q00637_through_once_more;
pub mod q00638_seekers_of_the_holy_grail;
pub mod q00639_guardians_of_the_holy_grail;
pub mod q00640_the_zero_hour;
pub mod q00641_attack_sailren;
pub mod q00642_a_powerful_primeval_creature;
pub mod q00643_rise_and_fall_of_the_elroki_tribe;
pub mod q00644_grave_robber_annihilation;
pub mod q00645_ghosts_of_batur;
pub mod q00646_signs_of_revolt;
pub mod q00647_influx_of_machines;
pub mod q00648_an_ice_merchants_dream;
pub mod q00649_a_looter_and_a_railroad_man;
pub mod q00650_a_broken_dream;
pub mod q00651_runaway_youth;
pub mod q00652_an_aged_ex_adventurer;
pub mod q00653_wild_maiden;
pub mod q00654_journey_to_a_settlement;
pub mod q00655_a_grand_plan_for_taming_wild_beasts;
pub mod q00659_id_rather_be_collecting_fairy_breath;
pub mod q00660_aiding_the_floran_village;
pub mod q00661_making_the_harvest_grounds_safe;
pub mod q00662_a_game_of_cards;
pub mod q00663_seductive_whispers;
pub mod q00688_defeat_the_elrokian_raiders;
pub mod q00999_tutorial;
pub mod ketra_varka_quests;
pub mod quest_bingo;
pub mod quest_common;
pub mod saga;
pub mod second_class_quest;
pub mod race;
pub mod sailren;
pub mod shadow_weapons;
pub(crate) mod servitors;
pub(crate) mod sin_eater;
mod teleport_to_race_track;
pub mod teleport_with_charm;
mod toma;
mod black_judge;
mod tribe_support;
mod tunatun;
pub mod tutorial;
pub mod valakas;
mod valakas_teleporters;
mod warrior_fishing_block;
pub mod wyvern_manager;

use std::sync::Arc;

use crate::game_loop::quests::{QuestRegistry, QuestScript};

/// Java's `ScriptEngineManager.executeScriptList()` + the `Quest`
/// constructor self-registration, collapsed into one boot-time list.
pub fn build_registry(soul_crystal_npc_ids: Vec<i32>, berserker_kill_ids: Vec<i32>) -> QuestRegistry {
    let scripts: Vec<Arc<dyn QuestScript>> = vec![
        Arc::new(q00001_letters_of_love::Q00001LettersOfLove),
        Arc::new(q00002_what_women_want::Q00002WhatWomenWant),
        Arc::new(q00003_will_the_seal_be_broken::Q00003WillTheSealBeBroken),
        Arc::new(q00004_long_live_the_paagrio_lord::Q00004LongLiveThePaagrioLord),
        Arc::new(q00005_miners_favor::Q00005MinersFavor),
        Arc::new(q00006_step_into_the_future::Q00006StepIntoTheFuture),
        Arc::new(q00007_a_trip_begins::Q00007ATripBegins),
        Arc::new(q00008_an_adventure_begins::Q00008AnAdventureBegins),
        Arc::new(q00009_into_the_city_of_humans::Q00009IntoTheCityOfHumans),
        Arc::new(q00010_into_the_world::Q00010IntoTheWorld),
        Arc::new(q00011_secret_meeting_with_ketra_orcs::Q00011SecretMeetingWithKetraOrcs),
        Arc::new(q00012_secret_meeting_with_varka_silenos::Q00012SecretMeetingWithVarkaSilenos),
        Arc::new(q00013_parcel_delivery::Q00013ParcelDelivery),
        Arc::new(q00014_whereabouts_of_the_archaeologist::Q00014WhereaboutsOfTheArchaeologist),
        Arc::new(q00015_sweet_whispers::Q00015SweetWhispers),
        Arc::new(q00016_the_coming_darkness::Q00016TheComingDarkness),
        Arc::new(q00017_light_and_darkness::Q00017LightAndDarkness),
        Arc::new(q00018_meeting_with_the_golden_ram::Q00018MeetingWithTheGoldenRam),
        Arc::new(q00019_go_to_the_pastureland::Q00019GoToThePastureland),
        Arc::new(q00020_bring_up_with_love::Q00020BringUpWithLove),
        Arc::new(q00021_hidden_truth::Q00021HiddenTruth),
        Arc::new(q00022_tragedy_in_von_hellmann_forest::Q00022TragedyInVonHellmannForest),
        Arc::new(q00023_lidias_heart::Q00023LidiasHeart),
        Arc::new(q00024_inhabitants_of_the_forest_of_the_dead::Q00024InhabitantsOfTheForestOfTheDead),
        Arc::new(q00025_hiding_behind_the_truth::Q00025HidingBehindTheTruth),
        Arc::new(q00027_chest_caught_with_a_bait_of_wind::Q00027ChestCaughtWithABaitOfWind),
        Arc::new(q00028_chest_caught_with_a_bait_of_icy_air::Q00028ChestCaughtWithABaitOfIcyAir),
        Arc::new(q00029_chest_caught_with_a_bait_of_earth::Q00029ChestCaughtWithABaitOfEarth),
        Arc::new(q00030_chest_caught_with_a_bait_of_fire::Q00030ChestCaughtWithABaitOfFire),
        Arc::new(q00031_secret_buried_in_the_swamp::Q00031SecretBuriedInTheSwamp),
        Arc::new(q00032_an_obvious_lie::Q00032AnObviousLie),
        Arc::new(q00033_make_a_pair_of_dress_shoes::Q00033MakeAPairOfDressShoes),
        Arc::new(q00034_in_search_of_cloth::Q00034InSearchOfCloth),
        Arc::new(q00035_find_glittering_jewelry::Q00035FindGlitteringJewelry),
        Arc::new(q00036_make_a_sewing_kit::Q00036MakeASewingKit),
        Arc::new(q00037_make_formal_wear::Q00037MakeFormalWear),
        Arc::new(q00038_dragon_fangs::Q00038DragonFangs),
        Arc::new(q00039_red_eyed_invaders::Q00039RedEyedInvaders),
        Arc::new(q00042_help_the_uncle::Q00042HelpTheUncle),
        Arc::new(q00043_help_the_sister::Q00043HelpTheSister),
        Arc::new(q00044_help_the_son::Q00044HelpTheSon),
        Arc::new(q00045_to_talking_island::Q00045ToTalkingIsland),
        Arc::new(q00046_once_more_in_the_arms_of_the_mother_tree::Q00046OnceMoreInTheArmsOfTheMotherTree),
        Arc::new(q00047_into_the_dark_elven_forest::Q00047IntoTheDarkElvenForest),
        Arc::new(q00048_to_the_immortal_plateau::Q00048ToTheImmortalPlateau),
        Arc::new(q00049_the_road_home::Q00049TheRoadHome),
        Arc::new(q00050_lanoscos_special_bait::Q00050LanoscosSpecialBait),
        Arc::new(q00051_o_fulles_special_bait::Q00051OFullesSpecialBait),
        Arc::new(q00052_willies_special_bait::Q00052WilliesSpecialBait),
        Arc::new(q00053_linnaeus_special_bait::Q00053LinnaeusSpecialBait),
        Arc::new(saga::SagaQuest::new(
            q00070_saga_of_the_phoenix_knight::saga(),
        )),
        Arc::new(saga::SagaQuest::new(q00071_saga_of_evas_templar::saga())),
        Arc::new(saga::SagaQuest::new(q00072_saga_of_the_sword_muse::saga())),
        Arc::new(saga::SagaQuest::new(q00073_saga_of_the_duelist::saga())),
        Arc::new(saga::SagaQuest::new(q00074_saga_of_the_dreadnought::saga())),
        Arc::new(saga::SagaQuest::new(q00075_saga_of_the_titan::saga())),
        Arc::new(saga::SagaQuest::new(
            q00076_saga_of_the_grand_khavatari::saga(),
        )),
        Arc::new(saga::SagaQuest::new(q00077_saga_of_the_dominator::saga())),
        Arc::new(saga::SagaQuest::new(q00078_saga_of_the_doomcryer::saga())),
        Arc::new(saga::SagaQuest::new(q00079_saga_of_the_adventurer::saga())),
        Arc::new(saga::SagaQuest::new(q00080_saga_of_the_wind_rider::saga())),
        Arc::new(saga::SagaQuest::new(q00081_saga_of_the_ghost_hunter::saga())),
        Arc::new(saga::SagaQuest::new(q00082_saga_of_the_sagittarius::saga())),
        Arc::new(saga::SagaQuest::new(
            q00083_saga_of_the_moonlight_sentinel::saga(),
        )),
        Arc::new(saga::SagaQuest::new(
            q00084_saga_of_the_ghost_sentinel::saga(),
        )),
        Arc::new(saga::SagaQuest::new(q00085_saga_of_the_cardinal::saga())),
        Arc::new(saga::SagaQuest::new(q00086_saga_of_the_hierophant::saga())),
        Arc::new(saga::SagaQuest::new(q00087_saga_of_evas_saint::saga())),
        Arc::new(saga::SagaQuest::new(q00088_saga_of_the_archmage::saga())),
        Arc::new(saga::SagaQuest::new(q00089_saga_of_the_mystic_muse::saga())),
        Arc::new(saga::SagaQuest::new(
            q00090_saga_of_the_storm_screamer::saga(),
        )),
        Arc::new(saga::SagaQuest::new(q00091_saga_of_the_arcana_lord::saga())),
        Arc::new(saga::SagaQuest::new(
            q00092_saga_of_the_elemental_master::saga(),
        )),
        Arc::new(saga::SagaQuest::new(
            q00093_saga_of_the_spectral_master::saga(),
        )),
        Arc::new(saga::SagaQuest::new(q00094_saga_of_the_soultaker::saga())),
        Arc::new(saga::SagaQuest::new(q00095_saga_of_the_hell_knight::saga())),
        Arc::new(saga::SagaQuest::new(
            q00096_saga_of_the_spectral_dancer::saga(),
        )),
        Arc::new(saga::SagaQuest::new(
            q00097_saga_of_the_shillien_templar::saga(),
        )),
        Arc::new(saga::SagaQuest::new(
            q00098_saga_of_the_shillien_saint::saga(),
        )),
        Arc::new(saga::SagaQuest::new(
            q00099_saga_of_the_fortune_seeker::saga(),
        )),
        Arc::new(saga::SagaQuest::new(q00100_saga_of_the_maestro::saga())),
        Arc::new(q00101_sword_of_solidarity::Q00101SwordOfSolidarity),
        Arc::new(q00102_sea_of_spores_fever::Q00102SeaOfSporesFever),
        Arc::new(q00103_spirit_of_craftsman::Q00103SpiritOfCraftsman),
        Arc::new(q00104_spirit_of_mirrors::Q00104SpiritOfMirrors),
        Arc::new(q00105_skirmish_with_orcs::Q00105SkirmishWithOrcs),
        Arc::new(q00106_forgotten_truth::Q00106ForgottenTruth),
        Arc::new(q00107_merciless_punishment::Q00107MercilessPunishment),
        Arc::new(q00108_jumble_tumble_diamond_fuss::Q00108JumbleTumbleDiamondFuss),
        Arc::new(q00109_in_search_of_the_nest::Q00109InSearchOfTheNest),
        Arc::new(q00115_the_other_side_of_truth::Q00115TheOtherSideOfTruth),
        Arc::new(q00116_beyond_the_hills_of_winter::Q00116BeyondTheHillsOfWinter),
        Arc::new(q00117_the_ocean_of_distant_stars::Q00117TheOceanOfDistantStars),
        Arc::new(q00118_to_lead_and_be_led::Q00118ToLeadAndBeLed),
        Arc::new(q00119_last_imperial_prince::Q00119LastImperialPrince),
        Arc::new(q00120_pavels_last_research::Q00120PavelsLastResearch),
        Arc::new(q00121_pavel_the_giant::Q00121PavelTheGiant),
        Arc::new(q00122_ominous_news::Q00122OminousNews),
        Arc::new(q00123_the_leader_and_the_follower::Q00123TheLeaderAndTheFollower),
        Arc::new(q00127_kamael_a_window_to_the_future::Q00127KamaelAWindowToTheFuture),
        Arc::new(q00151_cure_for_fever::Q00151CureForFever),
        Arc::new(q00152_shards_of_golem::Q00152ShardsOfGolem),
        Arc::new(q00153_deliver_goods::Q00153DeliverGoods),
        Arc::new(q00154_sacrifice_to_the_sea::Q00154SacrificeToTheSea),
        Arc::new(q00155_find_sir_windawood::Q00155FindSirWindawood),
        Arc::new(q00156_millennium_love::Q00156MillenniumLove),
        Arc::new(q00157_recover_smuggled_goods::Q00157RecoverSmuggledGoods),
        Arc::new(q00158_seed_of_evil::Q00158SeedOfEvil),
        Arc::new(q00159_protect_the_water_source::Q00159ProtectTheWaterSource),
        Arc::new(q00160_nerupas_request::Q00160NerupasRequest),
        Arc::new(q00161_fruit_of_the_mother_tree::Q00161FruitOfTheMotherTree),
        Arc::new(q00162_curse_of_the_underground_fortress::Q00162CurseOfTheUndergroundFortress),
        Arc::new(q00163_legacy_of_the_poet::Q00163LegacyOfThePoet),
        Arc::new(q00164_blood_fiend::Q00164BloodFiend),
        Arc::new(q00165_shilens_hunt::Q00165ShilensHunt),
        Arc::new(q00166_mass_of_darkness::Q00166MassOfDarkness),
        Arc::new(q00167_dwarven_kinship::Q00167DwarvenKinship),
        Arc::new(q00168_deliver_supplies::Q00168DeliverSupplies),
        Arc::new(q00169_offspring_of_nightmares::Q00169OffspringOfNightmares),
        Arc::new(q00170_dangerous_seduction::Q00170DangerousSeduction),
        Arc::new(q00171_acts_of_evil::Q00171ActsOfEvil),
        Arc::new(q00257_the_guard_is_busy::Q00257TheGuardIsBusy),
        Arc::new(q00258_bring_wolf_pelts::Q00258BringWolfPelts),
        Arc::new(q00259_request_from_the_farm_owner::Q00259RequestFromTheFarmOwner),
        Arc::new(q00260_orc_hunting::Q00260OrcHunting),
        Arc::new(q00261_collectors_dream::Q00261CollectorsDream),
        Arc::new(q00262_trade_with_the_ivory_tower::Q00262TradeWithTheIvoryTower),
        Arc::new(q00263_orc_subjugation::Q00263OrcSubjugation),
        Arc::new(q00264_keen_claws::Q00264KeenClaws),
        Arc::new(q00265_bonds_of_slavery::Q00265BondsOfSlavery),
        Arc::new(q00266_pleas_of_pixies::Q00266PleasOfPixies),
        Arc::new(q00267_wrath_of_verdure::Q00267WrathOfVerdure),
        Arc::new(q00271_proof_of_valor::Q00271ProofOfValor),
        Arc::new(q00272_wrath_of_ancestors::Q00272WrathOfAncestors),
        Arc::new(q00273_invaders_of_the_holy_land::Q00273InvadersOfTheHolyLand),
        Arc::new(q00274_skirmish_with_the_werewolves::Q00274SkirmishWithTheWerewolves),
        Arc::new(q00275_dark_winged_spies::Q00275DarkWingedSpies),
        Arc::new(q00276_totem_of_the_hestui::Q00276TotemOfTheHestui),
        Arc::new(q00277_gatekeepers_offering::Q00277GatekeepersOffering),
        Arc::new(q00291_revenge_of_the_redbonnet::Q00291RevengeOfTheRedbonnet),
        Arc::new(q00292_brigands_sweep::Q00292BrigandsSweep),
        Arc::new(q00293_the_hidden_veins::Q00293TheHiddenVeins),
        Arc::new(q00294_covert_business::Q00294CovertBusiness),
        Arc::new(q00295_dreaming_of_the_skies::Q00295DreamingOfTheSkies),
        Arc::new(q00296_tarantulas_spider_silk::Q00296TarantulasSpiderSilk),
        Arc::new(q00297_gatekeepers_favor::Q00297GatekeepersFavor),
        Arc::new(q00298_lizardmens_conspiracy::Q00298LizardmensConspiracy),
        Arc::new(q00299_gather_ingredients_for_pie::Q00299GatherIngredientsForPie),
        Arc::new(q00300_hunting_leto_lizardman::Q00300HuntingLetoLizardman),
        Arc::new(q00303_collect_arrowheads::Q00303CollectArrowheads),
        Arc::new(q00306_crystal_of_fire_and_ice::Q00306CrystalOfFireAndIce),
        Arc::new(q00313_collect_spores::Q00313CollectSpores),
        Arc::new(q00316_destroy_plague_carriers::Q00316DestroyPlagueCarriers),
        Arc::new(q00317_catch_the_wind::Q00317CatchTheWind),
        Arc::new(q00319_scent_of_death::Q00319ScentOfDeath),
        Arc::new(q00320_bones_tell_the_future::Q00320BonesTellTheFuture),
        Arc::new(q00324_sweetest_venom::Q00324SweetestVenom),
        Arc::new(q00325_grim_collector::Q00325GrimCollector),
        Arc::new(q00326_vanquish_remnants::Q00326VanquishRemnants),
        Arc::new(q00327_recover_the_farmland::Q00327RecoverTheFarmland),
        Arc::new(q00328_sense_for_business::Q00328SenseForBusiness),
        Arc::new(q00329_curiosity_of_a_dwarf::Q00329CuriosityOfADwarf),
        Arc::new(q00330_adept_of_taste::Q00330AdeptOfTaste),
        Arc::new(q00331_arrow_of_vengeance::Q00331ArrowOfVengeance),
        Arc::new(q00333_hunt_of_the_black_lion::Q00333HuntOfTheBlackLion),
        Arc::new(q00334_the_wishing_potion::Q00334TheWishingPotion),
        Arc::new(q00335_the_song_of_the_hunter::Q00335TheSongOfTheHunter),
        Arc::new(q00336_coins_of_magic::Q00336CoinsOfMagic),
        Arc::new(q00337_audience_with_the_land_dragon::Q00337AudienceWithTheLandDragon),
        Arc::new(q00338_alligator_hunter::Q00338AlligatorHunter),
        Arc::new(q00340_subjugation_of_lizardmen::Q00340SubjugationOfLizardmen),
        Arc::new(q00341_hunting_for_wild_beasts::Q00341HuntingForWildBeasts),
        Arc::new(q00343_under_the_shadow_of_the_ivory_tower::Q00343UnderTheShadowOfTheIvoryTower),
        Arc::new(q00344_1000_years_the_end_of_lamentation::Q00344TheEndOfLamentation),
        Arc::new(q00345_method_to_raise_the_dead::Q00345MethodToRaiseTheDead),
        Arc::new(q00347_go_get_the_calculator::Q00347GoGetTheCalculator),
        Arc::new(q00348_an_arrogant_search::Q00348AnArrogantSearch),
        Arc::new(q00350_enhance_your_weapon::Q00350EnhanceYourWeapon::new(soul_crystal_npc_ids)),
        Arc::new(q00351_black_swan::Q00351BlackSwan),
        Arc::new(q00352_help_rood_raise_a_new_pet::Q00352HelpRoodRaiseANewPet),
        Arc::new(q00353_power_of_darkness::Q00353PowerOfDarkness),
        Arc::new(q00354_conquest_of_alligator_island::Q00354ConquestOfAlligatorIsland),
        Arc::new(q00355_family_honor::Q00355FamilyHonor),
        Arc::new(q00356_dig_up_the_sea_of_spores::Q00356DigUpTheSeaOfSpores),
        Arc::new(q00357_warehouse_keepers_ambition::Q00357WarehouseKeepersAmbition),
        Arc::new(q00358_illegitimate_child_of_the_goddess::Q00358IllegitimateChildOfTheGoddess),
        Arc::new(q00359_for_a_sleepless_deadman::Q00359ForASleeplessDeadman),
        Arc::new(q00360_plunder_their_supplies::Q00360PlunderTheirSupplies),
        Arc::new(q00362_bards_mandolin::Q00362BardsMandolin),
        Arc::new(q00363_sorrowful_sound_of_flute::Q00363SorrowfulSoundOfFlute),
        Arc::new(q00364_jovial_accordion::Q00364JovialAccordion),
        Arc::new(q00365_devils_legacy::Q00365DevilsLegacy),
        Arc::new(q00366_silver_haired_shaman::Q00366SilverHairedShaman),
        Arc::new(q00367_electrifying_recharge::Q00367ElectrifyingRecharge),
        Arc::new(q00368_trespassing_into_the_holy_ground::Q00368TrespassingIntoTheHolyGround),
        Arc::new(q00369_collector_of_jewels::Q00369CollectorOfJewels),
        Arc::new(q00641_attack_sailren::Q00641AttackSailren),
        Arc::new(q00642_a_powerful_primeval_creature::Q00642APowerfulPrimevalCreature),
        Arc::new(q00643_rise_and_fall_of_the_elroki_tribe::Q00643RiseAndFallOfTheElrokiTribe),
        Arc::new(q00644_grave_robber_annihilation::Q00644GraveRobberAnnihilation),
        Arc::new(q00645_ghosts_of_batur::Q00645GhostsOfBatur),
        Arc::new(q00646_signs_of_revolt::Q00646SignsOfRevolt),
        Arc::new(q00647_influx_of_machines::Q00647InfluxOfMachines),
        Arc::new(q00648_an_ice_merchants_dream::Q00648AnIceMerchantsDream),
        Arc::new(q00649_a_looter_and_a_railroad_man::Q00649ALooterAndARailroadMan),
        Arc::new(q00650_a_broken_dream::Q00650ABrokenDream),
        Arc::new(q00651_runaway_youth::Q00651RunawayYouth),
        Arc::new(q00652_an_aged_ex_adventurer::Q00652AnAgedExAdventurer::new()),
        Arc::new(q00653_wild_maiden::Q00653WildMaiden),
        Arc::new(q00654_journey_to_a_settlement::Q00654JourneyToASettlement),
        Arc::new(q00655_a_grand_plan_for_taming_wild_beasts::Q00655AGrandPlanForTamingWildBeasts),
        Arc::new(q00659_id_rather_be_collecting_fairy_breath::Q00659IdRatherBeCollectingFairyBreath),
        Arc::new(q00660_aiding_the_floran_village::Q00660AidingTheFloranVillage),
        Arc::new(q00661_making_the_harvest_grounds_safe::Q00661MakingTheHarvestGroundsSafe),
        Arc::new(q00662_a_game_of_cards::Q00662AGameOfCards),
        Arc::new(q00663_seductive_whispers::Q00663SeductiveWhispers),
        Arc::new(q00688_defeat_the_elrokian_raiders::Q00688DefeatTheElrokianRaiders),
        Arc::new(q00110_to_the_primeval_isle::Q00110ToThePrimevalIsle),
        Arc::new(q00124_meeting_the_elroki::Q00124MeetingTheElroki),
        Arc::new(q00125_the_name_of_evil_1::Q00125TheNameOfEvil1),
        Arc::new(q00126_the_name_of_evil_2::Q00126TheNameOfEvil2),
        Arc::new(q00111_elrokian_hunters_proof::Q00111ElrokianHuntersProof),
        Arc::new(q00112_walk_of_fate::Q00112WalkOfFate),
        Arc::new(q00113_status_of_the_beacon_tower::Q00113StatusOfTheBeaconTower),
        Arc::new(q00114_resurrection_of_an_old_manager::Q00114ResurrectionOfAnOldManager),
        Arc::new(q00235_mimirs_elixir::Q00235MimirsElixir),
        Arc::new(q00222_test_of_the_duelist::Q00222TestOfTheDuelist),
        Arc::new(q00223_test_of_the_champion::Q00223TestOfTheChampion),
        Arc::new(q00224_test_of_sagittarius::Q00224TestOfSagittarius),
        Arc::new(q00225_test_of_the_searcher::Q00225TestOfTheSearcher::new()),
        Arc::new(q00231_test_of_the_maestro::Q00231TestOfTheMaestro),
        Arc::new(q00211_trial_of_the_challenger::Q00211TrialOfTheChallenger),
        Arc::new(q00212_trial_of_duty::Q00212TrialOfDuty),
        Arc::new(q00213_trial_of_the_seeker::Q00213TrialOfTheSeeker),
        Arc::new(q00214_trial_of_the_scholar::Q00214TrialOfTheScholar),
        Arc::new(q00215_trial_of_the_pilgrim::Q00215TrialOfThePilgrim),
        Arc::new(q00216_trial_of_the_guildsman::Q00216TrialOfTheGuildsman),
        Arc::new(q00217_testimony_of_trust::Q00217TestimonyOfTrust),
        Arc::new(q00218_testimony_of_life::Q00218TestimonyOfLife),
        Arc::new(q00219_testimony_of_fate::Q00219TestimonyOfFate),
        Arc::new(q00220_testimony_of_glory::Q00220TestimonyOfGlory::new()),
        Arc::new(q00221_testimony_of_prosperity::Q00221TestimonyOfProsperity),
        Arc::new(q00226_test_of_the_healer::Q00226TestOfTheHealer::new()),
        Arc::new(q00227_test_of_the_reformer::Q00227TestOfTheReformer::new()),
        Arc::new(q00228_test_of_magus::Q00228TestOfMagus),
        Arc::new(q00229_test_of_witchcraft::Q00229TestOfWitchcraft::new()),
        Arc::new(q00230_test_of_the_summoner::Q00230TestOfTheSummoner::new()),
        Arc::new(q00232_test_of_the_lord::Q00232TestOfTheLord::new()),
        Arc::new(q00233_test_of_the_war_spirit::Q00233TestOfTheWarSpirit),
        Arc::new(q00234_fates_whisper::Q00234FatesWhisper),
        Arc::new(q00241_possessor_of_a_precious_soul_1::Q00241PossessorOfAPreciousSoul1),
        Arc::new(q00242_possessor_of_a_precious_soul_2::Q00242PossessorOfAPreciousSoul2::new()),
        Arc::new(q00246_possessor_of_a_precious_soul_3::Q00246PossessorOfAPreciousSoul3),
        Arc::new(q00247_possessor_of_a_precious_soul_4::Q00247PossessorOfAPreciousSoul4),
        Arc::new(q00401_path_of_the_warrior::Q00401PathOfTheWarrior),
        Arc::new(q00402_path_of_the_human_knight::Q00402PathOfTheHumanKnight),
        Arc::new(q00403_path_of_the_rogue::Q00403PathOfTheRogue),
        Arc::new(q00404_path_of_the_human_wizard::Q00404PathOfTheHumanWizard),
        Arc::new(q00405_path_of_the_cleric::Q00405PathOfTheCleric),
        Arc::new(q00406_path_of_the_elven_knight::Q00406PathOfTheElvenKnight),
        Arc::new(q00407_path_of_the_elven_scout::Q00407PathOfTheElvenScout),
        Arc::new(q00408_path_of_the_elven_wizard::Q00408PathOfTheElvenWizard),
        Arc::new(q00409_path_of_the_elven_oracle::Q00409PathOfTheElvenOracle::default()),
        Arc::new(q00410_path_of_the_palus_knight::Q00410PathOfThePalusKnight),
        Arc::new(q00411_path_of_the_assassin::Q00411PathOfTheAssassin),
        Arc::new(q00412_path_of_the_dark_wizard::Q00412PathOfTheDarkWizard),
        Arc::new(q00413_path_of_the_shillien_oracle::Q00413PathOfTheShillienOracle),
        Arc::new(q00414_path_of_the_orc_raider::Q00414PathOfTheOrcRaider),
        Arc::new(q00415_path_of_the_orc_monk::Q00415PathOfTheOrcMonk),
        Arc::new(q00416_path_of_the_orc_shaman::Q00416PathOfTheOrcShaman),
        Arc::new(q00417_path_of_the_scavenger::Q00417PathOfTheScavenger),
        Arc::new(q00418_path_of_the_artisan::Q00418PathOfTheArtisan),
        Arc::new(q00419_get_a_pet::Q00419GetAPet),
        Arc::new(q00420_little_wing::Q00420LittleWing),
        Arc::new(q00421_little_wings_big_adventure::Q00421LittleWingsBigAdventure),
        Arc::new(q00422_repent_your_sins::Q00422RepentYourSins),
        Arc::new(q00426_quest_for_fishing_shot::Q00426QuestForFishingShot),
        Arc::new(q00431_wedding_march::Q00431WeddingMarch),
        Arc::new(q00432_birthday_party_song::Q00432BirthdayPartySong),
        Arc::new(q00501_proof_of_clan_alliance::Q00501ProofOfClanAlliance),
        Arc::new(q00503_pursuit_of_clan_ambition::Q00503PursuitOfClanAmbition),
        Arc::new(q00504_competition_for_the_bandit_stronghold::Q00504CompetitionForTheBanditStronghold),
        Arc::new(q00505_blood_offering::Q00505BloodOffering),
        Arc::new(q00508_a_clans_reputation::Q00508AClansReputation),
        Arc::new(q00509_a_clans_fame::Q00509AClansFame),
        Arc::new(q00510_a_clans_prestige::Q00510AClansPrestige),
        Arc::new(q00601_watching_eyes::Q00601WatchingEyes),
        Arc::new(q00602_shadow_of_light::Q00602ShadowOfLight),
        Arc::new(q00603_daimon_the_white_eyed_part1::Q00603DaimonTheWhiteEyedPart1),
        Arc::new(q00604_daimon_the_white_eyed_part2::Q00604DaimonTheWhiteEyedPart2),
        Arc::new(q00605_alliance_with_ketra_orcs::QUEST),
        Arc::new(q00606_battle_against_varka_silenos::QUEST),
        Arc::new(q00607_prove_your_courage_ketra::QUEST),
        Arc::new(q00608_slay_the_enemy_commander_ketra::QUEST),
        Arc::new(q00609_magical_power_of_water_part1::QUEST),
        Arc::new(q00610_magical_power_of_water_part2::QUEST),
        Arc::new(q00611_alliance_with_varka_silenos::QUEST),
        Arc::new(q00612_battle_against_ketra_orcs::QUEST),
        Arc::new(q00613_prove_your_courage_varka::QUEST),
        Arc::new(q00614_slay_the_enemy_commander_varka::QUEST),
        Arc::new(q00615_magical_power_of_fire_part1::QUEST),
        Arc::new(q00616_magical_power_of_fire_part2::QUEST),
        Arc::new(q00617_gather_the_flames::Q00617GatherTheFlames),
        Arc::new(q00618_into_the_flame::Q00618IntoTheFlame),
        Arc::new(q00619_relics_of_the_old_empire::Q00619RelicsOfTheOldEmpire),
        Arc::new(q00620_four_goblets::Q00620FourGoblets),
        Arc::new(q00621_egg_delivery::Q00621EggDelivery),
        Arc::new(q00622_specialty_liquor_delivery::Q00622SpecialtyLiquorDelivery),
        Arc::new(q00623_the_finest_food::Q00623TheFinestFood),
        Arc::new(q00624_the_finest_ingredients_part1::Q00624TheFinestIngredientsPart1),
        Arc::new(q00625_the_finest_ingredients_part2::Q00625TheFinestIngredientsPart2),
        Arc::new(q00626_a_dark_twilight::Q00626ADarkTwilight),
        Arc::new(q00627_heart_in_search_of_power::Q00627HeartInSearchOfPower),
        Arc::new(q00628_hunt_golden_ram::Q00628HuntGoldenRam),
        Arc::new(q00629_clean_up_the_swamp_of_screams::Q00629CleanUpTheSwampOfScreams),
        Arc::new(q00631_delicious_top_choice_meat::Q00631DeliciousTopChoiceMeat),
        Arc::new(q00632_necromancers_request::Q00632NecromancersRequest),
        Arc::new(q00633_in_the_forgotten_village::Q00633InTheForgottenVillage),
        Arc::new(q00634_in_search_of_fragments_of_dimension::Q00634InSearchOfFragmentsOfDimension),
        Arc::new(q00635_into_the_dimensional_rift::Q00635IntoTheDimensionalRift),
        Arc::new(q00636_truth_beyond_the_gate::Q00636TruthBeyondTheGate),
        Arc::new(q00637_through_once_more::Q00637ThroughOnceMore),
        Arc::new(q00638_seekers_of_the_holy_grail::Q00638SeekersOfTheHolyGrail),
        Arc::new(q00639_guardians_of_the_holy_grail::Q00639GuardiansOfTheHolyGrail),
        Arc::new(q00640_the_zero_hour::Q00640TheZeroHour),
        Arc::new(q00370_an_elder_sows_seeds::Q00370AnElderSowsSeeds),
        Arc::new(q00371_shrieks_of_ghosts::Q00371ShrieksOfGhosts),
        Arc::new(q00372_legacy_of_insolence::Q00372LegacyOfInsolence),
        Arc::new(q00373_supplier_of_reagents::Q00373SupplierOfReagents),
        Arc::new(q00374_whisper_of_dreams_part1::Q00374WhisperOfDreamsPart1),
        Arc::new(q00375_whisper_of_dreams_part2::Q00375WhisperOfDreamsPart2),
        Arc::new(q00376_exploration_of_the_giants_cave_part1::Q00376ExplorationOfTheGiantsCavePart1),
        Arc::new(q00377_exploration_of_the_giants_cave_part2::Q00377ExplorationOfTheGiantsCavePart2),
        Arc::new(q00378_grand_feast::Q00378GrandFeast),
        Arc::new(q00379_fantasy_wine::Q00379FantasyWine),
        Arc::new(q00380_bring_out_the_flavor_of_ingredients::Q00380BringOutTheFlavorOfIngredients),
        Arc::new(q00381_lets_become_a_royal_member::Q00381LetsBecomeARoyalMember),
        Arc::new(q00382_kails_magic_coin::Q00382KailsMagicCoin),
        Arc::new(q00383_treasure_hunt::Q00383TreasureHunt),
        Arc::new(q00384_warehouse_keepers_pastime::Q00384WarehouseKeepersPastime),
        Arc::new(q00385_yoke_of_the_past::Q00385YokeOfThePast),
        Arc::new(q00386_stolen_dignity::Q00386StolenDignity),
        Arc::new(alliance_master::AllianceMaster),
        Arc::new(clan_master::ClanMaster),
        Arc::new(guild_master::GuildMaster::new()),
        Arc::new(abercrombie::Abercrombie),
        Arc::new(asamah::Asamah),
        Arc::new(dorian::Dorian),
        Arc::new(kier::Kier),
        Arc::new(selina::Selina),
        Arc::new(clan_trader::ClanTrader),
        Arc::new(town_pets::TownPets),
        Arc::new(oracle_teleport::OracleTeleport::new()),
        Arc::new(seven_signs_dungeon_guard::SevenSignsDungeonGuard),
        Arc::new(gatekeeper_spirit::GatekeeperSpirit),
        Arc::new(cabale_buffer::CabaleBuffer),
        Arc::new(npc_buffers::NpcBuffers),
        Arc::new(turek_orcs::TurekOrcs),
        Arc::new(hunting_grounds_teleport::HuntingGroundsTeleport),
        Arc::new(monster_ais::CoupleMonsters),
        Arc::new(monster_ais::BerserkerMonsters::new(berserker_kill_ids)),
        Arc::new(monster_ais::SelfExplosionMonsters),
        Arc::new(monster_ais::SummonPrivatesOnDeath),
        Arc::new(monster_ais::SpecialSkillMonsters),
        Arc::new(monster_ais::SeeThroughSilentMove),
        Arc::new(monster_ais::HelpHero),
        Arc::new(monster_ais::DaggerBackAttack),
        Arc::new(monster_ais::AttackLowLevelMonsters),
        Arc::new(monster_ais::WarriorShouts),
        Arc::new(varka_ketra::VarkaKetra),
        Arc::new(chests::Chests),
        Arc::new(cruma_tower::CrumaTower),
        Arc::new(area_spawn_ais::CorpseOfDeadman),
        Arc::new(area_spawn_ais::AltarGatekeeper::default()),
        Arc::new(area_ais::SummonPc),
        Arc::new(area_ais::GatekeeperZombie),
        Arc::new(area_ais::PastureRaiders),
        Arc::new(area_ais::SplendorNinjas),
        Arc::new(area_ais::Gordon),
        Arc::new(newbie_helper::NewbieHelper),
        Arc::new(newbie_travel_token::NewbieTravelToken),
        Arc::new(q00999_tutorial::Q00999Tutorial),
        Arc::new(tutorial::Tutorial),
        Arc::new(wyvern_manager::WyvernManager),
        Arc::new(oly_buffer::OlyBuffer),
        Arc::new(monument_of_heroes::MonumentOfHeroes),
        Arc::new(nobless_master::NoblessMaster),
        Arc::new(shadow_weapons::ShadowWeapons),
        Arc::new(npc_location_info::NpcLocationInfo),
        Arc::new(village_master::DARK_ELF_CHANGE1),
        Arc::new(village_master::DARK_ELF_CHANGE2),
        Arc::new(village_master::FirstClassTransferTalk),
        Arc::new(village_master::DWARF_BLACKSMITH_CHANGE1_SCRIPT),
        Arc::new(village_master::DWARF_WAREHOUSE_CHANGE1_SCRIPT),
        Arc::new(village_master::ORC_CHANGE1_SCRIPT),
        Arc::new(village_master::ELF_HUMAN_FIGHTER_CHANGE1_SCRIPT),
        Arc::new(village_master::ELF_HUMAN_WIZARD_CHANGE1_SCRIPT),
        Arc::new(village_master::DWARF_BLACKSMITH_CHANGE2_SCRIPT),
        Arc::new(village_master::DWARF_WAREHOUSE_CHANGE2_SCRIPT),
        Arc::new(village_master::ELF_HUMAN_CLERIC_CHANGE2_SCRIPT),
        Arc::new(village_master::ELF_HUMAN_FIGHTER_CHANGE2_SCRIPT),
        Arc::new(village_master::ELF_HUMAN_WIZARD_CHANGE2_SCRIPT),
        Arc::new(village_master::ORC_CHANGE2_SCRIPT),
        Arc::new(teleport_to_race_track::TeleportToRaceTrack),
        Arc::new(antharas::Antharas),
        Arc::new(frintezza::Frintezza),
        Arc::new(race::Race),
        Arc::new(sailren::Sailren),
        Arc::new(baium::Baium),
        Arc::new(castle_chamberlain::CastleChamberlain),
        Arc::new(clan_hall_auctioneer::ClanHallAuctioneer),
        Arc::new(clan_hall_door_manager::ClanHallDoorManager),
        Arc::new(clan_hall_manager::ClanHallManager),
        Arc::new(valakas::Valakas),
        Arc::new(valakas_teleporters::ValakasTeleporters),
        Arc::new(core_boss::Core),
        Arc::new(dr_chaos::DrChaos),
        Arc::new(orfen::Orfen),
        Arc::new(queen_ant::QueenAnt),
        Arc::new(zaken::Zaken),
        Arc::new(teleport_with_charm::TeleportWithCharm),
        // ai/areas — slice 1: talk/teleporter NPCs.
        Arc::new(toma::Toma),
        Arc::new(black_judge::BlackJudge),
        Arc::new(elroki_teleporters::ElrokiTeleporters),
        Arc::new(pagan_teleporters::PaganTeleporters),
        Arc::new(tunatun::Tunatun),
        // ai/areas — slice 2: the small combat scripts.
        Arc::new(cave_maiden::CaveMaiden),
        Arc::new(pytan::Pytan),
        Arc::new(frozen_labyrinth::FrozenLabyrinth),
        Arc::new(pagan_keys::PaganKeys),
        Arc::new(hot_springs::HotSprings),
        Arc::new(plains_of_dion::PlainsOfDion),
        // ai/areas — slice 3: Den of Evil's Ragna Orcs (the zone's own
        // Kasha-eye script is @Disabled on this dist with no eye spawns).
        Arc::new(den_of_evil::RagnaOrcLeaders),
        Arc::new(den_of_evil::FrightenedRagnaOrc),
        // ai/areas — slice 4: the allied-tribe service NPCs (mirror pair).
        Arc::new(tribe_support::KetraOrcSupport),
        Arc::new(tribe_support::VarkaSilenosSupport),
        // ai/areas — slice 5.
        Arc::new(forge_of_the_gods::ForgeOfTheGods),
        // ai/areas — slice 6: the Beast Farm feeding chain (BeastFarm.java's
        // Gracia revamp NPCs never spawn on this dist — dead content).
        Arc::new(feedable_beasts::FeedableBeasts),
        // ai/areas — slice 7: Primeval Isle.
        Arc::new(primeval_isle::PrimevalIsle),
        // ai/areas — slice 8: the Four Sepulchers party dungeon.
        Arc::new(four_sepulchers::FourSepulchers),
        // ai/others — slice 1: the three wandering Mammon merchants (their
        // 30-minute relocation beat lives in `game_loop::area_npcs`).
        // ai/others — slice 2: the castle staff (CastleSideEffect is skipped —
        // it pushes the later-chronicle `ExCastleState`).
        Arc::new(castle_services::CastleBlacksmith),
        Arc::new(castle_services::CastleWarehouse),
        Arc::new(castle_services::CastleMercenaryManager),
        Arc::new(castle_services::CastleSiegeManager),
        Arc::new(castle_services::CastleTeleporter),
        // ai/others — slice 3: the small combat behaviours.
        Arc::new(mob_behaviours::PolymorphingOnAttack),
        Arc::new(mob_behaviours::PolymorphingAngel),
        Arc::new(mob_behaviours::TimakOrcTroopLeader),
        Arc::new(mob_behaviours::FleeMonsters),
        Arc::new(warrior_fishing_block::WarriorFishingBlock),
        Arc::new(mob_behaviours::FairyTrees),
        Arc::new(mob_behaviours::NonLethalableNpcs),
        // ai/others — slice 5: the talk/utility tail.
        Arc::new(misc_npcs::ArenaManager),
        Arc::new(misc_npcs::ToIVortex),
        Arc::new(misc_npcs::SymbolMaker),
        Arc::new(misc_npcs::RandomWalkingGuards),
        Arc::new(class_master::ClassMaster),
        Arc::new(healer_trainer::HealerTrainer),
        Arc::new(manor_manager::ManorManager),
        Arc::new(castle_court_magician::CastleCourtMagician),
        Arc::new(siege_guards::SiegeGuards),
        Arc::new(conquerable_halls::DevastatedCastle),
        Arc::new(conquerable_halls::FortressOfResistance),
        Arc::new(conquerable_halls::FortressOfTheDead),
        Arc::new(conquerable_halls::BANDIT_STRONGHOLD_SCRIPT),
        Arc::new(conquerable_halls::WILD_BEAST_RESERVE_SCRIPT),
        Arc::new(rainbow_springs_chateau::RainbowSpringsChateau),
        Arc::new(rooney::Rooney),
        Arc::new(rafforty::Rafforty),
        Arc::new(vervato::Vervato),
        Arc::new(venom::Venom::default()),
        Arc::new(monastery_of_silence::MonasteryOfSilence),
        Arc::new(ice_queens_castle::IceQueensCastle::default()),
        Arc::new(andreas_van_halter::AndreasVanHalter::default()),
        Arc::new(imperial_tomb_rooms::ImperialTombRooms::default()),
    ];
    QuestRegistry::new(scripts)
}
