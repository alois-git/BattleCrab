//! The names of the client sounds that quests play with `ctx.play_sound`.

pub struct QuestSound;

#[allow(non_upper_case_globals)]
impl QuestSound {
    pub const ITEMSOUND_QUEST_ACCEPT: &str = "ItemSound.quest_accept";
    pub const ITEMSOUND_QUEST_MIDDLE: &str = "ItemSound.quest_middle";
    pub const ITEMSOUND_QUEST_FINISH: &str = "ItemSound.quest_finish";
    pub const ITEMSOUND_QUEST_ITEMGET: &str = "ItemSound.quest_itemget";
    pub const ITEMSOUND_QUEST_GIVEUP: &str = "ItemSound.quest_giveup";
    pub const ITEMSOUND_QUEST_BEFORE_BATTLE: &str = "ItemSound.quest_before_battle";
    pub const ITEMSOUND_QUEST_JACKPOT: &str = "ItemSound.quest_jackpot";
    pub const ITEMSOUND_QUEST_FANFARE_2: &str = "ItemSound.quest_fanfare_2";
    pub const ITEMSOUND_ARMOR_WOOD: &str = "ItemSound.armor_wood_3";
    pub const AMDSOUND_WIND_LOOT: &str = "AmdSound.d_wind_loot_02";
    pub const INTERFACESOUND_CHARSTAT_OPEN: &str = "InterfaceSound.charstat_open_01";
    pub const AMBSOUND_DRONE: &str = "AmbSound.ed_drone_02";
    pub const ITEMSOUND_BROKEN_KEY: &str = "ItemSound2.broken_key";
    pub const ITEMSOUND_ENCHANT_SUCCESS: &str = "ItemSound3.sys_enchant_success";
    pub const ITEMSOUND_ENCHANT_FAILED: &str = "ItemSound3.sys_enchant_failed";
    pub const ETCSOUND_ELROKI_SONG_FULL: &str = "EtcSound.elcroki_song_full";
}
