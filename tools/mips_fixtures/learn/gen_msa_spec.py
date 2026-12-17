#!/usr/bin/env python3
"""Print the MSA instruction list (`mnemonic sig [caps]`) for learn.py."""
DF = {'b': 0, 'h': 1, 'w': 2, 'd': 3}
BITW = {'b': 3, 'h': 4, 'w': 5, 'd': 6}
LANE = {'b': 4, 'h': 3, 'w': 2, 'd': 1}
out = []
def fam(names, dfs, sig, caps=''):
    for n in names:
        for d in dfs:
            out.append(f'{n}.{d} {sig}' + (f' {caps}' if caps else ''))
BHWD = 'bhwd'
fam('add_a adds_a adds_s adds_u addv ave_s ave_u aver_s aver_u bclr binsl binsr bneg bset ceq clt_s clt_u '
    'cle_s cle_u div_s div_u dotp_s dotp_u dpadd_s dpadd_u dpsub_s dpsub_u hadd_s hadd_u hsub_s hsub_u '
    'ilvev ilvl ilvod ilvr max_a max_s max_u min_a min_s min_u mod_s mod_u maddv msubv mulv pckev pckod '
    'sll sra srar srl srlr subs_s subs_u subsus_u subsuu_s subv vshf asub_s asub_u'.split(), BHWD, 'w,w,w')
fam('madd_q maddr_q msub_q msubr_q mul_q mulr_q fexdo ftq'.split(), 'hw', 'w,w,w')
fam('fadd fsub fmul fdiv fmadd fmsub fmax fmax_a fmin fmin_a fceq fcle fclt fcne fcor fcueq fcule fcult '
    'fcun fcune fsaf fseq fsle fslt fsne fsor fsueq fsule fsult fsun fsune fexp2'.split(), 'wd', 'w,w,w')
fam('nloc nlzc pcnt'.split(), BHWD, 'w,w')
fam(['fill'], 'bhw', 'w,g'); fam(['fill'], 'd', 'w,g', '3')
fam('fclass flog2 frint frcp frsqrt fsqrt ffint_s ffint_u ftint_s ftint_u ftrunc_s ftrunc_u ffql ffqr fexupl fexupr'.split(), 'wd', 'w,w')
for d in BHWD:
    fam('bclri binsli binsri bnegi bseti sat_s sat_u slli srai srari srli srlri'.split(), d, f'w,w,u{BITW[d]}' )
    fam('addvi clei_u clti_u maxi_u mini_u subvi'.split(), d, 'w,w,u5')
    fam('ceqi clei_s clti_s maxi_s mini_s'.split(), d, 'w,w,s5')
    fam(['ldi'], d, 'w,s10')
    fam(['ld', 'st'], d, 'w,m')
    fam(['splat'], d, 'w,r'); fam(['sld'], d, 'w,r')
    fam(['splati'], d, f'w,l{LANE[d]}'); fam(['sldi'], d, f'w,l{LANE[d]}')
    fam(['insve'], d, f'l{LANE[d]},l0')
    fam(['copy_s'], d, f'g,l{LANE[d]}', '3' if d == 'd' else '')
    fam(['copy_u'], d, f'g,l{LANE[d]}', '3' if d == 'w' else '')
    fam(['insert'], d, f'l{LANE[d]},g', '3' if d == 'd' else '')
for n in 'andi nori ori xori bmnzi bmzi bseli'.split():
    out.append(f'{n}.b w,w,u8')
fam(['shf'], 'bhw', 'w,w,u8')
for n in 'and nor or xor bmnz bmz bsel'.split():
    out.append(f'{n}.v w,w,w')
out.append('move.v w,w')
out.append('ctcmsa k,g'); out.append('cfcmsa g,k')
print('\n'.join(out))
