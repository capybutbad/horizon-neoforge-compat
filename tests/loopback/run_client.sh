#!/usr/bin/env bash
# GOAL.md step 5: run the ignored live test (Horizon + example_mod) against the
# operator's isolated loopback test server. Usage:
#   tests/loopback/run_client.sh <check_full scratch dir> [127.0.0.1:25565]
# <scratch> is a tree made by `integration/check_full.py` (patched pinned
# Horizon plus companion). Any non-loopback address is refused by the test.
set -euo pipefail
scr="$(cd "$1" && pwd)"; addr="${2:-127.0.0.1:25565}"
export CARGO_TARGET_DIR="$scr/target" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 \
  CARGO_PROFILE_TEST_DEBUG=0 RUSTFLAGS="-C debuginfo=0" HORIZON_LAUNCHER_NO_SELF_UPDATE=1 \
  HORIZON_NO_AUDIO=1 HORIZON_TELEMETRY_URL=off HORIZON_LOOPBACK_ADDR="$addr"
for key in HORIZON_HOME HORIZON_LAUNCHER_HOME XDG_DATA_HOME XDG_CONFIG_HOME HORIZON_LAUNCHER_TRASH \
  HORIZON_LAUNCHER_CLIPBOARD HORIZON_LAUNCHER_DESKTOP TMPDIR; do
  lower="$(echo "$key" | tr 'A-Z' 'a-z')"; mkdir -p "$scr/_runtime/$lower"; export "$key=$scr/_runtime/$lower"
done
cd "$scr"
exec cargo test --target x86_64-unknown-linux-gnu --locked --offline -p horizon-client-lib \
  --no-default-features --lib \
  net::ordered_owner_tests::test_only_play::tests::live_loopback_echo_mod_and_example_mod_exchange_one_channel \
  -- --ignored --exact --nocapture
