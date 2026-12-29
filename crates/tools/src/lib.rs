//! Tools for the server's data and the game client. Where possible they run the server's
//! own code, so their answers match what happens in the game.
//!
//! Each tool is a module with a function that takes a config and returns a report. Printing
//! and reading arguments is done in the binary's `cli` modules.

pub mod client_dat;
pub mod client_files;
mod common;
pub mod dat_pack;
pub mod dat_roundtrip;
pub mod dat_schema;
pub mod dat_text;
pub mod datapack;
pub mod icon_atlas;
pub mod msg_gen;
pub mod msg_sync;
pub mod npc_sync;
pub mod npc_xml;
pub mod spawn_pockets;
pub mod system_msg;
pub mod utx;
