mul v0.4h, v1.4h, v2.h[7]
mul v0.8h, v1.8h, v2.h[0]
mul v0.2s, v1.2s, v2.s[3]
mul v0.4s, v1.4s, v2.s[2]
mul v0.4s, v1.4s, v31.s[3]
mla v0.4h, v1.4h, v2.h[7]
mla v0.8h, v1.8h, v2.h[0]
mla v0.2s, v1.2s, v2.s[3]
mla v0.4s, v1.4s, v2.s[2]
mla v0.4s, v1.4s, v31.s[3]
mls v0.4h, v1.4h, v2.h[7]
mls v0.8h, v1.8h, v2.h[0]
mls v0.2s, v1.2s, v2.s[3]
mls v0.4s, v1.4s, v2.s[2]
mls v0.4s, v1.4s, v31.s[3]
sqdmulh v0.4h, v1.4h, v2.h[7]
sqdmulh v0.8h, v1.8h, v2.h[0]
sqdmulh v0.2s, v1.2s, v2.s[3]
sqdmulh v0.4s, v1.4s, v2.s[2]
sqdmulh v0.4s, v1.4s, v31.s[3]
sqdmulh h0, h1, v2.h[3]
sqdmulh s0, s1, v2.s[3]
sqrdmulh v0.4h, v1.4h, v2.h[7]
sqrdmulh v0.8h, v1.8h, v2.h[0]
sqrdmulh v0.2s, v1.2s, v2.s[3]
sqrdmulh v0.4s, v1.4s, v2.s[2]
sqrdmulh v0.4s, v1.4s, v31.s[3]
sqrdmulh h0, h1, v2.h[3]
sqrdmulh s0, s1, v2.s[3]
sqrdmlah v0.4h, v1.4h, v2.h[7]
sqrdmlah v0.8h, v1.8h, v2.h[0]
sqrdmlah v0.2s, v1.2s, v2.s[3]
sqrdmlah v0.4s, v1.4s, v2.s[2]
sqrdmlah v0.4s, v1.4s, v31.s[3]
sqrdmlah h0, h1, v2.h[3]
sqrdmlah s0, s1, v2.s[3]
sqrdmlsh v0.4h, v1.4h, v2.h[7]
sqrdmlsh v0.8h, v1.8h, v2.h[0]
sqrdmlsh v0.2s, v1.2s, v2.s[3]
sqrdmlsh v0.4s, v1.4s, v2.s[2]
sqrdmlsh v0.4s, v1.4s, v31.s[3]
sqrdmlsh h0, h1, v2.h[3]
sqrdmlsh s0, s1, v2.s[3]
fmla v0.2s, v1.2s, v2.s[1]
fmla v0.4s, v1.4s, v2.s[3]
fmla v0.2d, v1.2d, v2.d[1]
fmla v0.4h, v1.4h, v2.h[7]
fmla v0.8h, v1.8h, v2.h[3]
fmla s0, s1, v2.s[3]
fmla d0, d1, v2.d[1]
fmla h0, h1, v2.h[7]
fmls v0.2s, v1.2s, v2.s[1]
fmls v0.4s, v1.4s, v2.s[3]
fmls v0.2d, v1.2d, v2.d[1]
fmls v0.4h, v1.4h, v2.h[7]
fmls v0.8h, v1.8h, v2.h[3]
fmls s0, s1, v2.s[3]
fmls d0, d1, v2.d[1]
fmls h0, h1, v2.h[7]
fmul v0.2s, v1.2s, v2.s[1]
fmul v0.4s, v1.4s, v2.s[3]
fmul v0.2d, v1.2d, v2.d[1]
fmul v0.4h, v1.4h, v2.h[7]
fmul v0.8h, v1.8h, v2.h[3]
fmul s0, s1, v2.s[3]
fmul d0, d1, v2.d[1]
fmul h0, h1, v2.h[7]
fmulx v0.2s, v1.2s, v2.s[1]
fmulx v0.4s, v1.4s, v2.s[3]
fmulx v0.2d, v1.2d, v2.d[1]
fmulx v0.4h, v1.4h, v2.h[7]
fmulx v0.8h, v1.8h, v2.h[3]
fmulx s0, s1, v2.s[3]
fmulx d0, d1, v2.d[1]
fmulx h0, h1, v2.h[7]
smlal v0.4s, v1.4h, v2.h[3]
smlal v0.2d, v1.2s, v2.s[3]
smlal2 v0.4s, v1.8h, v2.h[3]
smlal2 v0.2d, v1.4s, v2.s[3]
smlsl v0.4s, v1.4h, v2.h[3]
smlsl v0.2d, v1.2s, v2.s[3]
smlsl2 v0.4s, v1.8h, v2.h[3]
smlsl2 v0.2d, v1.4s, v2.s[3]
smull v0.4s, v1.4h, v2.h[3]
smull v0.2d, v1.2s, v2.s[3]
smull2 v0.4s, v1.8h, v2.h[3]
smull2 v0.2d, v1.4s, v2.s[3]
umlal v0.4s, v1.4h, v2.h[3]
umlal v0.2d, v1.2s, v2.s[3]
umlal2 v0.4s, v1.8h, v2.h[3]
umlal2 v0.2d, v1.4s, v2.s[3]
umlsl v0.4s, v1.4h, v2.h[3]
umlsl v0.2d, v1.2s, v2.s[3]
umlsl2 v0.4s, v1.8h, v2.h[3]
umlsl2 v0.2d, v1.4s, v2.s[3]
umull v0.4s, v1.4h, v2.h[3]
umull v0.2d, v1.2s, v2.s[3]
umull2 v0.4s, v1.8h, v2.h[3]
umull2 v0.2d, v1.4s, v2.s[3]
sqdmlal v0.4s, v1.4h, v2.h[3]
sqdmlal v0.2d, v1.2s, v2.s[3]
sqdmlal2 v0.4s, v1.8h, v2.h[3]
sqdmlal2 v0.2d, v1.4s, v2.s[3]
sqdmlal s0, h1, v2.h[3]
sqdmlal d0, s1, v2.s[3]
sqdmlsl v0.4s, v1.4h, v2.h[3]
sqdmlsl v0.2d, v1.2s, v2.s[3]
sqdmlsl2 v0.4s, v1.8h, v2.h[3]
sqdmlsl2 v0.2d, v1.4s, v2.s[3]
sqdmlsl s0, h1, v2.h[3]
sqdmlsl d0, s1, v2.s[3]
sqdmull v0.4s, v1.4h, v2.h[3]
sqdmull v0.2d, v1.2s, v2.s[3]
sqdmull2 v0.4s, v1.8h, v2.h[3]
sqdmull2 v0.2d, v1.4s, v2.s[3]
sqdmull s0, h1, v2.h[3]
sqdmull d0, s1, v2.s[3]
sshr v0.8b, v1.8b, #1
sshr v0.16b, v1.16b, #8
sshr v0.4h, v1.4h, #16
sshr v0.8h, v1.8h, #3
sshr v0.2s, v1.2s, #32
sshr v0.4s, v1.4s, #1
sshr v0.2d, v1.2d, #64
sshr d0, d1, #1
sshr d0, d1, #64
ssra v0.8b, v1.8b, #1
ssra v0.16b, v1.16b, #8
ssra v0.4h, v1.4h, #16
ssra v0.8h, v1.8h, #3
ssra v0.2s, v1.2s, #32
ssra v0.4s, v1.4s, #1
ssra v0.2d, v1.2d, #64
ssra d0, d1, #1
ssra d0, d1, #64
srshr v0.8b, v1.8b, #1
srshr v0.16b, v1.16b, #8
srshr v0.4h, v1.4h, #16
srshr v0.8h, v1.8h, #3
srshr v0.2s, v1.2s, #32
srshr v0.4s, v1.4s, #1
srshr v0.2d, v1.2d, #64
srshr d0, d1, #1
srshr d0, d1, #64
srsra v0.8b, v1.8b, #1
srsra v0.16b, v1.16b, #8
srsra v0.4h, v1.4h, #16
srsra v0.8h, v1.8h, #3
srsra v0.2s, v1.2s, #32
srsra v0.4s, v1.4s, #1
srsra v0.2d, v1.2d, #64
srsra d0, d1, #1
srsra d0, d1, #64
ushr v0.8b, v1.8b, #1
ushr v0.16b, v1.16b, #8
ushr v0.4h, v1.4h, #16
ushr v0.8h, v1.8h, #3
ushr v0.2s, v1.2s, #32
ushr v0.4s, v1.4s, #1
ushr v0.2d, v1.2d, #64
ushr d0, d1, #1
ushr d0, d1, #64
usra v0.8b, v1.8b, #1
usra v0.16b, v1.16b, #8
usra v0.4h, v1.4h, #16
usra v0.8h, v1.8h, #3
usra v0.2s, v1.2s, #32
usra v0.4s, v1.4s, #1
usra v0.2d, v1.2d, #64
usra d0, d1, #1
usra d0, d1, #64
urshr v0.8b, v1.8b, #1
urshr v0.16b, v1.16b, #8
urshr v0.4h, v1.4h, #16
urshr v0.8h, v1.8h, #3
urshr v0.2s, v1.2s, #32
urshr v0.4s, v1.4s, #1
urshr v0.2d, v1.2d, #64
urshr d0, d1, #1
urshr d0, d1, #64
ursra v0.8b, v1.8b, #1
ursra v0.16b, v1.16b, #8
ursra v0.4h, v1.4h, #16
ursra v0.8h, v1.8h, #3
ursra v0.2s, v1.2s, #32
ursra v0.4s, v1.4s, #1
ursra v0.2d, v1.2d, #64
ursra d0, d1, #1
ursra d0, d1, #64
sri v0.8b, v1.8b, #1
sri v0.16b, v1.16b, #8
sri v0.4h, v1.4h, #16
sri v0.8h, v1.8h, #3
sri v0.2s, v1.2s, #32
sri v0.4s, v1.4s, #1
sri v0.2d, v1.2d, #64
sri d0, d1, #1
sri d0, d1, #64
shl v0.8b, v1.8b, #0
shl v0.16b, v1.16b, #7
shl v0.4h, v1.4h, #15
shl v0.8h, v1.8h, #3
shl v0.2s, v1.2s, #31
shl v0.4s, v1.4s, #1
shl v0.2d, v1.2d, #63
shl d0, d1, #1
shl d0, d1, #63
sqshl v0.8b, v1.8b, #0
sqshl v0.16b, v1.16b, #7
sqshl v0.4h, v1.4h, #15
sqshl v0.8h, v1.8h, #3
sqshl v0.2s, v1.2s, #31
sqshl v0.4s, v1.4s, #1
sqshl v0.2d, v1.2d, #63
sqshl d0, d1, #1
sqshl d0, d1, #63
sqshl s0, s1, #1
sqshl b0, b1, #7
sqshl h0, h1, #3
sli v0.8b, v1.8b, #0
sli v0.16b, v1.16b, #7
sli v0.4h, v1.4h, #15
sli v0.8h, v1.8h, #3
sli v0.2s, v1.2s, #31
sli v0.4s, v1.4s, #1
sli v0.2d, v1.2d, #63
sli d0, d1, #1
sli d0, d1, #63
sqshlu v0.8b, v1.8b, #0
sqshlu v0.16b, v1.16b, #7
sqshlu v0.4h, v1.4h, #15
sqshlu v0.8h, v1.8h, #3
sqshlu v0.2s, v1.2s, #31
sqshlu v0.4s, v1.4s, #1
sqshlu v0.2d, v1.2d, #63
sqshlu d0, d1, #1
sqshlu d0, d1, #63
sqshlu s0, s1, #1
sqshlu b0, b1, #7
sqshlu h0, h1, #3
uqshl v0.8b, v1.8b, #0
uqshl v0.16b, v1.16b, #7
uqshl v0.4h, v1.4h, #15
uqshl v0.8h, v1.8h, #3
uqshl v0.2s, v1.2s, #31
uqshl v0.4s, v1.4s, #1
uqshl v0.2d, v1.2d, #63
uqshl d0, d1, #1
uqshl d0, d1, #63
uqshl s0, s1, #1
uqshl b0, b1, #7
uqshl h0, h1, #3
shrn v0.8b, v1.8h, #1
shrn v0.8b, v1.8h, #8
shrn v0.4h, v1.4s, #16
shrn v0.2s, v1.2d, #32
shrn2 v0.16b, v1.8h, #1
shrn2 v0.16b, v1.8h, #8
shrn2 v0.8h, v1.4s, #16
shrn2 v0.4s, v1.2d, #32
rshrn v0.8b, v1.8h, #1
rshrn v0.8b, v1.8h, #8
rshrn v0.4h, v1.4s, #16
rshrn v0.2s, v1.2d, #32
rshrn2 v0.16b, v1.8h, #1
rshrn2 v0.16b, v1.8h, #8
rshrn2 v0.8h, v1.4s, #16
rshrn2 v0.4s, v1.2d, #32
sqshrn v0.8b, v1.8h, #1
sqshrn v0.8b, v1.8h, #8
sqshrn v0.4h, v1.4s, #16
sqshrn v0.2s, v1.2d, #32
sqshrn2 v0.16b, v1.8h, #1
sqshrn2 v0.16b, v1.8h, #8
sqshrn2 v0.8h, v1.4s, #16
sqshrn2 v0.4s, v1.2d, #32
sqshrn b0, h1, #3
sqshrn h0, s1, #3
sqshrn s0, d1, #3
sqrshrn v0.8b, v1.8h, #1
sqrshrn v0.8b, v1.8h, #8
sqrshrn v0.4h, v1.4s, #16
sqrshrn v0.2s, v1.2d, #32
sqrshrn2 v0.16b, v1.8h, #1
sqrshrn2 v0.16b, v1.8h, #8
sqrshrn2 v0.8h, v1.4s, #16
sqrshrn2 v0.4s, v1.2d, #32
sqrshrn b0, h1, #3
sqrshrn h0, s1, #3
sqrshrn s0, d1, #3
sqshrun v0.8b, v1.8h, #1
sqshrun v0.8b, v1.8h, #8
sqshrun v0.4h, v1.4s, #16
sqshrun v0.2s, v1.2d, #32
sqshrun2 v0.16b, v1.8h, #1
sqshrun2 v0.16b, v1.8h, #8
sqshrun2 v0.8h, v1.4s, #16
sqshrun2 v0.4s, v1.2d, #32
sqshrun b0, h1, #3
sqshrun h0, s1, #3
sqshrun s0, d1, #3
sqrshrun v0.8b, v1.8h, #1
sqrshrun v0.8b, v1.8h, #8
sqrshrun v0.4h, v1.4s, #16
sqrshrun v0.2s, v1.2d, #32
sqrshrun2 v0.16b, v1.8h, #1
sqrshrun2 v0.16b, v1.8h, #8
sqrshrun2 v0.8h, v1.4s, #16
sqrshrun2 v0.4s, v1.2d, #32
sqrshrun b0, h1, #3
sqrshrun h0, s1, #3
sqrshrun s0, d1, #3
uqshrn v0.8b, v1.8h, #1
uqshrn v0.8b, v1.8h, #8
uqshrn v0.4h, v1.4s, #16
uqshrn v0.2s, v1.2d, #32
uqshrn2 v0.16b, v1.8h, #1
uqshrn2 v0.16b, v1.8h, #8
uqshrn2 v0.8h, v1.4s, #16
uqshrn2 v0.4s, v1.2d, #32
uqshrn b0, h1, #3
uqshrn h0, s1, #3
uqshrn s0, d1, #3
uqrshrn v0.8b, v1.8h, #1
uqrshrn v0.8b, v1.8h, #8
uqrshrn v0.4h, v1.4s, #16
uqrshrn v0.2s, v1.2d, #32
uqrshrn2 v0.16b, v1.8h, #1
uqrshrn2 v0.16b, v1.8h, #8
uqrshrn2 v0.8h, v1.4s, #16
uqrshrn2 v0.4s, v1.2d, #32
uqrshrn b0, h1, #3
uqrshrn h0, s1, #3
uqrshrn s0, d1, #3
sshll v0.8h, v1.8b, #0
sshll v0.8h, v1.8b, #7
sshll v0.4s, v1.4h, #15
sshll v0.2d, v1.2s, #31
sshll2 v0.8h, v1.16b, #0
sshll2 v0.8h, v1.16b, #7
sshll2 v0.4s, v1.8h, #15
sshll2 v0.2d, v1.4s, #31
ushll v0.8h, v1.8b, #0
ushll v0.8h, v1.8b, #7
ushll v0.4s, v1.4h, #15
ushll v0.2d, v1.2s, #31
ushll2 v0.8h, v1.16b, #0
ushll2 v0.8h, v1.16b, #7
ushll2 v0.4s, v1.8h, #15
ushll2 v0.2d, v1.4s, #31
sxtl v0.8h, v1.8b
sxtl v0.4s, v1.4h
sxtl v0.2d, v1.2s
uxtl v0.8h, v1.8b
uxtl v0.4s, v1.4h
uxtl v0.2d, v1.2s
sxtl2 v0.8h, v1.16b
sxtl2 v0.4s, v1.8h
sxtl2 v0.2d, v1.4s
uxtl2 v0.8h, v1.16b
uxtl2 v0.4s, v1.8h
uxtl2 v0.2d, v1.4s
scvtf v0.2s, v1.2s, #1
scvtf v0.4s, v1.4s, #32
scvtf v0.2d, v1.2d, #64
scvtf v0.4h, v1.4h, #16
scvtf v0.8h, v1.8h, #3
scvtf s0, s1, #3
scvtf d0, d1, #64
scvtf h0, h1, #3
ucvtf v0.2s, v1.2s, #1
ucvtf v0.4s, v1.4s, #32
ucvtf v0.2d, v1.2d, #64
ucvtf v0.4h, v1.4h, #16
ucvtf v0.8h, v1.8h, #3
ucvtf s0, s1, #3
ucvtf d0, d1, #64
ucvtf h0, h1, #3
fcvtzs v0.2s, v1.2s, #1
fcvtzs v0.4s, v1.4s, #32
fcvtzs v0.2d, v1.2d, #64
fcvtzs v0.4h, v1.4h, #16
fcvtzs v0.8h, v1.8h, #3
fcvtzs s0, s1, #3
fcvtzs d0, d1, #64
fcvtzs h0, h1, #3
fcvtzu v0.2s, v1.2s, #1
fcvtzu v0.4s, v1.4s, #32
fcvtzu v0.2d, v1.2d, #64
fcvtzu v0.4h, v1.4h, #16
fcvtzu v0.8h, v1.8h, #3
fcvtzu s0, s1, #3
fcvtzu d0, d1, #64
fcvtzu h0, h1, #3
saddl v0.8h, v1.8b, v2.8b
saddl v0.4s, v1.4h, v2.4h
saddl v0.2d, v1.2s, v2.2s
saddl2 v0.8h, v1.16b, v2.16b
saddl2 v0.4s, v1.8h, v2.8h
saddl2 v0.2d, v1.4s, v2.4s
saddw v0.8h, v1.8h, v2.8b
saddw v0.4s, v1.4s, v2.4h
saddw v0.2d, v1.2d, v2.2s
saddw2 v0.8h, v1.8h, v2.16b
saddw2 v0.4s, v1.4s, v2.8h
saddw2 v0.2d, v1.2d, v2.4s
ssubl v0.8h, v1.8b, v2.8b
ssubl v0.4s, v1.4h, v2.4h
ssubl v0.2d, v1.2s, v2.2s
ssubl2 v0.8h, v1.16b, v2.16b
ssubl2 v0.4s, v1.8h, v2.8h
ssubl2 v0.2d, v1.4s, v2.4s
ssubw v0.8h, v1.8h, v2.8b
ssubw v0.4s, v1.4s, v2.4h
ssubw v0.2d, v1.2d, v2.2s
ssubw2 v0.8h, v1.8h, v2.16b
ssubw2 v0.4s, v1.4s, v2.8h
ssubw2 v0.2d, v1.2d, v2.4s
addhn v0.8b, v1.8h, v2.8h
addhn v0.4h, v1.4s, v2.4s
addhn v0.2s, v1.2d, v2.2d
addhn2 v0.16b, v1.8h, v2.8h
addhn2 v0.8h, v1.4s, v2.4s
addhn2 v0.4s, v1.2d, v2.2d
sabal v0.8h, v1.8b, v2.8b
sabal v0.4s, v1.4h, v2.4h
sabal v0.2d, v1.2s, v2.2s
sabal2 v0.8h, v1.16b, v2.16b
sabal2 v0.4s, v1.8h, v2.8h
sabal2 v0.2d, v1.4s, v2.4s
subhn v0.8b, v1.8h, v2.8h
subhn v0.4h, v1.4s, v2.4s
subhn v0.2s, v1.2d, v2.2d
subhn2 v0.16b, v1.8h, v2.8h
subhn2 v0.8h, v1.4s, v2.4s
subhn2 v0.4s, v1.2d, v2.2d
sabdl v0.8h, v1.8b, v2.8b
sabdl v0.4s, v1.4h, v2.4h
sabdl v0.2d, v1.2s, v2.2s
sabdl2 v0.8h, v1.16b, v2.16b
sabdl2 v0.4s, v1.8h, v2.8h
sabdl2 v0.2d, v1.4s, v2.4s
smlal v0.8h, v1.8b, v2.8b
smlal v0.4s, v1.4h, v2.4h
smlal v0.2d, v1.2s, v2.2s
smlal2 v0.8h, v1.16b, v2.16b
smlal2 v0.4s, v1.8h, v2.8h
smlal2 v0.2d, v1.4s, v2.4s
sqdmlal v0.4s, v1.4h, v2.4h
sqdmlal v0.2d, v1.2s, v2.2s
sqdmlal2 v0.4s, v1.8h, v2.8h
sqdmlal2 v0.2d, v1.4s, v2.4s
sqdmlal s0, h1, h2
sqdmlal d0, s1, s2
smlsl v0.8h, v1.8b, v2.8b
smlsl v0.4s, v1.4h, v2.4h
smlsl v0.2d, v1.2s, v2.2s
smlsl2 v0.8h, v1.16b, v2.16b
smlsl2 v0.4s, v1.8h, v2.8h
smlsl2 v0.2d, v1.4s, v2.4s
sqdmlsl v0.4s, v1.4h, v2.4h
sqdmlsl v0.2d, v1.2s, v2.2s
sqdmlsl2 v0.4s, v1.8h, v2.8h
sqdmlsl2 v0.2d, v1.4s, v2.4s
sqdmlsl s0, h1, h2
sqdmlsl d0, s1, s2
smull v0.8h, v1.8b, v2.8b
smull v0.4s, v1.4h, v2.4h
smull v0.2d, v1.2s, v2.2s
smull2 v0.8h, v1.16b, v2.16b
smull2 v0.4s, v1.8h, v2.8h
smull2 v0.2d, v1.4s, v2.4s
sqdmull v0.4s, v1.4h, v2.4h
sqdmull v0.2d, v1.2s, v2.2s
sqdmull2 v0.4s, v1.8h, v2.8h
sqdmull2 v0.2d, v1.4s, v2.4s
sqdmull s0, h1, h2
sqdmull d0, s1, s2
pmull v0.8h, v1.8b, v2.8b
pmull v0.1q, v1.1d, v2.1d
pmull2 v0.8h, v1.16b, v2.16b
pmull2 v0.1q, v1.2d, v2.2d
uaddl v0.8h, v1.8b, v2.8b
uaddl v0.4s, v1.4h, v2.4h
uaddl v0.2d, v1.2s, v2.2s
uaddl2 v0.8h, v1.16b, v2.16b
uaddl2 v0.4s, v1.8h, v2.8h
uaddl2 v0.2d, v1.4s, v2.4s
uaddw v0.8h, v1.8h, v2.8b
uaddw v0.4s, v1.4s, v2.4h
uaddw v0.2d, v1.2d, v2.2s
uaddw2 v0.8h, v1.8h, v2.16b
uaddw2 v0.4s, v1.4s, v2.8h
uaddw2 v0.2d, v1.2d, v2.4s
usubl v0.8h, v1.8b, v2.8b
usubl v0.4s, v1.4h, v2.4h
usubl v0.2d, v1.2s, v2.2s
usubl2 v0.8h, v1.16b, v2.16b
usubl2 v0.4s, v1.8h, v2.8h
usubl2 v0.2d, v1.4s, v2.4s
usubw v0.8h, v1.8h, v2.8b
usubw v0.4s, v1.4s, v2.4h
usubw v0.2d, v1.2d, v2.2s
usubw2 v0.8h, v1.8h, v2.16b
usubw2 v0.4s, v1.4s, v2.8h
usubw2 v0.2d, v1.2d, v2.4s
raddhn v0.8b, v1.8h, v2.8h
raddhn v0.4h, v1.4s, v2.4s
raddhn v0.2s, v1.2d, v2.2d
raddhn2 v0.16b, v1.8h, v2.8h
raddhn2 v0.8h, v1.4s, v2.4s
raddhn2 v0.4s, v1.2d, v2.2d
uabal v0.8h, v1.8b, v2.8b
uabal v0.4s, v1.4h, v2.4h
uabal v0.2d, v1.2s, v2.2s
uabal2 v0.8h, v1.16b, v2.16b
uabal2 v0.4s, v1.8h, v2.8h
uabal2 v0.2d, v1.4s, v2.4s
rsubhn v0.8b, v1.8h, v2.8h
rsubhn v0.4h, v1.4s, v2.4s
rsubhn v0.2s, v1.2d, v2.2d
rsubhn2 v0.16b, v1.8h, v2.8h
rsubhn2 v0.8h, v1.4s, v2.4s
rsubhn2 v0.4s, v1.2d, v2.2d
uabdl v0.8h, v1.8b, v2.8b
uabdl v0.4s, v1.4h, v2.4h
uabdl v0.2d, v1.2s, v2.2s
uabdl2 v0.8h, v1.16b, v2.16b
uabdl2 v0.4s, v1.8h, v2.8h
uabdl2 v0.2d, v1.4s, v2.4s
umlal v0.8h, v1.8b, v2.8b
umlal v0.4s, v1.4h, v2.4h
umlal v0.2d, v1.2s, v2.2s
umlal2 v0.8h, v1.16b, v2.16b
umlal2 v0.4s, v1.8h, v2.8h
umlal2 v0.2d, v1.4s, v2.4s
umlsl v0.8h, v1.8b, v2.8b
umlsl v0.4s, v1.4h, v2.4h
umlsl v0.2d, v1.2s, v2.2s
umlsl2 v0.8h, v1.16b, v2.16b
umlsl2 v0.4s, v1.8h, v2.8h
umlsl2 v0.2d, v1.4s, v2.4s
umull v0.8h, v1.8b, v2.8b
umull v0.4s, v1.4h, v2.4h
umull v0.2d, v1.2s, v2.2s
umull2 v0.8h, v1.16b, v2.16b
umull2 v0.4s, v1.8h, v2.8h
umull2 v0.2d, v1.4s, v2.4s
xtn v0.8b, v1.8h
xtn v0.4h, v1.4s
xtn v0.2s, v1.2d
xtn2 v0.16b, v1.8h
xtn2 v0.8h, v1.4s
xtn2 v0.4s, v1.2d
sqxtn v0.8b, v1.8h
sqxtn v0.4h, v1.4s
sqxtn v0.2s, v1.2d
sqxtn2 v0.16b, v1.8h
sqxtn2 v0.8h, v1.4s
sqxtn2 v0.4s, v1.2d
uqxtn v0.8b, v1.8h
uqxtn v0.4h, v1.4s
uqxtn v0.2s, v1.2d
uqxtn2 v0.16b, v1.8h
uqxtn2 v0.8h, v1.4s
uqxtn2 v0.4s, v1.2d
sqxtun v0.8b, v1.8h
sqxtun v0.4h, v1.4s
sqxtun v0.2s, v1.2d
sqxtun2 v0.16b, v1.8h
sqxtun2 v0.8h, v1.4s
sqxtun2 v0.4s, v1.2d
fcvtn v0.4h, v1.4s
fcvtn v0.2s, v1.2d
fcvtn2 v0.8h, v1.4s
fcvtn2 v0.4s, v1.2d
fcvtxn v0.2s, v1.2d
fcvtxn2 v0.4s, v1.2d
fcvtl v0.4s, v1.4h
fcvtl v0.2d, v1.2s
fcvtl2 v0.4s, v1.8h
fcvtl2 v0.2d, v1.4s
shll v0.8h, v1.8b, #8
shll v0.4s, v1.4h, #16
shll v0.2d, v1.2s, #32
shll2 v0.8h, v1.16b, #8
shll2 v0.4s, v1.8h, #16
shll2 v0.2d, v1.4s, #32
saddlp v0.4h, v1.8b
saddlp v0.8h, v1.16b
saddlp v0.2s, v1.4h
saddlp v0.4s, v1.8h
saddlp v0.1d, v1.2s
saddlp v0.2d, v1.4s
uaddlp v0.4h, v1.8b
uaddlp v0.8h, v1.16b
uaddlp v0.2s, v1.4h
uaddlp v0.4s, v1.8h
uaddlp v0.1d, v1.2s
uaddlp v0.2d, v1.4s
sadalp v0.4h, v1.8b
sadalp v0.8h, v1.16b
sadalp v0.2s, v1.4h
sadalp v0.4s, v1.8h
sadalp v0.1d, v1.2s
sadalp v0.2d, v1.4s
uadalp v0.4h, v1.8b
uadalp v0.8h, v1.16b
uadalp v0.2s, v1.4h
uadalp v0.4s, v1.8h
uadalp v0.1d, v1.2s
uadalp v0.2d, v1.4s
sqxtn b0, h1
sqxtn h0, s1
sqxtn s0, d1
uqxtn b0, h1
sqxtun s0, d1
fcvtxn s0, d1
movi v0.2s, #0xab
movi v0.2s, #0xab, lsl #0
movi v0.2s, #0xab, lsl #8
movi v0.2s, #0xab, lsl #16
movi v0.2s, #0xab, lsl #24
movi v0.2s, #0xab, msl #8
movi v0.2s, #0xab, msl #16
movi v0.4s, #0xab
movi v0.4s, #0xab, lsl #0
movi v0.4s, #0xab, lsl #8
movi v0.4s, #0xab, lsl #16
movi v0.4s, #0xab, lsl #24
movi v0.4s, #0xab, msl #8
movi v0.4s, #0xab, msl #16
movi v0.4h, #255
movi v0.4h, #255, lsl #0
movi v0.4h, #255, lsl #8
movi v0.8h, #255
movi v0.8h, #255, lsl #0
movi v0.8h, #255, lsl #8
movi v0.8b, #1
movi v0.16b, #255
mvni v0.2s, #0xab
mvni v0.2s, #0xab, lsl #0
mvni v0.2s, #0xab, lsl #8
mvni v0.2s, #0xab, lsl #16
mvni v0.2s, #0xab, lsl #24
mvni v0.2s, #0xab, msl #8
mvni v0.2s, #0xab, msl #16
mvni v0.4s, #0xab
mvni v0.4s, #0xab, lsl #0
mvni v0.4s, #0xab, lsl #8
mvni v0.4s, #0xab, lsl #16
mvni v0.4s, #0xab, lsl #24
mvni v0.4s, #0xab, msl #8
mvni v0.4s, #0xab, msl #16
mvni v0.4h, #255
mvni v0.4h, #255, lsl #0
mvni v0.4h, #255, lsl #8
mvni v0.8h, #255
mvni v0.8h, #255, lsl #0
mvni v0.8h, #255, lsl #8
movi v0.2d, #0xff00ff00ff00ff00
movi d0, #0xff
movi d0, #0xffffffffffffffff
movi d0, #0xff00ff0000ff00ff
orr v0.2s, #0x12
orr v0.2s, #0x12, lsl #0
orr v0.2s, #0x12, lsl #8
orr v0.2s, #0x12, lsl #16
orr v0.2s, #0x12, lsl #24
orr v0.4s, #0x12
orr v0.4s, #0x12, lsl #0
orr v0.4s, #0x12, lsl #8
orr v0.4s, #0x12, lsl #16
orr v0.4s, #0x12, lsl #24
orr v0.4h, #0x12
orr v0.4h, #0x12, lsl #0
orr v0.4h, #0x12, lsl #8
orr v0.8h, #0x12
orr v0.8h, #0x12, lsl #0
orr v0.8h, #0x12, lsl #8
bic v0.2s, #0x12
bic v0.2s, #0x12, lsl #0
bic v0.2s, #0x12, lsl #8
bic v0.2s, #0x12, lsl #16
bic v0.2s, #0x12, lsl #24
bic v0.4s, #0x12
bic v0.4s, #0x12, lsl #0
bic v0.4s, #0x12, lsl #8
bic v0.4s, #0x12, lsl #16
bic v0.4s, #0x12, lsl #24
bic v0.4h, #0x12
bic v0.4h, #0x12, lsl #0
bic v0.4h, #0x12, lsl #8
bic v0.8h, #0x12
bic v0.8h, #0x12, lsl #0
bic v0.8h, #0x12, lsl #8
fmov v0.2s, #1.0
fmov v0.2s, #-0.5
fmov v0.2s, #31.0
fmov v0.2s, #0.125
fmov v0.2s, #2
fmov v0.2s, #-1.9375
fmov v0.4s, #1.0
fmov v0.4s, #-0.5
fmov v0.4s, #31.0
fmov v0.4s, #0.125
fmov v0.4s, #2
fmov v0.4s, #-1.9375
fmov v0.2d, #1.0
fmov v0.2d, #-0.5
fmov v0.2d, #31.0
fmov v0.2d, #0.125
fmov v0.2d, #2
fmov v0.2d, #-1.9375
fmov v0.4h, #1.0
fmov v0.4h, #-0.5
fmov v0.4h, #31.0
fmov v0.4h, #0.125
fmov v0.4h, #2
fmov v0.4h, #-1.9375
fmov v0.8h, #1.0
fmov v0.8h, #-0.5
fmov v0.8h, #31.0
fmov v0.8h, #0.125
fmov v0.8h, #2
fmov v0.8h, #-1.9375
