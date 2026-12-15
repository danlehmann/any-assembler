.set noreorder
b 1f
nop
beq $4, $5, 1f
addiu $4, $4, 1
1:
j 1b
jal foo
div $4, $5, $6
divu $4, $5, $6
rem $4, $5, $6
remu $4, $5, $6
mulo $4, $5, $6
mulou $4, $5, $6
bge $4, $5, 1b
bge $4, 5, 1b
abs $4, $5
abs $4, $4
jr $ra
jalr $25
.set reorder
j foo
jr $31
jalr $25
div $4, $5, $6
rem $4, $5, 7
abs $4, $5
.set noat
addiu $1, $1, 1
or $at, $4, $5
.set at
li $4, 0x12345678
.set at=$5
li $4, 0x12345678
abs $4, $6
.set at=$at
.set at=$5
mul $4, $6, 12
bgt $4, $6, foo
li $4, 0x12345678
.set at
mul $4, $6, 12
.set push
.set noreorder
b foo
.set pop
b foo
.set noreorder
.set nomacro
nop
b foo
nop
.set macro
.set reorder
b foo
foo:
.word 0
