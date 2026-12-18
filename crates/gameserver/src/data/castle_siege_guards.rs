//! The mercenary posting tickets per castle — CT_0 Interlude's
//! `managers/MercTicketManager` tables (`ITEM_IDS`, `NPC_IDS`,
//! `MAX_MERC_PER_TYPE`): 52 guardian types for each of the nine castles, 468
//! `(ticket item → guard npc, per-type limit)` rows. Classic read the same
//! binding from `data/residences/castles/*.xml` `<siegeGuards>`; CT_0 ships no
//! residence XML and keeps the table in Java, so it is transcribed here.
//!
//! Each row binds a **ticket item** to the **guard npc** it posts and how many
//! of that ticket's guard a castle may field (Java `isAtTypeLimit`). CT_0 never
//! immobilises a posted mercenary, so every holder is non-stationary.

use std::collections::HashMap;

/// `MercTicketManager.GUARDIAN_TYPES_COUNT`.
pub const GUARDIAN_TYPES_COUNT: usize = 52;

/// `MercTicketManager.ITEM_IDS` — castle `i` (1-based) owns
/// `[(i-1)*52, i*52)`.
#[rustfmt::skip]
const ITEM_IDS: [i32; 468] = [
    // Gludio
    3960, 3961, 3962, 3963, 3964, 3965, 3966, 3967, 3968, 3969, 6115, 6116, 6117,
    6118, 6119, 6120, 6121, 6122, 6123, 6124, 6038, 6039, 6040, 6041, 6042, 6043,
    6044, 6045, 6046, 6047, 6175, 6176, 6177, 6178, 6179, 6180, 6181, 6182, 6183,
    6184, 6235, 6236, 6237, 6238, 6239, 6240, 6241, 6242, 6243, 6244, 6295, 6296,
    // Dion
    3973, 3974, 3975, 3976, 3977, 3978, 3979, 3980, 3981, 3982, 6125, 6126, 6127,
    6128, 6129, 6130, 6131, 6132, 6133, 6134, 6051, 6052, 6053, 6054, 6055, 6056,
    6057, 6058, 6059, 6060, 6185, 6186, 6187, 6188, 6189, 6190, 6191, 6192, 6193,
    6194, 6245, 6246, 6247, 6248, 6249, 6250, 6251, 6252, 6253, 6254, 6297, 6298,
    // Giran
    3986, 3987, 3988, 3989, 3990, 3991, 3992, 3993, 3994, 3995, 6135, 6136, 6137,
    6138, 6139, 6140, 6141, 6142, 6143, 6144, 6064, 6065, 6066, 6067, 6068, 6069,
    6070, 6071, 6072, 6073, 6195, 6196, 6197, 6198, 6199, 6200, 6201, 6202, 6203,
    6204, 6255, 6256, 6257, 6258, 6259, 6260, 6261, 6262, 6263, 6264, 6299, 6300,
    // Oren
    3999, 4000, 4001, 4002, 4003, 4004, 4005, 4006, 4007, 4008, 6145, 6146, 6147,
    6148, 6149, 6150, 6151, 6152, 6153, 6154, 6077, 6078, 6079, 6080, 6081, 6082,
    6083, 6084, 6085, 6086, 6205, 6206, 6207, 6208, 6209, 6210, 6211, 6212, 6213,
    6214, 6265, 6266, 6267, 6268, 6269, 6270, 6271, 6272, 6273, 6274, 6301, 6302,
    // Aden
    4012, 4013, 4014, 4015, 4016, 4017, 4018, 4019, 4020, 4021, 6155, 6156, 6157,
    6158, 6159, 6160, 6161, 6162, 6163, 6164, 6090, 6091, 6092, 6093, 6094, 6095,
    6096, 6097, 6098, 6099, 6215, 6216, 6217, 6218, 6219, 6220, 6221, 6222, 6223,
    6224, 6275, 6276, 6277, 6278, 6279, 6280, 6281, 6282, 6283, 6284, 6303, 6304,
    // Innadril
    5205, 5206, 5207, 5208, 5209, 5210, 5211, 5212, 5213, 5214, 6165, 6166, 6167,
    6168, 6169, 6170, 6171, 6172, 6173, 6174, 6105, 6106, 6107, 6108, 6109, 6110,
    6111, 6112, 6113, 6114, 6225, 6226, 6227, 6228, 6229, 6230, 6231, 6232, 6233,
    6234, 6285, 6286, 6287, 6288, 6289, 6290, 6291, 6292, 6293, 6294, 6305, 6306,
    // Goddard
    6779, 6780, 6781, 6782, 6783, 6784, 6785, 6786, 6787, 6788, 6802, 6803, 6804,
    6805, 6806, 6807, 6808, 6809, 6810, 6811, 6792, 6793, 6794, 6795, 6796, 6797,
    6798, 6799, 6800, 6801, 6812, 6813, 6814, 6815, 6816, 6817, 6818, 6819, 6820,
    6821, 6822, 6823, 6824, 6825, 6826, 6827, 6828, 6829, 6830, 6831, 6832, 6833,
    // Rune
    7973, 7974, 7975, 7976, 7977, 7978, 7979, 7980, 7981, 7982, 7998, 7999, 8000,
    8001, 8002, 8003, 8004, 8005, 8006, 8007, 7988, 7989, 7990, 7991, 7992, 7993,
    7994, 7995, 7996, 7997, 8008, 8009, 8010, 8011, 8012, 8013, 8014, 8015, 8016,
    8017, 8018, 8019, 8020, 8021, 8022, 8023, 8024, 8025, 8026, 8027, 8028, 8029,
    // Schuttgart
    7918, 7919, 7920, 7921, 7922, 7923, 7924, 7925, 7926, 7927, 7941, 7942, 7943,
    7944, 7945, 7946, 7947, 7948, 7949, 7950, 7931, 7932, 7933, 7934, 7935, 7936,
    7937, 7938, 7939, 7940, 7951, 7952, 7953, 7954, 7955, 7956, 7957, 7958, 7959,
    7960, 7961, 7962, 7963, 7964, 7965, 7966, 7967, 7968, 7969, 7970, 7971, 7972,
];

