//! NPC packets: `NpcInfo`, `NpcHtmlMessage`, the `NpcSay` chat bubble and the
//! pet/summon owner views.

use commons::network::PacketWriter;

use super::opcodes;
use crate::data::npc_data::NpcTemplate;
use crate::model::inventory::PaperdollSlot;

/// The number of the chat for normal speech of an NPC, the same as for players.
pub const CHAT_NPC_GENERAL: i32 = 0;
/// The number of the chat for shouts of an NPC, the same as for players.
pub const CHAT_NPC_SHOUT: i32 = 1;

/// An NPC says something (0x02). The text is always sent as it is, because Interlude has no
/// table of NPC texts in the client.
pub fn npc_say(npc_object_id: i32, chat_type: i32, npc_id: i32, text: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::NPC_SAY);
    w.write_i32(npc_object_id);
    w.write_i32(chat_type);
    w.write_i32(1_000_000 + npc_id);
    w.write_string(text);
    w.into_bytes()
}

/// The red circle around a champion.
const TEAM_RED: u8 = 2;

/// The title of an NPC. With `ShowNpcLevel` or `ShowNpcAggression`, a monster's title
/// starts with its level (`Lv 20`), followed by `[A]` if it attacks on sight and `[G]` if
/// it helps its clan. The normal title comes last.
///
/// `champion_title` is the title for champions from the settings, or `None` for a normal
/// monster. It is put in front of a title with a level, but replaces a plain one.
pub fn npc_title(
    t: &NpcTemplate,
    cfg: &crate::config::NpcConfig,
    champion_title: Option<&str>,
) -> String {
    decorated_title(t, &t.title, cfg, champion_title)
}

/// Like [`npc_title`], but with another title in place of the template's.
fn decorated_title(
    t: &NpcTemplate,
    base: &str,
    cfg: &crate::config::NpcConfig,
    champion_title: Option<&str>,
) -> String {
    if !t.is_monster() || (!cfg.show_npc_level && !cfg.show_npc_aggression) {
        // The champion's title replaces the normal one here.
        if let Some(champ) = champion_title {
            return champ.to_string();
        }
        return base.to_string();
    }
    let mut title = String::new();
    if cfg.show_npc_level {
        title.push_str("Lv ");
        title.push_str(&t.level.to_string());
    }
    if cfg.show_npc_aggression {
        // The space is added even if no letter follows, as in "Lv 20 ".
        if !title.is_empty() {
            title.push(' ');
        }
        if t.is_aggressive {
            title.push_str("[A]");
        }
        if !t.clans.is_empty() && t.clan_help_range > 0 {
            title.push_str("[G]");
        }
    }
    if !base.is_empty() {
        title.push(' ');
        title.push_str(base);
    }
    // Here the champion's title goes in front.
    if let Some(champ) = champion_title {
        return format!("{champ} {title}");
    }
    title
}

/// The state of one NPC or summon that its template does not have.
/// `game_loop::space::visibility::npc_live_state` collects it, so all packets show the
/// same.
#[derive(Debug, Clone, Default)]
pub struct NpcLiveState {
    /// Only the normal visual effects are sent, not the special ones.
    pub aves: crate::model::skill::abnormal::AveMasks,
    /// `[clanId, crestId, allyId, allyCrestId]` of the owning castle / clan hall
    /// battle side, when the NPC displays one.
    pub clan: Option<[i32; 4]>,
    pub in_combat: bool,
    pub alike_dead: bool,
    pub p_atk_spd: i32,
    pub m_atk_spd: i32,
    pub in_water: bool,
    pub invisible: bool,
}

