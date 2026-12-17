//## -
.set k, 8
.skip k
//## -
s: nop
e:
.skip (e - s)
//## -
.skip 4
.skip (e - s), 0xff
s: nop
e: nop
//## -
nop
.skip 1f - .
1: nop
//## -
.skip (e - s)
.skip 4
s: .word 0
e: .word 1
