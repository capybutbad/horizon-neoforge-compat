# Loopback echo proof: operator steps (GOAL.md step 5)

This is the last part of GOAL.md step 5. It runs only on **your own machine**,
against an **isolated loopback test server** with an empty flat world. It is
never your real server, and the mod in `echo_mod/` is never put on a real one.

Viktor prepares and dry-runs everything up to step 3 below. **Only you can
accept the Minecraft EULA.** Viktor never writes `eula=true`, never starts the
server, and you cannot authorise Viktor to accept the EULA for you.

1. Prepare a fresh dir outside this repo. This downloads NeoForge's installer,
   checks the pinned SHA-256, installs libraries and builds the echo mod. It
   does not write eula.txt and does not start anything:
   `tests/loopback/prepare_server.sh ~/horizon-loopback-srv <jdk21-home>`
2. Build the client side once:
   `python3 integration/check_full.py <pristine Horizon checkout> <new scratch dir>`
   (pin `ae632edf48f6cae3ba52a5c81523ec712488c9cc`; see NEXT_AGENT.md).
3. Optional offline check: `java -cp ... CodecCheck` already ran in step 1
   and printed `PASS: example_mod:echo server codec matches the Horizon copy`.
4. **EULA gate: you, personally.** Read https://aka.ms/MinecraftEULA. If you
   accept it, write the file yourself:
   `echo eula=true > ~/horizon-loopback-srv/eula.txt`
5. Start the test server in one terminal:
   `tests/loopback/run_server.sh ~/horizon-loopback-srv <jdk21-home>`
   Wait for `Done (` in its output.
6. In a second terminal, run the client:
   `tests/loopback/run_client.sh <scratch dir> 127.0.0.1:25565`
   It passes when the server disconnects it with `horizon loopback echo ok`.
   The server log must show `HORIZON_LOOPBACK_ECHO sent counter=1 text=ping`
   and then `HORIZON_LOOPBACK_ECHO ok counter=2 text=pong:ping`.
7. Type `stop` in the server terminal. Keep the client test output and
   `grep HORIZON_LOOPBACK_ECHO ~/horizon-loopback-srv/logs/latest.log`.
   Commit neither the EULA file, the world nor the logs.

If the client never gets disconnected, stop it with Ctrl-C and keep both
outputs. That is a code issue for the next agent, not a reason to try a real
server.
