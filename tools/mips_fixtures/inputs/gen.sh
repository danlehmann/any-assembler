#!/bin/bash
# usage: gen.sh DIR -- write the generated candidate files dsp.s, msa.s and micro.s into DIR
# (they are 30k lines and fully determined by the learner specs and the generators).
HERE=$(cd "$(dirname "$0")" && pwd)
D=${1:?usage: gen.sh DIR}
mkdir -p "$D"
python3 "$HERE/../learn/gen_inputs.py" "$HERE/../learn/dsp.spec" | cat - "$HERE/dsp_tail.s" > "$D/dsp.s"
python3 "$HERE/../learn/gen_inputs.py" "$HERE/../learn/msa.spec" | cat - "$HERE/msa_tail.s" > "$D/msa.s"
python3 "$HERE/../gen_micro_inputs.py" > "$D/micro.s"
