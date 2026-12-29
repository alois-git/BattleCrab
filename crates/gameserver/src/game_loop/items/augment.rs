//! Augmenting a weapon with a life stone, and removing the augmentation again.
//!
//! The client confirms the weapon, the life stone and the gemstones one after the other.
//! Then [`handle_refine`] takes the stones and gives the weapon a random augmentation.
//! [`handle_refine_cancel`] removes it for adena.
//!
//! An augmentation is one number, `(stat34 << 16) + stat12`. Both halves are ids of
//! options, whose bonuses count while the weapon is worn.

use super::cursed_weapon;
use crate::data::augmentation_data::AugmentationRules;
use crate::data::item_data::ADENA_ID;
use crate::data::item_data::kinds::{CrystalType, ItemKind, WeaponType};
use crate::data::item_data::template::ItemTemplate;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::{
    is_dead, level_of, player_of, send_sm_bare_to_client, send_sm_to_client, send_to_client,
};
use crate::game_loop::items::item_mana;
use crate::model::components::player::LastFolkNpc;
use crate::model::inventory::{Inventory, ItemInstance};
use crate::network::client_packets as cp;
use crate::network::server_packets as sp;
use crate::world::World;
use commons::network::PacketReader;
use commons::system_messages::SmParam;

/// `AbstractRefinePacket.GEMSTONE_D` / `GEMSTONE_C`.
const GEMSTONE_D: i32 = 2130;
const GEMSTONE_C: i32 = 2131;

/// The grade of a life stone (0 none, 1 mid, 2 high, 3 top) and its level (0-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LifeStone {
    pub grade: i32,
    pub level: i32,
}

impl LifeStone {
    /// `LifeStone.LEVELS`: the player level each stone level requires.
    const PLAYER_LEVELS: [i32; 11] = [46, 49, 52, 55, 58, 61, 64, 67, 70, 76, 80];

    fn player_level(self) -> i32 {
        Self::PLAYER_LEVELS[self.level as usize]
    }
}

/// The items 8723 to 8762 are ten levels of each grade: none, mid, high, top.
pub(crate) fn life_stone(item_id: i32) -> Option<LifeStone> {
    let index = item_id - 8723;
    (0..40).contains(&index).then_some(LifeStone {
        grade: index / 10,
        level: index % 10,
    })
}

/// Gemstone D for weapons of grade C and B, Gemstone C for A and S.
fn gemstone_id(grade: CrystalType) -> i32 {
    match grade {
        CrystalType::C | CrystalType::B => GEMSTONE_D,
        CrystalType::A | CrystalType::S => GEMSTONE_C,
        _ => 0,
    }
}

/// The number of gemstones only depends on the grade of the weapon.
fn gemstone_count(grade: CrystalType) -> i32 {
    match grade {
        CrystalType::C => 20,
        CrystalType::B => 30,
        CrystalType::A => 20,
        CrystalType::S => 25,
        _ => 0,
    }
}

/// The adena price of removing an augmentation, by weapon grade and crystal
/// count without the enchant (aCis). `None` for a grade that cannot be
/// augmented.
fn cancel_price(template: &ItemTemplate) -> Option<i64> {
    let crystals = template.crystal_count;
    Some(match template.crystal_type {
        CrystalType::C if crystals < 988 => 95_000,
        CrystalType::C if crystals < 1336 => 115_000,
        CrystalType::C if crystals < 1912 => 150_000,
        CrystalType::C => 210_000,
        CrystalType::B if crystals < 1273 => 240_000,
        CrystalType::B => 270_000,
        CrystalType::A if crystals < 1928 => 330_000,
        CrystalType::A if crystals < 2803 => 390_000,
        CrystalType::A => 420_000,
        CrystalType::S => 480_000,
        _ => return None,
    })
}

