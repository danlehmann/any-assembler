//## -
c: nop
.skip c - c
//## -
c: nop
b: nop
.skip (c - b) & 4
//## -
c: nop
b: nop
.skip 4, (b - c)
//## -
c: nop
b: nop
.fill 2, 4, b - c
//## -
.skip (c - b) & 4
b: nop
c: nop
//## -
c: nop
.set d, c
.skip d - d
//## -
1: nop
2: nop
.skip 2b - 1b
//## -
.skip 2f - 1f
1: nop
2: nop
//## -
nop
.skip . - . 
//## -
nop
x: .skip 4
.skip . - x
