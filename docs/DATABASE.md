# Database

One database holds both the login and the game schema. **SQLite is the default**
and needs no setup; PostgreSQL is supported as an alternative backend for those
who prefer a database server ([below](#postgresql)). The servers open it through
`commons::db`, which accepts the JDBC-style URL the `.ini` files already carry
(`jdbc:sqlite:interlude_classic.db?journal_mode=WAL&busy_timeout=5000`) and
resolves a **relative SQLite path against the executable's directory** — so the
database belongs beside the binaries, and one URL string is correct for the
login server, the game server, the dashboard and the migration tool alike.

The tables are defined by the migrations in `crates/migration` and nothing else. The
base version (`m20261230_000001_base`) creates everything a new server needs, from
three files in `crates/migration/src/base`:

| File | Content |
|---|---|
| `schema_sqlite.sql` | the tables and indexes on SQLite |
| `schema_postgres.sql` | the same tables and indexes on PostgreSQL |
| `data.sql` | the starting rows, for both: castles, clan halls, grand bosses, Seven Signs, the Dimensional Rift, random spawns and herb drops |

A database from before the base version cannot be updated. Delete it and run `up` again.

## Applying migrations

The binary is `l2r-migrate` (`cargo build -p migration --release` →
`target/release/l2r-migrate`).

```bash
l2r-migrate status -u jdbc:sqlite:interlude_classic.db   # what is applied
l2r-migrate up     -u jdbc:sqlite:interlude_classic.db   # apply everything pending
l2r-migrate up     -n 1 -u …                             # apply one
l2r-migrate down   -n 1 -u …                             # roll one back (not the base version)
```

`-u` may be omitted when `DATABASE_URL` is set. During development,
`cargo run -p migration -- status -u sqlite://./interlude_classic.db` works the
same way.

One command deletes data and refuses to run without `--yes`:

```bash
l2r-migrate fresh   --yes -u …    # drop every table, rebuild from scratch
```

## Fresh install

```bash
l2r-migrate up -u jdbc:sqlite:interlude_classic.db
```

That creates all 122 tables, their indexes and the starting rows. Add the one row the login server
needs to know about a game server — either through the server's own
registration handshake, or by hand:

```sql
INSERT INTO gameservers (server_id, hexid, host) VALUES (1, '<hexid>', '127.0.0.1');
```

## Adding a migration

1. Create `crates/migration/src/m<YYYYMMDD>_<NNNNNN>_<name>.rs` with a `Migration`
   struct that implements `MigrationTrait`.
2. Add it to `Migrator::migrations()` in `crates/migration/src/lib.rs`, after the others.
3. Regenerate the entities (below), or write the new one in the same shape, and run
   `cargo nextest run -p migration -p models`. `models/tests/schema_parity.rs` fails if
   an entity and its table disagree.

As long as no server with players exists, a change can also go straight into the three
base files. `crates/migration/tests/base.rs` checks that both schema files have the same
tables and columns.

SQLite cannot change a column. Anything beyond adding or dropping a column or an index
means creating a new table, copying the rows and renaming it.

## Regenerating entities

Entities live in `crates/models/src/entity`, one module per table. They are
generated, not hand-written — the type fixes live in
`tools/normalize_entities.py`, so a correction survives the next regeneration:

```bash
# 1. a throwaway database with the current schema
rm -f /tmp/schema.db
cargo run -p migration -- up -u sqlite:///tmp/schema.db

# 2. generate, then re-type from the declared column types
cargo install sea-orm-cli --version 2.0.0        # once
sea-orm-cli generate entity -u "sqlite:///tmp/schema.db?mode=ro" -o /tmp/gen --with-serde none
python3 tools/normalize_entities.py /tmp/schema.db /tmp/gen crates/models/src/entity
```

Why the second step exists: `sea-orm-cli` infers Rust types from SQLite's
*storage classes*, so it types every integer as `i64`, `TINYINT` as `i8`,
`DECIMAL(20,0)` as `rust_decimal::Decimal`, and the `crests.data` blob as an
ignored `String`. The script re-types each field from the **declared** type
instead, and applies the handful of overrides that the DDL cannot express:

* `characters.curHp/curCp/curMp` and `pets.curHp/curMp` are declared as
  integers but hold doubles (Java writes them that way and SQLite keeps the
  fraction). They become `models::value::LooseF64`: `i32` would truncate a
  wounded character's HP, and a plain `f64` fails to decode outright, because
  sqlx 0.9 refuses to read a float out of a value SQLite filed as INTEGER —
  which is what happens whenever the HP lands on a whole number.
* Sixteen tables declare no primary key; SeaORM needs one, so the script
  supplies a logical key per table. This changes no schema — entities are
  generated from the migrated database, never the other way round.
* `accounts` keys off SQLite's implicit `rowid`, because its `login` is nullable
  (a NULL login marks a dashboard master account).

## Backup and rollback

Back the file up before every `up` — `deploy.sh` (untracked, per-operator) is
the natural place for `cp interlude_classic.db interlude_classic.db.bak-$(date
+%Y%m%d)` followed by `l2r-migrate up`, before the services start. To go back, stop the
services and restore the copy.

## Which tables are in use

All 122 are created; the Rust server currently reads or writes 57 of them. The
rest belong to features that are not ported yet (forums, offline trade, instance
timers, …) and exist so that porting one of them needs no schema work.

## PostgreSQL

An alternative to the default SQLite file, for anyone who would rather run the
game on a database server — to use existing PostgreSQL infrastructure, its
backup and replication tooling, or its admin tools. Everything works the same on
either backend, and both are tested in CI.

One thing only PostgreSQL allows: SQLite is one file on one disk, so with it the
login server, game server and dashboard share a machine. Pointed at one
PostgreSQL server, they can run on separate machines on a private network
(`docs/MONITORING.md` §9 item 5; the deploy scripts take a host per service).

```ini
# LoginServer.ini, Server.ini and Dashboard.ini — the same value in all three
URL = jdbc:postgresql://10.0.0.9:5432/l2?user=l2
```

`postgres://` and `postgresql://` URLs work too. The **password** does not go in
the URL — every `.ini` is committed. Set `L2_DATABASE_PASSWORD` in the
environment instead (`commons::db::PASSWORD_ENV`); a password in the URL still
wins if one is there. The deploy scripts install it from `DATABASE_PASSWORD` in
`deploy.env` into a chmod-600 file each service's unit loads. Logs and error
messages show the URL with any password masked.

Create the database (empty) and apply the migrations as for SQLite:

```bash
createdb -U postgres -O l2 l2
L2_DATABASE_PASSWORD=… l2r-migrate up -u 'jdbc:postgresql://10.0.0.9:5432/l2?user=l2'
```

### Differences from SQLite

- **Column types.** PostgreSQL's driver does not convert between types as SQLite does, so
  each column has the type that its entity reads: `integer` for `i32`, `bigint` for
  `i64`, `text` for a timestamp read as a `String`, and `varchar` for `CHAR`, which
  PostgreSQL would pad with spaces.
- **`accounts.rowid`** is SQLite's implicit row id. On PostgreSQL it is a real column.
- **Case-insensitive matches** (emails, character names) are spelled
  `lower(x) = lower(?)` in code, which both backends read alike for ASCII.
- **No prepared-statement cache** on PostgreSQL: sqlx keys it by SQL text, and
  the game binds integer literals of either width for one column (a character's
  `deletetime` is set from an `i64` and cleared with `0`). A cached statement
  reused with the other width fails the write — silently, where the caller only
  logs. Uncached, each statement is prepared with the types actually bound.

### Testing against PostgreSQL

Every test that needs a database gets it from `commons::db::testing::TestDb`:
an SQLite temp file by default, or a scratch database (created, then dropped) on
the server `L2R_TEST_DATABASE_URL` names. The whole suite runs on either:

```bash
docker run -d --name l2r-pg -e POSTGRES_USER=l2 -e POSTGRES_PASSWORD=l2 -p 55432:5432 postgres:17-alpine
L2R_TEST_DATABASE_URL=postgres://l2:l2@localhost:55432/l2 cargo nextest run --workspace
```

CI does both runs.

### Moving an existing SQLite database

There is no tool for it yet. The schema is the same table by table, so a copy is
`l2r-migrate up` on the empty PostgreSQL database, then the rows of each table
(e.g. `pgloader` with `data only`, or a CSV export per table) — but test it on a
copy first: SQLite will have stored any value in any column, and PostgreSQL will
refuse the ones that do not fit the column's type.