/// The fields that `NpcInfo` and `SummonInfo` share, in the order in which they are sent.
struct NpcInfoRecord<'a> {
    object_id: i32,
    display_id: i32,
    attackable: bool,
    x: i32,
    y: i32,
    z: i32,
    heading: i32,
    m_atk_spd: i32,
    p_atk_spd: i32,
    /// The speeds for running, walking, running and walking in water, and both for flying.
    /// They are already divided by the move multiplier.
    speeds: [i32; 6],
    move_multiplier: f64,
    atk_speed_multiplier: f64,
    collision_radius: f64,
    collision_height: f64,
    rhand: i32,
    chest: i32,
    lhand: i32,
    running: bool,
    in_combat: bool,
    alike_dead: bool,
    /// 0 none, 1 invisible, 2 play the summon animation.
    summon_state: u8,
    name: &'a str,
    title: &'a str,
    title_color: i32,
    pvp_flag: i32,
    karma: i32,
    abnormal_mask: u32,
    clan: [i32; 4],
    /// 1 in water, 2 flying, 0 otherwise.
    water_or_fly: u8,
    team: u8,
    enchant_effect: i32,
    flying: i32,
}

impl NpcInfoRecord<'_> {
    fn write(&self) -> Vec<u8> {
        let mut w = PacketWriter::with_capacity(192);
        w.write_u8(opcodes::NPC_INFO);
        w.write_i32(self.object_id);
        w.write_i32(self.display_id + 1_000_000);
        w.write_i32(self.attackable as i32);
        w.write_i32(self.x);
        w.write_i32(self.y);
        w.write_i32(self.z);
        w.write_i32(self.heading);
        w.write_i32(0);
        w.write_i32(self.m_atk_spd);
        w.write_i32(self.p_atk_spd);
        let [run, walk, swim_run, swim_walk, fly_run, fly_walk] = self.speeds;
        for v in [
            run, walk, swim_run, swim_walk, fly_run, fly_walk, fly_run, fly_walk,
        ] {
            w.write_i32(v);
        }
        w.write_f64(self.move_multiplier);
        w.write_f64(self.atk_speed_multiplier);
        w.write_f64(self.collision_radius);
        w.write_f64(self.collision_height);
        w.write_i32(self.rhand);
        w.write_i32(self.chest);
        w.write_i32(self.lhand);
        w.write_u8(1); // name above char
        w.write_u8(self.running as u8);
        w.write_u8(self.in_combat as u8);
        w.write_u8(self.alike_dead as u8);
        w.write_u8(self.summon_state);
        w.write_string(self.name);
        w.write_string(self.title);
        w.write_i32(self.title_color);
        w.write_i32(self.pvp_flag);
        w.write_i32(self.karma);
        w.write_i32(self.abnormal_mask as i32);
        for v in self.clan {
            w.write_i32(v);
        }
        w.write_u8(self.water_or_fly);
        w.write_u8(self.team);
        w.write_f64(self.collision_radius);
        w.write_f64(self.collision_height);
        w.write_i32(self.enchant_effect);
        w.write_i32(self.flying);
        w.into_bytes()
    }
}

/// `1.1 * attack speed / base attack speed`, with the precision of a 32-bit number.
pub fn atk_speed_multiplier(p_atk_spd: i32, base_p_atk_spd: i32) -> f64 {
    ((1.1 * p_atk_spd as f64) / base_p_atk_spd.max(1) as f64) as f32 as f64
}

/// The speeds divided by the move multiplier and rounded. Those for flying are 0 if the
/// creature does not fly.
fn speed_block(speeds: &crate::model::components::stats::Speeds) -> ([i32; 6], f64) {
    let mult = speeds.client_move_multiplier();
    let div = |v: f64| {
        if mult > 0.0 {
            (v / mult).round() as i32
        } else {
            v as i32
        }
    };
    // In the water, the swimming speeds are used.
    let (run, walk) = if speeds.swimming {
        (speeds.swim_run_spd, speeds.swim_walk_spd)
    } else {
        (speeds.run_spd, speeds.walk_spd)
    };
    (
        [
            div(run),
            div(walk),
            div(speeds.swim_run_spd),
            div(speeds.swim_walk_spd),
            0,
            0,
        ],
        mult,
    )
}

