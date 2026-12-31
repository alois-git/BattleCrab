//! The guards that defend a castle during a siege (`data/CastleGarrisons.xml`).

use std::collections::HashMap;

use quick_xml::events::Event;

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_str};
use crate::model::siege::SiegeSpawn;

const GARRISONS_FILE: &str = "data/CastleGarrisons.xml";

/// The guards of one castle. A castle that belongs to a clan has only a few of
/// them; its lord posts mercenaries.
#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Garrison {
    pub without_owner: Vec<SiegeSpawn>,
    pub with_owner: Vec<SiegeSpawn>,
}

pub fn load_garrisons(file_path: &str) -> HashMap<i32, Garrison> {
    let mut garrisons: HashMap<i32, Garrison> = HashMap::new();
    let Ok(content) = std::fs::read_to_string(format!("{file_path}{GARRISONS_FILE}")) else {
        tracing::warn!("CastleGarrisons: {GARRISONS_FILE} is missing.");
        return garrisons;
    };
    let mut castle_id = 0;
    let mut has_owner = false;
    for event in xml::events_trimmed(&content) {
        let (Event::Start(e) | Event::Empty(e)) = event else {
            continue;
        };
        match e.name().as_ref() {
            "garrison" => {
                castle_id = attr_i32(&e, "castleId").unwrap_or(0);
                has_owner = attr_str(&e, "owner").as_deref() == Some("CLAN");
            }
            "guard" => {
                let number = |name: &str| attr_i32(&e, name).unwrap_or(0);
                let garrison = garrisons.entry(castle_id).or_default();
                let guards = if has_owner {
                    &mut garrison.with_owner
                } else {
                    &mut garrison.without_owner
                };
                guards.push(SiegeSpawn {
                    npc_id: number("npcId"),
                    x: number("x"),
                    y: number("y"),
                    z: number("z"),
                    heading: number("heading"),
                });
            }
            _ => {}
        }
    }
    garrisons
}

/// Writes a new guard to the garrison of the castle without an owner.
pub fn save_guard(file_path: &str, castle_id: i32, guard: &SiegeSpawn) -> std::io::Result<()> {
    let path = format!("{file_path}{GARRISONS_FILE}");
    let content = std::fs::read_to_string(&path)?;
    let garrison = format!("<garrison castleId=\"{castle_id}\" owner=\"NPC\">");
    let end = content
        .find(&garrison)
        .and_then(|start| {
            content[start..]
                .find("\t</garrison>")
                .map(|len| start + len)
        })
        .ok_or(std::io::ErrorKind::InvalidData)?;
    let SiegeSpawn {
        npc_id,
        x,
        y,
        z,
        heading,
    } = guard;
    let line = format!(
        "\t\t<guard npcId=\"{npc_id}\" x=\"{x}\" y=\"{y}\" z=\"{z}\" heading=\"{heading}\" />\n"
    );
    std::fs::write(
        path,
        format!("{}{line}{}", &content[..end], &content[end..]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::DIST_GAME;

    #[test]
    fn a_castle_without_an_owner_has_the_larger_garrison() {
        let garrisons = load_garrisons(DIST_GAME);
        let sizes = (1..=9).map(|castle_id| {
            let garrison = &garrisons[&castle_id];
            (garrison.without_owner.len(), garrison.with_owner.len())
        });
        let expected = [
            (360, 24),
            (360, 24),
            (360, 24),
            (360, 24),
            (385, 21),
            (360, 24),
            (535, 48),
            (504, 44),
            (526, 52),
        ];
        assert!(sizes.eq(expected));
    }

    /// The guards must stand on the battlefield, and the guard script must know
    /// them, or they would not fight.
    #[test]
    fn every_guard_fights_for_its_castle() {
        let npcs = crate::data::NpcData::load_from(DIST_GAME);
        let zones = crate::data::zone_data::ZoneData::load_from(DIST_GAME);
        for (castle_id, garrison) in load_garrisons(DIST_GAME) {
            for guard in garrison.without_owner.iter().chain(&garrison.with_owner) {
                let template = npcs.get(guard.npc_id).expect("the guard exists");
                assert_eq!(template.type_name, "Defender", "{guard:?}");
                assert!(crate::scripts::is_siege_guard(guard.npc_id), "{guard:?}");
                assert_eq!(
                    zones.siege_castle_at(guard.x, guard.y, guard.z),
                    Some(castle_id),
                    "{guard:?}"
                );
            }
        }
    }
}
