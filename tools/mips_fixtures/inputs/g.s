ehb
jalr.hb $4,$6
rdhwr $6,$29
wait
mfc0 $6,$5,0
mul $4,$6,$8
cache 31,0($5)
eret
luxc1 $f8,$5($6)
pref 0,8
