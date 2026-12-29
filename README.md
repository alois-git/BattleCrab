<p align="center">
  <img src="docs/assets/battlecrab.png" alt="L2R Battlecrab — Lineage 2 Rust server" width="360">
</p>

<h1 align="center">BattleCrab</h1>

<p align="center">
  A Lineage 2 <b>Interlude</b> server in Rust, based on the rules of
  <b>aCis</b>.
</p>

---

## What it is

BattleCrab is an Interlude server based on [aCis](https://gitlab.com/Tryskell/acis),
an emulator made only for Interlude. aCis is the reference for how the game
should behave, and every rule is checked against the official Chronicle 4 (C4)
server. How the two are weighed is in
[docs/PURE_INTERLUDE.md](docs/PURE_INTERLUDE.md#sources).

- **Stock client.** It speaks the Interlude protocol, revision 746, so an
  unmodified Interlude client connects. See [docs/PROTOCOL.md](docs/PROTOCOL.md).
- **Datapack and config.** The XML, HTML and `.ini` files under `dist/` come from
  L2J Mobius CT_0 Interlude, with corrections from C4 and aCis.
- **SQLite database.** The schema also comes from CT_0. No other database server
  is needed.

**History.** The code was first ported from [L2J Mobius](https://l2jmobius.org),
from its *Classic* Interlude and then from its CT_0 Interlude project. CT_0 is no
longer the reference, but much of the code and data still comes from it. Not
every system has been compared with aCis yet: combat has.

## Status

The server is complete: login, world, combat, skills, all 344 CT_0 quests, the NPC
scripts, clans and clan wars, castle and clan-hall sieges, Seven Signs, the
Olympiad, grand bosses, pets, fishing and the GM commands. The project is now in
testing: playing the server and fixing where it differs from aCis and C4.

What it deliberately does not do is in [docs/SCOPE.md](docs/SCOPE.md).

## Documentation

| | |
|---|---|
| [Protocol](docs/PROTOCOL.md) | Protocol revision, opcode tables, encryption, how they were generated |
| [Interlude ledger](docs/PURE_INTERLUDE.md) | Which source decides a rule, what changed from Classic to CT_0, and every difference from CT_0 |
| [Running locally](docs/pure-interlude/RUNNING.md) | Server and test bot, step by step |
| [Threading model](docs/THREADING_MODEL.md) | Why one game thread owns the world, and what it costs |
| [Java → Rust decisions](docs/JAVA_TO_RUST_CHALLENGES.md) | Inheritance, a garbage-collected object graph, scripts: what was decided |
| [Project layout](docs/PROJECT_LAYOUT.md) | Where code lives and where new code goes |
| [All documentation](docs/README.md) | Database, logging, security, the dashboard |

## Architecture

One **game thread** owns all world state. Tokio handles the sockets, one thread
owns SQLite, one does pathfinding, and they talk to the game thread over
channels, so game logic takes no locks. Game objects live in an ECS
(`bevy_ecs`), and the loop ticks every 100 ms. Details in
[THREADING_MODEL.md](docs/THREADING_MODEL.md).

## Workspace

| Crate | |
|---|---|
| `crates/commons` | Shared code: networking, L2 crypto, config, SQLite |
| `crates/loginserver` | The login server |
| `crates/gameserver` | The game server |
| `crates/models` | SeaORM entities and shared repositories |
| `crates/migration` | The schema as migrations, and the `l2r-migrate` tool |
| `crates/tools` | Datapack and client tools (`l2r-tools`) |
| `crates/dashboard_api`, `web/dashboard` | The web dashboard and its API |
| `crates/launcher` | The player updater |

## Running locally

You need a Rust toolchain (edition 2024). The database is a SQLite file and the
datapack is in this repository.

```sh
cargo build --release
./target/release/l2r-migrate up -u "jdbc:sqlite:$PWD/interlude.db"
export DB="jdbc:sqlite:$PWD/interlude.db?journal_mode=WAL&busy_timeout=5000"

# terminal 1, from the repository root
DIST_LOGIN_CONFIG_LOGINSERVER_URL="$DB" ./target/release/loginserver

# terminal 2
CONFIG_DATABASE_URL="$DB" ./target/release/gameserver
```

Use an **absolute** database path: a relative one is resolved next to each
binary, where SQLite quietly creates an empty database.

Any `.ini` key can be overridden from the environment: the variable is the
config file's prefix plus the key in upper case, for example
`CONFIG_SERVER_GAMESERVERPORT=7778`.

| Port | Process | For |
|---:|---|---|
| 2106 | loginserver | game clients |
| 9014 | loginserver | game servers registering |
| 7777 | gameserver | game clients |
| 8080 | dashboard_api | the dashboard and its API |

Point an Interlude client at the login server. The address it is given for the
game server comes from `dist/game/config/ipconfig.xml`. Accounts are created
through the dashboard, or on first login with
`DIST_LOGIN_CONFIG_LOGINSERVER_AUTOCREATEACCOUNTS=True`.

The dashboard, the test bot and the details are in
[RUNNING.md](docs/pure-interlude/RUNNING.md) and
[DATABASE.md](docs/DATABASE.md).

## Tools

`l2r-tools` checks the datapack with the server's own geodata code, and unpacks,
edits and repacks the client's `system` files. See
[crates/tools/README.md](crates/tools/README.md).

## Testing

About 4,200 tests, run with [cargo-nextest](https://nexte.st):

```sh
cargo install cargo-nextest --locked   # once
cargo nextest run                      # whole workspace
cargo nextest run -p gameserver        # one crate
```

nextest runs each test in its own process, so tests cannot affect each other's
global state, and it stops any test that runs longer than about two minutes.
Tests that need the parsed datapack share a cached copy in
`target/dist-snapshots/`, rebuilt whenever the datapack or its parser changes.

## Linting

- Rust: `cargo clippy --workspace --all-targets -- -D warnings`. Lints still to
  fix are listed in `[workspace.lints.clippy]` in the root `Cargo.toml`.
- Dashboard: `cd web/dashboard && bun run lint` ([Biome](https://biomejs.dev)).
- The pre-commit hook runs both on staged files. Enable it once per clone with
  `git config core.hooksPath .githooks`.
