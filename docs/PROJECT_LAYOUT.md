# Project layout

Where things live, and where a new thing goes.

## The workspace

| Crate | What it is |
|---|---|
| `crates/commons` | What both servers need: networking, L2 encryption, the `.ini` reader, the database connection, system messages, logging and metrics. |
| `crates/loginserver` | The login server. |
| `crates/gameserver` | The game server. |
| `crates/models` | SeaORM entities for every table, and the queries that several programs share. |
| `crates/migration` | The database schema and the `l2r-migrate` program. |
| `crates/tools` | Tools for the datapack and the client files, `l2r-tools` ([README](../crates/tools/README.md)). |
| `crates/dashboard_api` | The HTTP API of the web dashboard ([DASHBOARD.md](DASHBOARD.md)). |
| `crates/launcher` | The updater and launcher for players. |
| `web/dashboard` | The dashboard itself (React, Bun, Biome). |
| `dist/` | What the servers read at run time: datapack and settings. |

## Inside `gameserver`

```
crates/gameserver/src/
├── main.rs        boot order, channels between threads, shutdown
├── world.rs       World, the single owner of everything that changes in the game
├── store.rs       links object ids to ECS entities; `Entity` never leaves this file
├── scheduler.rs   one-shot timers
├── session.rs     the state of one connection, from login to playing
├── db/            the database thread: DbCommand in, DbEvent out
├── config/        one module per settings file, reading only
├── data/          one module per kind of datapack file, read once at boot
├── model/         the things of the game: Player, Npc, Clan, Skill, Item…
├── network/       packets, encryption, connections
├── game_loop/     the loop, and all behaviour that runs on it
├── scripts/       quests and NPC scripts
├── geo/           geodata: heights, line of sight, path finding
└── loginlink/     the connection to the login server
```

| I am adding… | It goes in |
|---|---|
| A setting | `config/<file>.rs`. Use it in the same change: a setting that nothing reads misleads people. |
| A kind of datapack file | `data/<name>_data.rs` |
| A thing of the game | `model/<thing>.rs`: data and calculations. It sends no packets and saves nothing. |
| Behaviour | `game_loop/<subsystem>/` |
| A packet to the client | `network/server_packets/<family>.rs` |
| A packet from the client | `network/client_packets/`, and a handler in `game_loop/` |
| A quest or NPC script | `scripts/<name>.rs`, registered in `scripts::build_registry` |
| A GM command | `game_loop/admin/<area>.rs`. `AdminCommands.xml` says who may use it. |
| A table | a migration, a generated entity ([DATABASE.md](DATABASE.md)), and code in `db/` that both reads and writes it |
| A query that two programs need | `crates/models/src/repo/` |

A `model` type knows only its own data. Anything that involves two objects, or talks to a
client, is a function in `game_loop` that takes `&mut World`. Only `db/` reads or writes the
database: game code sends a `DbCommand` and handles the `DbEvent` that comes back.

## Main decisions

- **One thread owns the world**, so game code needs no locks. See
  [THREADING_MODEL.md](THREADING_MODEL.md).
- **Objects refer to each other by id**, never by reference. If the other object is gone, the
  lookup finds nothing. Timers keep ids too.
- **Players, monsters and items are entities with components** (`bevy_ecs`), not a tree of
  classes. A state that ends, such as a walk or a cast, is a component that exists only while it lasts.
- **Quests and scripts are compiled into the server.** A script handles events, such as a talk
  or a kill, through `QuestScript`.
- **SQLite is the normal database.** PostgreSQL works too and passes the same tests.

## Conventions

- A comment says what a reader cannot see in the code, in one or two plain sentences. Where a
  rule comes from belongs in [GAME_RULES.md](GAME_RULES.md) when it differs from aCis or C4.
- When the server does not behave as the datapack says, suspect the code first. Change a value in
  `dist/` only when aCis or C4 shows that it is wrong.
- Unit tests are in the module they test, tests of game behaviour in
  `game_loop/tests/<subsystem>_tests.rs`, and tests of a whole program in the `tests/` folder of its crate.
- Run tests with `cargo nextest run`, which gives each test its own process.
- Check that a new test fails without the change it is for.
- `cargo clippy --workspace --all-targets -- -D warnings` must pass. Lints still to fix are listed in
  `[workspace.lints.clippy]` in the root `Cargo.toml`.
- The pre-commit hook checks staged files. Turn it on once with `git config core.hooksPath .githooks`.
