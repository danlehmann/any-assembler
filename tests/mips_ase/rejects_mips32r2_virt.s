hypcall
hypcall %lo(foo)
mfgc0 $zero, $5
mfgc0 $4, $at
mfgc0 $4, $4
mfgc0 $zero, $5, 1
mfgc0 $4, $at, 1
mfgc0 $4, $5, -1
mfgc0 $4, $5, 1, 1
mtgc0 $ra, $5
mtgc0 $4, $zero
mtgc0 $4
mtgc0 $ra, $5, 1
mtgc0 $4, $zero, 1
mtgc0 $4, $5, 9
mfhgc0 $4, $5
mfhgc0 $32, $5
mfhgc0 $4, $ra
mfhgc0 $4, $5, 1
mfhgc0 $32, $5, 1
mfhgc0 $4, $ra, 1
mfhgc0 $4, $5, foo
mthgc0 $0, $5
mthgc0 $ac1, $5
mthgc0 $4, $32
mthgc0 $0, $5, 1
mthgc0 $ac1, $5, 1
mthgc0 $4, $32, 1
mthgc0 $4, $5, %lo(foo)
tlbgr
tlbginvf
lbe $zero, 4($5)
lbe $4, 8($5)
lbe $4, 0x8000($5)
lbe $4, 1024($5)
lbe $4, -2049($5)
lbue $2, 4($5)
lbue $4, 1($5)
lbue $4, $5
lbue $4, 511($5)
lbue $4, 2047($5)
lhe $4, 4($5)
lhe $32, 4($5)
lhe $4, -4($5)
lhe $4, 256($5)
lhe $4, -513($5)
lhe $4, %lo(foo)($5)
lhue $at, 4($5)
lhue $4, 2($5)
lhue $4, -0x8000($5)
lhue $4, 1023($5)
lhue $4, -2048($5)
lle $1, 4($5)
lle $4, 0($5)
lle $4, ($5)
lle $4, -257($5)
lle $4, -1025($5)
lle $4, 4($5), 1
lwe $ra, 4($5)
lwe $4, 16($5)
lwe $4, 255($5)
lwe $4, -512($5)
lwe $4, foo($5)
lwle $31, 4($5)
lwle $4, -1($5)
lwle $4, 0x7fff($5)
lwle $4, 512($5)
lwle $4, 2048($5)
lwre $0, 4($5)
lwre $ac1, 4($5)
lwre $4, 0($0)
lwre $4, -256($5)
lwre $4, -1024($5)
lwre $4
sbe $zero, 4($5)
sbe $4, 8($5)
sbe $4, 0x8000($5)
sbe $4, 1024($5)
sbe $4, -2049($5)
sce $2, 4($5)
sce $4, 1($5)
sce $4, $5
sce $4, 511($5)
sce $4, 2047($5)
she $4, 4($5)
she $32, 4($5)
she $4, -4($5)
she $4, 256($5)
she $4, -513($5)
she $4, %lo(foo)($5)
swe $at, 4($5)
swe $4, 2($5)
swe $4, -0x8000($5)
swe $4, 1023($5)
swe $4, -2048($5)
swle $1, 4($5)
swle $4, 0($5)
swle $4, ($5)
swle $4, -257($5)
swle $4, -1025($5)
swle $4, 4($5), 1
swre $ra, 4($5)
swre $4, 16($5)
swre $4, 255($5)
swre $4, -512($5)
swre $4, foo($5)
cachee -1, 4($5)
cachee 1, 8($5)
cachee 1, 0x8000($5)
cachee 1, 1024($5)
cachee 1, -2049($5)
prefe 32, 4($5)
prefe 1, 2($5)
prefe 1, -0x8000($5)
prefe 1, 1023($5)
prefe 1, -2048($5)
ginvi $1
ginvi
ginvt $zero, 1
ginvt $4, 5
crc32b $2, $5, $6
crc32b $4, $1, $6
crc32b $4, $5, $0
crc32b $4, $5, $ac1
crc32h $0, $5, $6
crc32h $ac1, $5, $6
crc32h $4, $32, $6
crc32h $4, $5, $ra
crc32h $4, $5, $6, 1
crc32w $ra, $5, $6
crc32w $4, $zero, $6
crc32w $4, $5, $at
crc32w $4, $4, $4
crc32d $at, $5, $6
crc32d $4, $31, $6
crc32d $4, $5, $2
crc32d $1, $1, $1
crc32cb $2, $5, $6
crc32cb $4, $1, $6
crc32cb $4, $5, $0
crc32cb $4, $5, $ac1
crc32ch $0, $5, $6
crc32ch $ac1, $5, $6
crc32ch $4, $32, $6
crc32ch $4, $5, $ra
crc32ch $4, $5, $6, 1
crc32cw $ra, $5, $6
crc32cw $4, $zero, $6
crc32cw $4, $5, $at
crc32cw $4, $4, $4
crc32cd $at, $5, $6
crc32cd $4, $31, $6
crc32cd $4, $5, $2
crc32cd $1, $1, $1
evp $4
