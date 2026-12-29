//! `SkillCheckEnable`, `SkillCheckRemove` and `SkillCheckGM`: at login, the skills of a
//! character are compared with the skill trees. Which skills are allowed is tested in
//! `data::skill_tree`.

use super::*;
use crate::data::SkillCheckSettings;
use crate::model::components::skills::SkillBook;

/// A skill that no class can learn.
const ILLEGAL_SKILL: i32 = 999_001;

/// Build a world whose class 0 tree teaches exactly one skill, so "allowed"
/// and "illegal" are both unambiguous.
fn world_with_one_class_skill(check: SkillCheckSettings) -> World {
    let (mut world, ..) = test_world();
    world.data.skill_check = check;
    world
        .data
        .skill_trees
        .insert_for_test(0, skill_learn(3, 1, "Power Strike", 1, 0));
    world
}

fn char_with_skills(object_id: i32, skills: &[(i32, i32, i32)]) -> CharData {
    let mut chr = dummy_char(object_id, "Checked");
    chr.class_id = 0;
    chr.base_class_id = 0;
    chr.skills = skills.to_vec();
    chr
}

fn book_of(bundle: &crate::model::PlayerData) -> Vec<(i32, i32)> {
    let mut v: Vec<(i32, i32)> = bundle.skills.0.iter().map(|(&i, &l)| (i, l)).collect();
    v.sort_unstable();
    v
}

#[test]
fn an_illegal_row_is_removed_and_recorded_while_a_class_skill_survives() {
    let world = world_with_one_class_skill(SkillCheckSettings {
        enable: true,
        remove: true,
        gm: true,
    });
    let chr = char_with_skills(4101, &[(3, 1, 0), (ILLEGAL_SKILL, 1, 0)]);
    let bundle = crate::model::Player::from_char(&world.data, &chr);

    assert_eq!(
        book_of(&bundle),
        vec![(3, 1)],
        "only the class skill is kept"
    );
    assert_eq!(
        bundle.illegal_skills,
        vec![(ILLEGAL_SKILL, 1)],
        "and the removal is reported"
    );
}

/// With `SkillCheckRemove` off, a forbidden skill is only reported. An operator can use
/// this to see what would be removed.
#[test]
fn removal_is_a_separate_key_from_the_check_itself() {
    let world = world_with_one_class_skill(SkillCheckSettings {
        enable: true,
        remove: false,
        gm: true,
    });
    let chr = char_with_skills(4102, &[(3, 1, 0), (ILLEGAL_SKILL, 1, 0)]);
    let bundle = crate::model::Player::from_char(&world.data, &chr);

    assert_eq!(
        book_of(&bundle),
        vec![(3, 1), (ILLEGAL_SKILL, 1)],
        "nothing is removed"
    );
    assert_eq!(
        bundle.illegal_skills,
        vec![(ILLEGAL_SKILL, 1)],
        "but the audit still reports it"
    );
}

/// `SkillCheckEnable = False` — nothing runs at all, not even the audit.
#[test]
fn the_check_is_off_by_default() {
    let world = world_with_one_class_skill(SkillCheckSettings::default());
    let chr = char_with_skills(4103, &[(ILLEGAL_SKILL, 1, 0)]);
    let bundle = crate::model::Player::from_char(&world.data, &chr);

    assert_eq!(book_of(&bundle), vec![(ILLEGAL_SKILL, 1)]);
    assert!(bundle.illegal_skills.is_empty());
}

/// The setting is easy to misread: false means that GMs are not checked, and true that they
/// are checked like everyone else.
#[test]
fn skill_check_gm_false_exempts_a_gm_and_true_checks_them() {
    for (gm_key, expect_checked) in [(false, false), (true, true)] {
        let mut world = world_with_one_class_skill(SkillCheckSettings {
            enable: true,
            remove: true,
            gm: gm_key,
        });
        // `test_world`'s access table is empty, so nothing is a GM; load the
        // real one, where 100 is.
        world.data.admin = crate::data::AdminData::load_from(crate::data::DIST_GAME);
        let mut chr = char_with_skills(4104, &[(ILLEGAL_SKILL, 1, 0)]);
        chr.access_level = 100;
        let bundle = crate::model::Player::from_char(&world.data, &chr);

        assert_eq!(
            !bundle.illegal_skills.is_empty(),
            expect_checked,
            "SkillCheckGM = {gm_key}: a GM should {} be checked",
            if expect_checked { "" } else { "not" }
        );
        assert_eq!(
            book_of(&bundle).is_empty(),
            expect_checked,
            "SkillCheckGM = {gm_key}: and the skill should {} be removed",
            if expect_checked { "" } else { "not" }
        );
    }
}