/// `MercTicketManager.NPC_IDS`, parallel to [`ITEM_IDS`].
#[rustfmt::skip]
const NPC_IDS: [i32; 468] = [
    // Gludio
    35010, 35011, 35012, 35013, 35014, 35015, 35016, 35017, 35018, 35019, 35020, 35021, 35022,
    35023, 35024, 35025, 35026, 35027, 35028, 35029, 35030, 35031, 35032, 35033, 35034, 35035,
    35036, 35037, 35038, 35039, 35040, 35041, 35042, 35043, 35044, 35045, 35046, 35047, 35048,
    35049, 35050, 35051, 35052, 35053, 35054, 35055, 35056, 35057, 35058, 35059, 35060, 35061,
    // Dion
    35010, 35011, 35012, 35013, 35014, 35015, 35016, 35017, 35018, 35019, 35020, 35021, 35022,
    35023, 35024, 35025, 35026, 35027, 35028, 35029, 35030, 35031, 35032, 35033, 35034, 35035,
    35036, 35037, 35038, 35039, 35040, 35041, 35042, 35043, 35044, 35045, 35046, 35047, 35048,
    35049, 35050, 35051, 35052, 35053, 35054, 35055, 35056, 35057, 35058, 35059, 35060, 35061,
    // Giran
    35010, 35011, 35012, 35013, 35014, 35015, 35016, 35017, 35018, 35019, 35020, 35021, 35022,
    35023, 35024, 35025, 35026, 35027, 35028, 35029, 35030, 35031, 35032, 35033, 35034, 35035,
    35036, 35037, 35038, 35039, 35040, 35041, 35042, 35043, 35044, 35045, 35046, 35047, 35048,
    35049, 35050, 35051, 35052, 35053, 35054, 35055, 35056, 35057, 35058, 35059, 35060, 35061,
    // Oren
    35010, 35011, 35012, 35013, 35014, 35015, 35016, 35017, 35018, 35019, 35020, 35021, 35022,
    35023, 35024, 35025, 35026, 35027, 35028, 35029, 35030, 35031, 35032, 35033, 35034, 35035,
    35036, 35037, 35038, 35039, 35040, 35041, 35042, 35043, 35044, 35045, 35046, 35047, 35048,
    35049, 35050, 35051, 35052, 35053, 35054, 35055, 35056, 35057, 35058, 35059, 35060, 35061,
    // Aden
    35010, 35011, 35012, 35013, 35014, 35015, 35016, 35017, 35018, 35019, 35020, 35021, 35022,
    35023, 35024, 35025, 35026, 35027, 35028, 35029, 35030, 35031, 35032, 35033, 35034, 35035,
    35036, 35037, 35038, 35039, 35040, 35041, 35042, 35043, 35044, 35045, 35046, 35047, 35048,
    35049, 35050, 35051, 35052, 35053, 35054, 35055, 35056, 35057, 35058, 35059, 35060, 35061,
    // Innadril
    35010, 35011, 35012, 35013, 35014, 35015, 35016, 35017, 35018, 35019, 35020, 35021, 35022,
    35023, 35024, 35025, 35026, 35027, 35028, 35029, 35030, 35031, 35032, 35033, 35034, 35035,
    35036, 35037, 35038, 35039, 35040, 35041, 35042, 35043, 35044, 35045, 35046, 35047, 35048,
    35049, 35050, 35051, 35052, 35053, 35054, 35055, 35056, 35057, 35058, 35059, 35060, 35061,
    // Goddard
    35010, 35011, 35012, 35013, 35014, 35015, 35016, 35017, 35018, 35019, 35020, 35021, 35022,
    35023, 35024, 35025, 35026, 35027, 35028, 35029, 35030, 35031, 35032, 35033, 35034, 35035,
    35036, 35037, 35038, 35039, 35040, 35041, 35042, 35043, 35044, 35045, 35046, 35047, 35048,
    35049, 35050, 35051, 35052, 35053, 35054, 35055, 35056, 35057, 35058, 35059, 35060, 35061,
    // Rune
    35010, 35011, 35012, 35013, 35014, 35015, 35016, 35017, 35018, 35019, 35020, 35021, 35022,
    35023, 35024, 35025, 35026, 35027, 35028, 35029, 35030, 35031, 35032, 35033, 35034, 35035,
    35036, 35037, 35038, 35039, 35040, 35041, 35042, 35043, 35044, 35045, 35046, 35047, 35048,
    35049, 35050, 35051, 35052, 35053, 35054, 35055, 35056, 35057, 35058, 35059, 35060, 35061,
    // Schuttgart
    35010, 35011, 35012, 35013, 35014, 35015, 35016, 35017, 35018, 35019, 35020, 35021, 35022,
    35023, 35024, 35025, 35026, 35027, 35028, 35029, 35030, 35031, 35032, 35033, 35034, 35035,
    35036, 35037, 35038, 35039, 35040, 35041, 35042, 35043, 35044, 35045, 35046, 35047, 35048,
    35049, 35050, 35051, 35052, 35053, 35054, 35055, 35056, 35057, 35058, 35059, 35060, 35061,
];