/// An NPC appears or changes (0x16). `attackable` comes from the template and not from the
/// player who sees the NPC, because everyone gets the same packet.
pub fn npc_info(
    v: &crate::model::npc::NpcView,
    t: &NpcTemplate,
    cfg: &crate::config::NpcConfig,
    champion_cfg: &crate::config::ChampionConfig,
    live: &NpcLiveState,
) -> Vec<u8> {
    let crate::model::npc::NpcView {
        npc,
        pos,
        vitals: _,
        speeds,
    } = v;

    // A monster only counts as a champion while champions are turned on.
    let is_champion = npc.champion && champion_cfg.enable;
    let champion_title = is_champion.then_some(champion_cfg.title.as_str());
    // A champion has the red circle only if `ChampionAura` is on.
    let team = if is_champion && champion_cfg.aura {
        TEAM_RED
    } else {
        npc.team
    };
    // `_name` stays empty (the client shows its own) unless the template asks
    // for the server-side name.
    let name = if t.server_side_name {
        t.name.as_str()
    } else {
        ""
    };
    // The title is "Invisible" for a hidden NPC. Otherwise it is the template's title if
    // `usingServerSideTitle` is set, or else the NPC's own one, such as a symbol with the
    // name of its caster. The level and the champion's title are added last.
    let title = if live.invisible {
        "Invisible".to_string()
    } else {
        let base = match &npc.title_override {
            Some(custom) if !t.server_side_title => custom.as_str(),
            _ => t.title.as_str(),
        };
        decorated_title(t, base, cfg, champion_title)
    };
    let mut abnormal_mask = live.aves.normal;
    if live.invisible {
        abnormal_mask |= crate::model::skill::abnormal::STEALTH_MASK;
    }
    let (speeds_arr, mult) = speed_block(speeds);
    NpcInfoRecord {
        object_id: npc.object_id,
        display_id: t.display_id,
        attackable: t.is_attackable_class() && t.type_name != "Guard",
        x: pos.x,
        y: pos.y,
        z: pos.z,
        heading: pos.heading,
        m_atk_spd: live.m_atk_spd,
        p_atk_spd: live.p_atk_spd,
        speeds: speeds_arr,
        move_multiplier: mult,
        atk_speed_multiplier: atk_speed_multiplier(live.p_atk_spd, t.base_p_atk_spd),
        collision_radius: npc.looks.collision_radius.unwrap_or(t.collision_radius),
        collision_height: npc.looks.collision_height.unwrap_or(t.collision_height),
        rhand: npc.looks.weapon_id.unwrap_or(t.rhand),
        chest: 0,
        lhand: t.lhand,
        running: speeds.running,
        in_combat: live.in_combat,
        alike_dead: live.alike_dead,
        summon_state: 0,
        name,
        title: &title,
        title_color: 0,
        pvp_flag: 0,
        karma: 0,
        abnormal_mask,
        clan: live.clan.unwrap_or_default(),
        water_or_fly: u8::from(live.in_water),
        team,
        enchant_effect: npc.enchant_effect,
        flying: 0,
    }
    .write()
}

