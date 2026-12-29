//! The command line of the [`tools`] library, with one module per command.
//!
//! Each module has the clap `Args` and a `run` that prints the result. The library itself
//! never prints, so a graphical program could use it too.

pub mod client_dat;
pub mod dat_text;
pub mod export_icon;
pub mod gen_messages;
pub mod icon_atlas;
pub mod msg_color;
pub mod progress;
pub mod spawn_pockets;
pub mod sync_messages;
pub mod sync_npc;

/// Prints the message and ends the program with status 2, for wrong arguments.
pub fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2)
}