/// `MercTicketManager.MAX_MERC_PER_TYPE`, parallel to [`ITEM_IDS`].
#[rustfmt::skip]
const MAX_MERC_PER_TYPE: [i32; 468] = [
    // Gludio
    5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 5, 2, 10,
    2, 2, 5, 2, 10, 2, 2, 2, 2, 5, 1, 1, 2,
    2, 5, 1, 1, 2, 2, 5, 1, 1, 2, 2, 5, 1,
    1, 5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 1, 1,
    // Dion
    5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 5, 2, 10,
    2, 2, 5, 2, 10, 2, 2, 2, 2, 5, 1, 1, 2,
    2, 5, 1, 1, 2, 2, 5, 1, 1, 2, 2, 5, 1,
    1, 5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 1, 1,
    // Giran
    5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 5, 2, 10,
    2, 2, 5, 2, 10, 2, 2, 2, 2, 5, 1, 1, 2,
    2, 5, 1, 1, 2, 2, 5, 1, 1, 2, 2, 5, 1,
    1, 5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 1, 1,
    // Oren
    5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 5, 2, 10,
    2, 2, 5, 2, 10, 2, 2, 2, 2, 5, 1, 1, 2,
    2, 5, 1, 1, 2, 2, 5, 1, 1, 2, 2, 5, 1,
    1, 5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 1, 1,
    // Aden
    10, 6, 20, 4, 4, 10, 6, 20, 4, 4, 10, 4, 20,
    4, 4, 10, 4, 20, 4, 4, 4, 4, 10, 2, 2, 4,
    4, 10, 2, 2, 4, 4, 10, 2, 2, 4, 4, 10, 2,
    2, 10, 6, 20, 4, 4, 10, 6, 20, 4, 4, 2, 2,
    // Innadril
    5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 5, 2, 10,
    2, 2, 5, 2, 10, 2, 2, 2, 2, 5, 1, 1, 2,
    2, 5, 1, 1, 2, 2, 5, 1, 1, 2, 2, 5, 1,
    1, 5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 1, 1,
    // Goddard
    5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 5, 2, 10,
    2, 2, 5, 2, 10, 2, 2, 2, 2, 5, 1, 1, 2,
    2, 5, 1, 1, 2, 2, 5, 1, 1, 2, 2, 5, 1,
    1, 5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 1, 1,
    // Rune
    5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 5, 2, 10,
    2, 2, 5, 2, 10, 2, 2, 2, 2, 5, 1, 1, 2,
    2, 5, 1, 1, 2, 2, 5, 1, 1, 2, 2, 5, 1,
    1, 5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 1, 1,
    // Schuttgart
    5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 5, 2, 10,
    2, 2, 5, 2, 10, 2, 2, 2, 2, 5, 1, 1, 2,
    2, 5, 1, 1, 2, 2, 5, 1, 1, 2, 2, 5, 1,
    1, 5, 3, 10, 2, 2, 5, 3, 10, 2, 2, 1, 1,
];

