//! `QuestCtx` helpers for the pet quests (Q419–Q422): pet collars, their
//! saved `pets` rows, and a monster's escort.

use super::QuestCtx;
use crate::model::inventory::Inventory;

impl QuestCtx<'_> {
    /// Q421's strider: `player.addItem(new_collar_item_id, 1, level)` with the
    /// hatchling's level as the enchant, then the old collar's `pets` row
    /// moves to the new collar with the strider's full HP, MP and food at that
    /// level. Returns whether the new collar was given.
    pub fn hand_pet_record_to_new_collar(&mut self, old_collar_oid: i32, new_collar_item_id: i32, level: i32) -> bool {
        if self.simulated {
            return false;
        }
        let collars_before = self.collar_object_ids(new_collar_item_id);
        self.give_items_enchanted(new_collar_item_id, 1, level);
        let Some(new_collar_oid) = self
            .collar_object_ids(new_collar_item_id)
            .into_iter()
            .find(|oid| !collars_before.contains(oid))
        else {
            return false;
        };
        let strider_level = self
            .world
            .data
            .pet_data
            .by_item_id(new_collar_item_id)
            .map(|t| (t.levels.get(&level).cloned(), t.max_meal(level)));
        let Some((Some(row), fed)) = strider_level else {
            return true;
        };
        // The owner's pet rows live in memory from login (`PlayerPets`) and
        // are stored with the character, so the row moves there too.
        if let Some(pets) = self
            .world
            .objects
            .get_component_mut::<crate::model::components::summons::PlayerPets>(&self.player)
            && let Some(mut pet) = pets.0.remove(&old_collar_oid)
        {
            pet.collar_object_id = new_collar_oid;
            pet.cur_hp = row.max_hp;
            pet.cur_mp = row.max_mp;
            pet.fed = fed;
            pets.0.insert(new_collar_oid, pet);
        }
        let _ = self.world.db.send(crate::db::DbCommand::MovePetRow {
            from_collar_object_id: old_collar_oid,
            to_collar_object_id: new_collar_oid,
            cur_hp: row.max_hp,
            cur_mp: row.max_mp,
            fed,
        });
        true
    }

    fn collar_object_ids(&self, item_id: i32) -> Vec<i32> {
        self.world
            .objects
            .get_component::<Inventory>(&self.player)
            .map(|inv| inv.items().iter().filter(|i| i.item_id == item_id).map(|i| i.object_id).collect())
            .unwrap_or_default()
    }

    /// `npc.asMonster().getMinionList().getSpawnedMinions()`, the living ones.
    pub fn live_minions(&self, npc_oid: i32) -> Vec<i32> {
        crate::game_loop::npc::minions::live_pack(self.world, npc_oid)
    }

    /// `player.getSummon().getId()`: the npc id of the pet or servitor out.
    pub fn summon_npc_id(&self) -> Option<i32> {
        let summon = crate::game_loop::servitor::pet_of(self.world, self.player)
            .or_else(|| crate::game_loop::servitor::servitor_of(self.world, self.player))?;
        self.world
            .objects
            .get_component::<crate::model::npc::Npc>(&summon)
            .map(|n| n.npc_id)
    }

    /// `player.setPkKills(n); player.updateUserInfo()` (Q422's penance).
    pub fn set_pk_kills(&mut self, pk_kills: i32) {
        if self.simulated {
            return;
        }
        if let Some(p) = self.world.objects.get_component_mut::<crate::model::Player>(&self.player) {
            p.pk_kills = pk_kills;
        }
        crate::game_loop::character::player_info::broadcast_user_info(self.world, self.player);
    }
}
