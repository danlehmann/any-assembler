//## +cssc
abs x0, x0
abs x0, x1
abs x0, x7
abs x0, x30
abs x0, xzr
abs x1, x0
abs x1, x1
abs x1, x7
abs x1, x30
abs x1, xzr
abs x7, x0
abs x7, x1
abs x7, x7
abs x7, x30
abs x7, xzr
abs x30, x0
abs x30, x1
abs x30, x7
abs x30, x30
abs x30, xzr
abs xzr, x0
abs xzr, x1
abs xzr, x7
abs xzr, x30
abs xzr, xzr
abs w0, w0
abs w0, w9
abs w0, wzr
abs w9, w0
abs w9, w9
abs w9, wzr
abs wzr, w0
abs wzr, w9
abs wzr, wzr
cnt x0, x0
cnt x0, x1
cnt x0, x7
cnt x0, x30
cnt x0, xzr
cnt x1, x0
cnt x1, x1
cnt x1, x7
cnt x1, x30
cnt x1, xzr
cnt x7, x0
cnt x7, x1
cnt x7, x7
cnt x7, x30
cnt x7, xzr
cnt x30, x0
cnt x30, x1
cnt x30, x7
cnt x30, x30
cnt x30, xzr
cnt xzr, x0
cnt xzr, x1
cnt xzr, x7
cnt xzr, x30
cnt xzr, xzr
cnt w0, w0
cnt w0, w9
cnt w0, wzr
cnt w9, w0
cnt w9, w9
cnt w9, wzr
cnt wzr, w0
cnt wzr, w9
cnt wzr, wzr
ctz x0, x0
ctz x0, x1
ctz x0, x7
ctz x0, x30
ctz x0, xzr
ctz x1, x0
ctz x1, x1
ctz x1, x7
ctz x1, x30
ctz x1, xzr
ctz x7, x0
ctz x7, x1
ctz x7, x7
ctz x7, x30
ctz x7, xzr
ctz x30, x0
ctz x30, x1
ctz x30, x7
ctz x30, x30
ctz x30, xzr
ctz xzr, x0
ctz xzr, x1
ctz xzr, x7
ctz xzr, x30
ctz xzr, xzr
ctz w0, w0
ctz w0, w9
ctz w0, wzr
ctz w9, w0
ctz w9, w9
ctz w9, wzr
ctz wzr, w0
ctz wzr, w9
ctz wzr, wzr
smax x0, x30, x0
smax x7, x30, x1
smax x30, xzr, x7
smax x1, x2, #0
smax w3, w4, #0
smax xzr, x2, #0
smax x3, xzr, #0
smax x1, x2, #1
smax w3, w4, #1
smax xzr, x2, #1
smax x3, xzr, #1
smax x1, x2, #127
smax w3, w4, #127
smax xzr, x2, #127
smax x3, xzr, #127
smax x1, x2, #-1
smax w3, w4, #-1
smax xzr, x2, #-1
smax x3, xzr, #-1
smax x1, x2, #-128
smax w3, w4, #-128
smax xzr, x2, #-128
smax x3, xzr, #-128
smax x1, x2, #127
smax w3, w4, #127
smax xzr, x2, #127
smax x3, xzr, #127
smax x1, x2, #0x10
smax w3, w4, #0x10
smax xzr, x2, #0x10
smax x3, xzr, #0x10
smax x1, x2, #-0x80
smax w3, w4, #-0x80
smax xzr, x2, #-0x80
smax x3, xzr, #-0x80
smin w9, w0, wzr
smin x7, x1, x7
smin x7, x30, x30
smin x7, xzr, xzr
smin w9, wzr, w0
smin w0, w0, w0
smin x0, x30, x1
smin x0, x1, x0
smin x0, x1, x30
smin x1, x7, x1
smin wzr, wzr, wzr
smin x1, x2, #0
smin w3, w4, #0
smin xzr, x2, #0
smin x3, xzr, #0
smin x1, x2, #1
smin w3, w4, #1
smin xzr, x2, #1
smin x3, xzr, #1
smin x1, x2, #127
smin w3, w4, #127
smin xzr, x2, #127
smin x3, xzr, #127
smin x1, x2, #-1
smin w3, w4, #-1
smin xzr, x2, #-1
smin x3, xzr, #-1
smin x1, x2, #-128
smin w3, w4, #-128
smin xzr, x2, #-128
smin x3, xzr, #-128
smin x1, x2, #127
smin w3, w4, #127
smin xzr, x2, #127
smin x3, xzr, #127
smin x1, x2, #0x10
smin w3, w4, #0x10
smin xzr, x2, #0x10
smin x3, xzr, #0x10
smin x1, x2, #-0x80
smin w3, w4, #-0x80
smin xzr, x2, #-0x80
smin x3, xzr, #-0x80
umax w0, w9, w0
umax x1, x7, x7
umax x7, x0, x7
umax x30, x0, xzr
umax x7, x7, x7
umax wzr, wzr, wzr
umax x0, x30, x30
umax xzr, x0, x1
umax wzr, w9, wzr
umax x1, x2, #0
umax w3, w4, #0
umax xzr, x2, #0
umax x3, xzr, #0
umax x1, x2, #1
umax w3, w4, #1
umax xzr, x2, #1
umax x3, xzr, #1
umax x1, x2, #127
umax w3, w4, #127
umax xzr, x2, #127
umax x3, xzr, #127
umax x1, x2, #128
umax w3, w4, #128
umax xzr, x2, #128
umax x3, xzr, #128
umax x1, x2, #255
umax w3, w4, #255
umax xzr, x2, #255
umax x3, xzr, #255
umax x1, x2, #127
umax w3, w4, #127
umax xzr, x2, #127
umax x3, xzr, #127
umax x1, x2, #128
umax w3, w4, #128
umax xzr, x2, #128
umax x3, xzr, #128
umax x1, x2, #255
umax w3, w4, #255
umax xzr, x2, #255
umax x3, xzr, #255
umax x1, x2, #0x10
umax w3, w4, #0x10
umax xzr, x2, #0x10
umax x3, xzr, #0x10
umin wzr, w9, wzr
umin x1, x30, xzr
umin x7, xzr, x7
umin x1, x1, x30
umin x1, x1, xzr
umin xzr, x0, x7
umin xzr, x0, x7
umin x0, x1, xzr
umin x1, xzr, x1
umin x7, xzr, x0
umin x1, x2, #0
umin w3, w4, #0
umin xzr, x2, #0
umin x3, xzr, #0
umin x1, x2, #1
umin w3, w4, #1
umin xzr, x2, #1
umin x3, xzr, #1
umin x1, x2, #127
umin w3, w4, #127
umin xzr, x2, #127
umin x3, xzr, #127
umin x1, x2, #128
umin w3, w4, #128
umin xzr, x2, #128
umin x3, xzr, #128
umin x1, x2, #255
umin w3, w4, #255
umin xzr, x2, #255
umin x3, xzr, #255
umin x1, x2, #127
umin w3, w4, #127
umin xzr, x2, #127
umin x3, xzr, #127
umin x1, x2, #128
umin w3, w4, #128
umin xzr, x2, #128
umin x3, xzr, #128
umin x1, x2, #255
umin w3, w4, #255
umin xzr, x2, #255
umin x3, xzr, #255
umin x1, x2, #0x10
umin w3, w4, #0x10
umin xzr, x2, #0x10
umin x3, xzr, #0x10
abs v0.4s, v1.4s
abs d0, d1
//## +cpa
addpt x2, x2, x15
addpt sp, x15, xzr
addpt x2, x15, x30
addpt x0, x15, x0
addpt sp, x2, x2
addpt x2, x30, x15
addpt x0, x2, x0
addpt x15, x30, x2
addpt sp, x15, x0
addpt x30, x2, x2
addpt x15, x30, x0
addpt x15, x15, x15
addpt x0, x15, x2
addpt x15, x2, x0
addpt x15, x30, x0
addpt x30, x15, xzr
addpt sp, x2, x2
addpt x15, x0, x2
addpt x30, x0, x15
addpt x15, sp, x2
addpt x0, x1, x2, lsl #0
addpt x0, x1, x2, lsl #1
addpt x0, x1, x2, lsl #2
addpt x0, x1, x2, lsl #3
addpt x0, x1, x2, lsl #4
addpt x0, x1, x2, lsl #5
addpt x0, x1, x2, lsl #6
addpt x0, x1, x2, lsl #7
subpt x15, sp, x30
subpt x0, sp, xzr
subpt x0, sp, xzr
subpt sp, x2, x0
subpt x0, x0, x2
subpt sp, x15, x0
subpt x30, x30, xzr
subpt x0, sp, x0
subpt x2, x30, x15
subpt x0, sp, xzr
subpt sp, x30, x15
subpt x0, x15, x2
subpt sp, x2, x2
subpt sp, sp, x30
subpt x30, x30, x0
subpt x30, sp, x15
subpt sp, x2, x0
subpt sp, x15, xzr
subpt x30, x0, x30
subpt x15, sp, x0
subpt x0, x1, x2, lsl #0
subpt x0, x1, x2, lsl #1
subpt x0, x1, x2, lsl #2
subpt x0, x1, x2, lsl #3
subpt x0, x1, x2, lsl #4
subpt x0, x1, x2, lsl #5
subpt x0, x1, x2, lsl #6
subpt x0, x1, x2, lsl #7
maddpt x15, x0, x30, x0
maddpt xzr, x30, x15, x30
maddpt x2, x2, x0, xzr
maddpt x15, x15, x2, xzr
maddpt x30, x30, x30, x0
maddpt x2, x30, x15, x30
maddpt x15, x15, x0, x30
maddpt x30, xzr, x15, x2
maddpt x30, xzr, xzr, x2
maddpt x30, x0, xzr, x2
maddpt x2, x30, x30, x15
maddpt xzr, x2, x30, x15
maddpt xzr, x2, x2, x0
msubpt x2, x15, xzr, x0
msubpt x15, x2, x15, x15
msubpt x0, x30, x15, xzr
msubpt x15, xzr, xzr, x2
msubpt xzr, x0, x0, xzr
msubpt x15, x30, x15, x15
msubpt xzr, x2, xzr, x2
msubpt x15, x0, x0, x2
msubpt x30, x15, x2, x30
//## +wfxt
wfet x0
wfet x1
wfet x7
wfet x30
wfet xzr
wfet x16
wfet x29
wfit x0
wfit x1
wfit x7
wfit x30
wfit xzr
wfit x16
wfit x29
//## -
chkfeat x16
//## -
rprfm pldkeep, x1, [x2]
rprfm pstkeep, x1, [x2]
rprfm pldstrm, x1, [x2]
rprfm pststrm, x1, [x2]
rprfm #0, x1, [x2]
rprfm #1, x1, [x2]
rprfm #2, x1, [x2]
rprfm #3, x1, [x2]
rprfm #4, x1, [x2]
rprfm #5, x1, [x2]
rprfm #7, x1, [x2]
rprfm #8, x1, [x2]
rprfm #9, x1, [x2]
rprfm #15, x1, [x2]
rprfm #16, x1, [x2]
rprfm #31, x1, [x2]
rprfm #32, x1, [x2]
rprfm #47, x1, [x2]
rprfm #63, x1, [x2]
rprfm 0, x1, [x2]
rprfm 5, x1, [x2]
rprfm 1+2, x1, [x2]
rprfm pldkeep, x0, [x3]
rprfm pldkeep, x1, [x3]
rprfm pldkeep, x7, [x3]
rprfm pldkeep, x30, [x3]
rprfm pldkeep, xzr, [x3]
rprfm #9, x2, [x3]
rprfm #9, x2, [sp]
//## +xs
dsb oshnxs
dsb nshnxs
dsb ishnxs
dsb synxs
dsb OSHNXS
dsb sy
dsb ish
dsb #0
dsb #1
dsb #2
dsb #3
dsb #4
dsb #5
dsb #6
dsb #7
dsb #8
dsb #9
dsb #10
dsb #11
dsb #12
dsb #13
dsb #14
dsb #15
dsb #16
dsb #20
dsb #24
dsb #28
//## -
dsb sy
dsb ish
dsb #0
dsb #1
dsb #2
dsb #3
dsb #4
dsb #5
dsb #6
dsb #7
dsb #8
dsb #9
dsb #10
dsb #11
dsb #12
dsb #13
dsb #14
dsb #15
//## +hbc
bc.eq .
bc.ne .
bc.cs .
bc.hs .
bc.cc .
bc.lo .
bc.mi .
bc.pl .
bc.vs .
bc.vc .
bc.hi .
bc.ls .
bc.ge .
bc.lt .
bc.gt .
bc.le .
bc.al .
bc.nv .
bc.EQ .
bc.ne .+4
bc.ne .-4
bc.ne .+8
bc.ne .+1048572
bc.ne .-1048576
bc.ne .+0x7fffc
bc.ne #8
bc.ne 8
bc.ne #-4
b.eq .
b.nv .
beq .
//## -
b.eq .
b.nv .
beq .