/// What others see of a servitor or pet (0x16). The title is the name of its owner while
/// the owner is online.
#[allow(clippy::too_many_arguments)]
pub fn summon_info(
    object_id: i32,
    t: &NpcTemplate,
    pos: &crate::model::components::space::Position,
    speeds: &crate::model::components::stats::Speeds,
    live: &NpcLiveState,
    name: &str,
    owner_name: &str,
    attackable: bool,
    pvp_flag: i32,
    karma: i32,
    team: u8,
    // 2 plays the animation of summoning. Otherwise the caller chooses: 0 for a change and
    // 1 after a teleport.
    value: u8,
    summoned: bool,
) -> Vec<u8> {
    let (speeds_arr, mult) = speed_block(speeds);
    NpcInfoRecord {
        object_id,
        display_id: t.display_id,
        attackable,
        x: pos.x,
        y: pos.y,
        z: pos.z,
        heading: pos.heading,
        m_atk_spd: live.m_atk_spd,
        p_atk_spd: live.p_atk_spd,
        speeds: speeds_arr,
        move_multiplier: mult,
        atk_speed_multiplier: atk_speed_multiplier(live.p_atk_spd, t.base_p_atk_spd),
        collision_radius: t.collision_radius,
        collision_height: t.collision_height,
        rhand: t.rhand,
        chest: 0,
        lhand: 0,
        running: true, // "always running"
        in_combat: live.in_combat,
        alike_dead: live.alike_dead,
        summon_state: if summoned { 2 } else { value },
        name,
        title: owner_name,
        title_color: 1,
        pvp_flag,
        karma,
        abnormal_mask: live.aves.normal,
        clan: [0; 4],
        water_or_fly: u8::from(live.in_water),
        team,
        enchant_effect: t.weapon_enchant,
        flying: 0,
    }
    .write()
}

/// What the owner sees of a servitor or pet. `summon_type` is 1 for a servitor and 2 for a
/// pet.
pub struct PetInfoView<'a> {
    pub summon_type: i32,
    pub object_id: i32,
    pub display_id: i32,
    pub pos: &'a crate::model::components::space::Position,
    pub speeds: &'a crate::model::components::stats::Speeds,
    pub live: &'a NpcLiveState,
    /// The template's base P. Atk. Spd., the divisor of the attack-speed
    /// multiplier.
    pub base_p_atk_spd: i32,
    pub collision_radius: f64,
    pub collision_height: f64,
    /// The item ids of a pet's weapon and armor, or 0 for a servitor.
    pub weapon: i32,
    pub armor: i32,
    pub has_owner: bool,
    /// The `0 = teleported, 1 = default, 2 = summoned` byte.
    pub value: u8,
    pub name: &'a str,
    /// The name of the owner.
    pub title: &'a str,
    pub pvp_flag: i32,
    pub karma: i32,
    /// The food of a pet or the remaining time of a servitor, as `(current, max)`.
    pub fed: (i32, i32),
    pub hp: (i32, i32),
    pub mp: (i32, i32),
    pub sp: i32,
    pub level: i32,
    pub exp: i64,
    pub exp_this_level: i64,
    pub exp_next_level: i64,
    pub weight: i32,
    pub max_load: i32,
    pub p_atk: i32,
    pub p_def: i32,
    pub m_atk: i32,
    pub m_def: i32,
    pub accuracy: i32,
    pub evasion: i32,
    pub critical: i32,
    pub move_speed: i32,
    pub mountable: bool,
    pub team: u8,
    pub soulshots_per_hit: i32,
    pub spiritshots_per_hit: i32,
}

