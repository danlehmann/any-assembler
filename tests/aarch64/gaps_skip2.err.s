//## -
e: nop
.skip e
//## -
e: nop
.skip e - 4
//## -
.skip . 
//## -
nop
.skip . - 4
//## -
a: nop
.skip (a - 4), 1
//## -
.skip 1f - 1b
1: nop