/// The augmentation config keys, as the roll takes them.
fn rules(world: &World) -> AugmentationRules {
    let c = &world.cfg.character;
    AugmentationRules {
        retail_like: c.retail_like_augmentation,
        retail_grade_chance: c.retail_like_augmentation_grade_chance,
        skill_chance: c.augmentation_skill_chance,
        glow_chance: c.augmentation_glow_chance,
        base_stat_chance: c.augmentation_base_stat_chance,
    }
}

/// The `Augment` link of a blacksmith: 1 opens the window to augment, 2 the window to
/// remove an augmentation.
pub(crate) fn open_window(world: &mut World, client_id: u32, arg: i32) {
    let packet = match arg {
        1 => sp::ex_show_variation_make_window(),
        2 => sp::ex_show_variation_cancel_window(),
        _ => return,
    };
    send_to_client(world, client_id, packet);
}

/// Paralyzed, stunned, asleep or running in fear.
fn is_out_of_control(world: &World, player: i32) -> bool {
    use crate::model::skill::effect_flag::{BLOCK_ACTIONS, FEAR};
    let is_paralyzed_by_gm = world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&player)
        .is_some_and(|flags| flags.paralyzed);
    let flags = crate::game_loop::skills::abnormal::flags_of(world, player);
    is_paralyzed_by_gm || flags & (BLOCK_ACTIONS | FEAR) != 0
}

/// Whether the player still stands by the NPC they last spoke to, the smith.
fn is_smith_near(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<LastFolkNpc>(&player)
        .is_some_and(|&LastFolkNpc(npc)| {
            crate::game_loop::combat::target::can_interact(world, player, npc)
        })
}

/// Whether the player trades or has an open request.
fn is_processing_transaction(world: &World, player: i32) -> bool {
    use crate::model::components::commerce::Trade;
    use crate::model::components::social::PendingRequest;
    world.objects.has_component::<PendingRequest>(&player)
        || crate::game_loop::commerce::trade::has_pending_trade(world, player)
        || world.objects.has_component::<Trade>(&player)
}

/// Whether the player may augment now. Tells the player if not.
pub(crate) fn player_can_augment(world: &World, client_id: u32, player: i32) -> bool {
    let refuse = |message| {
        send_sm_bare_to_client(world, client_id, message);
        false
    };
    if world
        .objects
        .get_component::<crate::model::Player>(&player)
        .is_some_and(|p| p.store_type != 0)
    {
        return refuse(
            sp::sm_ids::YOU_CANNOT_AUGMENT_ITEMS_WHILE_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP_IS_IN_OPERATION,
        );
    }
    if is_processing_transaction(world, player) {
        return refuse(sp::sm_ids::YOU_CANNOT_AUGMENT_ITEMS_WHILE_ENGAGED_IN_TRADE_ACTIVITIES);
    }
    if is_dead(world, player) {
        return refuse(sp::sm_ids::YOU_CANNOT_AUGMENT_ITEMS_WHILE_DEAD);
    }
    if is_out_of_control(world, player) {
        return refuse(sp::sm_ids::YOU_CANNOT_AUGMENT_ITEMS_WHILE_PARALYZED);
    }
    if crate::game_loop::activities::fishing::is_fishing(world, player) {
        return refuse(sp::sm_ids::YOU_CANNOT_AUGMENT_ITEMS_WHILE_FISHING);
    }
    if crate::game_loop::character::sit_stand::is_sitting(world, player) {
        return refuse(sp::sm_ids::YOU_CANNOT_AUGMENT_ITEMS_WHILE_SITTING_DOWN);
    }
    if cursed_weapon::is_cursed(world, player) {
        return false;
    }
    // An open enchant window does not prevent augmenting.
    is_smith_near(world, player)
}

