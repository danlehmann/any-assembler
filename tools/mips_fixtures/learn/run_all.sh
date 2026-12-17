#!/bin/bash
# Regenerate the learned ASE tables (src/mips/ase.rs) from LLVM.  Needs the same environment
# as ../runfx2.sh (LLVM_BIN/LLVM_LIB, MIPS_FIXTURE_LIMIT).  Takes a few minutes.
set -e
cd "$(dirname "$0")"
L() { python3 learn.py "$@"; }
LEARN_CAPS=dsp:+dsp,dspr2:+dspr2,dspr3:+dspr3 L dsp.spec be32 mips32r2 +dspr3 > dsp.out
LEARN_CAPS=mt:+mt L mt.spec be32 mips32r2 +mt > mt.out
LEARN_CAPS=virt:+virt L virt.spec be32 mips32r5 +virt > virt.out
LEARN_CAPS=eva:+eva L eva.spec be32 mips32r2 +eva > eva.out
LEARN_CAPS=ginv:+ginv L ginv.spec be32 mips32r6 +ginv > ginv.out
LEARN_CAPS=octeon:+cnmips,octeonp:+cnmipsp L octeon.spec be64 mips64r2 +cnmipsp > octeon.out
T=$(mktemp -d -t mips_learn.XXXXXX); trap 'rm -rf "$T"' EXIT
python3 gen_msa_spec.py > msa.spec
split -n l/4 -d msa.spec "$T/part_"
for p in "$T"/part_??; do LEARN_CAPS=msa:+msa python3 learn.py "$p" be64 mips64r6 +msa > "$p.out" & done
wait
cat "$T"/part_??.out > msa.out
grep -h FAILED *.out || true
python3 gen_ase.py ../../../src/mips/ase.rs DSP=dsp.out,dsp_extra.txt MT=mt.out VIRT=virt.out,virt_extra.txt EVA=eva.out GINV=ginv.out,crc_extra.txt MSA=msa.out,msa_extra.txt OCTEON=octeon.out,octeon_extra.txt
