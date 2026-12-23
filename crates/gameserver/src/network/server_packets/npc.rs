//! NPC packets: `NpcInfo`, `NpcHtmlMessage`, the `NpcSay` chat bubble and the
//! pet/summon owner views.

use commons::network::PacketWriter;

use super::opcodes;
use crate::data::npc_data::NpcTemplate;
use crate::model::inventory::PaperdollSlot;

/// CT_0 `ChatType.NPC_GENERAL` client id (the "Epilogue adjustment": Interlude
/// reuses `GENERAL`'s 0).
pub const CHAT_NPC_GENERAL: i32 = 0;
/// CT_0 `ChatType.NPC_SHOUT` client id (reuses `SHOUT`'s 1).
pub const CHAT_NPC_SHOUT: i32 = 1;

/// Port of CT_0 `serverpackets/NpcSay`: a chat bubble over an NPC. Interlude
/// has no client-side `NpcString` table, so the line is always literal text.
pub fn npc_say(npc_object_id: i32, chat_type: i32, npc_id: i32, text: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::NPC_SAY);
    w.write_i32(npc_object_id);
    w.write_i32(chat_type);
    w.write_i32(1_000_000 + npc_id);
    w.write_string(text);
    w.into_bytes()
}

/// Java `enums/Team.RED` — the champion aura.
const TEAM_RED: u8 = 2;

/// Port of `Creature.getTitle()`'s monster branch: with `ShowNpcLevel` /
/// `ShowNpcAggression` on, a monster's title becomes `Lv <level>` plus `[A]`
/// (template aggressive) / `[G]` (has a clan list and a clan-help range, i.e.
/// calls faction help), with the template title appended after. The trap
/// branch is skipped — traps are not modeled.
///
/// `champion_title` is `Some(ChampionTitle)` for a champion and `None`
/// otherwise — the config string travels in rather than the flag, because the
/// title lives in `ChampionMonsters.ini` while `cfg` here is `NpcConfig`.
/// Java has **two** champion arms and they
/// behave differently: inside the decorated-monster branch the title is
/// `"Champion " + decorated`, but the plain branch *replaces* the title with
/// `CHAMP_TITLE` outright rather than prefixing it. Both are reproduced.
pub fn npc_title(
    t: &NpcTemplate,
    cfg: &crate::config::NpcConfig,
    champion_title: Option<&str>,
) -> String {
    decorated_title(t, &t.title, cfg, champion_title)
}

