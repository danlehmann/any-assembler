add x0, x1, x2
add w0, w1, w2, lsl #3
add x0, x1, #4095
add x0, x1, #4096
add x0, x1, #-1
add x0, sp, #16
add sp, sp, #16
add x0, x1, w2, uxtw #2
add x0, x1, w2, sxtw
add x0, x1, x2, sxtx #1
add x0, sp, x1
add sp, x1, x2, lsl #3
adds x0, x1, #5
subs w0, w1, w2, asr #5
sub x0, x1, #1, lsl #12
cmp x0, #5
cmp w0, w1
cmp sp, x1
cmp x0, #-1
cmn x0, #-1
cmn w1, w2, lsl #3
neg x0, x1
negs w0, w1, lsl #2
and x0, x1, #0xff
and w0, w1, #0xf0f0f0f0
orr x0, x1, #0x5555555555555555
eor x0, x1, #0x8000000000000000
ands x0, x1, #1
tst x0, #0xff
tst w0, w1
bic x0, x1, #0xff
orn x0, x1, #0xff
and x0, x1, x2, ror #3
bic x0, x1, x2
orn w0, w1, w2, lsl #4
eon x0, x1, x2
bics x0, x1, x2
mvn x0, x1
mvn w0, w1, lsl #2
mov x0, x1
mov w0, w1
mov x0, sp
mov sp, x0
mov w0, wsp
mov x0, #0
mov x0, #1
mov x0, #-1
mov x0, #0xffff0000
mov x0, #0x10000
mov x0, #0x123400000000
mov w0, #0xffff0000
mov w0, #-2
mov x0, #0xffffffffffff0000
mov x0, #0x5555555555555555
mov w0, #0x55555555
mov sp, #0xff
movz x0, #1
movz x0, #1, lsl #16
movz w0, #1, lsl #16
movk x0, #0xffff, lsl #48
movn x0, #5, lsl #32
movn w0, #1
sbfm x0, x1, #3, #5
ubfm w0, w1, #3, #5
bfm x0, x1, #3, #5
sbfx x0, x1, #3, #5
ubfx w0, w1, #3, #5
bfxil x0, x1, #3, #5
sbfiz x0, x1, #3, #5
ubfiz w0, w1, #3, #5
bfi x0, x1, #3, #5
bfc x0, #3, #5
bfc w0, #3, #5
lsl x0, x1, #3
lsl w0, w1, #3
lsr x0, x1, #63
asr w0, w1, #31
ror x0, x1, #5
ror w0, w1, #5
lsl x0, x1, x2
lsr w0, w1, w2
asr x0, x1, x2
ror x0, x1, x2
sxtb w0, w1
sxtb x0, w1
sxth x0, w1
sxtw x0, w1
uxtb w0, w1
uxth w0, w1
extr x0, x1, x2, #7
extr w0, w1, w2, #7
csel x0, x1, x2, eq
csinc w0, w1, w2, ne
csinv x0, x1, x2, hs
csneg x0, x1, x2, lo
cset x0, eq
cset w0, hi
csetm x0, ne
cinc x0, x1, ls
cinv w0, w1, ge
cneg x0, x1, lt
ccmp x0, x1, #5, eq
ccmp w0, #3, #0, ne
ccmn x0, #31, #15, gt
ccmn w0, w1, #1, al
adc x0, x1, x2
adcs w0, w1, w2
sbc x0, x1, x2
sbcs w0, w1, w2
ngc x0, x1
ngcs w0, w1
udiv x0, x1, x2
sdiv w0, w1, w2
rbit x0, x1
rbit w0, w1
rev16 x0, x1
rev w0, w1
rev x0, x1
rev32 x0, x1
rev64 x0, x1
clz x0, x1
cls w0, w1
madd x0, x1, x2, x3
msub w0, w1, w2, w3
mul x0, x1, x2
mneg w0, w1, w2
smaddl x0, w1, w2, x3
smsubl x0, w1, w2, x3
umaddl x0, w1, w2, x3
umsubl x0, w1, w2, x3
smull x0, w1, w2
smnegl x0, w1, w2
umull x0, w1, w2
umnegl x0, w1, w2
smulh x0, x1, x2
umulh x0, x1, x2
ret
ret x1
br x3
blr x5
eret
drps
b .+8
b .-4
bl .+0x1000
b #8
b.eq .+8
b.ne .-8
b.hs .+16
b.al .+4
b.nv .+4
cbz x0, .+8
cbnz w1, .-8
tbz w0, #3, .+8
tbnz x0, #40, .+8
tbz x0, #3, .+12
br x0
blr x30
adr x0, .+8
adr x1, #-4
adr x0, .+0xfffff
adrp x0, #4096
adrp x0, #0x1000000
ldr x0, [x1]
ldr x0, [x1, #8]
ldr x0, [x1, #32760]
ldr x0, [x1, #4]
ldr x0, [x1, #-8]
ldr w0, [sp, #4]
ldr x0, [x1, #8]!
ldr x0, [x1, #-8]!
ldr x0, [x1], #8
ldr x0, [x1], #-256
ldr x0, [x1, x2]
ldr x0, [x1, x2, lsl #3]
ldr x0, [x1, w2, uxtw]
ldr x0, [x1, w2, sxtw #3]
ldr x0, [x1, x2, sxtx]
ldr w0, [x1, x2, lsl #2]
ldr x0, .+8
ldr w0, .-4
ldr b0, [x1]
ldr h0, [x1, #2]
ldr s0, [x1, #4]
ldr d0, [x1, #8]
ldr q0, [x1, #16]
ldr q0, [x1, x2, lsl #4]
ldr d0, .+8
ldr q0, .+8
ldr s0, [x1], #4
str q0, [x1, #16]!
strb w0, [x1, #1]
strb w0, [x1, x2]
strb w0, [x1, x2, lsl #0]
strh w0, [x1, #2]
strh w0, [x1, x2, lsl #1]
ldrb w0, [x1], #1
ldrh w0, [x1, #-2]
ldrsb w0, [x1]
ldrsb x0, [x1, #3]
ldrsh w0, [x1, #2]
ldrsh x0, [x1, x2, lsl #1]
ldrsw x0, [x1, #4]
ldrsw x0, .+8
ldrsw x0, [x1, x2, lsl #2]
ldur x0, [x1, #-8]
ldur w0, [x1, #3]
stur q0, [x1, #-1]
ldurb w0, [x1, #-1]
ldursh x0, [x1, #5]
ldursw x0, [x1, #5]
sturh w0, [x1]
ldtr x0, [x1, #-8]
sttr w0, [x1]
ldtrb w0, [x1, #5]
ldtrsb x0, [x1, #5]
ldtrsw x0, [x1, #5]
prfm pldl1keep, [x0]
prfm pstl3strm, [x0, #8]
prfm #31, [x0, x1]
prfm plil2keep, .+8
prfum pldl1keep, [x0, #-1]
ldp x0, x1, [x2]
ldp x0, x1, [x2, #16]
ldp x0, x1, [x2, #-16]!
ldp x0, x1, [x2], #504
ldp w0, w1, [x2, #4]
stp w0, w1, [x2, #-256]!
stp x29, x30, [sp, #-16]!
ldp s0, s1, [x2, #8]
ldp d0, d1, [x2, #-8]
stp q0, q1, [x2, #16]!
ldpsw x0, x1, [x2, #8]
ldnp x0, x1, [x2, #8]
stnp q0, q1, [x2]
ldxr x0, [x1]
ldxr w0, [x1]
ldaxr x0, [x1, #0]
stxr w0, x1, [x2]
stlxr w0, w1, [x2]
ldxrb w0, [x1]
ldaxrh w0, [x1]
stxrb w0, w1, [x2]
stlxrh w0, w1, [x2]
ldxp x0, x1, [x2]
ldaxp w0, w1, [x2]
stxp w0, x1, x2, [x3]
stlxp w0, w1, w2, [x3]
ldar x0, [x1]
ldarb w0, [x1]
ldarh w0, [x1]
stlr x0, [x1]
stlrb w0, [x1]
stlrh w0, [x1]
ldr x0, [x1, #1]!
nop
yield
wfe
wfi
sev
sevl
hint #5
hint #127
csdb
dgh
bti
bti c
bti j
bti jc
paciasp
autiasp
pacibsp
xpaclri
clrex
clrex #3
dmb ish
dmb sy
dmb #5
dmb ld
dsb oshst
dsb #15
isb
isb sy
isb #3
svc #0
svc #65535
hvc #1
smc #2
brk #0x1234
hlt #5
dcps1
dcps2 #4
mrs x0, nzcv
mrs x1, tpidr_el0
msr tpidr_el0, x1
mrs x0, midr_el1
mrs x0, currentel
msr daifset, #3
msr daifclr, #15
msr spsel, #1
msr spsel, #2
mrs x0, s3_0_c1_c2_3
msr s3_3_c15_c2_1, x0
mrs x0, sctlr_el1
msr ttbr0_el1, x0
mrs x0, id_aa64pfr0_el1
sys #0, c7, c5, #0
sys #3, c7, c11, #1, x5
sysl x0, #1, c2, c3, #4
dc zva, x0
dc civac, x1
dc cvau, x2
dc ivac, x0
ic iallu
ic ialluis
ic ivau, x0
at s1e1r, x0
tlbi vmalle1is
tlbi vae1, x0
tlbi alle2
msr spsel, #15
msr daifset, #15
