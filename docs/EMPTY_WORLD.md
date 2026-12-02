# Stock empty world (GOAL.md step 6): what is proven, and the first gap

Scope: exact NeoForge 21.1.248 / Minecraft 1.21.1, **no mods** on the server,
an empty flat world with no structures, animals, monsters or NPCs, view distance 2,
bound to 127.0.0.1, offline. Horizon joins on the **test profile** (unit-test
build only). Both production finish refusals are unchanged: production still
cannot join.

## The observer

`live_stock_empty_world_stays_through_spawn` (ignored, operator-run, in
`test_only_play::tests` of `ordered_owner_tests.rs`) calls the actual `run` with
the test profile against `HORIZON_LOOPBACK_ADDR` (loopback only). It drains the
published events on a separate thread. After `HORIZON_WORLD_STAY_SECS` (default 40,
which is more than two server keepalive intervals) the client shuts its own writer down. It
prints one `HORIZON_WORLD` line per tally and passes only if:

- `Joined` was published;
- the session was still up at the deadline (the client closed it, not the server);
- at least one `LevelChunkWithLight` was decoded.

It also records `AddEntity`, `UpdateAttributes` (attribute ids as delivered after
the 1.21.1 adapter), `ContainerSetContent`, unknown packet ids and every
non-fatal `DecodeError`.

Run it with `HORIZON_LOOPBACK_PROFILE=stock` for `prepare_server.sh`,
`run_server.sh` and `run_client.sh` (see `tests/loopback/OPERATOR.md`).

## Result of the one bounded run (2026-12-02)

See `docs/validation-empty-world-local.txt` for the exact lines.

- PASS for the test: `Tester joined the game`. The session lasted 40.03 s and the client closed it
  (the server logged `lost connection: Disconnected`), so there was no timeout and no kick.
- 9 `LevelChunkWithLight` were decoded (first at 0,0), along with `ChunkBatchStart/Finished` and
  `SetChunkCacheCenter`, which matches view distance 2.
- 41 `SetTime` packets: NeoForge fell back to vanilla time packets because the
  test profile offers no NeoForge play channels.
- Entities and items: no `AddEntity` (none expected in this world; the
  player itself is never sent as AddEntity). One `SetEntityData`. One
  `UpdateAttributes` for player 1 with pinned ids `[13, 26, 8, 28]`. One
  `ContainerSetContent` with 46 slots, 0 filled (an empty survival inventory).
- No unknown packet ids.
- **One non-fatal DecodeError: `commands: Server sent an impossible command tree`.**

## First missing prerequisite: NeoForge command argument types

NeoForge 21.1.248 registers five argument types after vanilla's 54 (ids 0–53):
`uuid` is vanilla 53; then `neoforge:test_argument` (54), `neoforge:test_class` (55),
`neoforge:enum` (56; property: an enum class name string) and `neoforge:modid` (57).
`/config showfile <mod:modid> <type:enum ...>` has permission level 0, so every
player's `Commands` tree contains them. On a NeoForge-type connection
`VanillaConnectionNetworkFilter` (with its `CommandTreeCleaner`) is not installed,
because the server assumes the client knows these types.

In Horizon, the 1.21.1 adapter's `COMMANDS` redecode maps argument ids through the
inherited 1.21.4 table, which gives -1 for 54–57. By source reading, it then reads `neoforge:enum`'s
string property as if there were none and loses its place. `session.clientbound` logs a
warning and passes the untranslated 1.21.1 bytes on. The pinned decoder then
rejects them, and the play loop publishes the `DecodeError` and keeps going. The
result is that the player has **no command tree and no command suggestions** on stock
NeoForge. The connection itself survives.

This is a content failure, not a connection failure. The fix is a design choice:

1. strip the NeoForge argument nodes (and their subtrees) on the test-profile
   route, the way NeoForge's own `CommandTreeCleaner` does for vanilla clients; or
2. teach the 1.21.1 adapter the four NeoForge argument types (read
   `neoforge:enum`'s class name, and map `modid` and `enum` onto string-like Horizon
   parsers). This only fires for NeoForge servers, because vanilla 1.21.1 never sends ids above 53.

## What this does not prove

- It does not prove production join. The production finish refusals are still in place.
- It does not check what the content means. The attribute ids are as delivered and were not checked
  against names. NeoForge's own attributes (`swim_speed`, `nametag_distance`,
  `creative_flight`, raw 31–33) were **not sent in this run**, so the source
  finding that they would collide with pinned ids through `up(v).unwrap_or(v)` remains
  unexercised live.
- It shows no entity or item content beyond an empty world: no mobs, dropped items or
  blocks placed. It also covers no rendering and no client-side world-state assertions beyond decoding.