/// [`npc_title`] over an explicit base title — CT_0 `AbstractNpcInfo` starts
/// from the template title when the template is `usingServerSideTitle`, else
/// from the instance's own `getTitle()`, then decorates it the same way.
fn decorated_title(
    t: &NpcTemplate,
    base: &str,
    cfg: &crate::config::NpcConfig,
    champion_title: Option<&str>,
) -> String {
    if !t.is_monster() || (!cfg.show_npc_level && !cfg.show_npc_aggression) {
        // Java: `if (isChampion()) return Config.CHAMP_TITLE;` — the template
        // title is dropped, not prefixed.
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
        // Java appends the separator space before checking the flags, so a
        // calm loner still gets "Lv 20 " — kept for byte parity.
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
    // Java: `return isChampion() ? Config.CHAMP_TITLE + " " + t1 : t1;` — here
    // it *is* a prefix, unlike the plain branch above.
    if let Some(champ) = champion_title {
        return format!("{champ} {title}");
    }
    title
}

/// The per-instance, per-moment state `NpcInfo`/`SummonInfo` read off the live
/// creature rather than its template — gathered once by
/// `game_loop::space::visibility::npc_live_state` so every builder agrees.
#[derive(Debug, Clone, Default)]
pub struct NpcLiveState {
    /// `getAbnormalVisualEffects()` — only the normal mask goes on the wire.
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

/// Every field of CT_0's `AbstractNpcInfo` record, in the order the three
/// subclasses (`NpcInfo`, `TrapInfo`, `SummonInfo`) write it.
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
    /// Run, walk, swim-run, swim-walk, fly-run, fly-walk — already divided by
    /// the move multiplier (Java `Math.round(speed / _moveMultiplier)`).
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

/// CT_0 `CreatureStat.getAttackSpeedMultiplier`: `(float) (1.1 * pAtkSpd /
/// basePAtkSpd)` — a float, widened to double by `writeDouble`.
pub fn atk_speed_multiplier(p_atk_spd: i32, base_p_atk_spd: i32) -> f64 {
    ((1.1 * p_atk_spd as f64) / base_p_atk_spd.max(1) as f64) as f32 as f64
}

/// Java `AbstractNpcInfo`'s speed block: each speed divided by the move
/// multiplier and rounded; the fly pair is zero unless the creature flies.
fn speed_block(speeds: &crate::model::components::stats::Speeds) -> ([i32; 6], f64) {
    let mult = speeds.client_move_multiplier();
    let div = |v: f64| {
        if mult > 0.0 {
            (v / mult).round() as i32
        } else {
            v as i32
        }
    };
    // `getRunSpeed()`/`getWalkSpeed()` return the swim stats in water.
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

/// Port of CT_0 `AbstractNpcInfo.NpcInfo` (0x16). The localisation pass
/// (`MULTILANG_ENABLE`) is skipped. `attackable` stands in for Java's
/// per-viewer `isAutoAttackable(attacker)`: the packet is built once and
/// broadcast, so it carries the template answer.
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

    // `Config.CHAMPION_ENABLE && isChampion()` — every champion consumer in
    // Java repeats the master gate rather than trusting the stored flag.
    let is_champion = npc.champion && champion_cfg.enable;
    let champion_title = is_champion.then_some(champion_cfg.title.as_str());
    // `Attackable.onRespawn`: `setTeam(champion ? RED : NONE)`, and only when
    // `ChampionAura` is on.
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
    // CT_0 `AbstractNpcInfo`'s title chain: "Invisible" for a hidden NPC;
    // otherwise the template title when the template is
    // `usingServerSideTitle`, else the instance's own title (a per-instance
    // `setTitle`, e.g. an EffectPoint seal naming its caster, falling back to
    // the template's), then the monster level/aggression decoration and the
    // champion prefix.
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

/// Port of CT_0 `AbstractNpcInfo.SummonInfo` (0x16, the `NPC_INFO` opcode) —
/// how everyone but the owner sees a servitor or pet. The title is the owner's
/// name while the owner is online; the title colour is always 1.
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
    // `_isSummoned ? 2 : _value` — 2 plays the summon animation, otherwise the
    // caller's value (Java passes 0 for a plain refresh, 1 on the teleport-in
    // path of `Summon.onTeleported`).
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

/// Everything CT_0's `PetInfo` / `PetStatusUpdate` write about the owner's own
/// summon. `summon_type` is Java `getSummonType()`: **1 = servitor, 2 = pet**.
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
    /// `getWeapon()` / `getArmor()`: a pet's r-hand / chest item ids, 0 for a
    /// servitor.
    pub weapon: i32,
    pub armor: i32,
    pub has_owner: bool,
    /// The `0 = teleported, 1 = default, 2 = summoned` byte.
    pub value: u8,
    pub name: &'a str,
    /// `getTitle()` — the owner's name.
    pub title: &'a str,
    pub pvp_flag: i32,
    pub karma: i32,
    /// `(current, max)` food — a servitor's remaining / total lifetime.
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

/// Port of CT_0 `serverpackets/PetInfo` — the owner's full view of their pet
/// or servitor (the status window, the summon's HP/food bars).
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

/// Port of CT_0 `serverpackets/PetStatusUpdate` — the owner's summon status
/// bars (HP/MP/food/exp) without the full `PetInfo`.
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

/// Port of CT_0 `serverpackets/PetStatusShow` — opens the owner's summon
/// status window (`summon_type`: 1 = servitor, 2 = pet).
pub fn pet_status_show(summon_type: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PET_STATUS_SHOW);
    w.write_i32(summon_type);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/PetDelete` — removes the summon from the
/// owner's pet window (`summon_type`: 1 = servitor, 2 = pet).
pub fn pet_delete(summon_type: i32, object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PET_DELETE);
    w.write_i32(summon_type);
    w.write_i32(object_id);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/NpcHtmlMessage` — the NPC dialog window
/// (`npcObjId`, html, `itemId`). `item_id` stays 0: the window is replaced by
/// the next html (or closed) on click.
pub fn npc_html_message(npc_object_id: i32, html: &str) -> Vec<u8> {
    npc_html_message_item(npc_object_id, 0, html)
}

/// `NpcHtmlMessage(npcObjId, itemId)`: a non-zero `item_id` marks the dialog
/// as item-bound, which the client does NOT close when a bypass button is
/// clicked — Java's `AdminHtml` sends every admin page as
/// `NpcHtmlMessage(0, 1)` so the GM menu survives its own buttons.
pub fn npc_html_message_item(npc_object_id: i32, item_id: i32, html: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::NPC_HTML_MESSAGE);
    w.write_i32(npc_object_id);
    w.write_string(clip_html(html));
    w.write_i32(item_id);
    w.into_bytes()
}

/// `AbstractHtmlPacket.setHtml`'s length guard: the client *crashes* on an
/// oversized dialog, so Java clips anything past 17 200 chars with a warning.
/// Counted in chars like Java's `substring` (never mid-UTF-8).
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

/// Port of `serverpackets/SetSummonRemainTime` — refreshes the summon's
/// remaining-lifetime bar. Sent on every upkeep tick.
pub fn set_summon_remain_time(max_time: i32, remaining: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SET_SUMMON_REMAIN_TIME);
    w.write_i32(max_time);
    w.write_i32(remaining);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/PetItemList` — the contents of the pet's own
/// inventory: a short count, then per item `type1`, object id, item id, count,
/// `type2`, a zero short, equipped, body-part mask, enchant and a zero short.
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

/// Port of CT_0 `serverpackets/PetInventoryUpdate` — changes to the pet's
/// inventory: a short count, then per item the change (1 added, 2 modified,
/// 3 removed) and the `PetItemList` fields. `inventory` is the pet's bag
/// after the change, read for the equipped flag.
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

/// Port of CT_0 `serverpackets/SpecialCamera` — the cinematic camera, used by the grand-boss
/// entry sequences (Valakas 19 times, Antharas 7).
///
/// **`range` is accepted and dropped.** Java's canonical constructor takes it,
/// stores every other parameter, and never assigns it — the wire carries eleven
/// ints and `range` is not one of them. It is kept in the signature so call
/// sites transcribe the Java argument list literally rather than silently
/// shifting every following parameter by one.
///
/// Java also ships an 11-arg overload that forwards `duration` and `range` into
/// each other's slots, so a caller's *range* is what gets written as the
/// duration. **The datapack uses it 38 times** — this doc used to claim nothing
/// did — and every one of them is in `ai/bosses/Frintezza`. The swap is applied
/// there, in `scripts/frintezza.rs::camera`, rather than here, so this function
/// stays the canonical 12-arg order that Antharas, Valakas and Dr. Chaos (all
/// 12-arg upstream, 36 sites) transcribe directly.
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

/// Port of `serverpackets/NicknameChanged` — `object_id`'s title is now
/// `title`. Broadcast beside a `UserInfo` so onlookers redraw the plate
/// without a full re-spawn.
pub fn nickname_changed(object_id: i32, title: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::NICK_NAME_CHANGED);
    w.write_i32(object_id);
    w.write_string(title);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/ShopPreviewInfo` — the "try on" outfit.
///
/// `slots` is the previewed item id per paperdoll slot; anything absent is 0
/// (the client draws what the character actually wears there).
///
/// The wire layout is CT_0's, quirks included: it leads with
/// `PAPERDOLL_TOTALSLOTS` (**17**) but then writes only **16** ints (no face
/// slot, underwear last), and the right hand is written **twice** — at the
/// r-hand position and again in the two-handed slot.
pub fn shop_preview_info(slots: &std::collections::HashMap<PaperdollSlot, i32>) -> Vec<u8> {
    use PaperdollSlot as P;
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SHOP_PREVIEW_INFO);
    w.write_i32(17); // CT_0 `Inventory.PAPERDOLL_TOTALSLOTS`, not the count that follows
    let at = |s: PaperdollSlot| slots.get(&s).copied().unwrap_or(0);
    for slot in [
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
        P::RHand, // written twice, as CT_0 does
        P::Hair,
        P::Under,
    ] {
        w.write_i32(at(slot));
    }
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

    /// The CT_0 `AbstractNpcInfo.NpcInfo.writeImpl` byte layout for Gina,
    /// with `enchant` as the trailing C4 enchant-effect int.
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

    /// `NpcInfo` byte layout, hand-computed against CT_0's
    /// `AbstractNpcInfo.NpcInfo.writeImpl`.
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

    /// `Creature.getTitle()` monster branch, per config combination.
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
        // Java writes the separator space even when no flag follows.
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