/// Everything the owner sees of a servitor or pet (0xB1), such as its status window with HP
/// and food.
pub fn pet_info(v: &PetInfoView) -> Vec<u8> {
    let (speeds, mult) = speed_block(v.speeds);
    let [run, walk, swim_run, swim_walk, fly_run, fly_walk] = speeds;
    let mut w = PacketWriter::with_capacity(320);
    w.write_u8(opcodes::PET_INFO);
    w.write_i32(v.summon_type);
    w.write_i32(v.object_id);
    w.write_i32(v.display_id + 1_000_000);
    w.write_i32(0); // 1 = attackable
    w.write_i32(v.pos.x);
    w.write_i32(v.pos.y);
    w.write_i32(v.pos.z);
    w.write_i32(v.pos.heading);
    w.write_i32(0);
    w.write_i32(v.live.m_atk_spd);
    w.write_i32(v.live.p_atk_spd);
    for s in [
        run, walk, swim_run, swim_walk, fly_run, fly_walk, fly_run, fly_walk,
    ] {
        w.write_i32(s);
    }
    w.write_f64(mult);
    w.write_f64(atk_speed_multiplier(v.live.p_atk_spd, v.base_p_atk_spd));
    w.write_f64(v.collision_radius);
    w.write_f64(v.collision_height);
    w.write_i32(v.weapon);
    w.write_i32(v.armor);
    w.write_i32(0); // left hand weapon
    w.write_u8(u8::from(v.has_owner));
    w.write_u8(u8::from(v.speeds.running));
    w.write_u8(u8::from(v.live.in_combat));
    w.write_u8(u8::from(v.live.alike_dead));
    w.write_u8(v.value);
    w.write_string(v.name);
    w.write_string(v.title);
    w.write_i32(1);
    w.write_i32(v.pvp_flag);
    w.write_i32(v.karma);
    w.write_i32(v.fed.0);
    w.write_i32(v.fed.1);
    w.write_i32(v.hp.0);
    w.write_i32(v.hp.1);
    w.write_i32(v.mp.0);
    w.write_i32(v.mp.1);
    w.write_i32(v.sp);
    w.write_i32(v.level);
    w.write_i64(v.exp);
    // "0% absolute value": never above the current exp.
    w.write_i64(v.exp_this_level.min(v.exp));
    w.write_i64(v.exp_next_level);
    w.write_i32(v.weight);
    w.write_i32(v.max_load);
    w.write_i32(v.p_atk);
    w.write_i32(v.p_def);
    w.write_i32(v.m_atk);
    w.write_i32(v.m_def);
    w.write_i32(v.accuracy);
    w.write_i32(v.evasion);
    w.write_i32(v.critical);
    w.write_i32(v.move_speed);
    w.write_i32(v.live.p_atk_spd);
    w.write_i32(v.live.m_atk_spd);
    w.write_i32(v.live.aves.normal as i32);
    w.write_i16(i16::from(v.mountable)); // ride button
    w.write_u8(if v.live.in_water { 1 } else { 0 }); // 1 = water, 2 = flying
    w.write_i16(0);
    w.write_u8(v.team);
    w.write_i32(v.soulshots_per_hit);
    w.write_i32(v.spiritshots_per_hit);
    w.into_bytes()
}

/// The HP, MP, food and XP of the owner's servitor or pet (0xB5).
pub fn pet_status_update(v: &PetInfoView) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PET_STATUS_UPDATE);
    w.write_i32(v.summon_type);
    w.write_i32(v.object_id);
    w.write_i32(v.pos.x);
    w.write_i32(v.pos.y);
    w.write_i32(v.pos.z);
    w.write_string(v.title);
    w.write_i32(v.fed.0);
    w.write_i32(v.fed.1);
    w.write_i32(v.hp.0);
    w.write_i32(v.hp.1);
    w.write_i32(v.mp.0);
    w.write_i32(v.mp.1);
    w.write_i32(v.level);
    w.write_i64(v.exp);
    w.write_i64(v.exp_this_level);
    w.write_i64(v.exp_next_level);
    w.into_bytes()
}

/// Opens the status window of a servitor (1) or pet (2) for its owner (0xB0).
pub fn pet_status_show(summon_type: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PET_STATUS_SHOW);
    w.write_i32(summon_type);
    w.into_bytes()
}

/// Removes a servitor (1) or pet (2) from its owner's window (0xB6).
pub fn pet_delete(summon_type: i32, object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PET_DELETE);
    w.write_i32(summon_type);
    w.write_i32(object_id);
    w.into_bytes()
}

/// Opens the dialog of an NPC (0x0F). A click on a button closes or replaces it.
pub fn npc_html_message(npc_object_id: i32, html: &str) -> Vec<u8> {
    npc_html_message_item(npc_object_id, 0, html)
}

