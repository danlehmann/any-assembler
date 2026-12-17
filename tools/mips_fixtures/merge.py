#!/usr/bin/env python3
"""merge.py WORKDIR DESTDIR [--fresh] -- fold per-configuration fixture files into a suite.

`fixture2.py` writes, for every configuration (tag), `insns_<tag>.s`, `rejects_<tag>.s`,
`allow_<tag>.txt` and `inputs_<tag>.txt` into WORKDIR.  Most lines are the same in every
configuration, so the committed form is one corpus per input group plus one allow-list:

* `corpus_<topic>.txt`: `#configs tag...` then `<hex mask><TAB><line>` where bit n of the mask
  says that the line is accepted by LLVM and this assembler with identical bytes in the nth
  configuration.  Every other (line, configuration) pair of the file must be rejected by
  this assembler unless the allow-list says otherwise (LLVM rejects those lines too).
  A line with mask 0 is a sampled line that LLVM rejects everywhere.
* `allow.txt`: `#configs tag...`, `#reason <n><TAB><text>`, then
  `<kind><TAB><reason n><TAB><hex mask><TAB><line>` for the deliberate differences.

Without `--fresh` the files already in DESTDIR are kept for the configurations that are not in
WORKDIR (a partial regeneration; the inputs must not have changed).  The old per-configuration
files in DESTDIR are removed.  `selfdis_<tag>.txt` (the self-disassembly quirk lists) are
regenerable and not committed.
"""
import glob, os, sys, re


def read_lines(path):
    if not os.path.exists(path):
        return []
    return [l for l in open(path).read().split('\n') if l.strip()]


def parse_mask(s):
    return int(s, 16)


class Topic:
    def __init__(self):
        self.tags = []          # configuration names, bit order
        self.lines = []         # ordered unique lines
        self.mask = {}          # line -> mask over self.tags


def load_existing(dest):
    """Existing suite files: topics and the allow-list as {tag: [(kind, reason, line)]}."""
    topics, allow = {}, {}
    reasons, tags, entries = {}, [], []
    for path in sorted(glob.glob(os.path.join(dest, 'corpus_*.txt'))):
        name = os.path.basename(path)[len('corpus_'):-len('.txt')]
        t = Topic()
        for l in open(path).read().split('\n'):
            if l.startswith('#configs'):
                t.tags = l.split()[1:]
            elif l.strip():
                m, line = l.split('\t', 1)
                t.lines.append(line)
                t.mask[line] = parse_mask(m)
        topics[name] = t
    path = os.path.join(dest, 'allow.txt')
    if os.path.exists(path):
        for l in open(path).read().split('\n'):
            if l.startswith('#configs'):
                tags = l.split()[1:]
            elif l.startswith('#reason'):
                _, n, text = l.split('\t', 2)
                reasons[n] = text
            elif l.strip():
                kind, n, m, line = l.split('\t', 3)
                entries.append((kind, reasons[n], line, parse_mask(m)))
    kept = kept_sets(topics)
    for tg in tags:
        allow[tg] = []
    for kind, reason, line, m in entries:
        for i, tg in enumerate(tags):
            if (m >> i) & 1:
                allow[tg].append((kind, reason, line))
    # `@tag` stands for every line kept in that configuration without an entry of its own.
    for tg, es in allow.items():
        explicit = {l for _, _, l in es if not l.startswith('@')}
        out = []
        for k, r, l in es:
            if l.startswith('@'):
                out.extend((k, r, x, ) for x in kept[l[1:]] if x not in explicit)
            else:
                out.append((k, r, l))
        allow[tg] = out
    return topics, allow


def kept_sets(topics):
    kept = {}
    for t in topics.values():
        for i, tg in enumerate(t.tags):
            kept[tg] = [l for l in t.lines if (t.mask[l] >> i) & 1]
    return kept


def compress(topics, allow):
    """Per configuration, replace the lines that cover everything another configuration of the
    same topic keeps by `@tag` (with the commonest kind and reason of those lines)."""
    kept = kept_sets(topics)
    topic_of = {tg: n for n, t in topics.items() for tg in t.tags}
    out = {}
    for tg, es in allow.items():
        info = {l: (k, r) for k, r, l in es}
        best = None
        for ref, ks in kept.items():
            if ref != tg and topic_of.get(ref) == topic_of.get(tg) and len(ks) >= 20 \
                    and all(x in info for x in ks) and (best is None or len(ks) > len(kept[best])):
                best = ref
        if best:
            count = {}
            for x in kept[best]:
                count[info[x]] = count.get(info[x], 0) + 1
            major = max(count, key=count.get)
            skip = {x for x in kept[best] if info[x] == major}
            es = [(major[0], major[1], '@' + best)] + [e for e in es if e[2] not in skip]
        out[tg] = es
    return out


