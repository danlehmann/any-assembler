import json, sys, pickle
from gen import *
from gen import vv_of
data = json.load(open(sys.argv[1]))
chosen = choose(data)
ok = roundtrip(data, chosen, None)
pickle.dump((chosen, ok), open(sys.argv[2], "wb"))
tot = sum(len([1 for t in tags if int(t[1]) == vv_of(chosen, k, t)]) for k, tags in data.items())
print(len(ok), "round-trip ok of", tot)
