//! Shortcut-panel and macro-list packets, CT_0 (Interlude) layouts.

use commons::network::PacketWriter;

use super::opcodes;

/// CT_0 `ShortcutInit` — the full panel, sent on enter world and after every
/// deletion (there's no per-slot delete packet; Java re-sends the whole
/// panel). Per slot: type ordinal, `slot + page * 12`, then the type's arm.
pub fn shortcut_init(shortcuts: &crate::model::components::player::Shortcuts) -> Vec<u8> {
    use crate::model::shortcut::ShortcutType;
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SHORT_CUT_INIT);
    w.write_i32(shortcuts.0.len() as i32);
    for sc in shortcuts.0.values() {
        w.write_i32(sc.kind.ordinal());
        w.write_i32(sc.client_slot());
        match sc.kind {
            ShortcutType::Item => {
                w.write_i32(sc.id);
                w.write_i32(1);
                w.write_i32(-1);
                w.write_i32(0);
                w.write_i32(0);
                w.write_i16(0);
                w.write_i16(0);
            }
            ShortcutType::Skill => {
                w.write_i32(sc.id);
                w.write_i32(sc.level);
                w.write_u8(0); // C5
                w.write_i32(1);
            }
            ShortcutType::Action | ShortcutType::Macro | ShortcutType::Recipe => {
                w.write_i32(sc.id);
                w.write_i32(1);
            }
            // CT_0's switch has no other arm — nothing more is written.
            ShortcutType::None | ShortcutType::Bookmark => {}
        }
    }
    w.into_bytes()
}

/// CT_0 `ShortcutRegister` — the echo for one registered slot: type ordinal,
/// `slot + page * 12`, the id (plus level and a `0` byte for a skill), then a
/// trailing constant `1`.
pub fn shortcut_register(sc: &crate::model::shortcut::Shortcut) -> Vec<u8> {
    use crate::model::shortcut::ShortcutType;
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SHORT_CUT_REGISTER);
    w.write_i32(sc.kind.ordinal());
    w.write_i32(sc.client_slot());
    match sc.kind {
        ShortcutType::Item | ShortcutType::Action | ShortcutType::Macro | ShortcutType::Recipe => {
            w.write_i32(sc.id)
        }
        ShortcutType::Skill => {
            w.write_i32(sc.id);
            w.write_i32(sc.level);
            w.write_u8(0); // C5
        }
        ShortcutType::None | ShortcutType::Bookmark => {}
    }
    w.write_i32(1);
    w.into_bytes()
}

/// CT_0 `SendMacroList(rev, count, macro)`: the macro-list revision, a `0`
/// byte, the total macro count, whether a macro follows, then the macro
/// (id, name, description, acronym, icon byte, commands).
pub fn send_macro_list(
    revision: i32,
    count: i32,
    macro_: Option<&crate::model::shortcut::Macro>,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SEND_MACRO_LIST);
    w.write_i32(revision);
    w.write_u8(0);
    w.write_u8(count as u8);
    w.write_u8(macro_.is_some() as u8);
    if let Some(m) = macro_ {
        w.write_i32(m.id);
        w.write_string(&m.name);
        w.write_string(&m.descr);
        w.write_string(&m.acronym);
        w.write_u8(m.icon as u8);
        w.write_u8(m.commands.len() as u8);
        for (i, cmd) in m.commands.iter().enumerate() {
            w.write_u8((i + 1) as u8);
            w.write_u8(cmd.kind.ordinal() as u8);
            w.write_i32(cmd.d1);
            w.write_u8(cmd.d2 as u8);
            w.write_string(&cmd.cmd);
        }
    }
    w.into_bytes()
}

