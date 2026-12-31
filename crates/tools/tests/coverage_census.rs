//! Checks that the server knows every name in the data of the skills a player can meet.
//!
//! The skill parser ignores an effect or condition it does not know, so such a skill would
//! load, cost MP and do nothing. The skill ids are read from the XML text and not with the
//! server's own loaders, so a mistake in those cannot hide a skill.

use gameserver::data::skill_data::SkillData;
use std::collections::BTreeSet;

mod common;
use common::{DIST, ids_in, learnable, scan};

/// The skills of players, NPCs, items and pets.
fn reachable() -> BTreeSet<i32> {
    let mut out = learnable();
    scan("data/stats/npcs", false, &[r#"<skill id=""#], &mut out);
    scan(
        "data/stats/items",
        false,
        &[r#"<skill id=""#, r#"skillId=""#],
        &mut out,
    );
    let pets = std::fs::read_to_string(format!("{DIST}data/PetSkillData.xml")).unwrap_or_default();
    ids_in(&pets, r#"skillId=""#, &mut out);
    out
}

#[test]
fn every_reachable_skill_uses_only_known_names() {
    let skills = SkillData::load_from(DIST);
    let reachable = reachable();
    assert_eq!(learnable().len(), 690);
    assert_eq!(reachable.len(), 1816);

    let unknown: Vec<String> = skills
        .gaps()
        .categories()
        .iter()
        .flat_map(|(category, names)| names.iter().map(move |entry| (category, entry)))
        .filter_map(|(category, (name, ids))| {
            let users: Vec<_> = ids.intersection(&reachable).collect();
            (!users.is_empty()).then(|| format!("{category} {name}: skills {users:?}"))
        })
        .collect();
    assert_eq!(unknown, Vec::<String>::new());
}