/// Whether the player may augment now and the weapon can be augmented.
fn is_valid_target(world: &World, client_id: u32, player: i32, target: &ItemInstance) -> bool {
    if !player_can_augment(world, client_id, player) {
        return false;
    }
    if target.is_augmented() {
        return false;
    }
    if super::conditions::is_hero_item(target.item_id) {
        return false;
    }
    if item_mana::is_shadow_item(target.mana_left) {
        return false;
    }
    // `ItemTemplate._common`: the 11605-12361 id range.
    if (11605..=12361).contains(&target.item_id) {
        return false;
    }
    let Some(template) = world.data.item_data.get(target.item_id) else {
        return false;
    };
    if template.kind != ItemKind::Weapon || template.is_time_limited() {
        return false;
    }
    if template.crystal_type.level() < CrystalType::C.level() {
        return false;
    }
    if matches!(
        world.data.item_data.weapon_type(target.item_id),
        WeaponType::None | WeaponType::FishingRod
    ) {
        return false;
    }
    world
        .cfg
        .character
        .augmentation_black_list
        .binary_search(&target.item_id)
        .is_err()
}

/// Whether the life stone can be used for this weapon and the player has the level for it.
fn is_valid_refiner(
    world: &World,
    client_id: u32,
    player: i32,
    target: &ItemInstance,
    refiner_item_id: i32,
) -> bool {
    if !is_valid_target(world, client_id, player, target) {
        return false;
    }
    let Some(stone) = life_stone(refiner_item_id) else {
        return false;
    };
    if level_of(world, player).unwrap_or(0) < stone.player_level() {
        send_sm_bare_to_client(
            world,
            client_id,
            sp::sm_ids::THE_LEVEL_OF_THE_HARDENER_IS_TOO_HIGH_TO_BE_USED,
        );
        return false;
    }
    true
}

/// Whether these are the right gemstones and enough of them.
fn is_valid_gemstone(
    world: &World,
    client_id: u32,
    player: i32,
    target: &ItemInstance,
    refiner_item_id: i32,
    gemstone: &ItemInstance,
) -> bool {
    if !is_valid_refiner(world, client_id, player, target, refiner_item_id) {
        return false;
    }
    let grade = crystal_type_of(world, target.item_id);
    gemstone_id(grade) == gemstone.item_id && i64::from(gemstone_count(grade)) <= gemstone.count
}

fn crystal_type_of(world: &World, item_id: i32) -> CrystalType {
    world
        .data
        .item_data
        .get(item_id)
        .map_or(CrystalType::None, |t| t.crystal_type)
}

/// A copy of the instance `object_id` in `player`'s bag.
fn item(world: &World, player: i32, object_id: i32) -> Option<ItemInstance> {
    world
        .objects
        .get_component::<Inventory>(&player)?
        .by_object_id(object_id)
        .copied()
}

/// `RequestConfirmTargetItem`: the weapon dropped into the make window.
pub(crate) fn handle_confirm_target_item(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = player_of(world, client_id) else {
        return;
    };
    let Some(target_obj) = PacketReader::new(body).read_i32() else {
        return;
    };
    let Some(target) = item(world, player, target_obj) else {
        return;
    };
    if !is_valid_target(world, client_id, player, &target) {
        let message = if target.is_augmented() {
            sp::sm_ids::ONCE_AN_ITEM_IS_AUGMENTED_IT_CANNOT_BE_AUGMENTED_AGAIN
        } else {
            sp::sm_ids::THIS_IS_NOT_A_SUITABLE_ITEM
        };
        send_sm_bare_to_client(world, client_id, message);
        return;
    }
    send_to_client(
        world,
        client_id,
        sp::ex_put_item_result_for_variation_make(target_obj, target.item_id),
    );
}

