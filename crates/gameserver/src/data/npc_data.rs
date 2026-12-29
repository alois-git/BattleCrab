//! The NPC templates (`data/stats/npcs/**/*.xml`): names, stats, AI, skills, drops and
//! minions of every monster and other NPC.

use crate::data::xml;
use std::collections::HashMap;
use std::sync::OnceLock;

use quick_xml::events::Event;
use tracing::info;

pub const NPCS_DIR: &str = "data/stats/npcs";

/// One item of a drop or spoil list.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct DropHolder {
    pub item_id: i32,
    pub min: i64,
    pub max: i64,
    /// In percent, from 0 to 100, with decimals.
    pub chance: f64,
}

/// Several drops that share one chance.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DropGroup {
    pub chance: f64,
    pub items: Vec<DropHolder>,
}

/// One `<npc>` row of a `<minions>` block.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MinionHolder {
    pub npc_id: i32,
    /// How many of this minion the leader keeps alive at once.
    pub count: i32,
    /// How long after its death it comes back to a living leader. 0 is never.
    pub respawn_secs: i32,
    /// The `<minions name="…">` list this row belongs to. Most leaders use `"Privates"`,
    /// which spawns together with the leader. The Ragna Orc leaders have `Privates1` to
    /// `3`, from which their script chooses.
    pub group: String,
}

/// The `<ai type="…">` attribute. Without it an NPC is a `FIGHTER`. Only `MAGE` and
/// `ARCHER` change what the AI does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum AiType {
    #[default]
    Fighter,
    Archer,
    Balanced,
    Mage,
    Healer,
    Corpse,
}

