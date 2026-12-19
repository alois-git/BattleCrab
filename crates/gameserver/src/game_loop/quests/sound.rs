//! CT_0 `QuestSound` — every constant under its Java name, so a port of
//! `playSound(player, QuestSound.X)` is `ctx.play_sound(QuestSound::X)` with
//! `use crate::game_loop::quests::QuestSound;`. The value is the client sound
//! name `PlaySound` carries (a raw string from Java `playSound(player, "...")`
//! goes to `play_sound` unchanged).

#![allow(dead_code)]

pub struct QuestSound;

#[allow(non_upper_case_globals)]
impl QuestSound {
    pub const ITEMSOUND_QUEST_ACCEPT: &str = "ItemSound.quest_accept";
    pub const ITEMSOUND_QUEST_MIDDLE: &str = "ItemSound.quest_middle";
    pub const ITEMSOUND_QUEST_FINISH: &str = "ItemSound.quest_finish";
    pub const ITEMSOUND_QUEST_ITEMGET: &str = "ItemSound.quest_itemget";
    pub const ITEMSOUND_QUEST_TUTORIAL: &str = "ItemSound.quest_tutorial";
    pub const ITEMSOUND_QUEST_GIVEUP: &str = "ItemSound.quest_giveup";
    pub const ITEMSOUND_QUEST_BEFORE_BATTLE: &str = "ItemSound.quest_before_battle";
    pub const ITEMSOUND_QUEST_JACKPOT: &str = "ItemSound.quest_jackpot";
    pub const ITEMSOUND_QUEST_FANFARE_1: &str = "ItemSound.quest_fanfare_1";
    pub const ITEMSOUND_QUEST_FANFARE_2: &str = "ItemSound.quest_fanfare_2";
    pub const ITEMSOUND_QUEST_FANFARE_MIDDLE: &str = "ItemSound.quest_fanfare_middle";
    pub const ITEMSOUND_ARMOR_WOOD: &str = "ItemSound.armor_wood_3";
    pub const ITEMSOUND_ARMOR_CLOTH: &str = "ItemSound.item_drop_equip_armor_cloth";
    pub const AMDSOUND_ED_CHIMES: &str = "AmdSound.ed_chimes_05";
    pub const HORROR_01: &str = "horror_01";
    pub const AMBSOUND_HORROR_01: &str = "AmbSound.dd_horror_01";
    pub const AMBSOUND_HORROR_03: &str = "AmbSound.d_horror_03";
    pub const AMBSOUND_HORROR_15: &str = "AmbSound.d_horror_15";
    pub const ITEMSOUND_ARMOR_LEATHER: &str = "ItemSound.itemdrop_armor_leather";
    pub const ITEMSOUND_WEAPON_SPEAR: &str = "ItemSound.itemdrop_weapon_spear";
    pub const AMBSOUND_MT_CREAK: &str = "AmbSound.mt_creak01";
    pub const AMBSOUND_EG_DRON: &str = "AmbSound.eg_dron_02";
    pub const SKILLSOUND_HORROR_02: &str = "SkillSound5.horror_02";
    pub const CHRSOUND_MHFIGHTER_CRY: &str = "ChrSound.MHFighter_cry";
    pub const AMDSOUND_WIND_LOOT: &str = "AmdSound.d_wind_loot_02";
    pub const INTERFACESOUND_CHARSTAT_OPEN: &str = "InterfaceSound.charstat_open_01";
    pub const AMDSOUND_HORROR_02: &str = "AmdSound.dd_horror_02";
    pub const CHRSOUND_FDELF_CRY: &str = "ChrSound.FDElf_Cry";
    pub const AMBSOUND_WINGFLAP: &str = "AmbSound.t_wingflap_04";
    pub const AMBSOUND_THUNDER: &str = "AmbSound.thunder_02";
    pub const AMBSOUND_DRONE: &str = "AmbSound.ed_drone_02";
    pub const AMBSOUND_CRYSTAL_LOOP: &str = "AmbSound.cd_crystal_loop";
    pub const AMBSOUND_PERCUSSION_01: &str = "AmbSound.dt_percussion_01";
    pub const AMBSOUND_PERCUSSION_02: &str = "AmbSound.ac_percussion_02";
    pub const ITEMSOUND_BROKEN_KEY: &str = "ItemSound2.broken_key";
    pub const ITEMSOUND_SIREN: &str = "ItemSound3.sys_siren";
    pub const ITEMSOUND_ENCHANT_SUCCESS: &str = "ItemSound3.sys_enchant_success";
    pub const ITEMSOUND_ENCHANT_FAILED: &str = "ItemSound3.sys_enchant_failed";
    pub const ITEMSOUND_SOW_SUCCESS: &str = "ItemSound3.sys_sow_success";
    pub const SKILLSOUND_HORROR_1: &str = "SkillSound5.horror_01";
    pub const SKILLSOUND_HORROR_2: &str = "SkillSound5.horror_02";
    pub const SKILLSOUND_ANTARAS_FEAR: &str = "SkillSound3.antaras_fear";
    pub const SKILLSOUND_JEWEL_CELEBRATE: &str = "SkillSound2.jewel.celebrate";
    pub const SKILLSOUND_LIQUID_MIX: &str = "SkillSound5.liquid_mix_01";
    pub const SKILLSOUND_LIQUID_SUCCESS: &str = "SkillSound5.liquid_success_01";
    pub const SKILLSOUND_LIQUID_FAIL: &str = "SkillSound5.liquid_fail_01";
    pub const ETCSOUND_ELROKI_SONG_FULL: &str = "EtcSound.elcroki_song_full";
    pub const ETCSOUND_ELROKI_SONG_1ST: &str = "EtcSound.elcroki_song_1st";
    pub const ETCSOUND_ELROKI_SONG_2ND: &str = "EtcSound.elcroki_song_2nd";
    pub const ETCSOUND_ELROKI_SONG_3RD: &str = "EtcSound.elcroki_song_3rd";
    pub const BS01_A: &str = "BS01_A";
    pub const BS02_A: &str = "BS02_A";
    pub const BS03_A: &str = "BS03_A";
    pub const BS04_A: &str = "BS04_A";
    pub const BS06_A: &str = "BS06_A";
    pub const BS07_A: &str = "BS07_A";
    pub const BS08_A: &str = "BS08_A";
    pub const BS01_D: &str = "BS01_D";
    pub const BS02_D: &str = "BS02_D";
    pub const BS05_D: &str = "BS05_D";
    pub const BS07_D: &str = "BS07_D";
}
