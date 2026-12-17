//! System, virtualisation and small ISA-extension instructions: far-pointer loads, VMX/SVM,
//! SSE4a, CET extras, WAITPKG, UINTR, Key Locker, PTWRITE, USER_MSR and friends.
//!
//! Hand-written in the DSL of `table.rs`; the lines are checked against `llc` by the corpora of
//! `tests/x86_64_gaps_reference.rs` (`tests/x86_gaps/`).  Instructions LLVM does not gate on a
//! feature have no `@feature`.

pub const SYS: &str = r#"
rdmsrlist - : pf2 0F 01 C6
wrmsrlist - : pf3 0F 01 C6
eretu - : pf3 0F 01 CA
erets - : pf2 0F 01 CA
pbndkb - : 0F 01 C7
seamops - : p66 0F 01 CE
incssp Rq : pf3 w 0F AE /5 @shstk attonly
rdssp Rq : pf3 w 0F 1E /1 @shstk attonly
tcvtrowd2ps VZ,UT,Bd : ev2 pf3 0F 38 4A @amx-avx512
tcvtrowd2ps VZ,UT,Ib : ev2 pf3 0F 3A 07 @amx-avx512
tcvtrowps2bf16h VZ,UT,Bd : ev2 pf2 0F 38 6D @amx-avx512
tcvtrowps2bf16h VZ,UT,Ib : ev2 pf2 0F 3A 07 @amx-avx512
tcvtrowps2bf16l VZ,UT,Bd : ev2 pf3 0F 38 6D @amx-avx512
tcvtrowps2bf16l VZ,UT,Ib : ev2 pf3 0F 3A 77 @amx-avx512
tcvtrowps2phh VZ,UT,Bd : ev2 0F 38 6D @amx-avx512
tcvtrowps2phh VZ,UT,Ib : ev2 0F 3A 07 @amx-avx512
tcvtrowps2phl VZ,UT,Bd : ev2 p66 0F 38 6D @amx-avx512
tcvtrowps2phl VZ,UT,Ib : ev2 pf2 0F 3A 77 @amx-avx512
tilemovrow VZ,UT,Bd : ev2 p66 0F 38 4A @amx-avx512
tilemovrow VZ,UT,Ib : ev2 p66 0F 3A 07 @amx-avx512
ldtilecfg M : v0 0F 38 49 /0 @amx-tile
sttilecfg M : v0 p66 0F 38 49 /0 @amx-tile
tilezero VT : v0 pf2 0F 38 49 /r @amx-tile
tilerelease : v0 0F 38 49 C0 @amx-tile
tileloadd VT,M : v0 pf2 0F 38 4B sib @amx-tile
tileloaddt1 VT,M : v0 p66 0F 38 4B sib @amx-tile
tilestored M,VT : v0 pf3 0F 38 4B sib @amx-tile
tdpbssd VT,UT,HT : v0 pf2 0F 38 5E @amx-int8
tdpbsud VT,UT,HT : v0 pf3 0F 38 5E @amx-int8
tdpbusd VT,UT,HT : v0 p66 0F 38 5E @amx-int8
tdpbuud VT,UT,HT : v0 0F 38 5E @amx-int8
tdpbf16ps VT,UT,HT : v0 pf3 0F 38 5C @amx-bf16
tdpfp16ps VT,UT,HT : v0 pf2 0F 38 5C @amx-fp16
tcmmimfp16ps VT,UT,HT : v0 p66 0F 38 6C @amx-complex
tcmmrlfp16ps VT,UT,HT : v0 0F 38 6C @amx-complex
tdpbf8ps VT,UT,HT : v0 map5 FD @amx-fp8
tdpbhf8ps VT,UT,HT : v0 pf2 map5 FD @amx-fp8
tdphbf8ps VT,UT,HT : v0 pf3 map5 FD @amx-fp8
tdphf8ps VT,UT,HT : v0 p66 map5 FD @amx-fp8
blcfill By,Ey : v0 map9 01 /1 @tbm
blci By,Ey : v0 map9 02 /6 @tbm
blcic By,Ey : v0 map9 01 /5 @tbm
blcmsk By,Ey : v0 map9 02 /1 @tbm
blcs By,Ey : v0 map9 01 /3 @tbm
blsfill By,Ey : v0 map9 01 /2 @tbm
blsic By,Ey : v0 map9 01 /6 @tbm
t1mskc By,Ey : v0 map9 01 /7 @tbm
tzmsk By,Ey : v0 map9 01 /4 @tbm
bextr Gd,Ed,Id : v0 mapa 10 @tbm
bextr Gq,Eq,Is : v0 vw1 mapa 10 @tbm
llwpcb Ry : v0 map9 12 /0 @lwp
slwpcb Ry : v0 map9 12 /1 @lwp
lwpins Bd,Ed,Id : v0 mapa 12 /0 @lwp
lwpins Bq,Ed,Id : v0 vw1 mapa 12 /0 @lwp
lwpval Bd,Ed,Id : v0 mapa 12 /1 @lwp
lwpval Bq,Ed,Id : v0 vw1 mapa 12 /1 @lwp
lfs Gv,M : 0F B4
lgs Gv,M : 0F B5
lss Gv,M : 0F B2
fcompi - : DF F1
fucompi - : DF E9
fcompi ST0,STi : DF F0 +r @x87
fcompi STi : DF F0 +r @x87
fucompi ST0,STi : DF E8 +r @x87
fucompi STi : DF E8 +r @x87
vmclear M64 : p66 0F C7 /6
vmptrld M64 : 0F C7 /6
vmptrst M64 : 0F C7 /7
vmxon M64 : pf3 0F C7 /6
vmread Eq,Gq : 0F 78
vmwrite Gq,Eq : 0F 79
vmcall - : 0F 01 C1
vmlaunch - : 0F 01 C2
vmresume - : 0F 01 C3
vmxoff - : 0F 01 C4
vmfunc - : 0F 01 D4
vmrun - : 0F 01 D8
vmmcall - : 0F 01 D9
vmload - : 0F 01 DA
vmsave - : 0F 01 DB
stgi - : 0F 01 DC
clgi - : 0F 01 DD
skinit - : 0F 01 DE
invlpga - : 0F 01 DF
invlpga RAX,ECX : 0F 01 DF intelonly
invlpga ECX,RAX : 0F 01 DF attonly
invlpgb - : 0F 01 FE
tlbsync - : 0F 01 FF
extrq UX,Ib,Ib : p66 0F 78 /0 @sse4a
extrq VX,UX : p66 0F 79 @sse4a
insertq VX,UX,Ib,Ib : pf2 0F 78 @sse4a
insertq VX,UX : pf2 0F 79 @sse4a
movntss M32,VX : pf3 0F 2B @sse4a
movntsd M64,VX : pf2 0F 2B @sse4a
ptwrite Ey : pf3 0F AE /4 @ptwrite
tpause Rd : p66 0F AE /6 @waitpkg
tpause Rq : p66 0F AE /6 @waitpkg
umwait Rd : pf2 0F AE /6 @waitpkg
umwait Rq : pf2 0F AE /6 @waitpkg
umonitor Rq : pf3 0F AE /6 @waitpkg
umonitor Rd : a32 pf3 0F AE /6 @waitpkg
incsspd Rd : pf3 0F AE /5 @shstk
incsspq Rq : pf3 w 0F AE /5 @shstk
rdsspd Rd : pf3 0F 1E /1 @shstk
rdsspq Rq : pf3 w 0F 1E /1 @shstk
rstorssp M32 : pf3 0F 01 /5 @shstk
saveprevssp - : pf3 0F 01 EA @shstk
setssbsy - : pf3 0F 01 E8 @shstk
clrssbsy M32 : pf3 0F AE /6 @shstk
prefetchit0 M8 : 0F 18 /7 @prefetchi
prefetchit1 M8 : 0F 18 /6 @prefetchi
prefetchrst2 M8 : 0F 18 /4 @prefetchi
hreset Ib : pf3 0F 3A F0 C0 @hreset
getsec - : 0F 37
wrmsrns - : 0F 01 C6
urdmsr Gq,Rq : pf2 0F 38 F8 @usermsr
uwrmsr Gq,Rq : pf3 0F 38 F8 @usermsr
lkgs Ew : pf2 0F 00 /6
senduipi Rq : pf3 0F C7 /6 @uintr
uiret - : pf3 0F 01 EC @uintr
testui - : pf3 0F 01 ED @uintr
clui - : pf3 0F 01 EE @uintr
stui - : pf3 0F 01 EF @uintr
aesenc128kl VX,M : pf3 0F 38 DC @kl
aesdec128kl VX,M : pf3 0F 38 DD @kl
aesenc256kl VX,M : pf3 0F 38 DE @kl
aesdec256kl VX,M : pf3 0F 38 DF @kl
aesencwide128kl M : pf3 0F 38 D8 /0 @widekl
aesdecwide128kl M : pf3 0F 38 D8 /1 @widekl
aesencwide256kl M : pf3 0F 38 D8 /2 @widekl
aesdecwide256kl M : pf3 0F 38 D8 /3 @widekl
encodekey128 Gd,Rd : pf3 0F 38 FA @kl
encodekey256 Gd,Rd : pf3 0F 38 FB @kl
loadiwkey VX,UX : pf3 0F 38 DC @kl
xsusldtrk - : pf2 0F 01 E8 @tsxldtrk
xresldtrk - : pf2 0F 01 E9 @tsxldtrk
enclv - : 0F 01 C0 @sgx
encls - : 0F 01 CF @sgx
enclu - : 0F 01 D7 @sgx
movrs Gb,M : 0F 38 8A @movrs
movrs Gv,M : 0F 38 8B @movrs
femms - : 0F 0E
xstorerng - : 0F A7 C0
xcryptecb - : pf3 0F A7 C8
xcryptcbc - : pf3 0F A7 D0
xcryptctr - : pf3 0F A7 D8
xcryptcfb - : pf3 0F A7 E0
xcryptofb - : pf3 0F A7 E8
montmul - : pf3 0F A6 C0
xsha1 - : pf3 0F A6 C8
xsha256 - : pf3 0F A6 D0
clzero - : 0F 01 FC @clzero
monitorx - : 0F 01 FA @mwaitx
mwaitx - : 0F 01 FB @mwaitx
rdpru - : 0F 01 FD @rdpru
pconfig - : 0F 01 C5 @pconfig
rdpkru - : 0F 01 EE @pku
wrpkru - : 0F 01 EF @pku
tdcall - : p66 0F 01 CC
seamcall - : p66 0F 01 CF
seamret - : p66 0F 01 CD
rmpadjust - : pf3 0F 01 FE
rmpupdate - : pf2 0F 01 FE
pvalidate - : pf2 0F 01 FF
psmash - : pf3 0F 01 FF
rmpquery - : pf3 0F 01 FD
clzero RAX : 0F 01 FC @clzero
psmash RAX : pf3 0F 01 FF
skinit EAX : 0F 01 DE
vmload RAX : 0F 01 DA
vmrun RAX : 0F 01 D8
vmsave RAX : 0F 01 DB
rdmsr Rq,Is : v0 pf2 map7 F6 /0
wrmsrns Is,Rq : v0 pf3 map7 F6 /0
urdmsr Rq,Is : v0 pf2 map7 F8 /0 @usermsr
uwrmsr Is,Rq : v0 pf3 map7 F8 /0 @usermsr
"#;