/// Like [`npc_html_message`]. With an `item_id` other than 0, the window stays open when a
/// button is clicked. The admin pages use 1 for this.
pub fn npc_html_message_item(npc_object_id: i32, item_id: i32, html: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::NPC_HTML_MESSAGE);
    w.write_i32(npc_object_id);
    w.write_string(clip_html(html));
    w.write_i32(item_id);
    w.into_bytes()
}

/// Cuts a dialog after 17,200 characters, because a longer one crashes the client.
pub(super) fn clip_html(html: &str) -> &str {
    const HTML_MAX_CHARS: usize = 17200;
    match html.char_indices().nth(HTML_MAX_CHARS) {
        Some((cut, _)) => {
            tracing::warn!(
                "NpcHtmlMessage: html is too long ({} chars)! this will crash the client!",
                html.chars().count()
            );
            &html[..cut]
        }
        None => html,
    }
}

/// How long the servitor stays (0xD1).
pub fn set_summon_remain_time(max_time: i32, remaining: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SET_SUMMON_REMAIN_TIME);
    w.write_i32(max_time);
    w.write_i32(remaining);
    w.into_bytes()
}

/// The items in a pet's inventory (0xB2).
pub fn pet_item_list(
    inventory: &crate::model::inventory::Inventory,
    data: &crate::data::GameData,
) -> Vec<u8> {
    let entries: Vec<_> = crate::network::enter_world::templated_items(inventory, data).collect();

    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PET_ITEM_LIST);
    w.write_i16(entries.len() as i16);
    for (item, template) in &entries {
        let equipped = inventory.paperdoll_slot_of(item.object_id).is_some();
        w.write_i16(template.type1 as i16);
        w.write_i32(item.object_id);
        w.write_i32(item.item_id);
        w.write_i32(item.count.clamp(0, i32::MAX as i64) as i32);
        w.write_i16(template.type2 as i16);
        w.write_i16(0);
        w.write_i16(i16::from(equipped));
        w.write_i32(template.body_part);
        w.write_i16(item.enchant_level as i16);
        w.write_i16(0);
    }
    w.into_bytes()
}

/// Changes to a pet's inventory (0xB3), each with its type: 1 added, 2 changed, 3 removed.
/// `inventory` is the state after the change and tells whether an item is equipped.
pub fn pet_inventory_update(
    changes: &[crate::model::inventory::ItemChange],
    inventory: &crate::model::inventory::Inventory,
    data: &crate::data::GameData,
) -> Vec<u8> {
    use crate::model::inventory::ItemChange;
    let entries: Vec<_> = changes
        .iter()
        .filter_map(|c| {
            let item = c.instance();
            let template = data.item_data.get(item.item_id)?;
            let change: i16 = match c {
                ItemChange::Added(_) => 1,
                ItemChange::Modified(_) => 2,
                ItemChange::Removed(_) => 3,
            };
            Some((change, item, template))
        })
        .collect();

    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PET_INVENTORY_UPDATE);
    w.write_i16(entries.len() as i16);
    for (change, item, template) in &entries {
        let equipped = inventory.paperdoll_slot_of(item.object_id).is_some();
        w.write_i16(*change);
        w.write_i16(template.type1 as i16);
        w.write_i32(item.object_id);
        w.write_i32(item.item_id);
        w.write_i32(item.count.clamp(0, i32::MAX as i64) as i32);
        w.write_i16(template.type2 as i16);
        w.write_i16(0);
        w.write_i16(i16::from(equipped));
        w.write_i32(template.body_part);
        w.write_i16(item.enchant_level as i16);
        w.write_i16(0);
    }
    w.into_bytes()
}

