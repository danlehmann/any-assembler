//## -
.skip (e - s)
.balign 16
s: nop
e: nop
//## -
.skip (f - e)
.skip (e - s)
s: nop
nop
e: nop
nop
f: nop
//## -
.skip (e - s)
s: nop
nop
e: nop
//## -
.skip (e - s)
.balign 16
s: nop
.balign 8
e: nop
//## -
nop
.skip 12
.skip (e - s)
s: nop
e: nop
