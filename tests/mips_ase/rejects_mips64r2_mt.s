dmt $32
dmt $ac1
dmt $4, 1
dmt 1
emt $32
emt $ac1
emt $4, 1
emt 1
dvpe $32
dvpe $ac1
dvpe $4, 1
dvpe 1
evpe $32
evpe $ac1
evpe $4, 1
evpe 1
fork $32, $5, $6
fork $ac1, $5, $6
fork $4, $32, $6
fork $4, $ac1, $6
fork $4, $5, $32
fork $4, $5, $ac1
fork $4, $5
fork $4, $5, $6, 1
yield $32, $5
yield $ac1, $5
yield $4, $32
yield $4, $ac1
yield $4, $5, 1
yield $32
yield $ac1
yield
yield $4, 1
mftr $32, $5, 1, 1, 1
mftr $ac1, $5, 1, 1, 1
mftr $4, $32, 1, 1, 1
mftr $4, $ac1, 1, 1, 1
mftr $4, $5, 2, 1, 1
mftr $4, $5, -1, 1, 1
mftr $4, $5, 3, 1, 1
mftr $4, $5, foo, 1, 1
mftr $4, $5, %lo(foo), 1, 1
mftr $4, $5, 1, 8, 1
mftr $4, $5, 1, -1, 1
mftr $4, $5, 1, 9, 1
mftr $4, $5, 1, foo, 1
mftr $4, $5, 1, %lo(foo), 1
mftr $4, $5, 1, 1, 2
mftr $4, $5, 1, 1, -1
mftr $4, $5, 1, 1, 3
mftr $4, $5, 1, 1, foo
mftr $4, $5, 1, 1, %lo(foo)
mftr $4, $5, 1, 1
mftr $4, $5, 1, 1, 1, 1
mttr $32, $5, 1, 1, 1
mttr $ac1, $5, 1, 1, 1
mttr $4, $32, 1, 1, 1
mttr $4, $ac1, 1, 1, 1
mttr $4, $5, 2, 1, 1
mttr $4, $5, -1, 1, 1
mttr $4, $5, 3, 1, 1
mttr $4, $5, foo, 1, 1
mttr $4, $5, %lo(foo), 1, 1
mttr $4, $5, 1, 8, 1
mttr $4, $5, 1, -1, 1
mttr $4, $5, 1, 9, 1
mttr $4, $5, 1, foo, 1
mttr $4, $5, 1, %lo(foo), 1
mttr $4, $5, 1, 1, 2
mttr $4, $5, 1, 1, -1
mttr $4, $5, 1, 1, 3
mttr $4, $5, 1, 1, foo
mttr $4, $5, 1, 1, %lo(foo)
mttr $4, $5, 1, 1
mttr $4, $5, 1, 1, 1, 1
mftc0 $32, $5
mftc0 $ac1, $5
mftc0 $4, $at
mftc0 $4, $zero
mftc0 $4, $ra
mftc0 $4, $32
mftc0 $4, $ac1
mftc0 $4
mftc0 $32, $5, 1
mftc0 $ac1, $5, 1
mftc0 $4, $at, 1
mftc0 $4, $zero, 1
mftc0 $4, $ra, 1
mftc0 $4, $32, 1
mftc0 $4, $ac1, 1
mftc0 $4, $5, 8
mftc0 $4, $5, -1
mftc0 $4, $5, 9
mftc0 $4, $5, foo
mftc0 $4, $5, %lo(foo)
mftc0 $4, $5, 1, 1
mftc1 $32, $f6
mftc1 $ac1, $f6
mftc1 $4, $f32
mftc1 $4
mftc1 $4, $f6, 1
mfthc1 $32, $f6
mfthc1 $ac1, $f6
mfthc1 $4, $f32
mfthc1 $4
mfthc1 $4, $f6, 1
cftc1 $32, $5
cftc1 $ac1, $5
cftc1 $4, $at
cftc1 $4, $zero
cftc1 $4, $ra
cftc1 $4, $32
cftc1 $4, $ac1
cftc1 $4
cftc1 $4, $5, 1
mttc0 $32, $5
mttc0 $ac1, $5
mttc0 $4, $at
mttc0 $4, $zero
mttc0 $4, $ra
mttc0 $4, $32
mttc0 $4, $ac1
mttc0 $4
mttc0 $32, $5, 1
mttc0 $ac1, $5, 1
mttc0 $4, $at, 1
mttc0 $4, $zero, 1
mttc0 $4, $ra, 1
mttc0 $4, $32, 1
mttc0 $4, $ac1, 1
mttc0 $4, $5, 8
mttc0 $4, $5, -1
mttc0 $4, $5, 9
mttc0 $4, $5, foo
mttc0 $4, $5, %lo(foo)
mttc0 $4, $5, 1, 1
mttc1 $32, $f6
mttc1 $ac1, $f6
mttc1 $4, $f32
mttc1 $4
mttc1 $4, $f6, 1
mtthc1 $32, $f6
mtthc1 $ac1, $f6
mtthc1 $4, $f32
mtthc1 $4
mtthc1 $4, $f6, 1
cttc1 $32, $5
cttc1 $ac1, $5
cttc1 $4, $at
cttc1 $4, $zero
cttc1 $4, $ra
cttc1 $4, $32
cttc1 $4, $ac1
cttc1 $4
cttc1 $4, $5, 1
mfthi $32
mfthi $ac1
mfthi
mfthi $4, 1
mfthi $32, $ac1
mfthi $ac1, $ac1
mfthi $4, $ac4
mfthi $4, $4
mfthi $4, $hi
mfthi $4, $lo
mfthi $4, $ac1, 1
mftlo $32
mftlo $ac1
mftlo
mftlo $4, 1
mftlo $32, $ac1
mftlo $ac1, $ac1
mftlo $4, $ac4
mftlo $4, $4
mftlo $4, $hi
mftlo $4, $lo
mftlo $4, $ac1, 1
mftacx $32
mftacx $ac1
mftacx
mftacx $4, 1
mftacx $32, $ac1
mftacx $ac1, $ac1
mftacx $4, $ac4
mftacx $4, $4
mftacx $4, $hi
mftacx $4, $lo
mftacx $4, $ac1, 1
mftdsp $32
mftdsp $ac1
mftdsp
mftdsp $4, 1
mftgpr $32, $5
mftgpr $ac1, $5
mftgpr $4, $32
mftgpr $4, $ac1
mftgpr $4
mftgpr $4, $5, 1
mtthi $32
mtthi $ac1
mtthi
mtthi $4, 1
mtthi $32, $ac1
mtthi $ac1, $ac1
mtthi $4, $ac4
mtthi $4, $4
mtthi $4, $hi
mtthi $4, $lo
mtthi $4, $ac1, 1
mttlo $32
mttlo $ac1
mttlo
mttlo $4, 1
mttlo $32, $ac1
mttlo $ac1, $ac1
mttlo $4, $ac4
mttlo $4, $4
mttlo $4, $hi
mttlo $4, $lo
mttlo $4, $ac1, 1
mttacx $32
mttacx $ac1
mttacx
mttacx $4, 1
mttacx $32, $ac1
mttacx $ac1, $ac1
mttacx $4, $ac4
mttacx $4, $4
mttacx $4, $hi
mttacx $4, $lo
mttacx $4, $ac1, 1
mttdsp $32
mttdsp $ac1
mttdsp
mttdsp $4, 1
mttgpr $32, $5
mttgpr $ac1, $5
mttgpr $4, $32
mttgpr $4, $ac1
mttgpr $4
mttgpr $4, $5, 1
