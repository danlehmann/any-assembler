add $4, $6, $8
add $7, $9, $11
addi $6, $6, 0x8000
addi $9, $9, 0x7fff
addiu $6, $6, -1
addiu $9, $9, 0x7fff
addiupc $5, foo
addiupc $8, foo
addu $4, $6, $8
addu $7, $9, $11
align $4, $6, $8, 2
align $7, $9, $11, 2
aluipc $5, 0x7fff
aluipc $8, -1
and $4, $6, $8
and $7, $9, $11
andi $6, $6, 255
andi $9, $9, 0x8000
aui $6, $6, 1
aui $9, $9, 100
auipc $5, 1
auipc $8, -1
balc foo
bc foo
bc1eqz $f12, foo
bc1eqz $f18, foo
bc1f $fcc1, foo
bc1f foo
bc1fl $fcc1, foo
bc1fl foo
bc1nez $f12, foo
bc1nez $f18, foo
bc1t $fcc1, foo
bc1t foo
bc1tl $fcc1, foo
bc1tl foo
bc2eqz $6, foo
bc2eqz $9, foo
bc2nez $6, foo
bc2nez $9, foo
beq $5, $7, foo
beq $8, $10, foo
beqc $5, $7, foo
beqc $8, $10, foo
beql $5, $7, foo
beql $8, $10, foo
beqzalc $6, foo
beqzalc $9, foo
beqzc $5, foo
beqzc $8, foo
bgec $5, $7, foo
bgec $8, $10, foo
bgeuc $5, $7, foo
bgeuc $8, $10, foo
bgez $5, foo
bgez $8, foo
bgezal $5, foo
bgezal $8, foo
bgezalc $4, foo
bgezall $5, foo
bgezall $8, foo
bgezc $4, foo
bgezl $5, foo
bgezl $8, foo
bgtz $5, foo
bgtz $8, foo
bgtzalc $6, foo
bgtzalc $9, foo
bgtzc $6, foo
bgtzc $9, foo
bgtzl $5, foo
bgtzl $8, foo
bitswap $4, $7
bitswap $7, $10
blez $5, foo
blez $8, foo
blezalc $6, foo
blezalc $9, foo
blezc $6, foo
blezc $9, foo
blezl $5, foo
blezl $8, foo
bltc $5, $7, foo
bltc $8, $10, foo
bltuc $5, $7, foo
bltuc $8, $10, foo
bltz $5, foo
bltz $8, foo
bltzal $5, foo
bltzal $8, foo
bltzalc $4, foo
bltzall $5, foo
bltzall $8, foo
bltzc $4, foo
bltzl $5, foo
bltzl $8, foo
bne $5, $7, foo
bne $8, $10, foo
bnec $5, $7, foo
bnec $8, $10, foo
bnel $5, $7, foo
bnel $8, $10, foo
bnezalc $6, foo
bnezalc $9, foo
bnezc $5, foo
bnezc $8, foo
bnvc $5, $7, foo
bnvc $8, $10, foo
bovc $5, $7, foo
bovc $8, $10, foo
break
break 0
break 0, 77
break 0x3ff
break 1, 0
cache 0, 4($29)
cache 31, 0($5)
cache 31, 4($29)
cfc1 $6, $31
cfc1 $9, $31
clo $4, $6
clo $7, $9
clz $4, $6
clz $7, $9
ctc1 $6, $31
ctc1 $9, $31
dadd $4, $6, $8
dadd $7, $9, $11
daddi $6, $6, 100
daddi $9, $9, 0
daddiu $6, $6, -32768
daddiu $9, $9, -32768
daddu $4, $6, $8
daddu $7, $9, $11
dahi $5, $6, 1
dahi $8, $9, -1
dalign $4, $6, $8, 5
dalign $7, $9, $11, 5
dati $5, $6, 0xffff
dati $8, $9, -32768
daui $6, $6, -1
daui $9, $9, 100
dbitswap $4, $7
dbitswap $7, $10
dclo $4, $6
dclo $7, $9
dclz $4, $6
dclz $7, $9
ddiv $4, $6, $8
ddiv $7, $9, $11
ddiv $zero, $6, $8
ddiv $zero, $9, $11
ddivu $4, $6, $8
ddivu $7, $9, $11
ddivu $zero, $6, $8
ddivu $zero, $9, $11
deret
di
di $6
di $9
div $4, $6, $8
div $7, $9, $11
div $zero, $6, $8
div $zero, $9, $11
divu $4, $6, $8
divu $7, $9, $11
divu $zero, $6, $8
divu $zero, $9, $11
dlsa $4, $6, $8, 2
dlsa $7, $9, $11, 2
dmfc0 $6, $5
dmfc0 $6, $5, 0
dmfc0 $9, $8
dmfc0 $9, $8, 0
dmfc1 $6, $f12
dmfc1 $9, $f18
dmfc2 $6, $5
dmfc2 $9, $8
dmod $4, $6, $8
dmod $7, $9, $11
dmodu $4, $6, $8
dmodu $7, $9, $11
dmtc0 $6, $5
dmtc0 $6, $5, 7
dmtc0 $9, $8
dmtc0 $9, $8, 1
dmtc1 $6, $f12
dmtc1 $9, $f18
dmtc2 $6, $5
dmtc2 $9, $8
dmuh $4, $6, $8
dmuh $7, $9, $11
dmuhu $4, $6, $8
dmuhu $7, $9, $11
dmul $4, $6, $8
dmul $7, $9, $11
dmult $5, $7
dmult $8, $10
dmultu $5, $7
dmultu $8, $10
dmulu $4, $6, $8
dmulu $7, $9, $11
drotr $4, $7, 7
drotr $7, $10, 1
drotr32 $4, $7, 0
drotr32 $7, $10, 0
drotrv $4, $7, $7
drotrv $7, $10, $10
dsbh $4, $7
dsbh $7, $10
dshd $4, $7
dshd $7, $10
dsll $4, $7, 31
dsll $7, $10, 1
dsll32 $4, $7, 0
dsll32 $7, $10, 31
dsllv $4, $7, $7
dsllv $7, $10, $10
dsra $4, $7, 0
dsra $7, $10, 0
dsra32 $4, $7, 31
dsra32 $7, $10, 31
dsrav $4, $7, $7
dsrav $7, $10, $10
dsrl $4, $7, 0
dsrl $7, $10, 31
dsrl32 $4, $7, 0
dsrl32 $7, $10, 0
dsrlv $4, $7, $7
dsrlv $7, $10, $10
dsub $4, $6, $8
dsub $7, $9, $11
dsubu $4, $6, $8
dsubu $7, $9, $11
ehb
ei
ei $6
ei $9
eret
j foo
jal foo
jalr $4, $6
jalr $5
jalr $7, $9
jalr $8
jalr.hb $4, $6
jalr.hb $5
jalr.hb $7, $9
jalr.hb $8
jalrc $6
jalrc $9
jialc $6, 0x7fff
jialc $9, 1
jic $6, 100
jic $9, -1
jr $5
jr $8
jr.hb $5
jr.hb $8
jrc $6
jrc $9
lapc $5, foo
lapc $8, foo
lb $6, -0x8000($7)
lb $9, 8
lbu $6, 4($29)
lbu $9, 4($29)
ld $6, -0x8000($7)
ld $9, 8
ldc1 $f12, -0x8000($7)
ldc1 $f18, 4($29)
ldc2 $6, -0x8000($7)
ldc2 $9, 0($5)
ldl $6, 0($5)
ldl $9, 8
ldpc $5, foo
ldpc $8, foo
ldr $6, 0($5)
ldr $9, 4($29)
ldxc1 $f14, $5($6)
ldxc1 $f8, $5($6)
lh $6, 0($5)
lh $9, 8
lhu $6, 0($5)
lhu $9, 8
ll $6, -256($7)
ll $6, 4($29)
ll $9, -0x8000($7)
ll $9, -256($7)
lld $6, -8($4)
lld $6, 0($5)
lld $9, 0($5)
lld $9, 0x7ffc($6)
lsa $4, $6, $8, 1
lsa $7, $9, $11, 1
lui $6, 0x8000
lui $9, 0x8000
luxc1 $f14, $5($6)
luxc1 $f8, $5($6)
lw $6, 4($29)
lw $9, 8
lwc1 $f12, 8
lwc1 $f18, 4($29)
lwc2 $6, 0x7ffc($6)
lwc2 $9, 8
lwl $6, 0x7ffc($6)
lwl $9, 8
lwpc $5, foo
lwpc $8, foo
lwr $6, 8
lwr $9, 0x7ffc($6)
lwu $6, 8
lwu $9, 8
lwupc $5, foo
lwupc $8, foo
lwxc1 $f14, $5($6)
lwxc1 $f8, $5($6)
madd $5, $7
madd $8, $10
maddu $5, $7
maddu $8, $10
mfc0 $6, $5
mfc0 $6, $5, 0
mfc0 $9, $8
mfc0 $9, $8, 1
mfc1 $6, $f12
mfc1 $9, $f18
mfc2 $6, $5
mfc2 $6, $5, 7
mfc2 $9, $8
mfc2 $9, $8, 1
mfhc1 $6, $f12
mfhc1 $9, $f18
mfhi $4
mfhi $7
mflo $4
mflo $7
mod $4, $6, $8
mod $7, $9, $11
modu $4, $6, $8
modu $7, $9, $11
movf $4, $6, $fcc1
movf $7, $9, $fcc1
movn $4, $6, $8
movn $7, $9, $11
movt $4, $6, $fcc1
movt $7, $9, $fcc1
movz $4, $6, $8
movz $7, $9, $11
msub $5, $7
msub $8, $10
msubu $5, $7
msubu $8, $10
mtc0 $6, $5
mtc0 $6, $5, 7
mtc0 $9, $8
mtc0 $9, $8, 0
mtc1 $6, $f12
mtc1 $9, $f18
mtc2 $6, $5
mtc2 $6, $5, 7
mtc2 $9, $8
mtc2 $9, $8, 1
mthc1 $6, $f12
mthc1 $9, $f18
mthi $5
mthi $8
mtlo $5
mtlo $8
muh $4, $6, $8
muh $7, $9, $11
muhu $4, $6, $8
muhu $7, $9, $11
mul $4, $6, $8
mul $7, $9, $11
mult $5, $7
mult $8, $10
multu $5, $7
multu $8, $10
mulu $4, $6, $8
mulu $7, $9, $11
nor $4, $6, $8
nor $7, $9, $11
or $4, $6, $8
or $7, $9, $11
ori $6, $6, 0
ori $9, $9, 1
pause
pref 0, 255($6)
pref 0, 8
pref 31, 0x7ffc($6)
pref 31, 4($29)
rdhwr $6, $29
rdhwr $9, $29
rotr $4, $7, 0
rotr $7, $10, 7
rotrv $4, $7, $7
rotrv $7, $10, $10
sb $6, -8($4)
sb $9, 0($5)
sc $6, 0($5)
sc $6, 4($29)
sc $9, 0x7ffc($6)
sc $9, 4($29)
scd $6, -8($4)
scd $6, 0($5)
scd $9, -256($7)
scd $9, 0x7ffc($6)
sd $6, 0x7ffc($6)
sd $9, -8($4)
sdbbp
sdbbp 0
sdbbp 0xfffff
sdbbp 77
sdc1 $f12, 0x7ffc($6)
sdc1 $f18, 4($29)
sdc2 $6, 0($5)
sdc2 $9, 4($29)
sdl $6, 0x7ffc($6)
sdl $9, 4($29)
sdr $6, -0x8000($7)
sdr $9, -8($4)
sdxc1 $f10, $5($6)
sdxc1 $f16, $5($6)
seb $4, $7
seb $7, $10
seh $4, $7
seh $7, $10
seleqz $4, $6, $8
seleqz $7, $9, $11
selnez $4, $6, $8
selnez $7, $9, $11
sh $6, 0($5)
sh $9, -8($4)
sigrie
sigrie 0x8000
sll $4, $7, 1
sll $7, $10, 0
sllv $4, $7, $7
sllv $7, $10, $10
slt $4, $6, $8
slt $7, $9, $11
slti $6, $6, 1
slti $9, $9, 0x7fff
sltiu $6, $6, 0
sltiu $9, $9, -1
sltu $4, $6, $8
sltu $7, $9, $11
sra $4, $7, 1
sra $7, $10, 7
srav $4, $7, $7
srav $7, $10, $10
srl $4, $7, 1
srl $7, $10, 7
srlv $4, $7, $7
srlv $7, $10, $10
ssnop
sub $4, $6, $8
sub $7, $9, $11
subu $4, $6, $8
subu $7, $9, $11
suxc1 $f10, $5($6)
suxc1 $f16, $5($6)
sw $6, 0x7ffc($6)
sw $9, -0x8000($7)
swc1 $f12, 4($29)
swc1 $f18, 0x7ffc($6)
swc2 $6, -8($4)
swc2 $9, 0x7ffc($6)
swl $6, 0($5)
swl $9, -8($4)
swr $6, 4($29)
swr $9, -0x8000($7)
swxc1 $f10, $5($6)
swxc1 $f16, $5($6)
sync
sync 0
synci -8($4)
synci 0($5)
syscall
syscall 0xfffff
syscall 1
teq $5, $7
teq $5, $7, 77
teq $8, $10
teq $8, $10, 1
teqi $5, -32768
teqi $8, 0
tge $5, $7
tge $5, $7, 0x3ff
tge $8, $10
tge $8, $10, 1
tgei $5, 100
tgei $8, -1
tgeiu $5, 100
tgeiu $8, 100
tgeu $5, $7
tgeu $5, $7, 0x3ff
tgeu $8, $10
tgeu $8, $10, 0x3ff
tlbinv
tlbinvf
tlbp
tlbr
tlbwi
tlbwr
tlt $5, $7
tlt $5, $7, 0
tlt $8, $10
tlt $8, $10, 1
tlti $5, -32768
tlti $8, -1
tltiu $5, -1
tltiu $8, 1
tltu $5, $7
tltu $5, $7, 77
tltu $8, $10
tltu $8, $10, 77
tne $5, $7
tne $5, $7, 1
tne $8, $10
tne $8, $10, 0x3ff
tnei $5, 100
tnei $8, 0x7fff
wait
wsbh $4, $7
wsbh $7, $10
xor $4, $6, $8
xor $7, $9, $11
xori $6, $6, 0xffff
xori $9, $9, 1
