# Product goal

Read this before `NEXT_AGENT.md`, `AGENTS.md`, `README.md`, or `docs/HANDOFF.md`.
Where those disagree with this file, this file wins. Older checkpoints are
history. This file changes the goal only. It does not make the client able to
join, and it awards no tracker points. **32/100. CANNOT JOIN.**

## What to build

A Horizon client that can connect to a **Minecraft 1.21.1 / NeoForge 21.1.248**
server, and a stable plug so a later Horizon mod can exchange that mod's own
messages with the NeoForge copy of the same mod already running on the server.

The server keeps its normal NeoForge mods. This repository does not install a
helper mod on that server. Create, Ponder, Sable, and the other rewrites stay
separate projects. They call the plug. They do not each grow their own
connection layer, and they do not require this layer to be redesigned. Grow the
plug only when a message cannot be carried at all.

21.1.248 is the only supported build. Do not claim another 21.1.x build works.
Do not test against the user's auto-updating server.

## Who may enter the world

The client a person would run must keep **both production finish refusals**
until the exit checklist at the bottom is proven on 21.1.248. Do not remove
them as a shortcut.

Tests may go further. A test-only profile may complete configuration and enter
play. That profile must be impossible to select by accident from the production
client.

A throwaway pair may live only under `tests/`. It proves one custom channel. It
is not shipped, and it is not put on a real server.

## Work in this order

Do not add another no-point owner regression, timer, or opted-out codec unless
it is the current step below.

1. **Enum inventory for the test profile.** A NeoForge-type connection always
   runs `CheckExtensibleEnums`. An empty list is not the client's enum list.
   Derive the test inventory from the pinned 21.1.248 sources, record the
   hash, and answer `neoforge:extensible_enum_data` only from that inventory.
   If the pinned sources do not contain a class, do not invent it. Production
   `Loader::new` keeps refusing that channel. A parser with no inventory does
   not finish this step.
2. **The rest of stock configuration**, in the server order in
   `docs/configuration-task-audit.md`, still on the test profile. Feature flags
   only with a real inventory. Do not acknowledge a task the test host cannot
   perform. Frozen registries and server config are in this step when a stock
   server actually sends them.
3. **Test-only play.** After the tasks a stock 21.1.248 server sends can
   complete, a test harness may pass configuration finish and enter play
   against a scripted peer. Production finish stays refused.
4. **The plug.** A small public API a later Horizon mod calls to register one
   channel and send and receive that channel's payloads. No mod blocks,
   machines, or screens live in this repository.
5. **Prove the plug.** One throwaway pair under `tests/`: a peer that speaks
   one made-up channel, and a Horizon-side caller of the API. Use a scripted
   peer first. An isolated loopback 21.1.248 server is allowed only for this
   proof and for step 6, with an empty world. Accept the EULA only inside that
   server's own directory. Do not commit the EULA, the world, or the server
   log. Never use the user's server.
6. **Stay in an empty world.** The items, blocks, chunks, and entities a stock
   21.1.248 empty world sends are in scope. A client that dies on the first
   chunk has not connected.
7. **Production finish.** Remove the production finish refusal only after
   steps 1–6 pass on exact 21.1.248, with a retained run of that exact source.
   Still 21.1.248 only.

## Exit checklist

All of these are required before anyone writes that the client can join:

- Stock 21.1.248 configuration completes for real, including enums, not by
  skipping tasks.
- The production client enters play on an isolated 21.1.248 server and stays
  through an empty-world spawn.
- A later mod can use the plug, proven by the throwaway test pair, without a
  server-side helper and without rewriting the connection layer.

Tracker rows still change only when that row's existing evidence rule is met.

## Still forbidden

Merging, force-pushing, rewriting individual mods, testing the user's server,
claiming 21.1.x in general, inventing a host inventory, acknowledging an
unsupported task, and treating 32/100 as closeness to joining.

Commit footer on every assistant commit: `AI-Assisted-By: {AI_NAME}`.