/// A non-GM never holds the override, so the key does not reach them at all —
/// pinned so a future short-circuit ("skip the check when `!skill_check.gm`")
/// cannot quietly disable the whole feature.
#[test]
fn an_ordinary_character_is_checked_whatever_skill_check_gm_says() {
    for gm_key in [false, true] {
        let world = world_with_one_class_skill(SkillCheckSettings {
            enable: true,
            remove: true,
            gm: gm_key,
        });
        let chr = char_with_skills(4105, &[(ILLEGAL_SKILL, 1, 0)]);
        let bundle = crate::model::Player::from_char(&world.data, &chr);
        assert_eq!(
            bundle.illegal_skills,
            vec![(ILLEGAL_SKILL, 1)],
            "SkillCheckGM = {gm_key} must not affect a plain character"
        );
    }
}

/// Some valid skills are in no tree. They are marked in the skill data itself.
#[test]
fn an_excluded_from_check_skill_is_kept_though_no_tree_grants_it() {
    let mut world = world_with_one_class_skill(SkillCheckSettings {
        enable: true,
        remove: true,
        gm: true,
    });
    let mut skill = passive_clan_test_skill(ILLEGAL_SKILL);
    skill.excluded_from_check = true;
    world.data.skill_data.insert_for_test(skill);

    let chr = char_with_skills(4106, &[(ILLEGAL_SKILL, 1, 0)]);
    let bundle = crate::model::Player::from_char(&world.data, &chr);
    assert_eq!(book_of(&bundle), vec![(ILLEGAL_SKILL, 1)]);
    assert!(bundle.illegal_skills.is_empty());
}

/// Nobles get their skills from the `nobless` column at login, and these skills are not
/// saved. A saved row for one is therefore forbidden and removed, but the noble keeps the
/// skill.
///
/// The check must run before the noble skills are added, or it would remove them.
#[test]
fn noble_skills_come_from_the_column_and_survive_the_check() {
    let mut world = world_with_one_class_skill(SkillCheckSettings {
        enable: true,
        remove: true,
        gm: true,
    });
    world
        .data
        .skill_trees
        .set_noble_skills_for_test(vec![(1323, 1)]);

    let mut chr = char_with_skills(4107, &[(1323, 1, 0)]);
    chr.noble = true;
    let bundle = crate::model::Player::from_char(&world.data, &chr);
    assert_eq!(
        book_of(&bundle),
        vec![(1323, 1)],
        "the nobless keeps Noblesse Blessing"
    );

    // …and a character who is *not* a nobless does not, however the row got
    // into their table.
    let chr = char_with_skills(4108, &[(1323, 1, 0)]);
    let bundle = crate::model::Player::from_char(&world.data, &chr);
    assert!(
        book_of(&bundle).is_empty(),
        "a non-nobless holding the row loses it"
    );
    assert_eq!(bundle.illegal_skills, vec![(1323, 1)]);
}

/// The persistence half of the same rule: hero and noble skills must not reach
/// `character_skills`, because both are derived on the way in and a stored row
/// would outlive the status.
#[test]
fn hero_and_noble_skills_are_filtered_out_of_the_flush() {
    let (mut world, ..) = test_world();
    world
        .data
        .skill_trees
        .set_noble_skills_for_test(vec![(1323, 1)]);
    world
        .data
        .skill_trees
        .set_hero_skills_for_test(vec![(395, 1)]);
    let _rx = ingame_player(&mut world, 1, 4109, 0, 0, 0);
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&4109) {
        book.0.insert(1323, 1);
        book.0.insert(395, 1);
        book.0.insert(3, 1);
    }

    let save = crate::game_loop::net::build_save_data(&world, 4109).expect("save data");
    let stored: Vec<i32> = save.skills.iter().map(|&(id, _, _)| id).collect();
    assert_eq!(
        stored,
        vec![3],
        "only the learned class skill is written; hero 395 and noble 1323 are not"
    );
}
