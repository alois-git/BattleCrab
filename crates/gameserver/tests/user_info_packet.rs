use gameserver::data::GameData;
use gameserver::model::Player;
use gameserver::model::PlayerView;
use gameserver::model::components::space::{Collision, Position};
use gameserver::model::components::stats::{
    BaseStats, CombatStats, PlayerVitals, Speeds, StatModifiers, Vitals,
};
use gameserver::network::server_packets::CharInfoState;
use gameserver::network::user_info::user_info;

#[tokio::test]
async fn user_info_test() {
    // Assuming you have your imports and a mock user object:
    // let user = User { id: "some_account_name".to_string() };
    // let object_id = 268_476_204;

    let player = Player {
        object_id: 268_476_204,
        name: "Adelante".to_string(),
        account: "Adelante".to_string(), // Maps to m.user_id
        title: "".to_string(),

        access_level: 0,
        name_color: gameserver::model::DEFAULT_NAME_COLOR,
        title_color: gameserver::model::DEFAULT_TITLE_COLOR,

        hero_aura: false,

        is_noble: false,

        class_index: 0,

        subclasses: Vec::new(),
        skills_by_index: Default::default(),
        reuses_by_index: Default::default(),
        team: 0,
        on_event: false,
        registered_on_event: false,
        hennas_by_index: Default::default(),
        shortcuts_by_index: Default::default(),

        base_level: 1,

        base_exp: 0,

        base_sp: 0,
        is_hero: false,
        tele_mode: Default::default(),
        blink_active: false,
        falling_until_tick: 0,
        level: 1,
        class_id: 10,
        base_class_id: 10, // Defaulting to class_id
        race: 0,           // Maps to m.race_id
        is_female: true,

        exp: 0,
        sp: 0,
        karma: 0,
        pk_kills: 0,
        pvp_kills: 0,
        cursed_weapon_equipped_id: 0,
        charges: 0,
        charges_seq: 0,
        vitality_points: 0,
        pccafe_points: 0,
        newbie: false,
        in_seven_signs_dungeon: false,
        wants_peace: 0,
        pc_cafe_seq: 0,
        prime_points: 0,
        fame: 0,
        // The golden packet below was captured with recom-left/have = 0.
        rec_have: 0,
        rec_left: 0,
        last_recom_date: 0,
        recommended: Vec::new(),

        // Extracted from your m.variables JSON string / sample fields
        clan_id: 0,
        clan_privs: 0,
        clan_leader: false,
        pledge_class: 0,
        clan_create_expiry_time: 0,
        clan_join_expiry_time: 0,
        create_date: String::new(),
        power_grade: 0,
        ally_id: 0,
        siege_state: 0,
        siege_side: 0,
        pledge_type: 0,
        lvl_joined_academy: 0,
        apprentice: 0,
        sponsor: 0,
        clan_crest_id: 0,
        clan_crest_large_id: 0,
        ally_crest_id: 0,
        face: 1,       // m.face / visualFaceId
        hair_style: 3, // visualHairStyleId
        hair_color: 2, // visualHairColorId

        cast_seq: 0,
        pending_revive: false,
        teleporting: false,
        jailed: false,
        sitting: false,
        selling_buffs: false,
        sell_buff_list: Vec::new(),
        last_petition_gm_name: None,
        snoop_listeners: Vec::new(),
        snooped: Vec::new(),
        gm_hidden: false,
        quest_zone_id: 0,
        charged_shots: 0,
        auto_shots: Vec::new(),
        mount_type: 0,
        mount_npc_id: 0,
        mount_level: 0,
        mount_feed: 0,
        mount_collar_object_id: 0,
        char_info_pending: false,
        trade_refusal: false,
        cond_overrides: 0,
        store_type: 0,
        spawn_protect_end_tick: 0,
        lost_exp_on_death: 0,
        revive_request: None,
        summon_request: None,
        pending_pet_collar: None,
        pending_mercenary_ticket: None,
    };
    let position = Position {
        x: -90939,
        y: 248_138,
        z: -3563,
        heading: 0,
    };
    let vitals = Vitals {
        max_hp: 98,
        cur_hp: 98.0,
        max_mp: 59,
        cur_mp: 59.0,
        dead: false,
    };
    let pvitals = PlayerVitals {
        max_cp: 49,
        cur_cp: 49.0,
    };
    let base = BaseStats {
        str_: 22,
        dex: 21,
        con: 27,
        int_: 41,
        wit: 20,
        men: 39,
    };
    let speeds = Speeds {
        run_spd: 0.0,
        walk_spd: 0.0,
        swim_run_spd: 0.0,
        swim_walk_spd: 0.0,
        move_multiplier: 1.0,
        base_run_spd: 0.0,
        base_walk_spd: 0.0,
        base_swim_run_spd: 0.0,
        base_swim_walk_spd: 0.0,
        running: true,
        swimming: false,
        swamp_multiplier: 1.0,
    };
    let collision = Collision {
        radius: 0.0,
        height: 0.0,
    };
    let combat = CombatStats {
        accuracy: 31,
        magic_accuracy: 31,
        ..Default::default()
    };
    let inventory = gameserver::model::inventory::Inventory::default();
    let mods = StatModifiers::default();
    let skills = gameserver::model::components::skills::SkillBook::default();
    let view = PlayerView {
        p: &player,
        pos: &position,
        vitals: &vitals,
        pvitals: &pvitals,
        base: &base,
        speeds: &speeds,
        collision: &collision,
        combat: &combat,
        inventory: &inventory,
        pvp_flag: 0,
        in_matching_room: false,
        mods: &mods,
        skills: &skills,
        cursed_weapon_level: 0,
        in_water: false,
    };
    let gd = GameData::load_from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../dist/game/"));
    let state = CharInfoState {
        max_load: 69_000,
        current_load: 1_234,
        inventory_limit: 80,
        atk_speed_multiplier: 1.0,
        ..Default::default()
    };
    let packet = user_info(&view, &gd, &state);

    // Expected bytes, written field by field in CT_0 `serverpackets/UserInfo`
    // order (Interlude opcode 0x04).
    let mut e = Expected::default();
    e.u8(0x04);
    e.i32(-90939); // x
    e.i32(248_138); // y
    e.i32(-3563); // z
    e.i32(0); // vehicle object id
    e.i32(268_476_204); // object id
    e.string("Adelante");
    e.i32(0); // race
    e.i32(1); // female
    e.i32(10); // base class
    e.i32(1); // level
    e.i64(0); // exp
    for stat in [22, 21, 27, 41, 20, 39] {
        e.i32(stat); // STR DEX CON INT WIT MEN
    }
    e.i32(98); // max hp
    e.i32(98); // cur hp
    e.i32(59); // max mp
    e.i32(59); // cur mp
    e.i32(0); // sp
    e.i32(1_234); // current load
    e.i32(69_000); // max load
    e.i32(20); // 20 = no weapon equipped
    for _ in 0..17 * 2 {
        e.i32(0); // paperdoll object ids, then display ids
    }
    // "c6 new h's" around the weapon augmentation id (twice).
    for _ in 0..14 {
        e.i16(0);
    }
    e.i32(0);
    for _ in 0..12 {
        e.i16(0);
    }
    e.i32(0);
    for _ in 0..4 {
        e.i16(0);
    }
    e.i32(0); // pAtk
    e.i32(0); // pAtkSpd
    e.i32(0); // pDef
    e.i32(0); // evasion
    e.i32(31); // accuracy
    e.i32(0); // crit
    e.i32(0); // mAtk
    e.i32(0); // mAtkSpd
    e.i32(0); // pAtkSpd again
    e.i32(0); // mDef
    e.i32(0); // pvp flag
    e.i32(0); // karma
    for _ in 0..8 {
        e.i32(0); // run/walk/swim run/swim walk/fly run/fly walk x2
    }
    e.f64(1.0); // move multiplier
    e.f64(1.0); // attack speed multiplier
    e.f64(0.0); // collision radius
    e.f64(0.0); // collision height
    e.i32(3); // hair style
    e.i32(2); // hair color
    e.i32(1); // face
    e.i32(0); // builder level (isGM)
    e.string(""); // title
    e.i32(0); // clan id
    e.i32(0); // clan crest
    e.i32(0); // ally id
    e.i32(0); // ally crest
    e.i32(0); // relation
    e.u8(0); // mount type
    e.u8(0); // private store type
    e.u8(0); // crystallize button
    e.i32(0); // pk kills
    e.i32(0); // pvp kills
    e.i16(0); // cubic count
    e.u8(0); // in party match room
    e.i32(0); // abnormal visual effects
    e.u8(0); // inside water
    e.i32(0); // clan privileges
    e.i16(0); // recommendations left
    e.i16(0); // recommendations have
    e.i32(0); // mount npc id
    e.i16(80); // inventory limit
    e.i32(10); // class id
    e.i32(0); // special effects
    e.i32(49); // max cp
    e.i32(49); // cur cp
    e.u8(0); // weapon enchant effect
    e.u8(0); // team
    e.i32(0); // clan crest large id
    e.u8(0); // noble
    e.u8(0); // hero aura
    e.u8(0); // fishing
    e.i32(0); // fish x
    e.i32(0); // fish y
    e.i32(0); // fish z
    e.i32(gameserver::model::DEFAULT_NAME_COLOR);
    e.u8(1); // running
    e.i32(0); // pledge class
    e.i32(0); // pledge type
    e.i32(gameserver::model::DEFAULT_TITLE_COLOR);
    e.i32(0); // cursed weapon level

    assert_eq!(e.0, packet);
    assert_eq!(gameserver::network::user_info::abnormal_mask_of(&packet), 0);
}

/// Little-endian packet byte builder, independent of the library's writer.
#[derive(Default)]
struct Expected(Vec<u8>);

impl Expected {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn i16(&mut self, v: i16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn i64(&mut self, v: i64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f64(&mut self, v: f64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    /// UTF-16LE, NUL-terminated.
    fn string(&mut self, s: &str) {
        for c in s.encode_utf16() {
            self.0.extend_from_slice(&c.to_le_bytes());
        }
        self.0.extend_from_slice(&[0, 0]);
    }
}