/// CT_0 `MacroList.sendUpdate` (minus the revision bump, which the caller
/// owns): one `SendMacroList` per macro carrying the total count, or a single
/// empty one when the player has none — at enter world and after every
/// create/modify/delete.
pub fn send_all_macros(macros: &crate::model::components::player::Macros) -> Vec<Vec<u8>> {
    if macros.entries.is_empty() {
        vec![send_macro_list(macros.revision, 0, None)]
    } else {
        let count = macros.entries.len() as i32;
        macros
            .entries
            .iter()
            .map(|m| send_macro_list(macros.revision, count, Some(m)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    // Layouts hand-computed against the CT_0 writeImpls.

    use commons::network::PacketWriter;

    use crate::model::components::player::{Macros, Shortcuts};
    use crate::model::shortcut::{Macro, MacroCmd, MacroType, Shortcut, ShortcutType};
    use crate::network::server_packets::opcodes;

    fn skill_shortcut() -> Shortcut {
        Shortcut {
            slot: 1,
            page: 0,
            kind: ShortcutType::Skill,
            id: 1177,
            level: 2,
            character_type: 1,
            shared_reuse_group: -1,
        }
    }

    #[test]
    fn shortcut_init_layout_per_type() {
        let shortcuts = Shortcuts(std::collections::BTreeMap::from_iter(
            [
                Shortcut {
                    slot: 0,
                    page: 0,
                    kind: ShortcutType::Action,
                    id: 2,
                    level: 0,
                    character_type: 1,
                    shared_reuse_group: -1,
                },
                skill_shortcut(),
                Shortcut {
                    slot: 0,
                    page: 1,
                    kind: ShortcutType::Item,
                    id: 0x1000_0005,
                    level: 0,
                    character_type: 1,
                    shared_reuse_group: 0,
                },
            ]
            .into_iter()
            .map(|sc| (sc.client_slot(), sc)),
        ));
        let mut w = PacketWriter::new();
        w.write_u8(opcodes::SHORT_CUT_INIT);
        w.write_i32(3);
        // Slot 0: ACTION.
        w.write_i32(3);
        w.write_i32(0);
        w.write_i32(2);
        w.write_i32(1);
        // Slot 1: SKILL.
        w.write_i32(2);
        w.write_i32(1);
        w.write_i32(1177);
        w.write_i32(2); // level
        w.write_u8(0); // C5
        w.write_i32(1);
        // Slot 12 (page 1 slot 0): ITEM.
        w.write_i32(1);
        w.write_i32(12);
        w.write_i32(0x1000_0005);
        w.write_i32(1);
        w.write_i32(-1);
        w.write_i32(0);
        w.write_i32(0);
        w.write_i16(0);
        w.write_i16(0);
        assert_eq!(super::shortcut_init(&shortcuts), w.into_bytes());
    }

    #[test]
    fn shortcut_register_skill_layout() {
        let mut w = PacketWriter::new();
        w.write_u8(opcodes::SHORT_CUT_REGISTER);
        w.write_i32(2); // SKILL
        w.write_i32(1); // slot + page*12
        w.write_i32(1177);
        w.write_i32(2);
        w.write_u8(0); // C5
        w.write_i32(1);
        assert_eq!(super::shortcut_register(&skill_shortcut()), w.into_bytes());
    }

    fn test_macro() -> Macro {
        Macro {
            id: 1000,
            icon: 3,
            name: "aa".into(),
            descr: "bb".into(),
            acronym: "cc".into(),
            commands: vec![MacroCmd {
                entry: 0,
                kind: MacroType::Skill,
                d1: 1177,
                d2: 1,
                cmd: String::new(),
            }],
        }
    }

    #[test]
    fn send_macro_list_layout() {
        let m = test_macro();
        let mut w = PacketWriter::new();
        w.write_u8(opcodes::SEND_MACRO_LIST);
        w.write_i32(5); // revision
        w.write_u8(0);
        w.write_u8(1); // count
        w.write_u8(1); // has macro
        w.write_i32(1000);
        w.write_string("aa");
        w.write_string("bb");
        w.write_string("cc");
        w.write_u8(3); // icon
        w.write_u8(1); // command count
        w.write_u8(1); // running index (1-based)
        w.write_u8(1); // MacroType.SKILL ordinal
        w.write_i32(1177);
        w.write_u8(1); // d2
        w.write_string("");
        assert_eq!(super::send_macro_list(5, 1, Some(&m)), w.into_bytes());
    }

    #[test]
    fn send_all_macros_empty_and_counted() {
        let empty = super::send_all_macros(&Macros::default());
        let mut w = PacketWriter::new();
        w.write_u8(opcodes::SEND_MACRO_LIST);
        w.write_i32(2); // enter-world revision
        w.write_u8(0);
        w.write_u8(0); // count
        w.write_u8(0); // no macro
        assert_eq!(empty, vec![w.into_bytes()]);

        let m2 = Macro {
            id: 1001,
            ..test_macro()
        };
        let macros = Macros {
            next_id: 1002,
            revision: 7,
            entries: vec![test_macro(), m2],
        };
        let pkts = super::send_all_macros(&macros);
        assert_eq!(pkts.len(), 2);
        for pkt in &pkts {
            assert_eq!(pkt[0], opcodes::SEND_MACRO_LIST);
            assert_eq!(i32::from_le_bytes([pkt[1], pkt[2], pkt[3], pkt[4]]), 7);
            assert_eq!(pkt[6], 2); // total count
            assert_eq!(pkt[7], 1); // has macro
        }
    }
}
