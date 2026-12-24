#!/bin/sh
# sccache-key.sh <new directory>: does a compiler cache serve a second checkout, with and without
# CARGO_TARGET_DIR? It uses a cache and a server of its own.
set -eu
D=$1; mkdir -p "$D/src"; cd "$D"; D=$PWD
export SCCACHE_DIR="$D/cache" SCCACHE_SERVER_PORT=4477 CARGO_BUILD_RUSTC_WRAPPER=sccache CARGO_INCREMENTAL=0
unset CARGO_TARGET_DIR || :
printf '[package]\nname = "p"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n[dependencies]\nserde_json = "1"\n' > Cargo.toml
printf 'fn main() {}\n' > src/main.rs
cargo generate-lockfile -q
for c in one two three four; do mkdir -p $c; cp -r Cargo.toml Cargo.lock src $c; done
stats() { sccache --show-stats | grep -E '^Cache (hits|misses) +[0-9]' | tr -s ' ' | tr '\n' ' '; sccache --zero-stats > /dev/null; echo; }
sccache --zero-stats > /dev/null 2>&1 || :
for c in one two; do (cd $c && cargo build -q); echo "$c, variable unset: $(stats)"; done
for c in three four; do (cd $c && CARGO_TARGET_DIR="$D/$c/target" cargo build -q); echo "$c, variable set to its own target: $(stats)"; done
sccache --stop-server > /dev/null
