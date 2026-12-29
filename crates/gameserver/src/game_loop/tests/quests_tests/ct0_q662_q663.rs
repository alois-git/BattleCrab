//! Tests of the card game quests 662 and 663.

use super::ct0_q222_q263::{event_page, give, kill_with, quest_rows, setup, talk_page};
use super::*;

fn items(quest: impl IntoIterator<Item = i32>, rewards: &[i32]) -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(quest);
    items.extend(rewards.iter().map(|&id| (id, "Reward", false)));
    items
}

fn var(world: &World, quest: &str, name: &str) -> Option<String> {
    quest_of(world, PLAYER, quest).and_then(|qs| qs.vars.get(name).cloned())
}

#[test]
fn q00662_a_triple_pays_the_30_hand() {
    const Q: &str = "Q00662_AGameOfCards";
    let (mut w, mut rx, n) = setup(61, &items([8765], &[959, 951]), &[30845]);
    talk_page!(w, rx, n[0], Q, "30845-01.htm");
    event_page!(w, rx, n[0], Q, "30845-03.htm", "30845-03.htm");
    kill_with(&mut w, 18001, &[499_999]);
    assert_eq!(item_count(&w, PLAYER, 8765), 1);
    give(&mut w, 8765, 49);
    talk_page!(w, rx, n[0], Q, "30845-05.htm");
    // Four equal cards pay 30 points.
    w.force_rolls([0, 0, 0, 0, 1]);
    event_page!(w, rx, n[0], Q, "30845-11.htm", "30845-11.htm");
    assert_eq!(
        (
            var(&w, Q, "state").as_deref(),
            var(&w, Q, "stateEx").as_deref()
        ),
        (Some("1010101"), Some("2"))
    );
    assert_eq!(item_count(&w, PLAYER, 8765), 0, "the 50 gems are spent");
    for turn in ["First", "Second", "Third", "Fourth"] {
        let page = event(&mut w, &mut rx, Q, turn).unwrap();
        assert!(
            page.contains("Put the first card face up"),
            "{turn}: still turning"
        );
    }
    let page = event(&mut w, &mut rx, Q, "Fifth").unwrap();
    assert!(
        page.contains("<font color=\"ff6f6f\">!</font>"),
        "the turned cards show"
    );
    assert_eq!(
        (item_count(&w, PLAYER, 959), item_count(&w, PLAYER, 951)),
        (2, 2)
    );
    assert_eq!(
        var(&w, Q, "state").as_deref(),
        Some("0"),
        "the table is cleared"
    );
}

#[test]
fn q00663_a_round_won_and_the_practice_game() {
    const Q: &str = "Q00663_SeductiveWhispers";
    let (mut w, mut rx, n) = setup(50, &items([8766], &[]), &[30846]);
    talk_page!(w, rx, n[0], Q, "30846-01.htm");
    event_page!(w, rx, n[0], Q, "30846-03.htm", "30846-03.htm");
    kill_with(&mut w, 20674, &[0]);
    assert_eq!(item_count(&w, PLAYER, 8766), 1, "every kill drops a bead");
    give(&mut w, 8766, 49);
    talk_page!(w, rx, n[0], Q, "30846-05.htm");
    event_page!(w, rx, n[0], Q, "30846-09.htm", "30846-09.htm");
    assert_eq!(item_count(&w, PLAYER, 8766), 0);
    // A Sun 5 (suit roll 0, number roll 4) is a five: round 1 is won.
    w.force_rolls([0, 4]);
    let page = event(&mut w, &mut rx, Q, "30846-14.htm").unwrap();
    assert!(page.contains("Sun Card: 5"), "the drawn card shows");
    assert_eq!(var(&w, Q, "state").as_deref(), Some("7"));
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, n[0], Q, "30846-21.htm", "30846-21.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 40000);
    // The one-bead practice game pays 800 on a five.
    give(&mut w, 8766, 1);
    event_page!(w, rx, n[0], Q, "30846-22.htm", "30846-22.htm");
    assert_eq!(var(&w, Q, "state").as_deref(), Some("1005"));
    w.force_rolls([1, 4]);
    let adena = adena_of(&w, PLAYER);
    let page = event(&mut w, &mut rx, Q, "30846-25.htm").unwrap();
    assert!(page.contains("Moon Card: 5"));
    assert_eq!(
        (adena_of(&w, PLAYER) - adena, var(&w, Q, "state").as_deref()),
        (800, Some("1"))
    );
}
