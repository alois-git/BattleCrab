# Running the pure Interlude (CT_0, protocol 746) server locally

You don't need Postgres. The login server, the game server and the optional dashboard share a single
SQLite file. The datapack is in `dist/` in this repository.

## 1. Build

```sh
cd ~/git/personal/BattleCrab
cargo build --release
```

Use the release build for playing. A debug build takes about 20 s to boot and ticks slowly.

## 2. Create the database (once)

Use an **absolute** path. With a relative one, each binary looks for the file next to itself and quietly
creates an empty database there.

```sh
./target/release/l2r-migrate up -u "jdbc:sqlite:$PWD/interlude.db"
export DB="jdbc:sqlite:$PWD/interlude.db?journal_mode=WAL&busy_timeout=5000"
```

Running the migration again on an existing database is safe.

`export DB=…` only applies to the terminal you ran it in. Run it again in **every** terminal that starts
a server. Otherwise `$DB` is empty and the server fails with
`cannot open database …/target/release/ (from URL ``)`.

## 3. Login server (terminal 1)

```sh
cd ~/git/personal/BattleCrab
export DB="jdbc:sqlite:$PWD/interlude.db?journal_mode=WAL&busy_timeout=5000"
DIST_LOGIN_CONFIG_LOGINSERVER_URL="$DB" \
DIST_LOGIN_CONFIG_LOGINSERVER_AUTOCREATEACCOUNTS=True \
  ./target/release/loginserver
```

`AUTOCREATEACCOUNTS=True` creates an account the first time someone logs in with an unknown name.
Run the login server from the repository root, because it reads `dist/login/config/LoginServer.ini` by
that relative path. It listens on **2106** for game clients and on **9014** for game servers registering.

## 4. Game server (terminal 2)

```sh
cd ~/git/personal/BattleCrab
export DB="jdbc:sqlite:$PWD/interlude.db?journal_mode=WAL&busy_timeout=5000"
CONFIG_DATABASE_URL="$DB" CONFIG_SERVER_LOGINHOST=127.0.0.1 ./target/release/gameserver
```

Wait for `Registered on login as Server 1: Bartz`. The game server listens on **7777**.

- Any `.ini` key can be overridden from the environment: use the file's prefix plus the key in upper case,
  for example `CONFIG_SERVER_GAMESERVERPORT=7778`. The database `URL` is in `Database.ini`, hence
  `CONFIG_DATABASE_URL`.
- If the client runs on another machine, the address the game server advertises comes from
  `dist/game/config/Server.ini`.
- The README's "How to run" section also covers the optional dashboard.

## 5. Connect

### Stock Interlude client

Point the client's `l2.ini` (or a hosts entry) at the login server, `127.0.0.1` for a local run.

### Test bot (`l2_rust`, branch `ct0`)

```sh
cd ~/git/personal/l2_rust
git checkout ct0
L2_LOGIN_SERVER=127.0.0.1 L2_HEADLESS=1 username=bot1 password=bot1 RUST_LOG=info cargo run
```

| Variable | Meaning |
|---|---|
| `L2_LOGIN_SERVER` | Login server IP. **Set it to `127.0.0.1` for a local server**: the default is a remote server (`79.137.70.1`). The port is fixed at 2106; the game server address comes from the login server's server list. |
| `L2_HEADLESS=1` | Run without the GTK window. The window is the default. |
| `username` / `password` | The account to use, **only when there is no `accounts.json`** in the bot folder. Otherwise the accounts saved there are used. |
| `L2_START_COMBAT_AFTER=<seconds>` | Start fighting that long after connecting. |
| `RUST_LOG` | Log level (`info`, `debug`). |

CT_0's `Server.ini` ships `PacketEncryption = False`: the server tells the client in `KeyPacket` not to
encrypt, which the stock client honours. The bot ignores that flag and always encrypts, so start the game
server with `CONFIG_SERVER_PACKETENCRYPTION=True` for bot runs (or fix the bot to read the flag).

When the account has no character, the bot creates one by itself: a male Human Fighter named after the
account (letters and digits only). The bot can't choose the race, class or sex yet. If the account
already has characters, the bot uses the first one.
