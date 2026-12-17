//## -
.skip c-b
b: nop
c: nop
//## -
nop
.skip c-b
.p2align 4
b: nop
c: nop
//## -
.skip d-c
b: nop
.p2align 3
c: nop
.p2align 3
d: nop
//## -
.skip e-d
.skip d-c
c: nop
d: nop
nop
e: nop
//## -
.skip d-c
.skip e-d
c: nop
d: nop
nop
e: nop
//## -
.skip c-b
b: nop
.skip d-c
c: nop
d: nop
//## -
.byte 1
.skip c-b
b: .hword 2
c: .byte 3
//## -
ldr x0, =0x1122334455
.skip c-b
b: nop
c: nop
.ltorg