/// Moves the player's camera, for the scenes with grand bosses (0xC7).
///
/// `range` is not part of the packet. It is only a parameter so that the calls keep the
/// same order as the scenes of the bosses. Frintezza's scenes exchange duration and range,
/// which `scripts/frintezza.rs::camera` handles.
#[allow(clippy::too_many_arguments)]
pub fn special_camera(
    object_id: i32,
    force: i32,
    angle1: i32,
    angle2: i32,
    time: i32,
    _range: i32,
    duration: i32,
    rel_yaw: i32,
    rel_pitch: i32,
    is_wide: i32,
    rel_angle: i32,
    unk: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SPECIAL_CAMERA);
    w.write_i32(object_id);
    w.write_i32(force);
    w.write_i32(angle1);
    w.write_i32(angle2);
    w.write_i32(time);
    w.write_i32(duration);
    w.write_i32(rel_yaw);
    w.write_i32(rel_pitch);
    w.write_i32(is_wide);
    w.write_i32(rel_angle);
    w.write_i32(unk);
    w.into_bytes()
}

/// A creature has a new title (0xCC). Others see it at once.
pub fn nickname_changed(object_id: i32, title: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::NICK_NAME_CHANGED);
    w.write_i32(object_id);
    w.write_string(title);
    w.into_bytes()
}

/// Shows what the character would look like with the items it tries on (0xF0). `slots` has
/// the item id for each slot, and the client shows the character's own item for a missing
/// one.
///
/// `two_handed_weapon` is 0, or the item id of the weapon if it needs both hands. Then it
/// appears twice.
pub fn shop_preview_info(
    slots: &std::collections::HashMap<PaperdollSlot, i32>,
    two_handed_weapon: i32,
) -> Vec<u8> {
    use PaperdollSlot as P;
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SHOP_PREVIEW_INFO);
    let at = |s: PaperdollSlot| slots.get(&s).copied().unwrap_or(0);
    for slot in [
        P::Under,
        P::REar,
        P::LEar,
        P::Neck,
        P::RFinger,
        P::LFinger,
        P::Head,
        P::RHand,
        P::LHand,
        P::Gloves,
        P::Chest,
        P::Legs,
        P::Feet,
        P::Cloak,
    ] {
        w.write_i32(at(slot));
    }
    w.write_i32(two_handed_weapon);
    w.write_i32(at(P::Hair));
    w.into_bytes()
}

#[cfg(test)]
mod tests {
    use commons::network::PacketWriter;

    /// The Gina fixture shared by the `NpcInfo` layout tests: a Folk NPC with
    /// a server-side name, run 120 / walk 60, pAtkSpd 300 / mAtkSpd 333.
    fn gina() -> (
        crate::data::npc_data::NpcTemplate,
        crate::model::npc::Npc,
        crate::model::components::space::Position,
        crate::model::components::stats::Vitals,
        crate::model::components::stats::Speeds,
    ) {
        let mut t = crate::data::npc_data::default_template(30001);
        t.name = "Gina".into();
        t.server_side_name = true;
        t.level = 5;
        t.base_hp_max = 100.0;
        t.base_mp_max = 50.0;
        let (npc, (mut pos, _region, vitals, speeds, _collision, _attack, _ai, _aggro, _buffs)) =
            crate::model::npc::Npc::for_test(0x4000_0001, 30001, 100, 200, -300, 100, 50);
        pos.heading = 4000;
        (t, npc, pos, vitals, speeds)
    }

