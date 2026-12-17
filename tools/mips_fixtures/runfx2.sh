#!/bin/bash
# usage: runfx2.sh [OUTDIR]   (default: <repo>/tests/mips)
# Regenerates corpus_all.txt and allow.txt for all 12 revisions and the two Octeon CPUs, 3 at a time.
# Environment: MIPS_FIXTURE_BIN (assembler binary), LLVM_BIN/LLVM_LIB, MIPS_FIXTURE_LIMIT.
HERE=$(cd "$(dirname "$0")" && pwd)
OUT=${1:-$HERE/../../tests/mips}
mkdir -p "$OUT"; OUT=$(cd "$OUT" && pwd)
W=$(mktemp -d -t mips_fx_run.XXXXXX); trap 'rm -rf "$W"' EXIT
mkdir -p "$W/stage"
cd "$HERE/inputs" || exit 1
python3 "$HERE/sw2.py" 32 > "$W/sw2_32.s"; python3 "$HERE/sw2.py" 64 > "$W/sw2_64.s"
IN="tbl.s c.s b.s m.s s.s two.s br.s dli.s dli2.s ul.s g.s g2.s fp.s fp2.s odd.s rot.s r6.s r6b.s li64.s zb.s extra.s fpint.s octeon.s $W/sw2_32.s $W/sw2_64.s"
rc=0
run() { PYTHONDONTWRITEBYTECODE=1 python3 "$HERE/fixture2.py" $1 $2 "$W/stage" $IN > "$W/$2.log" 2>&1 || { echo "FAILED $2"; cat "$W/$2.log" | tail -20; rc=1; }; }
CONFIGS=${MIPS_FIXTURE_CONFIGS:-"be32:mips32r2 be64:mips64r2 be32:mips32 be64:mips64 be32:mips32r6 be64:mips64r6 be32:mips32r5 be64:mips64r5 be32:mips1 be32:mips2 be64:mips3 be64:mips4 be64:octeon be64:octeon+"}
n=0
for c in $CONFIGS; do
  run ${c%%:*} ${c##*:} &
  n=$((n+1)); [ $((n%3)) -eq 0 ] && wait
done
wait
# Fold the per-configuration files into the corpus and allow-list (a full run starts afresh).
FRESH=--fresh; [ -n "$MIPS_FIXTURE_CONFIGS" ] && FRESH=
PYTHONDONTWRITEBYTECODE=1 python3 "$HERE/merge.py" "$W/stage" "$OUT" $FRESH
exit $rc