/// VEX instructions of newer extensions, in the alternation syntax of `tablevec` (expanded
/// with it): AVX-VNNI-INT8/INT16, AVX-NE-CONVERT, SHA512, SM3 and SM4.
pub const VEX_NEW: &str = r#"
vpmacssww VX,HX,WX:128,LX : v128 map8 85 @xop
vpmacsswd VX,HX,WX:128,LX : v128 map8 86 @xop
vpmacssdql VX,HX,WX:128,LX : v128 map8 87 @xop
vpmacssdd VX,HX,WX:128,LX : v128 map8 8E @xop
vpmacssdqh VX,HX,WX:128,LX : v128 map8 8F @xop
vpmacsww VX,HX,WX:128,LX : v128 map8 95 @xop
vpmacswd VX,HX,WX:128,LX : v128 map8 96 @xop
vpmacsdql VX,HX,WX:128,LX : v128 map8 97 @xop
vpmacsdd VX,HX,WX:128,LX : v128 map8 9E @xop
vpmacsdqh VX,HX,WX:128,LX : v128 map8 9F @xop
vpmadcsswd VX,HX,WX:128,LX : v128 map8 A6 @xop
vpmadcswd VX,HX,WX:128,LX : v128 map8 B6 @xop
vpperm VX,HX,WX:128,LX : v128 map8 A3 @xop
vpperm VX,HX,LX,WX:128 : v128 vw1 map8 A3 @xop
vpcmov VX,HX,WX:128,LX : v128 map8 A2 @xop +y
vpcmov VX,HX,LX,WX:128 : v128 vw1 map8 A2 @xop +y
vprotb VX,WX:128,Ib : v128 map8 C0 @xop
vprotw VX,WX:128,Ib : v128 map8 C1 @xop
vprotd VX,WX:128,Ib : v128 map8 C2 @xop
vprotq VX,WX:128,Ib : v128 map8 C3 @xop
vprotb VX,WX:128,HX : v128 map9 90 @xop
vprotb VX,HX,WX:128 : v128 vw1 map9 90 @xop
vpshlb VX,WX:128,HX : v128 map9 94 @xop
vpshlb VX,HX,WX:128 : v128 vw1 map9 94 @xop
vpshab VX,WX:128,HX : v128 map9 98 @xop
vpshab VX,HX,WX:128 : v128 vw1 map9 98 @xop
vprotw VX,WX:128,HX : v128 map9 91 @xop
vprotw VX,HX,WX:128 : v128 vw1 map9 91 @xop
vpshlw VX,WX:128,HX : v128 map9 95 @xop
vpshlw VX,HX,WX:128 : v128 vw1 map9 95 @xop
vpshaw VX,WX:128,HX : v128 map9 99 @xop
vpshaw VX,HX,WX:128 : v128 vw1 map9 99 @xop
vprotd VX,WX:128,HX : v128 map9 92 @xop
vprotd VX,HX,WX:128 : v128 vw1 map9 92 @xop
vpshld VX,WX:128,HX : v128 map9 96 @xop
vpshld VX,HX,WX:128 : v128 vw1 map9 96 @xop
vpshad VX,WX:128,HX : v128 map9 9A @xop
vpshad VX,HX,WX:128 : v128 vw1 map9 9A @xop
vprotq VX,WX:128,HX : v128 map9 93 @xop
vprotq VX,HX,WX:128 : v128 vw1 map9 93 @xop
vpshlq VX,WX:128,HX : v128 map9 97 @xop
vpshlq VX,HX,WX:128 : v128 vw1 map9 97 @xop
vpshaq VX,WX:128,HX : v128 map9 9B @xop
vpshaq VX,HX,WX:128 : v128 vw1 map9 9B @xop
vpcomb VX,HX,WX:128,Ib : v128 map8 CC @xop
vpcomltb VX,HX,WX:128 : v128 map8 CC imm=00 @xop
vpcomleb VX,HX,WX:128 : v128 map8 CC imm=01 @xop
vpcomgtb VX,HX,WX:128 : v128 map8 CC imm=02 @xop
vpcomgeb VX,HX,WX:128 : v128 map8 CC imm=03 @xop
vpcomeqb VX,HX,WX:128 : v128 map8 CC imm=04 @xop
vpcomneqb VX,HX,WX:128 : v128 map8 CC imm=05 @xop
vpcomfalseb VX,HX,WX:128 : v128 map8 CC imm=06 @xop
vpcomtrueb VX,HX,WX:128 : v128 map8 CC imm=07 @xop
vpcomw VX,HX,WX:128,Ib : v128 map8 CD @xop
vpcomltw VX,HX,WX:128 : v128 map8 CD imm=00 @xop
vpcomlew VX,HX,WX:128 : v128 map8 CD imm=01 @xop
vpcomgtw VX,HX,WX:128 : v128 map8 CD imm=02 @xop
vpcomgew VX,HX,WX:128 : v128 map8 CD imm=03 @xop
vpcomeqw VX,HX,WX:128 : v128 map8 CD imm=04 @xop
vpcomneqw VX,HX,WX:128 : v128 map8 CD imm=05 @xop
vpcomfalsew VX,HX,WX:128 : v128 map8 CD imm=06 @xop
vpcomtruew VX,HX,WX:128 : v128 map8 CD imm=07 @xop
vpcomd VX,HX,WX:128,Ib : v128 map8 CE @xop
vpcomltd VX,HX,WX:128 : v128 map8 CE imm=00 @xop
vpcomled VX,HX,WX:128 : v128 map8 CE imm=01 @xop
vpcomgtd VX,HX,WX:128 : v128 map8 CE imm=02 @xop
vpcomged VX,HX,WX:128 : v128 map8 CE imm=03 @xop
vpcomeqd VX,HX,WX:128 : v128 map8 CE imm=04 @xop
vpcomneqd VX,HX,WX:128 : v128 map8 CE imm=05 @xop
vpcomfalsed VX,HX,WX:128 : v128 map8 CE imm=06 @xop
vpcomtrued VX,HX,WX:128 : v128 map8 CE imm=07 @xop
vpcomq VX,HX,WX:128,Ib : v128 map8 CF @xop
vpcomltq VX,HX,WX:128 : v128 map8 CF imm=00 @xop
vpcomleq VX,HX,WX:128 : v128 map8 CF imm=01 @xop
vpcomgtq VX,HX,WX:128 : v128 map8 CF imm=02 @xop
vpcomgeq VX,HX,WX:128 : v128 map8 CF imm=03 @xop
vpcomeqq VX,HX,WX:128 : v128 map8 CF imm=04 @xop
vpcomneqq VX,HX,WX:128 : v128 map8 CF imm=05 @xop
vpcomfalseq VX,HX,WX:128 : v128 map8 CF imm=06 @xop
vpcomtrueq VX,HX,WX:128 : v128 map8 CF imm=07 @xop
vpcomub VX,HX,WX:128,Ib : v128 map8 EC @xop
vpcomltub VX,HX,WX:128 : v128 map8 EC imm=00 @xop
vpcomleub VX,HX,WX:128 : v128 map8 EC imm=01 @xop
vpcomgtub VX,HX,WX:128 : v128 map8 EC imm=02 @xop
vpcomgeub VX,HX,WX:128 : v128 map8 EC imm=03 @xop
vpcomequb VX,HX,WX:128 : v128 map8 EC imm=04 @xop
vpcomnequb VX,HX,WX:128 : v128 map8 EC imm=05 @xop
vpcomfalseub VX,HX,WX:128 : v128 map8 EC imm=06 @xop
vpcomtrueub VX,HX,WX:128 : v128 map8 EC imm=07 @xop
vpcomuw VX,HX,WX:128,Ib : v128 map8 ED @xop
vpcomltuw VX,HX,WX:128 : v128 map8 ED imm=00 @xop
vpcomleuw VX,HX,WX:128 : v128 map8 ED imm=01 @xop
vpcomgtuw VX,HX,WX:128 : v128 map8 ED imm=02 @xop
vpcomgeuw VX,HX,WX:128 : v128 map8 ED imm=03 @xop
vpcomequw VX,HX,WX:128 : v128 map8 ED imm=04 @xop
vpcomnequw VX,HX,WX:128 : v128 map8 ED imm=05 @xop
vpcomfalseuw VX,HX,WX:128 : v128 map8 ED imm=06 @xop
vpcomtrueuw VX,HX,WX:128 : v128 map8 ED imm=07 @xop
vpcomud VX,HX,WX:128,Ib : v128 map8 EE @xop
vpcomltud VX,HX,WX:128 : v128 map8 EE imm=00 @xop
vpcomleud VX,HX,WX:128 : v128 map8 EE imm=01 @xop
vpcomgtud VX,HX,WX:128 : v128 map8 EE imm=02 @xop
vpcomgeud VX,HX,WX:128 : v128 map8 EE imm=03 @xop
vpcomequd VX,HX,WX:128 : v128 map8 EE imm=04 @xop
vpcomnequd VX,HX,WX:128 : v128 map8 EE imm=05 @xop
vpcomfalseud VX,HX,WX:128 : v128 map8 EE imm=06 @xop
vpcomtrueud VX,HX,WX:128 : v128 map8 EE imm=07 @xop
vpcomuq VX,HX,WX:128,Ib : v128 map8 EF @xop
vpcomltuq VX,HX,WX:128 : v128 map8 EF imm=00 @xop
vpcomleuq VX,HX,WX:128 : v128 map8 EF imm=01 @xop
vpcomgtuq VX,HX,WX:128 : v128 map8 EF imm=02 @xop
vpcomgeuq VX,HX,WX:128 : v128 map8 EF imm=03 @xop
vpcomequq VX,HX,WX:128 : v128 map8 EF imm=04 @xop
vpcomnequq VX,HX,WX:128 : v128 map8 EF imm=05 @xop
vpcomfalseuq VX,HX,WX:128 : v128 map8 EF imm=06 @xop
vpcomtrueuq VX,HX,WX:128 : v128 map8 EF imm=07 @xop
vfrczps VX,WX:128 : v128 map9 80 @xop +y
vfrczpd VX,WX:128 : v128 map9 81 @xop +y
vfrczss VX,WX:32 : v128 map9 82 @xop
vfrczsd VX,WX:64 : v128 map9 83 @xop
vphaddbw VX,WX:128 : v128 map9 C1 @xop
vphaddbd VX,WX:128 : v128 map9 C2 @xop
vphaddbq VX,WX:128 : v128 map9 C3 @xop
vphaddwd VX,WX:128 : v128 map9 C6 @xop
vphaddwq VX,WX:128 : v128 map9 C7 @xop
vphadddq VX,WX:128 : v128 map9 CB @xop
vphaddubw VX,WX:128 : v128 map9 D1 @xop
vphaddubd VX,WX:128 : v128 map9 D2 @xop
vphaddubq VX,WX:128 : v128 map9 D3 @xop
vphadduwd VX,WX:128 : v128 map9 D6 @xop
vphadduwq VX,WX:128 : v128 map9 D7 @xop
vphaddudq VX,WX:128 : v128 map9 DB @xop
vphsubbw VX,WX:128 : v128 map9 E1 @xop
vphsubwd VX,WX:128 : v128 map9 E2 @xop
vphsubdq VX,WX:128 : v128 map9 E3 @xop
vfmaddsubps VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 5C @fma4 +y
vfmaddsubps VX,HX,WX:128,LX : v128 p66 0F 3A 5C @fma4 +y
vfmaddsubpd VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 5D @fma4 +y
vfmaddsubpd VX,HX,WX:128,LX : v128 p66 0F 3A 5D @fma4 +y
vfmsubaddps VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 5E @fma4 +y
vfmsubaddps VX,HX,WX:128,LX : v128 p66 0F 3A 5E @fma4 +y
vfmsubaddpd VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 5F @fma4 +y
vfmsubaddpd VX,HX,WX:128,LX : v128 p66 0F 3A 5F @fma4 +y
vfmaddps VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 68 @fma4 +y
vfmaddps VX,HX,WX:128,LX : v128 p66 0F 3A 68 @fma4 +y
vfmaddpd VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 69 @fma4 +y
vfmaddpd VX,HX,WX:128,LX : v128 p66 0F 3A 69 @fma4 +y
vfmsubps VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 6C @fma4 +y
vfmsubps VX,HX,WX:128,LX : v128 p66 0F 3A 6C @fma4 +y
vfmsubpd VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 6D @fma4 +y
vfmsubpd VX,HX,WX:128,LX : v128 p66 0F 3A 6D @fma4 +y
vfnmaddps VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 78 @fma4 +y
vfnmaddps VX,HX,WX:128,LX : v128 p66 0F 3A 78 @fma4 +y
vfnmaddpd VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 79 @fma4 +y
vfnmaddpd VX,HX,WX:128,LX : v128 p66 0F 3A 79 @fma4 +y
vfnmsubps VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 7C @fma4 +y
vfnmsubps VX,HX,WX:128,LX : v128 p66 0F 3A 7C @fma4 +y
vfnmsubpd VX,HX,LX,WX:128 : v128 vw1 p66 0F 3A 7D @fma4 +y
vfnmsubpd VX,HX,WX:128,LX : v128 p66 0F 3A 7D @fma4 +y
vfmaddss VX,HX,LX,WX:32 : v128 vw1 p66 0F 3A 6A @fma4
vfmaddss VX,HX,WX:32,LX : v128 p66 0F 3A 6A @fma4
vfmaddsd VX,HX,LX,WX:64 : v128 vw1 p66 0F 3A 6B @fma4
vfmaddsd VX,HX,WX:64,LX : v128 p66 0F 3A 6B @fma4
vfmsubss VX,HX,LX,WX:32 : v128 vw1 p66 0F 3A 6E @fma4
vfmsubss VX,HX,WX:32,LX : v128 p66 0F 3A 6E @fma4
vfmsubsd VX,HX,LX,WX:64 : v128 vw1 p66 0F 3A 6F @fma4
vfmsubsd VX,HX,WX:64,LX : v128 p66 0F 3A 6F @fma4
vfnmaddss VX,HX,LX,WX:32 : v128 vw1 p66 0F 3A 7A @fma4
vfnmaddss VX,HX,WX:32,LX : v128 p66 0F 3A 7A @fma4
vfnmaddsd VX,HX,LX,WX:64 : v128 vw1 p66 0F 3A 7B @fma4
vfnmaddsd VX,HX,WX:64,LX : v128 p66 0F 3A 7B @fma4
vfnmsubss VX,HX,LX,WX:32 : v128 vw1 p66 0F 3A 7E @fma4
vfnmsubss VX,HX,WX:32,LX : v128 p66 0F 3A 7E @fma4
vfnmsubsd VX,HX,LX,WX:64 : v128 vw1 p66 0F 3A 7F @fma4
vfnmsubsd VX,HX,WX:64,LX : v128 p66 0F 3A 7F @fma4
vpdpb[ss,su,uu]d{,s} VX,HX,WX:128 : v128 [pf2,pf3,] 0F 38 {50,51} @avxvnniint8 +y
vpdpw[su,us,uu]d{,s} VX,HX,WX:128 : v128 [pf3,p66,] 0F 38 {D2,D3} @avxvnniint16 +y
vbcstnebf162ps VX,M16 : v128 pf3 0F 38 B1 @avxneconvert +y
vbcstnesh2ps VX,M16 : v128 p66 0F 38 B1 @avxneconvert +y
vcvtneebf162ps VX,M128 : v128 pf3 0F 38 B0 @avxneconvert +y
vcvtneeph2ps VX,M128 : v128 p66 0F 38 B0 @avxneconvert +y
vcvtneobf162ps VX,M128 : v128 pf2 0F 38 B0 @avxneconvert +y
vcvtneoph2ps VX,M128 : v128 0F 38 B0 @avxneconvert +y
vsha512msg1 VY,UX : v256 pf2 0F 38 CC @sha512
vsha512msg2 VY,UY : v256 pf2 0F 38 CD @sha512
vsha512rnds2 VY,HY,UX : v256 pf2 0F 38 CB @sha512
vsm3msg1 VX,HX,WX:128 : v128 0F 38 DA @sm3
vsm3msg2 VX,HX,WX:128 : v128 p66 0F 38 DA @sm3
vsm3rnds2 VX,HX,WX:128,Ib : v128 p66 0F 3A DE @sm3
vsm4key4 VX,HX,WX:128 : v128 pf3 0F 38 DA @sm4 +y
vsm4rnds4 VX,HX,WX:128 : v128 pf2 0F 38 DA @sm4 +y
"#;
