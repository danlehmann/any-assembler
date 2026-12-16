hypcall 1024
mfgc0 $ac1, $5
mfgc0 $32, $5, 1
mfgc0 $4, $5, 8
mtgc0 $ac1, $5
mtgc0 $32, $5, 1
mtgc0 $4, $5, 8
mfhgc0 $ac1, $5
mfhgc0 $32, $5, 1
mfhgc0 $4, $5, 8
mthgc0 $ac1, $5
mthgc0 $32, $5, 1
mthgc0 $4, $5, 8
tlbgr 1
lbe $1, 4($5)
lbe $ac1, 4($5)
lbe $4, -4($5)
lbe $4, 255($5)
lbe $4, 1024($5)
lbe $4, -2048($5)
lbue $0, 4($5)
lbue $32, 4($5)
lbue $4, 16($5)
lbue $4, 0x8000($5)
lbue $4, 1023($5)
lbue $4, 2048($5)
lhe $4, 4($5)
lhe $ra, 4($5)
lhe $4, 8($5)
lhe $4, -0x8000($5)
lhe $4, 512($5)
lhe $4, 2047($5)
lhe $4, 4($5), 1
lhue $zero, 4($5)
lhue $4, 2($5)
lhue $4, 0x7fff($5)
lhue $4, 511($5)
lhue $4, -1025($5)
lhue $4
lle $at, 4($5)
lle $4, -1($5)
lle $4, $5
lle $4, -257($5)
lle $4, -1024($5)
lle $4, %lo(foo)($5)
lwe $31, 4($5)
lwe $4, 1($5)
lwe $4, ($5)
lwe $4, -256($5)
lwe $4, -513($5)
lwe $4, foo($5)
lwle $2, 4($5)
lwle $4, 0($5)
lwle $4, 0($0)
lwle $4, 256($5)
lwle $4, -512($5)
lwle $4, -2049($5)
lwre $1, 4($5)
lwre $ac1, 4($5)
lwre $4, -4($5)
lwre $4, 255($5)
lwre $4, 1024($5)
lwre $4, -2048($5)
sbe $0, 4($5)
sbe $32, 4($5)
sbe $4, 16($5)
sbe $4, 0x8000($5)
sbe $4, 1023($5)
sbe $4, 2048($5)
sce $4, 4($5)
sce $ra, 4($5)
sce $4, 8($5)
sce $4, -0x8000($5)
sce $4, 512($5)
sce $4, 2047($5)
sce $4, 4($5), 1
she $zero, 4($5)
she $4, 2($5)
she $4, 0x7fff($5)
she $4, 511($5)
she $4, -1025($5)
she $4
swe $at, 4($5)
swe $4, -1($5)
swe $4, $5
swe $4, -257($5)
swe $4, -1024($5)
swe $4, %lo(foo)($5)
swle $31, 4($5)
swle $4, 1($5)
swle $4, ($5)
swle $4, -256($5)
swle $4, -513($5)
swle $4, foo($5)
swre $2, 4($5)
swre $4, 0($5)
swre $4, 0($0)
swre $4, 256($5)
swre $4, -512($5)
swre $4, -2049($5)
cachee 31, 4($5)
cachee 1, 1($5)
cachee 1, ($5)
cachee 1, -256($5)
cachee 1, -513($5)
cachee 1, foo($5)
prefe 32, 4($5)
prefe 1, -1($5)
prefe 1, $5
prefe 1, -257($5)
prefe 1, -1024($5)
prefe 1, %lo(foo)($5)
ginvi $31
ginvi $4, 1
ginvt $zero, 1
ginvt $4, -1
crc32b $0, $5, $6
crc32b $32, $5, $6
crc32b $4, $zero, $6
crc32b $4, $5, $31
crc32b $1, $1, $1
crc32h $1, $5, $6
crc32h $ac1, $5, $6
crc32h $4, $ra, $6
crc32h $4, $5, $at
crc32h $31, $31, $31
crc32w $2, $5, $6
crc32w $4, $0, $6
crc32w $4, $32, $6
crc32w $4, $5, $zero
crc32w $4, $4, $4
crc32d $31, $5, $6
crc32d $4, $1, $6
crc32d $4, $ac1, $6
crc32d $4, $5, $ra
crc32d $4, $5
crc32cb $at, $5, $6
crc32cb $4, $2, $6
crc32cb $4, $5, $0
crc32cb $4, $5, $32
crc32cb $4, $5, $6, 1
crc32ch $zero, $5, $6
crc32ch $4, $31, $6
crc32ch $4, $5, $1
crc32ch $4, $5, $ac1
crc32cw $4, $5, $6
crc32cw $ra, $5, $6
crc32cw $4, $at, $6
crc32cw $4, $5, $2
crc32cw $0, $0, $0
crc32cd $0, $5, $6
crc32cd $32, $5, $6
crc32cd $4, $zero, $6
crc32cd $4, $5, $31
crc32cd $1, $1, $1
dvp $4
