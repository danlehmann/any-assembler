ldr x0, [x1, #32768]
ldr w0, [x1, #-257]
ldr w0, [x1, x2, lsl #3]
stnp d0, d1, [x2], #8
hint #128
msr id_aa64pfr0_el1, x0
tlbi vmalle1, x0
dc zva
msr pan, #2
msr uao, #1
msr dit, #2
msr ssbs, #2
msr tco,#2
msr allint, #2