/// `RequestConfirmRefinerItem`: the life stone, answered with the gemstone
/// id and count the weapon needs.
pub(crate) fn handle_confirm_refiner(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = player_of(world, client_id) else {
        return;
    };
    let mut r = PacketReader::new(body);
    let (Some(target_obj), Some(refiner_obj)) = (r.read_i32(), r.read_i32()) else {
        return;
    };
    let Some(target) = item(world, player, target_obj) else {
        return;
    };
    let Some(refiner) = item(world, player, refiner_obj) else {
        return;
    };
    if !is_valid_refiner(world, client_id, player, &target, refiner.item_id) {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::THIS_IS_NOT_A_SUITABLE_ITEM);
        return;
    }
    let grade = crystal_type_of(world, target.item_id);
    send_to_client(
        world,
        client_id,
        sp::ex_put_intensive_result_for_variation_make(
            refiner_obj,
            refiner.item_id,
            gemstone_id(grade),
            gemstone_count(grade),
        ),
    );
}

/// `RequestConfirmGemStone`: the gemstones, echoed back when they are the
/// right kind and exactly the required count.
pub(crate) fn handle_confirm_gemstone(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = player_of(world, client_id) else {
        return;
    };
    let Some(cp::items::RefineRequest {
        target_obj,
        mineral_obj,
        fee_obj,
        fee_count,
    }) = cp::items::RefineRequest::read(body)
    else {
        return;
    };
    let (Some(target), Some(refiner), Some(gemstone)) = (
        item(world, player, target_obj),
        item(world, player, mineral_obj),
        item(world, player, fee_obj),
    ) else {
        return;
    };
    if !is_valid_gemstone(
        world,
        client_id,
        player,
        &target,
        refiner.item_id,
        &gemstone,
    ) {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::THIS_IS_NOT_A_SUITABLE_ITEM);
        return;
    }
    if fee_count != i64::from(gemstone_count(crystal_type_of(world, target.item_id))) {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::GEMSTONE_QUANTITY_IS_INCORRECT);
        return;
    }
    send_to_client(
        world,
        client_id,
        sp::ex_put_commission_result_for_variation_make(fee_obj, fee_count as i32),
    );
}

/// `RequestRefine`: checks everything again, takes the stones and gives the weapon a random
/// augmentation.
pub(crate) fn handle_refine(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = player_of(world, client_id) else {
        return;
    };
    let Some(cp::items::RefineRequest {
        target_obj,
        mineral_obj,
        fee_obj,
        fee_count,
    }) = cp::items::RefineRequest::read(body)
    else {
        return;
    };
    let (Some(target), Some(refiner), Some(gemstone)) = (
        item(world, player, target_obj),
        item(world, player, mineral_obj),
        item(world, player, fee_obj),
    ) else {
        return;
    };

    let fail = |world: &mut World| {
        send_to_client(world, client_id, sp::ex_variation_result(0, 0, false));
        send_sm_bare_to_client(
            world,
            client_id,
            sp::sm_ids::AUGMENTATION_FAILED_DUE_TO_INAPPROPRIATE_CONDITIONS,
        );
    };
    if !is_valid_gemstone(
        world,
        client_id,
        player,
        &target,
        refiner.item_id,
        &gemstone,
    ) {
        fail(world);
        return;
    }
    let Some(stone) = life_stone(refiner.item_id) else {
        return;
    };
    let Some(template) = world.data.item_data.get(target.item_id) else {
        return;
    };
    let is_magic_weapon = template.is_magic_weapon;
    if fee_count != i64::from(gemstone_count(template.crystal_type)) {
        fail(world);
        return;
    }

    // Take the weapon off first, so that the bonuses are updated correctly.
    super::equip::unequip_if_worn(world, client_id, player, target_obj);

    for (object_id, count) in [(mineral_obj, 1), (fee_obj, fee_count)] {
        let Some(change) = inventory::remove_inventory_item_change(world, player, object_id, count)
        else {
            return;
        };
        inventory::send_inventory_update(world, player, vec![change]);
    }

    let augmentation_id = {
        let rules = rules(world);
        let mut rnd = |bound| world.roll(bound);
        world.data.augmentation.generate_random_augmentation(
            &rules,
            stone.level,
            stone.grade,
            refiner.item_id,
            is_magic_weapon,
            &mut rnd,
        )
    };
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
        inv.set_augmentation(target_obj, augmentation_id);
    }

    let [stat12, stat34] = crate::model::inventory::augment_options(augmentation_id);
    send_to_client(
        world,
        client_id,
        sp::ex_variation_result(stat12, stat34, true),
    );
    let changes = inventory::modified_changes(world, player, &[target_obj]);
    inventory::send_inventory_update(world, player, changes);
}

