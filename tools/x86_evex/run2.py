import json, sys, pickle, collections
from gen import *
data = json.load(open(sys.argv[1]))
chosen, ok = pickle.load(open(sys.argv[2], "rb"))
forms = derive(data, chosen, ok)
add_rounding(forms, data, chosen, ok)
att_names(forms, chosen)
json.dump(forms, open(sys.argv[3], "w"))
print(len(forms), "forms", len({f["mnem"] for f in forms}), "mnemonics")
