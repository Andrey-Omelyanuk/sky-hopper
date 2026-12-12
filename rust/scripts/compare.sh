#!/usr/bin/env sh
# Run the Rust scaling scenarios and, when Godot is available, the matching
# Godot harnesses. Results land in $OUT_DIR (default /tmp/sky-compare).
#
# Usage:
#   rust/scripts/compare.sh
#   GODOT=/path/to/godot rust/scripts/compare.sh
#   MEMORY_COUNTS="1000 5000 10000" SOLIDS=1000 TICKS=300 \
#     rust/scripts/compare.sh
#
# The Rust side runs idle (no replay), matching the Godot scaling harness,
# which also leaves the player idle during measurement.

set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
RUST_DIR="$ROOT/rust"
OUT_DIR="${OUT_DIR:-/tmp/sky-compare}"
LEVEL="${LEVEL:-$ROOT/levels/level1.json}"
MEMORY_COUNTS="${MEMORY_COUNTS:-1000 5000 10000}"
SOLIDS="${SOLIDS:-1000}"
TICKS="${TICKS:-300}"
WARMUP="${WARMUP:-30}"
SEED="${SEED:-1}"
CARGO="${CARGO:-cargo}"
GODOT="${GODOT:-godot}"

mkdir -p "$OUT_DIR"

echo "== build Rust tools =="
(
    cd "$RUST_DIR"
    "$CARGO" build --release -p sky-bench --bin sky-bench --bin sky-compare --bin trace_diff
)

BENCH="$RUST_DIR/target/release/sky-bench"
COMPARE="$RUST_DIR/target/release/sky-compare"
TRACE_DIFF="$RUST_DIR/target/release/trace_diff"

echo "== Rust scenarios =="
for MEMORY in $MEMORY_COUNTS; do
    RUST_JSON="$OUT_DIR/rust_m${MEMORY}_s${SOLIDS}.json"
    echo "   memory=$MEMORY solids=$SOLIDS ticks=$TICKS"
    "$BENCH" --level "$LEVEL" --ticks "$TICKS" --warmup "$WARMUP" \
        --synthetic-memory "$MEMORY" --synthetic-solids "$SOLIDS" --seed "$SEED" \
        --json >"$RUST_JSON"
done

if ! command -v "$GODOT" >/dev/null 2>&1; then
    echo
    echo "Godot not found ($GODOT). Rust reports are in $OUT_DIR:"
    for MEMORY in $MEMORY_COUNTS; do
        echo "   $OUT_DIR/rust_m${MEMORY}_s${SOLIDS}.json"
    done
    echo
    echo "Re-run with GODOT=/path/to/godot once the engine is available."
    exit 0
fi

echo
echo "== Godot scaling + comparison =="
for MEMORY in $MEMORY_COUNTS; do
    GODOT_JSON="$OUT_DIR/godot_m${MEMORY}_s${SOLIDS}.json"
    echo "   memory=$MEMORY solids=$SOLIDS ticks=$TICKS"
    "$GODOT" --headless --path "$ROOT" --script tests/scaling_trace.gd -- \
        --memory "$MEMORY" --solids "$SOLIDS" --ticks "$TICKS" --seed "$SEED" \
        --out "$GODOT_JSON" >/dev/null
    "$COMPARE" "$OUT_DIR/rust_m${MEMORY}_s${SOLIDS}.json" "$GODOT_JSON" --strict
    echo
done

echo "== movement trace =="
"$BENCH" --level "$LEVEL" \
    --replay "$ROOT/levels/replays/jump_right.json" \
    --trace-out "$OUT_DIR/rust_trace.json" --json >"$OUT_DIR/rust_movement.json"
"$GODOT" --headless --path "$ROOT" --script tests/movement_trace.gd -- \
    --replay res://levels/replays/jump_right.json \
    --out "$OUT_DIR/godot_trace.json" >/dev/null
"$TRACE_DIFF" "$OUT_DIR/rust_trace.json" "$OUT_DIR/godot_trace.json"

echo
echo "outputs: $OUT_DIR"
