#!/usr/bin/env python3
"""Add the per-operand facts the field layout alone does not give.

For every table line, taking a sample instruction (from the corpus) of that
mnemonic, ask LLVM
  * which operands accept a condition-register name (`cr2`/`eq`): flagged
    by a `c` after the operand kind;
  * what an omitted optional operand defaults to: appended as the seventh
    `/`-separated component (after the bias).

usage: annotate.py TABLE... --corpus CORPUS   (rewrites the tables in place)
"""

import argparse
import re
import sys

import llvm

TRIPLE, CPU = llvm.VARIANTS["ppc64le"]


def split_operands(text):
    """`lwz 3, 8(4)` -> ('lwz', ['3', '8(4)'])."""
    parts = text.split(None, 1)
    if len(parts) == 1:
        return parts[0], []
    return parts[0], [t.strip() for t in parts[1].split(",")]


def parse_table(path):
    rows = []
    for line in open(path):
        line = line.rstrip("\n")
        if not line.strip():
            continue
        f = line.split()
        rows.append({"name": f[0], "opc": f[1], "req": int(f[2]), "ops": f[3:]})
    return rows


def write_table(path, rows):
    with open(path, "w") as out:
        for r in rows:
            out.write(" ".join([r["name"], r["opc"], str(r["req"])] + r["ops"]) + "\n")


def spec_fields(op):
    f = op.split("/")
    segs, lo, hi, step, kind = f[:5]
    bias = f[5] if len(f) > 5 else "0"
    default = f[6] if len(f) > 6 else "0"
    return segs, int(lo), int(hi), int(step), kind.rstrip("c"), bias, default


def annotate(table_paths, corpus_path):
    """Rewrite the table files in place with `c` flags and defaults."""
    samples = {}
    for line in open(corpus_path):
        line = line.strip()
        if line:
            samples.setdefault(split_operands(line)[0], line)

    tables = {p: parse_table(p) for p in table_paths}
    queries = []  # (table path, row, operand index, kind, line)

    def syntactic(row):
        """Map syntactic operand index -> table operand index."""
        index, out = 0, []
        for op in row["ops"]:
            if index >= len(row["ops"]):
                break
            out.append(index)
            index += 2 if spec_fields(row["ops"][index])[4] == "d" else 1
        return out

    for path, rows in tables.items():
        for row in rows:
            sample = samples.get(row["name"])
            if sample is None:
                continue
            name, toks = split_operands(sample)
            idx = syntactic(row)
            if len(toks) > len(idx):
                continue
            for j, tok in enumerate(toks):
                if "(" in tok:
                    continue
                for probe, value in (("cr2", 2), ("eq", 2)):
                    base = [t for t in toks]
                    numeric = base[:j] + [str(value)] + base[j + 1:]
                    named = base[:j] + [probe] + base[j + 1:]
                    queries.append((row, idx[j], "cr", name + " " + ", ".join(numeric), name + " " + ", ".join(named)))
            # defaults of optional operands: the tokens after `required`
            for j in range(row["req"], len(toks)):
                short = toks[:j]
                if any("(" in t for t in toks[j:j + 1]):
                    continue
                short_line = name + (" " + ", ".join(short) if short else "")
                lo, hi = spec_fields(row["ops"][idx[j]])[1:3]
                for v in list(range(max(lo, 0), min(hi, 64) + 1)):
                    queries.append((row, idx[j], "def", short_line, name + " " + ", ".join(toks[:j] + [str(v)]), v))

    # Evaluate all lines in a few big batches.
    lines = []
    for q in queries:
        lines.append(q[3])
        lines.append(q[4])
    words = {}
    uniq = sorted(set(lines))
    for i in range(0, len(uniq), 4000):
        chunk = uniq[i:i + 4000]
        for l, w in zip(chunk, llvm.assemble(chunk, TRIPLE, CPU)):
            words[l] = w

    cr_ok = set()
    defaults = {}
    for q in queries:
        row, oi, kind = q[0], q[1], q[2]
        if kind == "cr":
            a, b = words[q[3]], words[q[4]]
            if a is not None and a == b:
                cr_ok.add((row["name"], oi))
        else:
            base, full, v = words[q[3]], words[q[4]], q[5]
            if base is not None and base == full and (row["name"], oi) not in defaults:
                defaults[(row["name"], oi)] = v

    # An instruction and its record form (`mtfsf`, `mtfsf.`) take the same
    # operands: share what was learned about either.
    names = {row["name"] for rows in tables.values() for row in rows}
    for name in names:
        twin = name + "."
        if twin in names:
            for oi in range(32):
                if (name, oi) in cr_ok or (twin, oi) in cr_ok:
                    cr_ok.update({(name, oi), (twin, oi)})
            for oi in range(32):
                if (name, oi) in defaults and (twin, oi) not in defaults:
                    defaults[(twin, oi)] = defaults[(name, oi)]
                if (twin, oi) in defaults and (name, oi) not in defaults:
                    defaults[(name, oi)] = defaults[(twin, oi)]

    for path, rows in tables.items():
        for row in rows:
            new = []
            for oi, op in enumerate(row["ops"]):
                segs, lo, hi, step, kind, bias, default = spec_fields(op)
                if (row["name"], oi) in cr_ok:
                    kind += "c"
                if (row["name"], oi) in defaults:
                    default = str(defaults[(row["name"], oi)])
                text = "%s/%d/%d/%d/%s" % (segs, lo, hi, step, kind)
                if bias != "0" or default != "0":
                    text += "/%s/%s" % (bias, default)
                new.append(text)
            row["ops"] = new
        write_table(path, rows)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("tables", nargs="+")
    ap.add_argument("--corpus", required=True)
    args = ap.parse_args()
    annotate(args.tables, args.corpus)


if __name__ == "__main__":
    main()
