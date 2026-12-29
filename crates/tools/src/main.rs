//! `l2r-tools`: tools for the server's data and the game client. This file only lists the
//! commands. Their flags and output are in [`cli`], and the work is done in the `tools`
//! library.

mod cli;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "l2r-tools", about, version)]
struct Cli {
    /// Server data root (the directory holding `data/`).
    #[arg(long, default_value = "dist/game", global = true)]
    game_dir: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Find spawn rows buried under the floor by geodata layer snapping.
    SpawnPockets(cli::spawn_pockets::Args),

    /// Client data, end to end: decrypt `system` to editable text, or pack and
    /// re-encrypt it back.
    ClientDat(cli::client_dat::Args),

    /// One stage of that pipeline on its own: decrypted `.dat` <-> text.
    DatText(cli::dat_text::Args),

    /// Export item icons from the client's texture packages as PNGs.
    ExportIcon(cli::export_icon::Args),

    /// Pack every item icon into one image and a map for the web dashboard.
    IconAtlas(cli::icon_atlas::Args),

    /// Edit system-message colours in a terminal UI.
    MsgColor(cli::msg_color::Args),

    /// Write the system messages in `commons` again, from the reference server's list and
    /// the client's unpacked SystemMsg text.
    GenMessages(cli::gen_messages::Args),

    /// Push this server's system-message table into the client's SystemMsg
    /// files: overwrite text and colour, append messages the client lacks.
    SyncMessages(cli::sync_messages::Args),

    /// Make the names and titles of NPCs in the server's data and the client's NpcName
    /// table the same, in either direction.
    SyncNpc(cli::sync_npc::Args),
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::SpawnPockets(args) => cli::spawn_pockets::run(&cli.game_dir, &args),
        Command::ClientDat(args) => cli::client_dat::run(&args),
        Command::DatText(args) => cli::dat_text::run(&args),
        Command::ExportIcon(args) => cli::export_icon::run(&args),
        Command::IconAtlas(args) => cli::icon_atlas::run(&args),
        Command::MsgColor(args) => cli::msg_color::run(&args),
        Command::GenMessages(args) => cli::gen_messages::run(&args),
        Command::SyncMessages(args) => cli::sync_messages::run(&args),
        Command::SyncNpc(args) => cli::sync_npc::run(&cli.game_dir, &args),
    }
}
