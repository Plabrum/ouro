#!/bin/sh
# Usage: run_differential.sh SEED [BATCHES] [PER_BATCH]
# Generates programs, runs each batch under ouro and python3, diffs stdout.
# Output dir: $OUT (default: a scratch dir under /tmp). Needs `target/debug/ouro`.
set -u
SEED=$1
BATCHES=${2:-10}
PER=${3:-10}
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
OURO=${OURO:-$ROOT/target/debug/ouro}
OUT=${OUT:-/tmp/ouro-diff-$SEED}
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/repos/ouro-target}
python3 "$HERE/gen_differential.py" "$SEED" "$OUT" "$BATCHES" "$PER"
bad=0
for f in "$OUT"/b*.ouro; do
  b=${f%.ouro}
  python3 "$b.py" >"$b.py.out" 2>"$b.py.err"
  timeout 300 "$OURO" run "$f" >"$b.ouro.out" 2>"$b.ouro.err"
  rc=$?
  if [ $rc -ne 0 ] || ! cmp -s "$b.py.out" "$b.ouro.out"; then
    echo "MISMATCH $(basename "$b") (ouro exit $rc)"
    bad=$((bad + 1))
  fi
done
echo "seed $SEED: $BATCHES batches, $bad bad"