/// `RequestConfirmCancelItem`: the augmented weapon dropped into the cancel
/// window, answered with the removal price.
pub(crate) fn handle_confirm_cancel_item(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = player_of(world, client_id) else {
        return;
    };
    let Some(target_obj) = PacketReader::new(body).read_i32() else {
        return;
    };
    if !player_can_augment(world, client_id, player) {
        return;
    }
    let Some(target) = item(world, player, target_obj) else {
        return;
    };
    if !target.is_augmented() {
        send_sm_bare_to_client(
            world,
            client_id,
            sp::sm_ids::AUGMENTATION_REMOVAL_CAN_ONLY_BE_DONE_ON_AN_AUGMENTED_ITEM,
        );
        return;
    }
    let Some(price) = world
        .data
        .item_data
        .get(target.item_id)
        .and_then(cancel_price)
    else {
        return;
    };
    send_to_client(
        world,
        client_id,
        sp::ex_put_item_result_for_variation_cancel(target_obj, price as i32),
    );
}

/// `RequestRefineCancel`: charge the removal price, take the weapon off and
/// strip its augmentation.
pub(crate) fn handle_refine_cancel(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = player_of(world, client_id) else {
        return;
    };
    let Some(target_obj) = PacketReader::new(body).read_i32() else {
        return;
    };
    let fail =
        |world: &mut World| send_to_client(world, client_id, sp::ex_variation_cancel_result(false));

    let Some(target) = item(world, player, target_obj) else {
        fail(world);
        return;
    };
    if !target.is_augmented() {
        send_sm_bare_to_client(
            world,
            client_id,
            sp::sm_ids::AUGMENTATION_REMOVAL_CAN_ONLY_BE_DONE_ON_AN_AUGMENTED_ITEM,
        );
        fail(world);
        return;
    }
    // The same conditions as for augmenting. Otherwise the seller could remove the
    // augmentation while the item is offered in a trade or a store.
    if !player_can_augment(world, client_id, player) {
        fail(world);
        return;
    }
    let Some(price) = world
        .data
        .item_data
        .get(target.item_id)
        .and_then(cancel_price)
    else {
        fail(world);
        return;
    };

    if inventory::adena(world, player) < price {
        send_sm_bare_to_client(world, client_id, sp::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA);
        fail(world);
        return;
    }
    let adena_change = world
        .objects
        .get_component_mut::<Inventory>(&player)
        .map(|inv| inv.remove_item(ADENA_ID, price))
        .unwrap_or_default();
    inventory::send_inventory_update(world, player, adena_change);
    send_sm_to_client(
        world,
        client_id,
        sp::sm_ids::S1_ADENA_DISAPPEARED,
        &[SmParam::Int(price as i32)],
    );

    // Unequipping drops the option bonuses while the item still carries them.
    super::equip::unequip_if_worn(world, client_id, player, target_obj);
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
        inv.remove_augmentation(target_obj);
    }
    send_to_client(world, client_id, sp::ex_variation_cancel_result(true));
    let changes = inventory::modified_changes(world, player, &[target_obj]);
    inventory::send_inventory_update(world, player, changes);
    send_sm_to_client(
        world,
        client_id,
        sp::sm_ids::AUGMENTATION_HAS_BEEN_SUCCESSFULLY_REMOVED_FROM_YOUR_S1,
        &[SmParam::ItemName(target.item_id)],
    );
}
