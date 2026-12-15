irg x0, x1
irg x0, x1, x2
irg sp, x1
irg x0, sp, xzr
gmi x0, x1, x2
gmi x0, sp, xzr
addg x0, x1, #16, #1
addg sp, sp, #1008, #15
addg x0, x1, #0, #0
subg x0, x1, #16, #1
subg sp, sp, #0, #3
subp x0, x1, x2
subps x0, x1, x2
subp x0, sp, sp
subps xzr, x1, sp
cmpp x1, x2
cmpp sp, x2
stg x0, [x1]
stg x0, [x1, #16]
stg sp, [sp, #-16]
stg x0, [x1, #4080]
stg x0, [x1, #-4096]
stg x0, [x1, #16]!
stg x0, [x1], #16
stg x0, [x1, #-16]!
stzg x0, [x1, #32]
stzg x0, [x1], #-32
stzg x0, [x1, #32]!
st2g x0, [x1, #32]
st2g x0, [x1], #32
st2g x0, [x1, #32]!
stz2g x0, [x1, #32]
stz2g x0, [x1], #32
stz2g x0, [x1, #32]!
ldg x0, [x1]
ldg x0, [x1, #16]
ldg x0, [x1, #-4096]
ldg x0, [x1, #4080]
stgp x0, x1, [x2]
stgp x0, x1, [x2, #16]
stgp x0, x1, [x2, #-1024]
stgp x0, x1, [x2, #1008]
stgp x0, x1, [x2], #16
stgp x0, x1, [x2, #16]!
stgp x0, x1, [sp, #16]
ldgm x0, [x1]
stgm x0, [x1]
stzgm x0, [x1]
ldgm x0, [sp]
ldapur w0, [x1]
ldapur x0, [x1, #-256]
ldapur x0, [x1, #255]
ldapurb w0, [x1, #1]
ldapurh w0, [x1, #2]
ldapursb w0, [x1, #3]
ldapursb x0, [x1, #3]
ldapursh w0, [x1, #3]
ldapursh x0, [x1, #3]
ldapursw x0, [x1, #3]
stlur w0, [x1]
stlur x0, [x1, #-8]
stlurb w0, [x1, #5]
stlurh w0, [x1, #5]
ldapur x0, [sp, #8]
