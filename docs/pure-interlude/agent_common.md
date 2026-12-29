# Common brief — BattleCrab, pure Interlude (protocol 746)

You work in a git worktree of BattleCrab (Rust L2 server, originally a port of L2J Mobius *Classic* Interlude,
protocol 110) on a branch based on `interlude-ct0`. It is now a pure **Interlude** server
(stock client, protocol 746). **Reference: aCis** (<https://gitlab.com/Tryskell/acis>), checked against the official
C4 server; how to weigh them is in `docs/PURE_INTERLUDE.md`, "Sources". Fallback, and origin of the code and datapack:
L2J Mobius CT_0 at `<L2J_Mobius>/ (on this machine `/home/alo/git/lineage2/L2J_Mobius/`; adjust per machine) L2J_Mobius_CT_0_Interlude/` (Java `java/org/l2jmobius/gameserver/...`,
datapack `dist/game/data`). The Classic Java tree BattleCrab was ported from is not checked out; recreate it when needed with
`git -C <L2J_Mobius> archive 1ed8aa63f90^ L2J_Mobius_Classic_Interlude | tar -x -C <dir>`.

Read first: `docs/pure-interlude/HANDOFF.md` and `docs/PURE_INTERLUDE.md` (ledger: loaders, skill gap table,
engine follow-ups, ignored-test ledger). Protocol/packets are already CT_0; the CT_0 datapack is in `dist/`.

State at start: see the latest test counts in `HANDOFF.md`.

Rules
- Read the rule in aCis and in C4 before changing it, and cite the class or function in code comments only where helpful.
  If they differ a lot, keep the current rule and report the question.
  Remove Classic-only behaviour rather than keeping it behind flags.
- Stay inside your task's scope. At most one agent runs at a time; do NOT spawn sub-agents. Avoid broad refactors / renames / `cargo fmt`
  of files you don't otherwise change, to keep merges easy.
- Add or update tests for the behaviour you port (game_loop tests use helpers in
  `crates/gameserver/src/game_loop/tests/mod.rs`). Tests pinning a replaced rule → update to the new one.
- Done = `cargo clippy --workspace --tests` has no new warnings, `cargo nextest run --workspace` all green
  (cargo-nextest is installed). Build is incremental; don't run the full suite more than needed.
- Update `docs/PURE_INTERLUDE.md` (ledger) for what you ported / what remains.
- Commit your work on your worktree branch in one or a few commits. Commit messages: plain, commits under the user's git identity only: **no
  Claude author, no Co-Authored-By / attribution trailers** (user preference). Do not push, do not touch other branches.
- Final report (concise): branch name + commits, what was ported, what was deliberately left out and why,
  test counts, anything the merger must know (files with likely conflicts).