impl AiType {
    fn parse(s: &str) -> Self {
        match s {
            "ARCHER" => Self::Archer,
            "BALANCED" => Self::Balanced,
            "MAGE" => Self::Mage,
            "HEALER" => Self::Healer,
            "CORPSE" => Self::Corpse,
            _ => Self::Fighter,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NpcTemplate {
    pub id: i32,
    /// `displayId` attribute, defaults to `id`; `NpcInfo` sends `+1000000`.
    pub display_id: i32,
    pub level: i32,
    /// The `type` attribute, such as `Folk` or `Monster`.
    pub type_name: String,
    pub name: String,
    pub title: String,
    pub server_side_name: bool,
    pub server_side_title: bool,
    /// `<race>` as a number of [`crate::enums::Race`]. This can be a race of the players or
    /// a kind of creature, such as `UNDEAD` or `BEAST`. `None` if the file gives no race.
    pub race: Option<i32>,

    pub base_str: i32,
    pub base_int: i32,
    pub base_dex: i32,
    pub base_wit: i32,
    pub base_con: i32,
    pub base_men: i32,

    // <vitals> / <attack> / <defence> / <speed> (CreatureTemplate defaults).
    pub base_hp_max: f64,
    pub base_mp_max: f64,
    pub base_hp_reg: f64,
    pub base_mp_reg: f64,
    pub base_p_atk: f64,
    pub base_m_atk: f64,
    pub base_p_def: f64,
    pub base_m_def: f64,
    pub base_p_atk_spd: i32,
    pub base_m_atk_spd: i32,
    pub base_atk_range: i32,
    /// `<attack type>`: `FIST` unless set.
    pub base_attack_type: String,
    pub base_walk_spd: f64,
    pub base_run_spd: f64,

    // <collision>
    pub collision_radius: f64,
    pub collision_height: f64,
    /// The size while the `Grow` effect is active (`<radius grown>`, `<height grown>`). 0
    /// means that none is given, and the NPC then keeps its normal size.
    pub collision_radius_grown: f64,
    pub collision_height_grown: f64,

    /// The `random` attribute: how much the damage varies.
    pub base_rnd_dam: i32,
    /// The `critical` attribute: the critical rate before the DEX bonus and the factor of
    /// 10.
    pub base_crit_rate: f64,
    /// `<attack accuracy>`, added to the accuracy that comes from level and DEX.
    pub accuracy_bonus: f64,
    /// `<attack reuseDelay>`: the reload of a monster archer's bow, before
    /// attack speed.
    pub base_reuse_delay_ms: i32,
    /// `<hitTime>` / 1000: the part of the swing after which the blow lands,
    /// for example 0.39 for a wolf.
    pub hit_time_factor: Option<f64>,
    /// `<defence shield>` and `<defence shieldRate>`: a shield the monster
    /// blocks with, although it wears no item.
    pub base_shield_defence: f64,
    pub base_shield_rate_percent: f64,

    pub exp: f64,
    pub sp: f64,
    /// Raid points for the whole kill, shared by those who made it.
    pub raid_points: i32,

    /// How many seconds the corpse stays. `None` means the default from the settings.
    pub corpse_time: Option<i32>,
    /// `<exCrtEffect>`: whether this NPC can receive critical hits.
    pub ex_crt_effect: bool,

    /// Items that drop on their own, outside a group.
    pub drop_list_death: Vec<DropHolder>,
    /// Items that drop as a group with one chance.
    pub drop_groups: Vec<DropGroup>,
    /// What a spoiled monster gives to Sweeper. It is rolled when the monster dies.
    pub drop_list_spoil: Vec<DropHolder>,

    // <equipment>
    pub rhand: i32,
    pub lhand: i32,
    /// `<equipment weaponEnchant>`: the enchant glow of the weapon, shown if
    /// `EnableRandomEnchantEffect` is off. No NPC sets it at the moment.
    pub weapon_enchant: i32,

    // The flags of the `<status>` tag.
    pub attackable: bool,
    pub targetable: bool,
    pub talkable: bool,
    pub show_name: bool,
    pub can_move: bool,
    /// Whether manor seeds can be sown on this monster.
    pub can_be_sown: bool,
    /// The NPC cannot be killed: damage leaves it at least 1 HP. Such a monster never
    /// becomes a champion.
    pub undying: bool,
    pub flying: bool,
    pub random_walk: bool,
    /// Whether the NPC plays idle animations while it stands around.
    pub random_animation: bool,

    // <ai>
    /// Whether the monster attacks players on sight. If the file does not say, monsters do
    /// and all other NPCs do not. `aggro_range` is only the distance at which it looks for
    /// players, and passive monsters have one too.
    pub is_aggressive: bool,
    pub aggro_range: i32,
    pub clan_help_range: i32,
    /// `<ai type="…">`. A mage may cast each time its AI runs, without the skill chance
    /// roll and also while moving. An archer keeps its distance.
    pub ai_type: AiType,
    /// A monster other than a mage uses a skill if `random(100) < random(min, max)`. With
    /// the defaults 7 and 15 this is about 1 time in 9. No NPC sets its own values at the
    /// moment.
    pub min_skill_chance: i32,
    pub max_skill_chance: i32,
    /// The clans of this NPC (`<clanList>`). Two NPCs help each other if they share a clan,
    /// or if one of them has the clan `ALL`.
    pub clans: Vec<String>,
    /// The minions that spawn with this NPC.
    pub minions: Vec<MinionHolder>,
    /// NPCs that this one does not help, even if they are in the same clan.
    pub ignore_clan_npc_ids: Vec<i32>,

    /// The NPC's own skills as `(skill_id, level)`, from `<skillList>`. The passive ones,
    /// such as HP Increase (4408) or P. Def. (4412), are part of its stats. Without them it
    /// would only have the raw values of `<vitals>` and `<attack>`.
    ///
    /// The skills under `<parameters>` are for the AI and are not in this list.
    pub skill_list: Vec<(i32, i32)>,
    /// The `<param name value>` rows of `<parameters>`, such as `despawn_time`. Read them
    /// with [`Self::ai_param_f64`].
    pub ai_params: HashMap<String, String>,
    /// The `<skill name id level>` rows of `<parameters>`, such as the `union_skill` of a
    /// symbol. They are not in `skill_list`.
    pub ai_skill_params: HashMap<String, (i32, i32)>,
    /// The base resistance to each element, by
    /// [`Element::index`](crate::model::stats::Element::index).
    pub base_element_res: [i32; 6],
    /// The element of the monster's attacks and its power. `None` if it has none.
    pub base_attack_element: Option<(crate::model::stats::Element, i32)>,
}

impl NpcTemplate {
    /// A `<param>` as a number, or the default if it is missing.
    pub fn ai_param_f64(&self, name: &str, default: f64) -> f64 {
        self.ai_params
            .get(name)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    /// A `<param>` as a whole number, or the default if it is missing.
    pub fn ai_param_i32(&self, name: &str, default: i32) -> i32 {
        self.ai_params
            .get(name)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    /// Whether the NPC is one of the monster types, which players can attack freely.
    pub fn is_monster(&self) -> bool {
        matches!(
            self.type_name.as_str(),
            "Monster"
                | "Chest"
                | "ControllableMob"
                | "EventMonster"
                | "FeedableBeast"
                | "TamedBeast"
                | "GrandBoss"
                | "RaidBoss"
                | "FestivalMonster"
                | "RiftInvader"
        )
    }

    /// A town guard, who attacks players with karma. The guards of a siege have the type
    /// `Defender` instead.
    pub fn is_guard(&self) -> bool {
        self.type_name == "Guard"
    }

    /// Whether the two NPCs share a clan. `ALL` on either side matches every clan.
    pub fn shares_clan_with(&self, other: &NpcTemplate) -> bool {
        if self.clans.is_empty() || other.clans.is_empty() {
            return false;
        }
        if self.clans.iter().any(|c| c == "ALL") || other.clans.iter().any(|c| c == "ALL") {
            return true;
        }
        self.clans.iter().any(|c| other.clans.contains(c))
    }

    /// Whether the NPC can be attacked at all. The client gets this in `NpcInfo`, and it
    /// decides whether targeting the NPC shows its HP.
    pub fn is_attackable_class(&self) -> bool {
        self.is_monster()
            || matches!(
                self.type_name.as_str(),
                "Guard"
                    | "Defender"
                    | "FortCommander"
                    | "Doppelganger"
                    | "FriendlyMob"
                    | "FriendlyNpc"
            )
    }

    /// Whether a player can attack this NPC without holding Ctrl. Only monsters.
    pub fn is_auto_attackable(&self) -> bool {
        self.is_monster()
    }

    /// Whether this is a quest monster, which has "Quest" in its title. It never becomes a
    /// champion, because a champion has much more HP and would slow the quest down.
    pub fn is_quest_monster(&self) -> bool {
        self.title.contains("Quest")
    }

    /// Whether this is a raid boss or grand boss. The list of drops shows other rates for
    /// them.
    pub fn is_raid(&self) -> bool {
        matches!(self.type_name.as_str(), "RaidBoss" | "GrandBoss")
    }
}

/// One item that one NPC drops or gives when spoiled, for the drop search of the community
/// board.
#[derive(Debug, Clone)]
pub struct CbDrop {
    pub item_id: i32,
    pub npc_id: i32,
    pub npc_level: i32,
    pub min: i64,
    pub max: i64,
    /// The chance in percent, including the chance of the group.
    pub chance: f64,
    pub is_spoil: bool,
    pub is_raid: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct NpcData {
    by_id: HashMap<i32, NpcTemplate>,
    /// The NPCs that drop each item, for the drop search of the community board. It is
    /// built from `by_id` at the first search.
    ///
    /// A saved copy leaves it out, because `by_id` may have changed since.
    #[serde(skip)]
    drop_index: OnceLock<HashMap<i32, Vec<CbDrop>>>,
}

/// A copy starts without the drop index. [`NpcData::insert_for_test`] may change the copy,
/// and the drop search would still show the old templates.
impl Clone for NpcData {
    fn clone(&self) -> Self {
        Self {
            by_id: self.by_id.clone(),
            drop_index: OnceLock::new(),
        }
    }
}

impl NpcData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        Self::load_from_with(file_path, true)
    }

    /// Loads all templates. With `custom` it also reads `stats/npcs/custom/`, which
    /// contains for example the managers of the TvT event (70010 and 70011).
    ///
    /// The custom folder is read second, so a file there can replace a template.
    pub fn load_from_with(file_path: &str, custom: bool) -> Self {
        let mut by_id = HashMap::new();
        let dir = format!("{file_path}{NPCS_DIR}");
        {
            for path in xml::xml_files_in(&dir) {
                parse_file(&path, &mut by_id);
            }
            if custom {
                for path in xml::xml_files_in(format!("{dir}/custom")) {
                    parse_file(&path, &mut by_id);
                }
            }
        }
        info!("NpcData: Loaded {} NPCs.", by_id.len());
        Self {
            by_id,
            drop_index: OnceLock::new(),
        }
    }

    /// Every loaded template, in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = &NpcTemplate> {
        self.by_id.values()
    }

    pub fn get(&self, npc_id: i32) -> Option<&NpcTemplate> {
        self.by_id.get(&npc_id)
    }

    /// The first template with this name, in any case. If several share the name, any of
    /// them is returned. The admin spawn commands accept a name in place of an id.
    pub fn get_by_name(&self, name: &str) -> Option<&NpcTemplate> {
        self.by_id
            .values()
            .find(|t| t.name.eq_ignore_ascii_case(name))
    }

    /// All templates of the type `Monster` with this level, sorted by id so that the pages
    /// of the admin menu stay the same.
    pub fn monsters_of_level(&self, level: i32) -> Vec<&NpcTemplate> {
        let mut v: Vec<&NpcTemplate> = self
            .by_id
            .values()
            .filter(|t| t.level == level && t.type_name.eq_ignore_ascii_case("Monster"))
            .collect();
        v.sort_by_key(|t| t.id);
        v
    }

    /// All templates of the type `Folk` whose name starts with this text, sorted by id.
    /// Upper and lower case matter.
    pub fn folk_starting_with(&self, text: &str) -> Vec<&NpcTemplate> {
        let mut v: Vec<&NpcTemplate> = self
            .by_id
            .values()
            .filter(|t| t.type_name.eq_ignore_ascii_case("Folk") && t.name.starts_with(text))
            .collect();
        v.sort_by_key(|t| t.id);
        v
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self {
            by_id: HashMap::new(),
            drop_index: OnceLock::new(),
        }
    }

    /// Synthetic catalog for unit tests (same hook as `ItemData::from_templates`).
    #[doc(hidden)]
    pub fn from_templates(templates: Vec<NpcTemplate>) -> Self {
        Self {
            by_id: templates.into_iter().map(|t| (t.id, t)).collect(),
            drop_index: OnceLock::new(),
        }
    }

    /// All templates, in no particular order.
    pub fn all(&self) -> impl Iterator<Item = &NpcTemplate> {
        self.by_id.values()
    }

    /// The NPCs that drop each item, sorted by level. Built at the first call. Adena (57)
    /// is left out.
    pub fn drop_index(&self) -> &HashMap<i32, Vec<CbDrop>> {
        self.drop_index.get_or_init(|| {
            const ADENA_ID: i32 = crate::data::item_data::ADENA_ID;
            let mut index: HashMap<i32, Vec<CbDrop>> = HashMap::new();
            let add = |index: &mut HashMap<i32, Vec<CbDrop>>,
                       t: &NpcTemplate,
                       d: &DropHolder,
                       chance: f64,
                       is_spoil: bool| {
                if d.item_id == ADENA_ID {
                    return;
                }
                index.entry(d.item_id).or_default().push(CbDrop {
                    item_id: d.item_id,
                    npc_id: t.id,
                    npc_level: t.level,
                    min: d.min,
                    max: d.max,
                    chance,
                    is_spoil,
                    is_raid: t.is_raid(),
                });
            };
            // First the drops in groups, then the single ones, then the spoil list.
            for t in self.by_id.values() {
                for group in &t.drop_groups {
                    let group_chance = group.chance / 100.0;
                    for d in &group.items {
                        add(&mut index, t, d, d.chance * group_chance, false);
                    }
                }
                for d in &t.drop_list_death {
                    add(&mut index, t, d, d.chance, false);
                }
                for d in &t.drop_list_spoil {
                    add(&mut index, t, d, d.chance, true);
                }
            }
            for list in index.values_mut() {
                list.sort_by_key(|d| d.npc_level);
            }
            index
        })
    }

    /// Register one synthetic template (same hook as `SkillData::insert_for_test`).
    #[doc(hidden)]
    pub fn insert_for_test(&mut self, t: NpcTemplate) {
        self.by_id.insert(t.id, t);
    }
}

/// A template with the default values.
pub fn default_template(id: i32) -> NpcTemplate {
    NpcTemplate {
        id,
        display_id: id,
        level: 85,
        type_name: "Folk".to_string(),
        name: String::new(),
        title: String::new(),
        server_side_name: false,
        server_side_title: false,
        race: None,
        base_str: 40,
        base_int: 21,
        base_dex: 30,
        base_wit: 20,
        base_con: 43,
        base_men: 25,
        base_hp_max: 0.0,
        base_mp_max: 0.0,
        base_hp_reg: 0.0,
        base_mp_reg: 0.0,
        base_p_atk: 0.0,
        base_m_atk: 0.0,
        base_p_def: 0.0,
        base_m_def: 0.0,
        base_p_atk_spd: 300,
        base_m_atk_spd: 333,
        base_atk_range: 40,
        base_attack_type: "FIST".to_string(),
        base_walk_spd: 50.0,
        base_run_spd: 120.0,
        collision_radius: 0.0,
        collision_height: 0.0,
        collision_radius_grown: 0.0,
        collision_height_grown: 0.0,
        base_rnd_dam: 0,
        base_crit_rate: 4.0,
        accuracy_bonus: 0.0,
        base_reuse_delay_ms: 0,
        hit_time_factor: None,
        base_shield_defence: 0.0,
        base_shield_rate_percent: 0.0,
        exp: 0.0,
        sp: 0.0,
        raid_points: 0,
        corpse_time: None,
        ex_crt_effect: true,
        drop_list_death: Vec::new(),
        drop_groups: Vec::new(),
        drop_list_spoil: Vec::new(),
        rhand: 0,
        lhand: 0,
        weapon_enchant: 0,
        attackable: true,
        targetable: true,
        talkable: true,
        show_name: true,
        can_move: true,
        can_be_sown: false,
        undying: false,
        flying: false,
        random_walk: false,
        random_animation: true,
        is_aggressive: false,
        ai_type: AiType::Fighter,
        min_skill_chance: 7,
        max_skill_chance: 15,
        clans: Vec::new(),
        ignore_clan_npc_ids: Vec::new(),
        minions: Vec::new(),
        aggro_range: 0,
        clan_help_range: 0,
        skill_list: Vec::new(),
        ai_params: HashMap::new(),
        ai_skill_params: HashMap::new(),
        base_element_res: [0; 6],
        base_attack_element: None,
    }
}

fn parse_file(path: &std::path::Path, out: &mut HashMap<i32, NpcTemplate>) {
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };

    let mut cur: Option<NpcTemplate> = None;
    // `<attack>` and `<defence>` are used twice: under `<stats>`, which is what we want,
    // and under `<attribute>`, where they are elements.
    let mut in_attribute = false;
    // `<dropLists>` scope: which list `<item>` lines belong to.
    #[derive(PartialEq)]
    enum DropScope {
        None,
        Death,
        Spoil,
    }
    let mut drop_scope = DropScope::None;
    let mut cur_group: Option<DropGroup> = None;
    // `<corpseTime>` carries its value as element text.
    let mut in_corpse_time = false;
    let mut in_hit_time = false;
    let mut in_ex_crt_effect = false;
    let mut in_clan = false;
    let mut in_ignore_npc_id = false;
    // `<parameters>` can contain `<minions><npc …/></minions>`. These `<npc>` tags refer to
    // other templates and must not start a new one, or the rest of the leader's data would
    // be lost.
    let mut in_parameters = false;
    // Only the skills inside `<skillList>` are the NPC's own. Those in `<parameters>` are
    // for the AI.
    let mut in_skill_list = false;
    // `<parameters>` also has other `<npc>` rows, so the minions need a flag of their own.
    let mut in_minions = false;
    let mut minion_group = String::new();
    let mut in_race = false;

    for event in xml::events(&content) {
        let (e, self_closing) = match event {
            Event::Start(e) => (e, false),
            Event::Empty(e) => (e, true),
            Event::Text(text) => {
                if in_ex_crt_effect {
                    if let Some(t) = cur.as_mut() {
                        t.ex_crt_effect = text.trim().eq_ignore_ascii_case("true");
                    }
                } else if in_corpse_time {
                    if let Some(t) = cur.as_mut()
                        && let Ok(v) = text.trim().parse()
                    {
                        t.corpse_time = Some(v);
                    }
                } else if in_hit_time {
                    if let Some(t) = cur.as_mut()
                        && let Ok(per_mille) = text.trim().parse::<f64>()
                        && per_mille > 0.0
                    {
                        t.hit_time_factor = Some(per_mille / 1000.0);
                    }
                } else if in_clan {
                    if let Some(t) = cur.as_mut() {
                        let name = text.trim().to_string();
                        if !name.is_empty() {
                            t.clans.push(name);
                        }
                    }
                } else if in_ignore_npc_id {
                    if let Some(t) = cur.as_mut()
                        && let Ok(v) = text.trim().parse()
                    {
                        t.ignore_clan_npc_ids.push(v);
                    }
                } else if in_race && let Some(t) = cur.as_mut() {
                    t.race = parse_race(text.trim());
                }
                continue;
            }
            Event::End(e) => {
                match e.name().as_ref().to_ascii_lowercase().as_str() {
                    "parameters" => in_parameters = false,
                    "minions" => in_minions = false,
                    "skilllist" => in_skill_list = false,
                    // A minion's `</npc>` inside `<parameters>` must not flush
                    // the parent template.
                    "npc" if !in_parameters => {
                        if let Some(t) = cur.take() {
                            finish_template(t, out);
                        }
                    }
                    "attribute" => in_attribute = false,
                    "corpsetime" => in_corpse_time = false,
                    "hittime" => in_hit_time = false,
                    "excrteffect" => in_ex_crt_effect = false,
                    "race" => in_race = false,
                    "clan" => in_clan = false,
                    "ignorenpcid" => in_ignore_npc_id = false,
                    "drop" | "spoil" => drop_scope = DropScope::None,
                    "group" => {
                        if let (Some(t), Some(g)) = (cur.as_mut(), cur_group.take()) {
                            t.drop_groups.push(g);
                        }
                    }
                    _ => {}
                }
                continue;
            }
            _ => continue,
        };
        let name = e.name().as_ref().to_ascii_lowercase();
        match name.as_str() {
            "parameters" => in_parameters = !self_closing,
            "skilllist" => in_skill_list = !self_closing,
            // A skill of the NPC. The `<skill>` rows of `<parameters>` are handled below.
            "skill" if in_skill_list => {
                if let (Some(t), Some(id)) = (cur.as_mut(), attr_i32(&e, "id")) {
                    let level = attr_i32(&e, "level").unwrap_or(1);
                    t.skill_list.push((id, level));
                }
            }
            // A skill that an AI script asks for by its `name`. It is not one of the NPC's
            // normal skills.
            "skill" if in_parameters => {
                if let (Some(t), Some(pname), Some(id)) =
                    (cur.as_mut(), attr_str(&e, "name"), attr_i32(&e, "id"))
                {
                    let level = attr_i32(&e, "level").unwrap_or(1);
                    t.ai_skill_params.insert(pname, (id, level));
                }
            }
            // A number or text for the AI script, such as `despawn_time`.
            "param" if in_parameters => {
                if let (Some(t), Some(pname), Some(v)) =
                    (cur.as_mut(), attr_str(&e, "name"), attr_str(&e, "value"))
                {
                    t.ai_params.insert(pname, v);
                }
            }
            // An `<npc>` in `<parameters>` is not a new NPC but a minion of this one.
            "npc" if in_parameters => {
                if in_minions && let (Some(t), Some(id)) = (cur.as_mut(), attr_i32(&e, "id")) {
                    t.minions.push(MinionHolder {
                        npc_id: id,
                        count: attr_i32(&e, "count").unwrap_or(1),
                        respawn_secs: attr_i32(&e, "respawnTime").unwrap_or(0),
                        group: minion_group.clone(),
                    });
                }
                continue;
            }
            "npc" => {
                let Some(id) = attr_i32(&e, "id") else {
                    continue;
                };
                let mut t = default_template(id);
                if let Some(v) = attr_i32(&e, "displayId") {
                    t.display_id = v;
                }
                if let Some(v) = attr_i32(&e, "level") {
                    t.level = v;
                }
                if let Some(v) = attr_str(&e, "type") {
                    t.type_name = v;
                }
                t.name = attr_str(&e, "name").unwrap_or_default();
                t.title = attr_str(&e, "title").unwrap_or_default();
                // All NPCs except guards walk around by default.
                t.random_walk = t.type_name != "Guard";
                // Monsters attack on sight unless the file says otherwise.
                t.is_aggressive = t.is_monster();
                t.server_side_name = attr_bool(&e, "usingServerSideName").unwrap_or(false);
                t.server_side_title = attr_bool(&e, "usingServerSideTitle").unwrap_or(false);
                cur = Some(t);
            }
            "attribute" => in_attribute = true,
            "stats" => {
                if let Some(t) = cur.as_mut() {
                    set_i32(&e, "str", &mut t.base_str);
                    set_i32(&e, "int", &mut t.base_int);
                    set_i32(&e, "dex", &mut t.base_dex);
                    set_i32(&e, "wit", &mut t.base_wit);
                    set_i32(&e, "con", &mut t.base_con);
                    set_i32(&e, "men", &mut t.base_men);
                }
            }
            "vitals" => {
                if let Some(t) = cur.as_mut() {
                    set_f64(&e, "hp", &mut t.base_hp_max);
                    set_f64(&e, "mp", &mut t.base_mp_max);
                    set_f64(&e, "hpRegen", &mut t.base_hp_reg);
                    set_f64(&e, "mpRegen", &mut t.base_mp_reg);
                }
            }
            // The base resistance to the six elements.
            "defence" if in_attribute => {
                if let Some(t) = cur.as_mut() {
                    for (i, key) in ["fire" as &str, "water", "wind", "earth", "holy", "dark"]
                        .iter()
                        .enumerate()
                    {
                        if let Some(v) = attr_f64(&e, key) {
                            t.base_element_res[i] = v as i32;
                        }
                    }
                }
            }
            // The element of the attack. If there are several rows, the last one counts.
            "attack" if in_attribute => {
                if let (Some(t), Some(ty)) = (cur.as_mut(), attr_str(&e, "type"))
                    && let Some(el) = crate::model::stats::Element::from_xml(&ty)
                {
                    let v = attr_f64(&e, "value").unwrap_or(0.0) as i32;
                    t.base_attack_element = Some((el, v));
                }
            }
            "attack" if !in_attribute => {
                if let Some(t) = cur.as_mut() {
                    set_f64(&e, "physical", &mut t.base_p_atk);
                    set_f64(&e, "magical", &mut t.base_m_atk);
                    if let Some(v) = attr_f64(&e, "attackSpeed") {
                        t.base_p_atk_spd = v as i32;
                    }
                    set_i32(&e, "range", &mut t.base_atk_range);
                    if let Some(attack_type) = attr_str(&e, "type") {
                        t.base_attack_type = attack_type;
                    }
                    set_i32(&e, "random", &mut t.base_rnd_dam);
                    set_f64(&e, "critical", &mut t.base_crit_rate);
                    set_f64(&e, "accuracy", &mut t.accuracy_bonus);
                    set_i32(&e, "reuseDelay", &mut t.base_reuse_delay_ms);
                }
            }
            "defence" if !in_attribute => {
                if let Some(t) = cur.as_mut() {
                    set_f64(&e, "physical", &mut t.base_p_def);
                    set_f64(&e, "magical", &mut t.base_m_def);
                    set_f64(&e, "shield", &mut t.base_shield_defence);
                    set_f64(&e, "shieldRate", &mut t.base_shield_rate_percent);
                }
            }
            "walk" => {
                if let Some(t) = cur.as_mut()
                    && let Some(v) = attr_f64(&e, "ground")
                {
                    t.base_walk_spd = if v <= 0.0 { 0.1 } else { v };
                }
            }
            "run" => {
                if let Some(t) = cur.as_mut()
                    && let Some(v) = attr_f64(&e, "ground")
                {
                    t.base_run_spd = if v <= 0.0 { 0.1 } else { v };
                }
            }
            "acquire" => {
                if let Some(t) = cur.as_mut() {
                    set_f64(&e, "exp", &mut t.exp);
                    set_f64(&e, "sp", &mut t.sp);
                    set_i32(&e, "raidPoints", &mut t.raid_points);
                }
            }
            "equipment" => {
                if let Some(t) = cur.as_mut() {
                    set_i32(&e, "rhand", &mut t.rhand);
                    set_i32(&e, "lhand", &mut t.lhand);
                    set_i32(&e, "weaponEnchant", &mut t.weapon_enchant);
                }
            }
            "status" => {
                if let Some(t) = cur.as_mut() {
                    t.attackable = attr_bool(&e, "attackable").unwrap_or(true);
                    t.targetable = attr_bool(&e, "targetable").unwrap_or(true);
                    t.talkable = attr_bool(&e, "talkable").unwrap_or(true);
                    t.show_name = attr_bool(&e, "showName").unwrap_or(true);
                    t.can_move = attr_bool(&e, "canMove").unwrap_or(true);
                    t.can_be_sown = attr_bool(&e, "canBeSown").unwrap_or(false);
                    t.undying = attr_bool(&e, "undying").unwrap_or(false);
                    t.flying = attr_bool(&e, "flying").unwrap_or(false);
                    if let Some(v) = attr_bool(&e, "randomWalk") {
                        t.random_walk = v;
                    }
                    if let Some(v) = attr_bool(&e, "randomAnimation") {
                        t.random_animation = v;
                    }
                }
            }
            "ai" => {
                if let Some(t) = cur.as_mut() {
                    if let Some(v) = attr_bool(&e, "isAggressive") {
                        t.is_aggressive = v;
                    }
                    set_i32(&e, "aggroRange", &mut t.aggro_range);
                    set_i32(&e, "clanHelpRange", &mut t.clan_help_range);
                    if let Some(v) = attr_str(&e, "type") {
                        t.ai_type = AiType::parse(&v);
                    }
                    set_i32(&e, "minSkillChance", &mut t.min_skill_chance);
                    set_i32(&e, "maxSkillChance", &mut t.max_skill_chance);
                }
            }
            "corpsetime" => in_corpse_time = !self_closing,
            "hittime" => in_hit_time = !self_closing,
            "excrteffect" => in_ex_crt_effect = !self_closing,
            "race" => in_race = !self_closing,
            "minions" => {
                in_minions = !self_closing;
                if in_minions {
                    minion_group = attr_str(&e, "name").unwrap_or_else(|| "Privates".to_string());
                }
            }
            "clan" => in_clan = !self_closing,
            "ignorenpcid" => in_ignore_npc_id = !self_closing,
            "drop" => drop_scope = DropScope::Death,
            "spoil" => drop_scope = DropScope::Spoil,
            "group" => {
                cur_group = Some(DropGroup {
                    chance: attr_f64(&e, "chance").unwrap_or(0.0),
                    items: Vec::new(),
                });
            }
            "item" if drop_scope != DropScope::None || cur_group.is_some() => {
                let holder = DropHolder {
                    item_id: attr_i32(&e, "id").unwrap_or(0),
                    min: attr_i32(&e, "min").unwrap_or(1) as i64,
                    max: attr_i32(&e, "max").unwrap_or(1) as i64,
                    chance: attr_f64(&e, "chance").unwrap_or(0.0),
                };
                if let Some(g) = cur_group.as_mut() {
                    g.items.push(holder);
                } else if drop_scope == DropScope::Death {
                    if let Some(t) = cur.as_mut() {
                        t.drop_list_death.push(holder);
                    }
                } else if drop_scope == DropScope::Spoil
                    && let Some(t) = cur.as_mut()
                {
                    t.drop_list_spoil.push(holder);
                }
            }
            "radius" => {
                if let Some(t) = cur.as_mut() {
                    set_f64(&e, "normal", &mut t.collision_radius);
                    set_f64(&e, "grown", &mut t.collision_radius_grown);
                }
            }
            "height" => {
                if let Some(t) = cur.as_mut() {
                    set_f64(&e, "normal", &mut t.collision_height);
                    set_f64(&e, "grown", &mut t.collision_height_grown);
                }
            }
            _ => {}
        }
        // A tag without content has no end tag.
        if self_closing
            && name.as_str() == "npc"
            && let Some(t) = cur.take()
        {
            finish_template(t, out);
        }
    }
}

fn finish_template(mut t: NpcTemplate, out: &mut HashMap<i32, NpcTemplate>) {
    // An NPC with a walking speed of 0.1 or less counts as able to move, whatever `canMove`
    // says.
    if t.base_walk_spd <= 0.1 {
        t.can_move = true;
    }
    // The monsters of the Festival of Darkness always attack on sight and have no idle
    // animations.
    if t.type_name == "FestivalMonster" {
        t.is_aggressive = true;
        t.random_animation = false;
    }
    out.insert(t.id, t);
}

/// The number of the race in [`crate::enums::Race`], for a race of the players or a kind of
/// creature.
fn parse_race(text: &str) -> Option<i32> {
    let upper = text.to_ascii_uppercase();
    // Also accept the spelling "DARKELF".
    let normalized = if upper == "DARKELF" {
        "DARK_ELF"
    } else {
        upper.as_str()
    };
    crate::enums::Race::from_name(normalized).map(|r| r.ordinal())
}

/// The value of an attribute with its XML entities resolved. For example, the file has
/// `Singer &amp; Dancer Agathion`, and players must see "Singer & Dancer Agathion".
fn attr_str(e: &quick_xml::events::BytesStart, key: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == key)
        .map(|a| {
            a.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .map(std::borrow::Cow::into_owned)
                .unwrap_or_else(|_| a.value.into_owned())
        })
}

fn attr_i32(e: &quick_xml::events::BytesStart, key: &str) -> Option<i32> {
    attr_str(e, key).and_then(|v| v.parse().ok())
}

fn attr_f64(e: &quick_xml::events::BytesStart, key: &str) -> Option<f64> {
    attr_str(e, key).and_then(|v| v.parse().ok())
}

fn attr_bool(e: &quick_xml::events::BytesStart, key: &str) -> Option<bool> {
    attr_str(e, key).map(|v| v == "true")
}

fn set_i32(e: &quick_xml::events::BytesStart, key: &str, dst: &mut i32) {
    if let Some(v) = attr_i32(e, key) {
        *dst = v;
    }
}

fn set_f64(e: &quick_xml::events::BytesStart, key: &str, dst: &mut f64) {
    if let Some(v) = attr_f64(e, key) {
        *dst = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::dist;

    /// The bug this guards: `quick-xml` hands back the attribute's raw text,
    /// so an entity survives into the string a player reads.
    #[test]
    fn xml_entities_in_an_attribute_are_resolved() {
        let e = quick_xml::events::BytesStart::from_content(r#"npc name="a &amp; ""#, 3);
        assert_eq!(attr_str(&e, "name").as_deref(), Some("a & "));
    }

    #[test]
    fn loads_real_dist_files() {
        let data = dist::npcs();
        // The files have 7081 `<npc>` tags, and 538 of them are minions.
        assert_eq!(data.len(), 6543, "NPC templates");

        // Lector (30001).
        let t = data.get(30001).expect("npc 30001");
        assert_eq!(t.name, "Lector");
        assert_eq!(t.title, "Trader");
        assert_eq!(t.level, 70);
        assert_eq!(t.type_name, "Merchant");
        assert_eq!(t.base_hp_max, 2444.46819);
        assert_eq!(t.base_p_atk_spd, 253);
        assert_eq!(t.base_run_spd, 120.0);
        assert_eq!(t.collision_radius, 10.0);
        assert_eq!(t.collision_height, 24.0);
        assert_eq!(t.aggro_range, 1000);
        assert!(!t.is_monster());
        assert!(!t.is_aggressive, "Merchant, and isAggressive=false");
        assert_eq!(t.base_p_def, 295.91597);
        assert_eq!(t.base_m_def, 216.53847);

        // A real monster: Gremlin (id 20001).
        let g = data.get(20001).expect("npc 20001");
        assert!(g.is_monster());
        assert!(g.is_attackable_class());
        assert_eq!(g.base_rnd_dam, 30);
        assert_eq!(g.base_crit_rate, 4.0);
        // A passive monster also has an aggro range.
        assert_eq!(g.aggro_range, 1000);
        assert!(!g.is_aggressive);
        // Gora Werewolf (20012) has no `isAggressive`, so it attacks on sight. An NPC that
        // is not a monster does not.
        assert!(data.get(20012).expect("npc 20012").is_aggressive);
        assert!(!data.get(30141).expect("Folk 30141").is_aggressive);

        // Goblin (20003): adena 30 to 42 at 70 %, items and herbs, each in its group.
        let goblin = data.get(20003).expect("npc 20003");
        assert!(!goblin.is_aggressive);
        assert!(goblin.drop_list_death.is_empty());
        assert_eq!(goblin.drop_groups.len(), 9);
        let first = &goblin.drop_groups[0];
        assert_eq!(first.chance, 70.0);
        let adena = first.items.iter().find(|d| d.item_id == 57).expect("adena");
        assert_eq!((adena.min, adena.max, adena.chance), (30, 42, 100.0));
        // Goblin (20003) gives Magic Ring (33.3333 %), Recipe: Broad Sword and Charcoal.
        assert_eq!(goblin.drop_list_spoil.len(), 3);
        let magic_ring = goblin
            .drop_list_spoil
            .iter()
            .find(|d| d.item_id == 116)
            .expect("spoil Magic Ring");
        assert_eq!(magic_ring.chance, 33.3333);

        // <corpseTime> element text (pet Wolf 12077: 1200); absent = None.
        assert_eq!(data.get(12077).unwrap().corpse_time, Some(1200));
        assert_eq!(g.corpse_time, None);

        // Several monsters are called "Gremlin", so only the name is checked and not the
        // id.
        assert_eq!(
            data.get_by_name("Gremlin").map(|t| t.name.as_str()),
            Some("Gremlin")
        );
        assert_eq!(
            data.get_by_name("gremlin").map(|t| t.name.as_str()),
            Some("Gremlin")
        );
        assert!(data.get_by_name("NoSuchNpcName").is_none());

        // getAllMonstersOfLevel (spawn-by-level "List" buttons): exact level +
        // Monster type, id-sorted. Gremlin (20001) is level 1, type Monster.
        let lvl1 = data.monsters_of_level(1);
        assert!(
            lvl1.iter().any(|t| t.id == 20001),
            "Gremlin should be a level-1 Monster"
        );
        assert!(
            lvl1.iter()
                .all(|t| t.level == 1 && t.type_name.eq_ignore_ascii_case("Monster"))
        );
        assert!(
            lvl1.windows(2).all(|w| w[0].id <= w[1].id),
            "monsters_of_level sorted by id"
        );
        // Folk 30141 (Talloth) is not a monster of any level.
        assert!(!data.monsters_of_level(70).iter().any(|t| t.id == 30141));

        // The search by first letter only finds NPCs of the kind Folk.
        let t_folk = data.folk_starting_with("T");
        assert!(
            t_folk.iter().any(|t| t.id == 30141),
            "Talloth should list under 'T'"
        );
        assert!(
            t_folk
                .iter()
                .all(|t| t.type_name.eq_ignore_ascii_case("Folk") && t.name.starts_with('T'))
        );
    }

    /// The monsters of Primeval Isle have drops in groups.
    #[test]
    fn grouped_drops_parse() {
        let data = dist::npcs();
        let t = data
            .get(22119)
            .or_else(|| data.get(22100))
            .expect("a 221xx monster");
        // Every monster in that file carries grouped drops.
        assert!(
            !t.drop_groups.is_empty(),
            "npc {} should have drop groups",
            t.id
        );
        let group = &t.drop_groups[0];
        assert!(group.chance > 0.0);
        assert!(!group.items.is_empty());
    }

    #[test]
    fn drop_index_inverts_drops_and_excludes_adena() {
        let data = dist::npcs();
        let index = data.drop_index();
        // Adena (57) is on the list of items that are left out.
        assert!(
            !index.contains_key(&57),
            "adena excluded from the drop index"
        );
        // Goblin (20003) gives Magic Ring (116) when it is spoiled.
        let ring = index.get(&116).expect("Magic Ring indexed");
        let goblin_spoil = ring
            .iter()
            .find(|d| d.npc_id == 20003 && d.is_spoil)
            .expect("goblin spoils Magic Ring");
        assert_eq!(goblin_spoil.npc_level, data.get(20003).unwrap().level);
        // Each item's list is sorted by NPC level (ascending).
        assert!(
            ring.windows(2).all(|w| w[0].npc_level <= w[1].npc_level),
            "sorted by level"
        );
        // Cached: a second call returns the same populated map.
        assert!(
            std::ptr::eq(index, data.drop_index()),
            "drop index is built once and cached"
        );
    }

    #[test]
    fn status_flags_parse() {
        let data = dist::npcs();
        // A Life Control Tower.
        let t = data.get(13003).expect("npc 13003");
        assert!(!t.attackable);
        assert!(!t.can_move);
    }

    /// The minions of a leader must not end the leader's own template. Greyclaw Kutus
    /// (25001) has two kinds of minions, followed by its drops.
    #[test]
    fn npc_with_nested_minions_keeps_its_body_and_drops() {
        let data = dist::npcs();

        let boss = data
            .get(25001)
            .expect("npc 25001 must load despite nested minions");
        assert_eq!(boss.type_name, "RaidBoss");
        assert_eq!(boss.level, 23);
        assert_eq!(boss.drop_groups.len(), 3, "all 3 death-drop groups parsed");
        assert!(
            boss.drop_groups
                .iter()
                .flat_map(|g| &g.items)
                .any(|d| d.item_id == 6576),
            "Blessed Scroll: Enchant Armor (D) drop"
        );
        assert_eq!(boss.minions.len(), 2);

        // The minion ref must not have created/corrupted 25002: its own later
        // `<npc>` block is the real definition (a level-22 Monster).
        let minion = data.get(25002).expect("npc 25002 real block");
        assert_eq!(minion.type_name, "Monster");
        assert_eq!(minion.level, 22);
    }
}

#[cfg(test)]
mod clan_tests {
    use crate::data::dist;

    #[test]
    fn parses_minions_from_dist() {
        let data = dist::npcs();
        let leaders = data.all().filter(|t| !t.minions.is_empty()).count();
        let entries: usize = data.all().map(|t| t.minions.len()).sum();
        println!("MINION LEADERS={leaders} ENTRIES={entries}");
        assert_eq!(leaders, 305, "NPCs with followers in stats/npcs");
        assert_eq!(entries, 534, "follower lines in stats/npcs");

        // Greyclaw Kutus 25001 declares 25002 x3 and 25003 x1.
        let boss = data.get(25001).expect("25001 loads");
        assert!(!boss.minions.is_empty(), "3404 must carry its escort");
    }

    #[test]
    fn parses_clans_and_guards_from_dist() {
        let data = dist::npcs();
        let with_clans = data.all().filter(|t| !t.clans.is_empty()).count();
        let guards = data.all().filter(|t| t.is_guard()).count();
        let ignores = data
            .all()
            .filter(|t| !t.ignore_clan_npc_ids.is_empty())
            .count();
        println!("CLANS={with_clans} GUARDS={guards} IGNORES={ignores}");
        assert!(
            with_clans > 2000,
            "expected thousands of faction NPCs, got {with_clans}"
        );
        assert!(guards > 100, "expected ~186 Guard templates, got {guards}");
        assert!(
            ignores > 0,
            "expected some ignoreNpcId lists, got {ignores}"
        );

        // Cave Servant 20236 sits in a clanList that also carries ignoreNpcIds.
        if let Some(t) = data.get(20236) {
            assert!(!t.clans.is_empty(), "20236 should carry a clan");
        }
    }
}

#[cfg(test)]
mod race_tests {
    use crate::data::dist;

    /// The Newbie Guides have a race of the players, and monsters have a kind of creature.
    #[test]
    fn parses_playable_races_from_dist() {
        let data = dist::npcs();
        // One Newbie Guide per starter village. Id order is *not* race
        // order: 30601 is the Dwarven village (DWARF=4), 30602 the Orc one
        // (ORC=3).
        for (npc_id, race) in [(30598, 0), (30599, 1), (30600, 2), (30601, 4), (30602, 3)] {
            let t = data.get(npc_id).unwrap_or_else(|| panic!("{npc_id} loads"));
            assert_eq!(t.race, Some(race), "npc {npc_id} race");
        }
        // A monster's `<race>UNDEAD</race>` now parses too (24), and it's
        // still never equal to any playable race's ordinal (0-6).
        assert_eq!(
            data.get(20015).and_then(|t| t.race),
            Some(crate::enums::Race::Undead.ordinal()),
            "undead parses to its own Race ordinal"
        );
    }
}