/// `MercTicketManager.MERCS_MAX_PER_CASTLE` — the sum of each castle's
/// per-type limits (Aden's are doubled).
pub const MERCS_MAX_PER_CASTLE: [i32; 9] = [176, 176, 176, 176, 352, 176, 176, 176, 176];

/// One `<guard>` row — Java `SiegeGuardHolder`.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct SiegeGuardHolder {
    pub castle_id: i32,
    pub item_id: i32,
    pub npc_id: i32,
    /// `MAX_MERC_PER_TYPE` — how many of this ticket's guard the castle may
    /// have posted at once (Java `isAtTypeLimit`).
    pub max_npc_amount: i32,
    /// Classic's `stationary="true"` (hold the post instead of roaming). CT_0
    /// has no such flag: always `false` from [`CastleSiegeGuards::load_from`].
    pub stationary: bool,
}

/// Mercenary ticket item id → the guard it posts.
#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct CastleSiegeGuards {
    tickets: HashMap<i32, SiegeGuardHolder>,
}

impl CastleSiegeGuards {
    /// The table is compiled in (see the module header); `_file_path` keeps
    /// the loader's place in `GameData::load_from_with`.
    pub fn load_from(_file_path: &str) -> Self {
        let mut tickets = HashMap::new();
        for (i, &item_id) in ITEM_IDS.iter().enumerate() {
            tickets.insert(
                item_id,
                SiegeGuardHolder {
                    castle_id: (i / GUARDIAN_TYPES_COUNT) as i32 + 1,
                    item_id,
                    npc_id: NPC_IDS[i],
                    max_npc_amount: MAX_MERC_PER_TYPE[i],
                    stationary: false,
                },
            );
        }
        Self { tickets }
    }

    pub fn empty() -> Self {
        Self::default()
    }

    #[cfg(test)]
    pub fn insert_for_test(&mut self, item_id: i32, castle_id: i32) {
        self.tickets.insert(
            item_id,
            SiegeGuardHolder {
                castle_id,
                item_id,
                npc_id: 35030,
                max_npc_amount: 2,
                stationary: true,
            },
        );
    }

    #[cfg(test)]
    pub fn insert_holder_for_test(&mut self, holder: SiegeGuardHolder) {
        self.tickets.insert(holder.item_id, holder);
    }

    /// Java `SiegeGuardManager.getSiegeGuardByItem(castleId, itemId)`.
    pub fn by_item(&self, castle_id: i32, item_id: i32) -> Option<&SiegeGuardHolder> {
        self.tickets
            .get(&item_id)
            .filter(|h| h.castle_id == castle_id)
    }

    /// Java `SiegeGuardManager.getSiegeGuardByNpc(castleId, npcId)`.
    pub fn by_npc(&self, castle_id: i32, npc_id: i32) -> Option<&SiegeGuardHolder> {
        self.tickets
            .values()
            .find(|h| h.castle_id == castle_id && h.npc_id == npc_id)
    }

    /// Java `SiegeGuardManager.getSiegeGuardByItem(castleId, itemId) != null`.
    pub fn is_ticket_of(&self, castle_id: i32, item_id: i32) -> bool {
        self.by_item(castle_id, item_id).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CT_0 `MercTicketManager`: 468 tickets, 52 per castle, and each castle's
    /// per-type limits sum to its `MERCS_MAX_PER_CASTLE` entry.
    #[test]
    fn ct0_merc_ticket_table() {
        let g = CastleSiegeGuards::load_from("");
        assert_eq!(g.tickets.len(), 468);
        for castle in 1..=9 {
            let rows: Vec<_> = g
                .tickets
                .values()
                .filter(|h| h.castle_id == castle)
                .collect();
            assert_eq!(rows.len(), GUARDIAN_TYPES_COUNT, "castle {castle}");
            let sum: i32 = rows.iter().map(|h| h.max_npc_amount).sum();
            assert_eq!(
                sum,
                MERCS_MAX_PER_CASTLE[castle as usize - 1],
                "castle {castle}"
            );
        }
        // Gludio's first ticket (3960) posts 35010, five at most; Schuttgart's
        // last (7972) posts 35061, one at most.
        let first = g.by_item(1, 3960).expect("Gludio 3960");
        assert_eq!(
            (first.npc_id, first.max_npc_amount, first.stationary),
            (35010, 5, false)
        );
        let last = g.by_item(9, 7972).expect("Schuttgart 7972");
        assert_eq!((last.npc_id, last.max_npc_amount), (35061, 1));
        assert!(
            g.by_item(2, 3960).is_none(),
            "a ticket belongs to one castle"
        );
        assert_eq!(g.by_npc(5, 35010).map(|h| h.item_id), Some(4012));
    }
}
