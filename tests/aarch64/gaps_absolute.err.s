//## -
.skip c & 4
c: nop
//## -
nop
.skip c & 0
c: nop
//## -
c: nop
.skip c & 4
//## -
c: nop
.skip c & 0
//## -
c: nop
.fill 2, 4, c
//## -
c: nop
.skip 4, c
//## -
c: nop
.skip 4, c & 1
//## -
c: nop
.fill 2, c, 1
//## -
c: nop
.fill c, 1, 1
//## -
c: nop
.fill 2, 1, c * 0
//## -
c: nop
.fill 2, 1, c >> 40
//## -
c: nop
.skip c >> 40
//## -
c: nop
.skip c == c
//## -
c: nop
.skip c * 0
//## -
c: nop
b: nop
.skip c - b
//## -
.skip c - b
.skip 4, b
b: nop
c: nop
//## -
.skip 4, c
c: nop
//## -
.rept c
nop
.endr
c: nop
//## -
c: nop
.rept c
nop
.endr
//## -
c: nop
.if c
nop
.endif
//## -
c: nop
.if c & 1
nop
.endif
//## -
c: nop
b: nop
.set d, c - b
.skip d
//## -
c: nop
.set d, c
.skip d
//## -
1: nop
.skip 1b
//## -
nop
.skip . & 4