    /// The expected packet for Gina. `enchant` is the last number, the glow of her weapon.
    fn gina_expected(enchant: i32) -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_u8(0x16); // NPC_INFO
        w.write_i32(0x4000_0001);
        w.write_i32(1_030_001); // display id + 1000000
        w.write_i32(0); // Folk is not auto-attackable
        w.write_i32(100);
        w.write_i32(200);
        w.write_i32(-300);
        w.write_i32(4000); // heading
        w.write_i32(0);
        w.write_i32(333); // m atk spd
        w.write_i32(300); // p atk spd
        // run, walk, swim run, swim walk, fly run, fly walk, fly run, fly walk
        for v in [120, 60, 0, 0, 0, 0, 0, 0] {
            w.write_i32(v);
        }
        w.write_f64(1.0); // move multiplier (walking at base walk speed)
        w.write_f64(1.1_f32 as f64); // (float) 1.1 * pAtkSpd / basePAtkSpd
        w.write_f64(0.0); // collision radius (template)
        w.write_f64(0.0); // collision height (template)
        w.write_i32(0); // rhand
        w.write_i32(0); // chest
        w.write_i32(0); // lhand
        w.write_u8(1); // name above char
        w.write_u8(0); // running
        w.write_u8(0); // in combat
        w.write_u8(0); // alike dead
        w.write_u8(0); // not summoned
        w.write_string("Gina");
        w.write_string(""); // template title
        w.write_i32(0); // title color
        w.write_i32(0); // pvp flag
        w.write_i32(0); // karma
        w.write_i32(0); // abnormal visual effects
        for _ in 0..4 {
            w.write_i32(0); // clan, crest, ally, ally crest
        }
        w.write_u8(0); // water / fly
        w.write_u8(0); // team
        w.write_f64(0.0); // collision radius
        w.write_f64(0.0); // collision height
        w.write_i32(enchant);
        w.write_i32(0); // flying
        w.into_bytes()
    }

    fn gina_live() -> super::NpcLiveState {
        super::NpcLiveState {
            p_atk_spd: 300,
            m_atk_spd: 333,
            ..Default::default()
        }
    }

    #[test]
    fn npc_info_layout_matches_java() {
        let (t, npc, pos, vitals, speeds) = gina();
        let v = crate::model::npc::NpcView {
            npc: &npc,
            pos: &pos,
            vitals: &vitals,
            speeds: &speeds,
        };
        assert_eq!(
            super::npc_info(
                &v,
                &t,
                &crate::config::NpcConfig::default(),
                &crate::config::ChampionConfig::default(),
                &gina_live(),
            ),
            gina_expected(0)
        );
    }

    /// `EnableRandomEnchantEffect`: an NPC whose weapon glows writes the level
    /// in the C4 enchant-effect int; nothing else changes.
    #[test]
    fn npc_info_carries_the_weapon_enchant_glow() {
        let (t, mut npc, pos, vitals, speeds) = gina();
        npc.enchant_effect = 12;
        let v = crate::model::npc::NpcView {
            npc: &npc,
            pos: &pos,
            vitals: &vitals,
            speeds: &speeds,
        };
        assert_eq!(
            super::npc_info(
                &v,
                &t,
                &crate::config::NpcConfig::default(),
                &crate::config::ChampionConfig::default(),
                &gina_live(),
            ),
            gina_expected(12)
        );
    }

    /// The title for each combination of the settings.
    #[test]
    fn npc_title_level_and_aggression_flags() {
        let mut t = crate::data::npc_data::default_template(20001);
        t.type_name = "Monster".into();
        t.level = 20;
        t.is_aggressive = true;
        t.clans = vec!["ORC_CLAN".into()];
        t.clan_help_range = 300;

        let mut cfg = crate::config::NpcConfig::default();
        assert_eq!(super::npc_title(&t, &cfg, None), ""); // both off → template title
        cfg.show_npc_level = true;
        cfg.show_npc_aggression = true;
        assert_eq!(super::npc_title(&t, &cfg, None), "Lv 20 [A][G]");

        t.is_aggressive = false;
        t.clan_help_range = 0;
        // The space is there even without a letter after it.
        assert_eq!(super::npc_title(&t, &cfg, None), "Lv 20 ");

        cfg.show_npc_level = false;
        t.is_aggressive = true;
        t.title = "Raid Fighter".into();
        assert_eq!(super::npc_title(&t, &cfg, None), "[A] Raid Fighter");

        // Non-monsters keep their template title untouched.
        t.type_name = "Folk".into();
        assert_eq!(super::npc_title(&t, &cfg, None), "Raid Fighter");
    }
}
