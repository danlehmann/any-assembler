hypcall
hypcall foo
mfgc0 $31, $5
mfgc0 $4, $1
mfgc0 $4, $ac1
mfgc0 $0, $5, 1
mfgc0 $32, $5, 1
mfgc0 $4, $zero, 1
mfgc0 $4, $5, -1
mfgc0 $4, $4, 1
mtgc0 $at, $5
mtgc0 $4, $2
mtgc0 $0, $0
mtgc0 $1, $5, 1
mtgc0 $ac1, $5, 1
mtgc0 $4, $ra, 1
mtgc0 $4, $5, 9
mtgc0 $4, $5, 1, 1
mfhgc0 $zero, $5
mfhgc0 $4, $31
mfhgc0 $1, $1
mfhgc0 $2, $5, 1
mfhgc0 $4, $0, 1
mfhgc0 $4, $32, 1
mfhgc0 $4, $5, foo
mthgc0 $4, $5
mthgc0 $ra, $5
mthgc0 $4, $at
mthgc0 $31, $31
mthgc0 $31, $5, 1
mthgc0 $4, $1, 1
mthgc0 $4, $ac1, 1
mthgc0 $4, $5, %lo(foo)
tlbgp 1
tlbginv
lbe $2, 4($5)
lbe $4, 0($5)
lbe $4, 0($0)
lbe $4, 256($5)
lbe $4, -512($5)
lbe $4, -2049($5)
lbue $1, 4($5)
lbue $ac1, 4($5)
lbue $4, -4($5)
lbue $4, 255($5)
lbue $4, 1024($5)
lbue $4, -2048($5)
lhe $0, 4($5)
lhe $32, 4($5)
lhe $4, 16($5)
lhe $4, 0x8000($5)
lhe $4, 1023($5)
lhe $4, 2048($5)
lhue $4, 4($5)
lhue $ra, 4($5)
lhue $4, 8($5)
lhue $4, -0x8000($5)
lhue $4, 512($5)
lhue $4, 2047($5)
lhue $4, 4($5), 1
lle $zero, 4($5)
lle $4, 2($5)
lle $4, 0x7fff($5)
lle $4, 511($5)
lle $4, -1025($5)
lle $4
lwe $at, 4($5)
lwe $4, -1($5)
lwe $4, $5
lwe $4, -257($5)
lwe $4, -1024($5)
lwe $4, %lo(foo)($5)
lwle $31, 4($5)
lwle $4, 1($5)
lwle $4, ($5)
lwle $4, -256($5)
lwle $4, -513($5)
lwle $4, foo($5)
lwre $2, 4($5)
lwre $4, 0($5)
lwre $4, 0($0)
lwre $4, 256($5)
lwre $4, -512($5)
lwre $4, -2049($5)
sbe $1, 4($5)
sbe $ac1, 4($5)
sbe $4, -4($5)
sbe $4, 255($5)
sbe $4, 1024($5)
sbe $4, -2048($5)
sce $0, 4($5)
sce $32, 4($5)
sce $4, 16($5)
sce $4, 0x8000($5)
sce $4, 1023($5)
sce $4, 2048($5)
she $4, 4($5)
she $ra, 4($5)
she $4, 8($5)
she $4, -0x8000($5)
she $4, 512($5)
she $4, 2047($5)
she $4, 4($5), 1
swe $zero, 4($5)
swe $4, 2($5)
swe $4, 0x7fff($5)
swe $4, 511($5)
swe $4, -1025($5)
swe $4
swle $at, 4($5)
swle $4, -1($5)
swle $4, $5
swle $4, -257($5)
swle $4, -1024($5)
swle $4, %lo(foo)($5)
swre $31, 4($5)
swre $4, 1($5)
swre $4, ($5)
swre $4, -256($5)
swre $4, -513($5)
swre $4, foo($5)
cachee 32, 4($5)
cachee 1, -1($5)
cachee 1, $5
cachee 1, -257($5)
cachee 1, -1024($5)
cachee 1, %lo(foo)($5)
prefe -1, 4($5)
prefe 1, 2($5)
prefe 1, 0x7fff($5)
prefe 1, 511($5)
prefe 1, -1025($5)
prefe 1
ginvt $ac1, 1
ginvt $4, 1, 1
crc32b $zero, $5, $6
crc32b $4, $31, $6
crc32b $4, $5, $1
crc32b $4, $5, $ac1
crc32h $31, $5, $6
crc32h $4, $1, $6
crc32h $4, $ac1, $6
crc32h $4, $5, $ra
crc32w $1, $5, $6
crc32w $ac1, $5, $6
crc32w $4, $ra, $6
crc32w $4, $5, $at
crc32d $4, $5, $6
crc32d $ra, $5, $6
crc32d $4, $at, $6
crc32d $4, $5, $2
crc32d $0, $0, $0
crc32cb $0, $5, $6
crc32cb $32, $5, $6
crc32cb $4, $zero, $6
crc32cb $4, $5, $31
crc32cb $4, $5, $6, 1
crc32ch $zero, $5, $6
crc32ch $4, $31, $6
crc32ch $4, $5, $1
crc32ch $4, $5, $ac1
crc32cw $31, $5, $6
crc32cw $4, $1, $6
crc32cw $4, $ac1, $6
crc32cw $4, $5, $ra
crc32cd $1, $5, $6
crc32cd $ac1, $5, $6
crc32cd $4, $ra, $6
crc32cd $4, $5, $at
crc32cd $31, $31, $31
