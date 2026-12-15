dlsa $4, $5, $6, 3
dbitswap $4, $5
dalign $4, $5, $6, 5
dalign $4, $5, $6, 0
daui $4, $5, 1
dahi $4, $4, 1
dati $4, $4, 1
lwupc $4, foo
ldpc $4, foo
lld $4, 8($5)
scd $4, 8($5)
dclz $4, $5
dmul $4, $5, $6
bgezal $4, foo
bal foo
lwpc $4, foo
bltzal $4, foo
bltz $4, foo
blez $4, foo
bgtz $4, foo
bgez $4, foo
beq $4, $5, foo
bne $4, $5, foo
beq $4, $0, foo
b foo
j foo
jal foo
jalr $4
jr $ra
bc1eqz $f4, foo
bc2eqz $4, foo
bc2nez $4, foo
move $4, $5
li $4, 5
nop
lw $4, foo
abs $4, $5
bgt $4, $5, foo
beqz $4, foo
bnez $4, foo
beqzl $4, foo
ssnop
ehb
pause
sigrie 5
sigrie
wait
tlbp
tlbr
tlbwi
tlbwr
tlbinv
tlbinvf
ginvi $4
ginvt $4, 0
deret
eret
eretnc
mfc0 $4, $12
mfc0 $4, $12, 2
dmfc0 $4, $12
mthc0 $4, $12
mfhc0 $4, $12
llwp $4, $5, $6
scwp $4, $5, $6
lldp $4, $5, $6
scdp $4, $5, $6
rdhwr $4, $29
synci 4($5)
sync 4
sync_mb
cfc1 $4, $31
cop2 5
sdbbp 4
syscall 4
break 4
tgeu $4, $5
tgeu $4, $5, 3
teq $4, 5
tlt $4, $5
tne $4, $5
mul $4, $5, 5
clz $4, $5
mult $4, $5
madd $4, $5
mfhi $4
movz $4, $5, $6
lwl $4, 0($5)
cache 1, 8($5)
cache 1, 300($5)
pref 1, 8($5)
ll $4, 300($5)
ll $4, 8($5)
sc $4, 8($5)
ll $4, 0x100($5)
ll $4, 255($5)
ll $4, -256($5)
ll $4, -257($5)
sc $4, 256($5)
ll $4, foo
ll $4, 0x10000($5)
ext $4, $5, 3, 4
ins $4, $5, 3, 4
dext $4, $5, 3, 4
dext $4, $5, 3, 40
dext $4, $5, 40, 4
dextm $4, $5, 3, 40
dextu $4, $5, 40, 4
dins $4, $5, 3, 4
dins $4, $5, 3, 40
dins $4, $5, 40, 4
dinsm $4, $5, 3, 40
dinsu $4, $5, 40, 4
dext $4, $5, 40, 30
dext $4, $5, 0, 64
ext $4, $5, 0, 32
ext $4, $5, 1, 32
ins $4, $5, 31, 1
beqc $4, $4, foo
bovc $4, $4, foo
beqc $0, $4, foo
