//! The 3x3 bingo board shared by Q384 (Warehouse Keeper's Pastime) and Q386
//! (Stolen Dignity), as their CT_0 scripts keep it in two quest variables:
//! `numbers`, the board's cells in order (`"4 9 1 7 2 8 3 5 6"`), and
//! `selected`, the picked numbers at their cells (`"? 9 ? ? ? ? ? 5 ?"`).
//! Without a board (`numbers` unset) Java throws; these return `None`.

use crate::game_loop::quests::QuestCtx;

const NUMBERS: &str = "numbers";
const SELECTED: &str = "selected";

/// The eight lines of the board, as cell indexes.
const LINES: [[usize; 3]; 8] = [[0, 1, 2], [3, 4, 5], [6, 7, 8], [0, 3, 6], [1, 4, 7], [2, 5, 8], [0, 4, 8], [2, 4, 6]];

/// `createBingoBoard`: a new shuffle of 1–9 (as `Collections.shuffle`,
/// swapping cell `i - 1` with a random one below `i`, from the end) and no
/// picks.
pub fn create_board(ctx: &mut QuestCtx) {
    let mut cells: Vec<i32> = (1..=9).collect();
    for i in (2..=cells.len()).rev() {
        let j = ctx.roll(i as i32) as usize;
        cells.swap(i - 1, j);
    }
    let numbers = cells.iter().map(i32::to_string).collect::<Vec<_>>().join(" ");
    ctx.set_var(NUMBERS, numbers);
    ctx.set_var(SELECTED, "? ? ? ? ? ? ? ? ?");
}

fn numbers(ctx: &QuestCtx) -> Option<Vec<i32>> {
    let numbers = ctx.get_var(NUMBERS)?;
    numbers.split(' ').map(|n| n.parse().ok()).collect()
}

fn selected(ctx: &QuestCtx) -> Vec<String> {
    ctx.get_var(SELECTED)
        .unwrap_or_default()
        .split(' ')
        .map(str::to_string)
        .collect()
}

/// `selectBingoNumber`: marks `num` at its cell (the first cell if it is
/// not on the board, as Java's `pos = 0`).
pub fn select(ctx: &mut QuestCtx, num: i32) -> Option<()> {
    let pos = numbers(ctx)?.iter().position(|&n| n == num).unwrap_or(0);
    let mut picks = selected(ctx);
    if let Some(cell) = picks.get_mut(pos) {
        *cell = num.to_string();
    }
    ctx.set_var(SELECTED, picks.join(" "));
    Some(())
}

/// `isSelectedBingoNumber`: Java's `selected.contains(num)`.
pub fn is_selected(ctx: &QuestCtx, num: i32) -> bool {
    ctx.get_var(SELECTED).is_some_and(|s| s.contains(&num.to_string()))
}

/// `getBingoSelectCount`: the digits in `selected`.
pub fn select_count(ctx: &QuestCtx) -> usize {
    ctx.get_var(SELECTED)
        .unwrap_or_default()
        .chars()
        .filter(char::is_ascii_digit)
        .count()
}

/// `getMatchedBingoLineCount`: the lines whose three cells are all picked.
pub fn matched_lines(ctx: &QuestCtx) -> usize {
    let picks = selected(ctx);
    let picked = |i: usize| picks.get(i).is_some_and(|c| c != "?");
    LINES.iter().filter(|line| line.iter().all(|&i| picked(i))).count()
}

/// `fillBoard`: each `<?CellN?>` shows its number once picked, else `?`.
pub fn fill_board(ctx: &QuestCtx, html: String) -> Option<String> {
    let mut result = html;
    for (i, n) in numbers(ctx)?.into_iter().enumerate() {
        let shown = if is_selected(ctx, n) { n.to_string() } else { "?".into() };
        result = result.replace(&format!("<?Cell{}?>", i + 1), &shown);
    }
    Some(result)
}

/// `colorBoard`: every number shown, picked ones in red.
pub fn color_board(ctx: &QuestCtx, html: String) -> Option<String> {
    let mut result = html;
    for (i, n) in numbers(ctx)?.into_iter().enumerate() {
        let color = if is_selected(ctx, n) { "ff0000" } else { "ffffff" };
        result = result.replace(&format!("<?FontColor{}?>", i + 1), color);
        result = result.replace(&format!("<?Cell{}?>", i + 1), &n.to_string());
    }
    Some(result)
}

/// `takeHtml`: picks `num` (one of the first five picks) and shows the board
/// on the page for the pick count; a number already picked shows the
/// "already chosen" page for the count instead.
pub fn take_html(ctx: &mut QuestCtx, num: i32, npc_id: i32) -> Option<String> {
    numbers(ctx)?;
    let page = if !is_selected(ctx, num) {
        select(ctx, num)?;
        match select_count(ctx) {
            2 => Some(14),
            3 => Some(16),
            4 => Some(18),
            5 => Some(20),
            _ => None,
        }
    } else {
        match select_count(ctx) {
            1 => Some(15),
            2 => Some(17),
            3 => Some(19),
            4 => Some(21),
            _ => None,
        }
    };
    // Java's `fillBoard(qs, null)` throws on any other count.
    let html = ctx.get_htm(&format!("{npc_id}-{}.html", page?));
    fill_board(ctx, html)
}

/// `beforeReward`: the sixth pick. Three lines or none pay `reward` (with
/// the line count) and show the whole board; one or two lines show it with
/// no reward. A number already picked shows the "already chosen" page.
pub fn before_reward(
    ctx: &mut QuestCtx,
    num: i32,
    npc_id: i32,
    reward: impl FnOnce(&mut QuestCtx, usize),
) -> Option<String> {
    numbers(ctx)?;
    if is_selected(ctx, num) {
        let html = ctx.get_htm(&format!("{npc_id}-25.html"));
        return fill_board(ctx, html);
    }
    select(ctx, num)?;
    let lines = matched_lines(ctx);
    let six = select_count(ctx) == 6;
    let page = if lines == 3 && six {
        reward(ctx, lines);
        22
    } else if lines == 0 && six {
        reward(ctx, lines);
        24
    } else {
        23
    };
    let html = ctx.get_htm(&format!("{npc_id}-{page}.html"));
    color_board(ctx, html)
}
