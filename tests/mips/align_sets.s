.set x, 1
li $4, x
.word x
.set x, 2
li $5, x
.word x
.word y
.set y, 5
.set y, 6
.word y
.byte 1
.p2align 3, , 2
.byte 1
.p2align 3, , 8
.byte 1, 2, 3
.p2align 4
.word 5
.byte 1
.align 2
nop
.byte 9
.balign 8, 0xab
.byte 1
.p2align 4, 0x55, 3
.word 1
