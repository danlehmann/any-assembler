fmov s0, s1
fmov d0, d1
fmov h0, h1
fmov s0, #1.0
fmov d0, #-1.5
fmov d0, #31.0
fmov d0, #0.125
fmov d0, #0.0
fmov s0, #0.0
fmov h0, #0.0
fmov h0, #2.0
fmov d0, 2
fmov d0, #3
fmov w0, s1
fmov s1, w0
fmov x0, d1
fmov d1, x0
fmov w0, h1
fmov x0, h1
fmov h0, w1
fmov h0, x1
fmov x0, v1.d[1]
fmov v1.d[1], x0
fabs d0, d1
fneg s0, s1
fsqrt h0, h1
frintn d0, d1
frintp s0, s1
frintm d0, d1
frintz d0, d1
frinta d0, d1
frintx d0, d1
frinti d0, d1
fcvt d0, s1
fcvt s0, d1
fcvt h0, s1
fcvt s0, h1
fcvt d0, h1
fcvt h0, d1
fadd s0, s1, s2
fadd d0, d1, d2
fadd h0, h1, h2
fsub d0, d1, d2
fmul d0, d1, d2
fdiv d0, d1, d2
fmax d0, d1, d2
fmin d0, d1, d2
fmaxnm d0, d1, d2
fminnm d0, d1, d2
fnmul d0, d1, d2
fmadd d0, d1, d2, d3
fmsub s0, s1, s2, s3
fnmadd d0, d1, d2, d3
fnmsub h0, h1, h2, h3
fcmp d0, d1
fcmp s0, #0.0
fcmp h0, h1
fcmpe d0, d1
fcmpe s0, #0.0
fccmp d0, d1, #5, eq
fccmpe s0, s1, #0, ne
fcsel d0, d1, d2, lt
fcsel h0, h1, h2, al
fcvtns w0, s1
fcvtnu x0, d1
fcvtms w0, d1
fcvtmu x0, s1
fcvtas w0, h1
fcvtau x0, h1
fcvtps w0, s1
fcvtpu x0, d1
fcvtzs w0, s1
fcvtzu x0, d1
fcvtzs w0, s1, #1
fcvtzs w0, s1, #32
fcvtzs x0, d1, #64
fcvtzu x0, d1, #3
scvtf s0, w1
scvtf d0, x1
ucvtf h0, w1
ucvtf d0, x1
scvtf d0, x1, #3
ucvtf s0, w1, #32
fjcvtzs w0, d1
frint32z s0, s1
frint64x d0, d1
