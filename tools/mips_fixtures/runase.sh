#!/bin/bash
# usage: runase.sh [OUTDIR]   (default: <repo>/tests/mips_ase)
# Regenerates the fixtures of the application-specific extensions (DSP, MT, virtualization,
# EVA, CRC, GINV, MSA).  Same environment variables as runfx2.sh.
HERE=$(cd "$(dirname "$0")" && pwd)
OUT=${1:-$HERE/../../tests/mips_ase}
mkdir -p "$OUT"; OUT=$(cd "$OUT" && pwd)
W=$(mktemp -d -t mips_ase_run.XXXXXX); trap 'rm -rf "$W"' EXIT
mkdir -p "$W/stage"
IN="$HERE/inputs"
"$IN/gen.sh" "$W/gen"; GEN="$W/gen"
rc=0
# Fold the per-configuration files into the corpora and the allow-list; a run of every
# configuration starts afresh, a partial one (ONLY_MICRO/ONLY_SET) updates the committed files.
finish() {
  local fresh=--fresh; [ -n "$ONLY_MICRO$ONLY_SET$MIPS_FIXTURE_CONFIGS" ] && fresh=
  PYTHONDONTWRITEBYTECODE=1 python3 "$HERE/merge.py" "$W/stage" "$OUT" $fresh
  exit $rc
}
run() { # variant cpu[:ext] inputs... ; env HEADER_LINES/TAG_SUFFIX pass through
  local v=$1 c=$2; shift 2
  local log="$W/$v.$c$TAG_SUFFIX.log"
  PYTHONDONTWRITEBYTECODE=1 python3 "$HERE/fixture2.py" "$v" "$c" "$W/stage" "$@" > "$log" 2>&1 \
    || { echo "FAILED $v $c$TAG_SUFFIX"; head -40 "$log"; rc=1; }
  grep -h "kept=" "$log"
}
VIE="$IN/virt_eva_ginv_crc.s"
CONFIGS=(
  "be32 mips32r2:dsp $GEN/dsp.s" "be32 mips32r2:dspr2 $GEN/dsp.s" "le32 mips32r5:dspr3 $GEN/dsp.s"
  "be64 mips64r2:dsp $GEN/dsp.s" "le64 mips64r5:dspr2 $GEN/dsp.s" "be32 mips32 $GEN/dsp.s" "be32 mips32:dsp $GEN/dsp.s"
  "be32 mips32r2:mt $IN/mt.s" "le64 mips64r2:mt $IN/mt.s"
  "be32 mips32r5:virt,eva $VIE" "be64 mips64r5:virt,eva $VIE" "le32 mips32r2:eva $VIE"
  "be32 mips32r6:crc,ginv $VIE" "le64 mips64r6:crc,ginv,eva $VIE" "be32 mips32r2:virt $VIE"
  "be32 mips32r5:msa,fp64 $GEN/msa.s" "le32 mips32r6:msa $GEN/msa.s" "be64 mips64r6:msa $GEN/msa.s"
  "le64 mips64r2:msa $GEN/msa.s"
)
# The same extensions inside microMIPS code (32-bit only; LLVM has no MSA there).
MICRO_CONFIGS=(
  "be32 mips32r2:dsp,micromips $GEN/dsp.s" "le32 mips32r2:dspr2,micromips $GEN/dsp.s"
  "be32 mips32r5:dspr3,micromips $GEN/dsp.s" "be32 mips32r2:mt,micromips $IN/mt.s"
  "le32 mips32r2:mt,micromips $IN/mt.s"
  "be32 mips32r5:virt,eva,micromips $VIE" "le32 mips32r5:virt,eva,micromips $VIE"
  "be32 mips32r6:crc,ginv,micromips $VIE" "le32 mips32r6:crc,ginv,eva,micromips $VIE"
  "be32 mips32r5:msa,fp64,micromips $GEN/msa.s"
)
[ -n "$ONLY_MICRO" ] && CONFIGS=()
CONFIGS+=("${MICRO_CONFIGS[@]}")
[ -n "$ONLY_MICRO" ] && CONFIGS=("${MICRO_CONFIGS[@]}")
n=0
[ -n "$ONLY_SET" ] && CONFIGS=()
for c in "${CONFIGS[@]}"; do
  run $c &
  n=$((n+1)); [ $((n%3)) -eq 0 ] && wait
done
wait
[ -n "$ONLY_MICRO" ] && finish
# The same lines through `.set` instead of the command line.
HEADER_LINES='.set dspr2' TAG_SUFFIX=_setdsp run be32 mips32r2 "$GEN/dsp.s" &
HEADER_LINES='.set mt' TAG_SUFFIX=_setmt run le32 mips32r2 "$IN/mt.s" &
HEADER_LINES='.set msa' TAG_SUFFIX=_setmsa run be64 mips64r6 "$GEN/msa.s" &
wait
HEADER_LINES='.set virt' TAG_SUFFIX=_setvirt run be32 mips32r5 "$VIE" &
HEADER_LINES='.set crc;;.set ginv' TAG_SUFFIX=_setcrc_ginv run le32 mips32r6 "$VIE" &
wait
finish
