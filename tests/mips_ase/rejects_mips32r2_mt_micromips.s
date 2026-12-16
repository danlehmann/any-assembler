dmt $4
dmt $2
dmt $zero
dmt $ac1
dmt 1
emt $1
emt $at
emt $32
emt $4, 1
dvpe $0
dvpe $31
dvpe $ra
dvpe
evpe $4
evpe $2
evpe $zero
evpe $ac1
evpe 1
fork $1, $5, $6
fork $at, $5, $6
fork $32, $5, $6
fork $4, $1, $6
fork $4, $at, $6
fork $4, $32, $6
fork $4, $5, $1
fork $4, $5, $at
fork $4, $5, $32
fork $1, $1, $1
fork $4, $5
yield $0, $5
yield $31, $5
yield $ra, $5
yield $4, $0
yield $4, $31
yield $4, $ra
yield $0, $0
yield $4, $4
yield $0
yield $31
yield $ra
yield
mftr $0, $5, 1, 1, 1
mftr $31, $5, 1, 1, 1
mftr $ra, $5, 1, 1, 1
mftr $4, $0, 1, 1, 1
mftr $4, $31, 1, 1, 1
mftr $4, $ra, 1, 1, 1
mftr $4, $5, 0, 1, 1
mftr $4, $5, 3, 1, 1
mftr $4, $5, 1, 0, 1
mftr $4, $5, 1, -1, 1
mftr $4, $5, 1, %lo(foo), 1
mftr $4, $5, 1, 1, -1
mftr $4, $5, 1, 1, %lo(foo)
mftr $31, $31, 1, 1, 1
mftr $4, $5, 1, 1, 1, 1
mttr $1, $5, 1, 1, 1
mttr $at, $5, 1, 1, 1
mttr $32, $5, 1, 1, 1
mttr $4, $1, 1, 1, 1
mttr $4, $at, 1, 1, 1
mttr $4, $32, 1, 1, 1
mttr $4, $5, 2, 1, 1
mttr $4, $5, foo, 1, 1
mttr $4, $5, 1, 7, 1
mttr $4, $5, 1, 9, 1
mttr $4, $5, 1, 1, 0
mttr $4, $5, 1, 1, 3
mttr $0, $0, 1, 1, 1
mttr $4, $4, 1, 1, 1
mftc0 $4, $5
mftc0 $2, $5
mftc0 $zero, $5
mftc0 $ac1, $5
mftc0 $4, $2
mftc0 $4, $zero
mftc0 $4, $ac1
mftc0 $31, $31
mftc0 $32, $5, 1
mftc0 $4, $zero, 1
mftc0 $4, $ac1, 1
mftc0 $4, $5, 9
mftc0 $4, $5, 1, 1
mftc1 $4, $f32
mfthc1 $32, $f6
mfthc1 $4
cftc1 $ac1, $5
cftc1 $4, $ra
cftc1 $4
mttc0 $0, $5
mttc0 $31, $5
mttc0 $ra, $5
mttc0 $4, $0
mttc0 $4, $31
mttc0 $4, $ra
mttc0 $0, $0
mttc0 $4, $4
mttc0 $ac1, $5, 1
mttc0 $4, $ra, 1
mttc0 $4, $5, 8
mttc0 $4, $5, foo
mttc1 $32, $f6
mttc1 $4
mtthc1 $ac1, $f6
mtthc1 $4, $f6, 1
cttc1 $4, $at
cttc1 $4, $32
cttc1 $4, $5, 1
mfthi $1
mfthi $at
mfthi $32
mfthi $4, 1
mfthi $4, $ac4
mfthi $4, $lo
mftlo $0
mftlo $31
mftlo $ra
mftlo
mftlo $ac1, $ac1
mftlo $4, $hi
mftacx $4
mftacx $2
mftacx $zero
mftacx $ac1
mftacx $32, $ac1
mftacx $4, $4
mftacx $4, $ac1, 1
mftdsp
mftgpr $ac1, $5
mftgpr $4
mtthi $0
mtthi $31
mtthi $ra
mtthi
mtthi $ac1, $ac1
mtthi $4, $hi
mttlo $4
mttlo $2
mttlo $zero
mttlo $ac1
mttlo $32, $ac1
mttlo $4, $4
mttlo $4, $ac1, 1
mttacx $1
mttacx $at
mttacx $32
mttacx $4, 1
mttacx $4, $ac4
mttacx $4, $lo
mttdsp $ac1
mttgpr $32, $5
mttgpr $4, $ac1
