#!/usr/bin/env python3
"""Regenerate the PowerPC instruction tables and test corpora from LLVM.

    python3 tools/ppc_table/generate.py --work /tmp/ppc-gen            # everything
    python3 tools/ppc_table/generate.py --work /tmp/ppc-gen --stages sweep,layout

Stages (each reads the previous one's files from --work, as JSON):
  sweep   llvm-objdump over the opcode space           -> samples{32,64}.json
  layout  bit-flip analysis of operand bits            -> layouts{32,64}.json
  probe   llc probing of operand ranges and steps      -> ranges{32,64}.json
  emit    write src/powerpc/table.txt, table_prefixed.txt
  corpus  write the tests/powerpc_*.txt corpora
  annotate  add CR-name flags and optional-operand defaults to the tables

The LLVM tools are found as described in llvm.py (LLVM_BIN / LLVM_LIB, or the
active rustup toolchain).  `table_extra.txt` is hand-written and not touched.
"""

import argparse
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import annotate  # noqa: E402
import corpus  # noqa: E402
import emit  # noqa: E402
import layout  # noqa: E402
import probe  # noqa: E402
import sweep  # noqa: E402

ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
STAGES = ["sweep", "corpus", "layout", "probe", "emit", "annotate"]


def load(work, name):
    with open(os.path.join(work, name + ".json")) as f:
        return json.load(f)


def save(work, name, data):
    with open(os.path.join(work, name + ".json"), "w") as f:
        json.dump(data, f)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--work", required=True, help="directory for intermediate files")
    ap.add_argument("--stages", default=",".join(STAGES))
    ap.add_argument("--src", default=os.path.join(ROOT, "src/powerpc"))
    ap.add_argument("--tests", default=os.path.join(ROOT, "tests"))
    args = ap.parse_args()
    os.makedirs(args.work, exist_ok=True)
    stages = args.stages.split(",")
    unknown = set(stages) - set(STAGES)
    if unknown:
        sys.exit("unknown stages: %s" % ", ".join(sorted(unknown)))

    if "sweep" in stages:
        save(args.work, "samples32", sweep.sweep32())
        save(args.work, "samples64", sweep.sweep64(load(args.work, "samples32")))
    if "corpus" in stages:
        corpus.build(load(args.work, "samples32"), load(args.work, "samples64"), args.tests, HERE)
    for width, skip in ((32, ()), (64, ("pmdm", "xxssum"))):
        if "layout" in stages:
            entries, failures = layout.classify(load(args.work, "samples%d" % width), width, skip)
            print("layout%d: %d entries, %d failures" % (width, len(entries), len(failures)))
            for name, why in failures:
                print("  skipped", name, why)
            save(args.work, "layouts%d" % width, entries)
        if "probe" in stages:
            entries, failures = probe.probe(load(args.work, "layouts%d" % width))
            print("probe%d: %d entries, %d failures" % (width, len(entries), len(failures)))
            save(args.work, "ranges%d" % width, entries)
        if "emit" in stages:
            lines, warnings = emit.emit(load(args.work, "ranges%d" % width), width)
            name = "table.txt" if width == 32 else "table_prefixed.txt"
            with open(os.path.join(args.src, name), "w") as f:
                f.write("\n".join(lines) + "\n")
            print("emit%d: %d lines" % (width, len(lines)))
            for w in warnings:
                print("  note", *w)
    if "annotate" in stages:
        annotate.annotate(
            [os.path.join(args.src, "table.txt")],
            os.path.join(args.tests, "powerpc_corpus.txt"),
        )


if __name__ == "__main__":
    main()
