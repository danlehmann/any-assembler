#!/bin/bash
# usage: runase.sh [OUTDIR]   (default: <repo>/tests/mips_ase)
# Regenerates the fixtures of the application-specific extensions (DSP, MT, virtualization,
# EVA, CRC, GINV, MSA).  Same environment variables as runfx2.sh.
HERE=$(cd "$(dirname "$0")" && pwd)
OUT=${1:-$HERE/../../tests/mips_ase}
mkdir -p "$OUT"; OUT=$(cd "$OUT" && pwd)
W=$(mktemp -d -t mips_ase_run.XXXXXX); trap 'rm -rf "$W"' EXIT
IN="$HERE/inputs"
rc=0
run() { # variant cpu[:ext] inputs... ; env HEADER_LINES/TAG_SUFFIX pass through
  local v=$1 c=$2; shift 2
  local log="$W/$v.$c$TAG_SUFFIX.log"
  PYTHONDONTWRITEBYTECODE=1 python3 "$HERE/fixture2.py" "$v" "$c" "$OUT" "$@" > "$log" 2>&1 \
    || { echo "FAILED $v $c$TAG_SUFFIX"; head -40 "$log"; rc=1; }
  grep -h "kept=" "$log"
}
VIE="$IN/virt_eva_ginv_crc.s"
CONFIGS=(
  "be32 mips32r2:dsp $IN/dsp.s" "be32 mips32r2:dspr2 $IN/dsp.s" "le32 mips32r5:dspr3 $IN/dsp.s"
  "be64 mips64r2:dsp $IN/dsp.s" "le64 mips64r5:dspr2 $IN/dsp.s" "be32 mips32 $IN/dsp.s" "be32 mips32:dsp $IN/dsp.s"
  "be32 mips32r2:mt $IN/mt.s" "le64 mips64r2:mt $IN/mt.s"
  "be32 mips32r5:virt,eva $VIE" "be64 mips64r5:virt,eva $VIE" "le32 mips32r2:eva $VIE"
  "be32 mips32r6:crc,ginv $VIE" "le64 mips64r6:crc,ginv,eva $VIE" "be32 mips32r2:virt $VIE"
  "be32 mips32r5:msa,fp64 $IN/msa.s" "le32 mips32r6:msa $IN/msa.s" "be64 mips64r6:msa $IN/msa.s"
  "le64 mips64r2:msa $IN/msa.s"
)
# The same extensions inside microMIPS code (32-bit only; LLVM has no MSA there).
MICRO_CONFIGS=(
  "be32 mips32r2:dsp,micromips $IN/dsp.s" "le32 mips32r2:dspr2,micromips $IN/dsp.s"
  "be32 mips32r5:dspr3,micromips $IN/dsp.s" "be32 mips32r2:mt,micromips $IN/mt.s"
  "le32 mips32r2:mt,micromips $IN/mt.s"
  "be32 mips32r5:virt,eva,micromips $VIE" "le32 mips32r5:virt,eva,micromips $VIE"
  "be32 mips32r6:crc,ginv,micromips $VIE" "le32 mips32r6:crc,ginv,eva,micromips $VIE"
  "be32 mips32r5:msa,fp64,micromips $IN/msa.s"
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
[ -n "$ONLY_MICRO" ] && exit $rc
# The same lines through `.set` instead of the command line.
HEADER_LINES='.set dspr2' TAG_SUFFIX=_setdsp run be32 mips32r2 "$IN/dsp.s" &
HEADER_LINES='.set mt' TAG_SUFFIX=_setmt run le32 mips32r2 "$IN/mt.s" &
HEADER_LINES='.set msa' TAG_SUFFIX=_setmsa run be64 mips64r6 "$IN/msa.s" &
wait
HEADER_LINES='.set virt' TAG_SUFFIX=_setvirt run be32 mips32r5 "$VIE" &
HEADER_LINES='.set crc;;.set ginv' TAG_SUFFIX=_setcrc_ginv run le32 mips32r6 "$VIE" &
wait
exit $rc
