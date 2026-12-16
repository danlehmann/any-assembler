#!/bin/bash
# Learn the microMIPS encodings of the ASEs (src/mips/ase_micro.rs).  Same environment as
# run_all.sh.  The `micro_*.out` files are the learner's output; `gen_ase.py` writes the table.
set -e
cd "$(dirname "$0")"
L() { python3 learn.py "$@"; }
export LEARN_HEADER='.set noreorder'
LEARN_CAPS=dsp:+dsp,dspr2:+dspr2,dspr3:+dspr3 L dsp.spec be32 mips32r2 +dspr3,+micromips > micro_dsp.out &
LEARN_CAPS=mt:+mt L mt.spec be32 mips32r2 +mt,+micromips > micro_mt.out &
LEARN_CAPS=virt:+virt L virt.spec be32 mips32r5 +virt,+micromips > micro_virt.out &
LEARN_CAPS=eva:+eva L eva.spec be32 mips32r2 +eva,+micromips > micro_eva.out &
wait
LEARN_CAPS=ginv:+ginv L ginv.spec be32 mips32r6 +ginv,+micromips > micro_ginv.out &
LEARN_CAPS=crc:+crc L crc.spec be32 mips32r6 +crc,+micromips > micro_crc.out &
wait
grep -h FAILED micro_*.out || true
python3 gen_ase.py ../../../src/mips/ase_micro.rs DSP=micro_dsp.out,micro_ase_extra.txt MT=micro_mt.out VIRT=micro_virt.out EVA=micro_eva.out GINV=micro_ginv.out,micro_crc.out
