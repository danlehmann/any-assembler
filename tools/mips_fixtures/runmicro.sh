#!/bin/bash
# usage: runmicro.sh [OUTDIR]   (default: <repo>/tests/mips_micro)
# Regenerates the microMIPS fixtures (32-bit variants only: LLVM has no 64-bit microMIPS):
# the base candidate files plus inputs/micro.s, enabled by the command line (`-mattr`) or by
# `.set micromips`.  Environment: as for runfx2.sh.
HERE=$(cd "$(dirname "$0")" && pwd)
OUT=${1:-$HERE/../../tests/mips_micro}
mkdir -p "$OUT"; OUT=$(cd "$OUT" && pwd)
W=$(mktemp -d -t mips_micro_run.XXXXXX); trap 'rm -rf "$W"' EXIT
mkdir -p "$W/stage"
"$HERE/inputs/gen.sh" "$W/gen"
cd "$HERE/inputs" || exit 1
python3 "$HERE/sw2.py" 32 > "$W/sw2_32.s"
IN="tbl.s c.s b.s m.s s.s two.s br.s dli.s dli2.s ul.s g.s g2.s fp.s fp2.s odd.s rot.s r6.s r6b.s zb.s extra.s fpint.s $W/gen/micro.s micro_forms.s $W/sw2_32.s"
rc=0
run() { # variant cpu[:ext] ; env HEADER_LINES / TAG_SUFFIX pass through
  # Little-endian runs get their own file names (the fixtures differ in the allow lists).
  local sfx=$TAG_SUFFIX; case $1 in le*) sfx=${TAG_SUFFIX}_le;; esac
  local log="$W/$1.$2$sfx.log"
  TAG_SUFFIX=$sfx PYTHONDONTWRITEBYTECODE=1 python3 "$HERE/fixture2.py" $1 $2 "$W/stage" $IN > "$log" 2>&1 \
    || { echo "FAILED $1 $2$sfx"; head -40 "$log"; rc=1; }
  grep -h "kept=" "$log"
}
CONFIGS=${MIPS_FIXTURE_CONFIGS:-"be32:mips32r2:micromips le32:mips32r2:micromips be32:mips32r3:micromips be32:mips32r5:micromips le32:mips32r5:micromips be32:mips32r6:micromips le32:mips32r6:micromips be32:mips32:micromips"}
n=0
for c in $CONFIGS; do
  v=${c%%:*}; cfg=${c#*:}
  run $v $cfg &
  n=$((n+1)); [ $((n%3)) -eq 0 ] && wait
done
wait
# `.set micromips` instead of the command line, and switching back and forth.
HEADER_LINES='.set micromips' TAG_SUFFIX=_setmm run be32 mips32r2 &
HEADER_LINES='.set micromips' TAG_SUFFIX=_setmm run le32 mips32r6 &
HEADER_LINES='.set micromips;;.set nomicromips;;.set micromips' TAG_SUFFIX=_setmm2 run be32 mips32r5 &
wait
FRESH=--fresh; [ -n "$MIPS_FIXTURE_CONFIGS" ] && FRESH=
PYTHONDONTWRITEBYTECODE=1 python3 "$HERE/merge.py" "$W/stage" "$OUT" $FRESH
exit $rc
