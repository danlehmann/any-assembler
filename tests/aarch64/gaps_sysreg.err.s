//## -
msr amcntenclr0_el0, x0
msr amcntenclr1_el0, x0
mrs x0, amcntenclr1_el0
mrs x0, amevcntr110_el0
msr amevcntr03_el0, x0
msr amevcntr16_el0, x0
//## -
mrs x0, amevcntvoff08_el2
msr amevcntvoff16_el2, x0
msr amevcntvoff015_el2, x0
mrs x0, amevcntvoff15_el2
mrs x0, amevcntvoff11_el2
mrs x0, amevcntvoff05_el2
//## -
mrs x0, brbinf14_el1
mrs x0, brbsrc20_el1
mrs x0, brbtgt22_el1
mrs x0, brbsrcinj_el1
mrs x0, brbtgt30_el1
mrs x0, brbtgtinj_el1
//## -
mrs x0, ccsidr2_el1
//## -
mrs x0, dit
msr dit, x0
//## -
mrs x0, cntpctss_el0
mrs x0, cntvctss_el0
mrs x0, cntscale_el2
msr cntscale_el2, x0
mrs x0, cntiscale_el2
msr cntiscale_el2, x0
//## -
mrs x0, hfgrtr_el2
msr hfgrtr_el2, x0
mrs x0, hfgwtr_el2
msr hfgwtr_el2, x0
mrs x0, hfgitr_el2
msr hfgitr_el2, x0
//## -
mrs x0, trciteedcr
msr trciteedcr, x0
mrs x0, trcitecr_el1
msr trcitecr_el1, x0
mrs x0, trcitecr_el2
msr trcitecr_el2, x0
//## -
mrs x0, lorsa_el1
msr lorsa_el1, x0
mrs x0, lorea_el1
msr lorea_el1, x0
mrs x0, lorn_el1
msr lorn_el1, x0
//## -
mrs x0, accdata_el1
msr accdata_el1, x0
//## -
mrs x0, mecid_p0_el2
msr mecid_p0_el2, x0
mrs x0, mecid_a0_el2
msr mecid_a0_el2, x0
mrs x0, mecid_p1_el2
msr mecid_p1_el2, x0
//## -
mrs x0, mpamsm_el1
msr mpamsm_el1, x0
//## -
mrs x0, rgsr_el1
msr rgsr_el1, x0
mrs x0, gcr_el1
msr gcr_el1, x0
mrs x0, tfsr_el1
msr tfsr_el1, x0
//## -
mrs x0, allint
msr allint, x0
mrs x0, icc_nmiar1_el1
//## -
mrs x0, vncr_el2
msr vncr_el2, x0
//## -
mrs x0, pan
msr pan, x0
//## -
mrs x0, apiakeylo_el1
msr apiakeylo_el1, x0
mrs x0, apiakeyhi_el1
msr apiakeyhi_el1, x0
mrs x0, apibkeylo_el1
msr apibkeylo_el1, x0
//## -
mrs x0, rndr
mrs x0, rndrrs
//## -
mrs x0, erridr_el1
mrs x0, errselr_el1
msr errselr_el1, x0
mrs x0, erxfr_el1
mrs x0, erxctlr_el1
msr erxctlr_el1, x0
//## -
mrs x0, erxgsr_el1
//## -
mrs x0, gptbr_el3
msr gptbr_el3, x0
mrs x0, gpccr_el3
msr gpccr_el3, x0
//## -
mrs x0, sder32_el2
msr sder32_el2, x0
mrs x0, vstcr_el2
msr vstcr_el2, x0
mrs x0, cnthvs_tval_el2
msr cnthvs_tval_el2, x0
//## -
mrs x0, id_aa64smfr0_el1
mrs x0, smpri_el1
msr smpri_el1, x0
mrs x0, smcr_el1
msr smcr_el1, x0
mrs x0, smidr_el1
//## -
mrs x0, pmscr_el1
msr pmscr_el1, x0
mrs x0, pmsicr_el1
msr pmsicr_el1, x0
mrs x0, pmsirr_el1
msr pmsirr_el1, x0
//## -
mrs x0, pmsnevfr_el1
msr pmsnevfr_el1, x0
//## -
mrs x0, id_pfr2_el1
mrs x0, scxtnum_el1
msr scxtnum_el1, x0
mrs x0, scxtnum_el0
msr scxtnum_el0, x0
mrs x0, scxtnum_el2
//## -
mrs x0, ssbs
msr ssbs, x0
//## -
mrs x0, id_aa64zfr0_el1
mrs x0, zcr_el1
msr zcr_el1, x0
mrs x0, zcr_el2
msr zcr_el2, x0
mrs x0, zcr_el12
//## -
mrs x0, rcwsmask_el1
msr rcwsmask_el1, x0
mrs x0, rcwmask_el1
msr rcwmask_el1, x0
//## -
mrs x0, trfcr_el1
msr trfcr_el1, x0
mrs x0, trfcr_el2
msr trfcr_el2, x0
mrs x0, trfcr_el12
msr trfcr_el12, x0
//## -
mrs x0, uao
msr uao, x0
//## -
mrs x0, id_isar6_el1
//## -
mrs x0, vsttbr_el2
msr vsttbr_el2, x0
//## -
msr prbar14_el2, x0
mrs x0, prbar7_el1
mrs x0, prlar15_el1
mrs x0, prbar14_el1
msr prlar11_el1, x0
msr prbar2_el1, x0
//## -
mrs x0, cnthv_tval_el2
mrs x0, ttbr1_el2
mrs x0, afsr0_el12
msr cntkctl_el12, x0
mrs x0, cntp_tval_el02
msr cnthv_cval_el2, x0
//## -
mrs x0, contextidr_el2
msr contextidr_el2, x0
