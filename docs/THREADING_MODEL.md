# Threading model

Many threads, but exactly one of them, the **game thread**, owns and changes the world.
Everything else talks to it over channels. That is why there is no `Arc<Mutex<Player>>` in
this code, and why game code reads from top to bottom.

## 1. The threads

```mermaid
flowchart TB
    subgraph net["tokio runtime — N worker threads"]
        conn["per-connection tasks<br/>read · decrypt · frame · parse<br/>serialize · encrypt · write"]
        link["login-link task<br/>game ↔ login TCP, Blowfish"]
    end

    subgraph game["GAME THREAD — 1 dedicated OS thread"]
        world[("owns World<br/>ECS objects · regions · managers<br/>scheduler · client table")]
        tickloop["100 ms tick loop"]
    end

    subgraph svc["service threads"]
        db["DB THREAD<br/>SQLite, WAL<br/>single writer"]
        path["PATH WORKER<br/>CellPathFinding<br/>over shared read-only geodata"]
    end

    clients(("game<br/>clients")) <-->|"TCP"| conn
    conn -->|"GameEvent::Net"| tickloop
    tickloop -->|"per-client outbound queue<br/>(drop policy past threshold)"| conn
    link -->|"GameEvent::Login"| tickloop
    tickloop -->|"unbounded mpsc"| link
    tickloop -->|"mpsc&lt;DbCommand&gt;"| db
    db -->|"GameEvent::Db"| tickloop
    tickloop -->|"mpsc&lt;PathRequest&gt;"| path
    path -->|"GameEvent::Path"| tickloop
    tickloop --- world
```

On a computer with 8 cores that is one game thread, one database thread, one path worker and
the tokio threads.

The services send their results as `GameEvent`s into one channel (`crate::events`), because the
game thread sleeps on that channel. No game state is shared. The geodata is, but it never changes
after boot, and so are two counters for each connection that measure its queues.

The channels are made in `crates/gameserver/src/main.rs`. The loop is `game_loop/mod.rs`.

## 2. The tick

A tick takes 100 ms (`game_loop::TICK`):

1. **Events.** The thread waits on the channel until the tick is over, and handles every packet,
   database result and path as soon as it arrives. A packet does not wait for the next tick.
2. **Timers** that are due.
3. **Systems**, always in the same order.

When a tick takes too long, the next one starts later. The loop does not try to catch up.

| System | Every |
|---|---:|
| Walking, player combat, drowning, falling | 100 ms |
| Auto-play and auto-use | 300 ms |
| Monster AI, combat stance, PvP flags, zones with effects, walkers, auto-potions, autosave check | 1 s |
| Regeneration of HP, MP and CP, weight | 3.3 s |

A monster also thinks at once when it arrives somewhere or is hit. With only the turn once a
second, it would reach its target and stand there before it strikes.

**Timers** (`scheduler.rs`) are for things that happen once: the end of a cast, a buff that runs
out, a door that closes. A timer keeps the ids of its objects. If one of them is gone when the
timer fires, nothing happens.

## 3. Why one thread

- **No deadlocks and no data races.** An attack touches the attacker, the target, their parties
  and everybody who sees it. With a lock for each object, every such function would have to take
  its locks in the right order.
- **The order is always the same**, for the systems of a tick and for the packets of a client, so
  a bug can be repeated.
- **Tests are simple.** A test builds a `World`, calls a function and checks the result.
- **One core is enough.** Most monsters are idle, and the expensive work (encryption, packets,
  path finding, the database) runs on other threads.

What it costs:

- One core is the limit for game logic. If that is ever too little, the world could be split by
  region or instance, each with a loop of its own. Do not build this before the measurements ask for it.
- One slow system delays everybody.
- A handler cannot wait for the database. It sends a request and goes on when the answer arrives.

## 4. Rules

1. **Nothing on the game thread may block:** no files, no database, no sockets, no path finding,
   no locks that another thread can hold.
2. **Timers and queued work keep ids**, not objects.
3. **Queues stay limited.** To the client: above `DropPacketThreshold` (`Network.ini`, if
   `DropPackets` is on) packets that the next one replaces, such as movement and status updates, are
   dropped and counted. From the client: a connection stops reading after 256 packets that the game
   thread has not handled yet (`MAX_PACKETS_IN_FLIGHT`).
4. **Every tick is measured.** `tick_busy_micros` shows how long it worked. A tick over 50 ms logs a
   warning that names the slowest steps and the slowest event.
5. **A panic costs one client, not the server.** Each packet is handled inside `catch_unwind`, and the
   client that sent it is disconnected. If the game thread dies anyway, the process ends with
   an error, so that systemd restarts it. For this reason `panic = "abort"` must not be set.

`cargo bench -p gameserver --features bench-api --bench tick` measures each system with the
whole world loaded.

## 5. How objects are stored

The objects of the world are entities in an ECS, the crate `bevy_ecs`. Nothing else of Bevy is
used. An object is an id, and its data is in components. Components of one kind lie together in
memory, so a system goes through them quickly. Components such as `Movement` and
`Casting` exist only while the object walks or casts, so a system never looks at idle monsters.

The game thread owns the ECS like everything else. `store.rs` links object ids to entities,
and the components are in `model/components/`.
