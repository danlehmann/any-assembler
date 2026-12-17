#!/bin/bash
# usage: llc_link.sh VARIANT(be32|le32|be64|le64) CPU file.s [dis|obj]
# Assembles file.s with LLVM (as module asm), links it at 0x1000 and prints the .asmtest
# bytes as hex.  Environment: LLVM_BIN (dir with llc, rust-lld, llvm-objdump, rust-objcopy;
# default: the pinned 1.100.1 toolchain's llvm-tools), LLVM_LIB (library dir for them),
# MIPS_FIXTURE_ATTR (optional -mattr value, e.g. +dsp,+dspr2),
# MIPS_FIXTURE_LIMIT (optional command prefix, e.g. a ulimit wrapper).
V=$1; CPU=$2; F=$3
case $V in
be32) T=mips-unknown-linux-gnu; E=elf32btsmip;;
le32) T=mipsel-unknown-linux-gnu; E=elf32ltsmip;;
be64) T=mips64-unknown-linux-gnuabi64; E=elf64btsmip;;
le64) T=mips64el-unknown-linux-gnuabi64; E=elf64ltsmip;;
esac
SYS=$(rustc +1.100.1 --print sysroot 2>/dev/null)
S=${LLVM_BIN:-$SYS/lib/rustlib/x86_64-unknown-linux-gnu/bin}
export LD_LIBRARY_PATH=${LLVM_LIB:-$SYS/lib}
LIM=${MIPS_FIXTURE_LIMIT:-}
D=$(mktemp -d); trap 'rm -rf "$D"' EXIT
{ echo "target triple = \"$T\""; echo 'module asm ".section .asmtest,\22ax\22"'; while IFS= read -r l; do printf 'module asm "%s"\n' "$(echo "$l" | sed 's/\\/\\5C/g; s/"/\\22/g')"; done < $F; } > $D/i.ll
CP=""; [ "$CPU" != "-" ] && CP="-mcpu=$CPU"
[ -n "$MIPS_FIXTURE_ATTR" ] && CP="$CP -mattr=$MIPS_FIXTURE_ATTR"
$LIM $S/llc -filetype=obj -mtriple=$T $CP -o $D/i.o $D/i.ll || exit 1
if [ "$4" = obj ]; then $S/llvm-objdump -dr $D/i.o; exit; fi
$LIM $S/rust-lld -flavor gnu -m $E -e 0 --no-relax --image-base=0 --section-start=.asmtest=0x1000 -o $D/i.elf $D/i.o || exit 1
if [ "$4" = dis ]; then $S/llvm-objdump -d --mcpu=${CPU/-/} $D/i.elf | grep -v "^$" | tail -n +4; else $S/rust-objcopy -O binary -j .asmtest $D/i.elf $D/i.bin; xxd -p $D/i.bin | tr -d '\n'; echo; fi
rm -rf $D