def insert_ordered(topic, new_lines):
    """Merge `new_lines` (in input order) into topic.lines so that the order of every list
    merged so far is kept (a topological sort; ties go to the line seen first)."""
    chains = getattr(topic, 'chains', None)
    if chains is None:
        chains = topic.chains = [list(topic.lines)]
    chains.append(list(new_lines))
    first = {}
    for c in chains:
        for l in c:
            first.setdefault(l, len(first))
    succ, indeg = {l: set() for l in first}, {l: 0 for l in first}
    for c in chains:
        for x, y in zip(c, c[1:]):
            if x != y and y not in succ[x]:
                succ[x].add(y)
                indeg[y] += 1
    import heapq
    heap = [(first[l], l) for l in first if indeg[l] == 0]
    heapq.heapify(heap)
    out = []
    while heap:
        _, l = heapq.heappop(heap)
        out.append(l)
        for y in succ[l]:
            indeg[y] -= 1
            if indeg[y] == 0:
                heapq.heappush(heap, (first[y], y))
    if len(out) != len(first):  # inconsistent orders: keep what is there, append the rest
        seen = set(out)
        out += [l for l in first if l not in seen]
    topic.lines = out


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    fresh = '--fresh' in sys.argv
    work, dest = args
    os.makedirs(dest, exist_ok=True)
    topics, allow = ({}, {}) if fresh else load_existing(dest)
    tags = sorted(re.sub(r'^insns_|\.s$', '', os.path.basename(p))
                  for p in glob.glob(os.path.join(work, 'insns_*.s')))
    if not tags:
        sys.exit('no fixture files in ' + work)
    for tag in tags:
        inputs = read_lines(os.path.join(work, f'inputs_{tag}.txt'))
        stems = sorted(os.path.basename(i)[:-2] if i.endswith('.s') else i for i in inputs)
        name = stems[0] if len(stems) == 1 else 'all'
        # A configuration belongs to one topic; drop it from the others first.
        for tn, t in topics.items():
            if tag in t.tags and tn != name:
                bit = 1 << t.tags.index(tag)
                for l in t.mask:
                    t.mask[l] &= ~bit
        t = topics.setdefault(name, Topic())
        if tag not in t.tags:
            t.tags.append(tag)
        bit = 1 << t.tags.index(tag)
        for l in t.mask:
            t.mask[l] &= ~bit
        keep = read_lines(os.path.join(work, f'insns_{tag}.s'))
        rejects = read_lines(os.path.join(work, f'rejects_{tag}.s'))
        insert_ordered(t, keep)
        insert_ordered(t, rejects)
        for l in t.lines:
            t.mask.setdefault(l, 0)
        for l in keep:
            t.mask[l] |= bit
        allow[tag] = [tuple(e.split('\t', 2)) for e in read_lines(os.path.join(work, f'allow_{tag}.txt'))]
    # Write the corpus files.
    for name, t in sorted(topics.items()):
        # Keep tag order stable (sorted) in the file.
        order = sorted(range(len(t.tags)), key=lambda i: t.tags[i])
        stags = [t.tags[i] for i in order]

        def remap(m):
            return sum(((m >> i) & 1) << j for j, i in enumerate(order))
        with open(os.path.join(dest, f'corpus_{name}.txt'), 'w') as f:
            f.write('#configs ' + ' '.join(stags) + '\n')
            for l in t.lines:
                f.write(f'{remap(t.mask[l]):x}\t{l}\n')
    # Write the allow-list: merge identical entries.
    stags = sorted(allow)
    merged, order = {}, []
    for tg, es in compress(topics, allow).items():
        for key in es:
            if key not in merged:
                merged[key] = 0
                order.append(key)
            merged[key] |= 1 << stags.index(tg)
    reasons = sorted({r for k, r, l in order})
    rid = {r: str(i) for i, r in enumerate(reasons)}
    with open(os.path.join(dest, 'allow.txt'), 'w') as f:
        f.write('#configs ' + ' '.join(stags) + '\n')
        for r in reasons:
            f.write(f'#reason\t{rid[r]}\t{r}\n')
        for key in sorted(order, key=lambda key: (key[0], rid[key[1]].zfill(4))):
            k, r, l = key
            f.write(f'{k}\t{rid[r]}\t{merged[key]:x}\t{l}\n')
    for pat in ('insns_*.s', 'rejects_*.s', 'allow_*.txt', 'selfdis_*.txt'):
        for p in glob.glob(os.path.join(dest, pat)):
            os.remove(p)
    print('merged', len(tags), 'configurations into', dest)


main()
