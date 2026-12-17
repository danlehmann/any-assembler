//! Table lines for x87, MMX, SSE and the AVX family.
//!
//! Besides the DSL of `table`, lines may use lock-step alternation: every
//! `{a,b}` group in a line expands in step (index `i` picks element `i` of
//! each), and `[a,b]` groups form a second, independent dimension.  A trailing
//! tag copies the line: `+y` (256-bit AVX form), `+y2` (the same, requiring
//! AVX2) or `+q` (MMX form).

/// Raw (unexpanded) table text of this module and `tablevex`.
pub fn all(t: &mut String) {
    t.push_str(SSE);
    t.push_str(X87);
    super::tablevex::all(t);
}

fn find_group(s: &str, open: char, close: char) -> Option<(usize, usize)> {
    let a = s.find(open)?;
    let b = a + s[a..].find(close)?;
    Some((a, b))
}

fn expand_groups(line: &str, out: &mut Vec<String>) {
    // Collect `{}` and `[]` groups.
    let mut groups: Vec<(usize, usize, bool, Vec<String>)> = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let (open, close, round) = match bytes[i] {
            b'{' => ('{', '}', true),
            b'[' => ('[', ']', false),
            _ => {
                i += 1;
                continue;
            }
        };
        let (a, b) = find_group(&line[i..], open, close)
            .map(|(a, b)| (a + i, b + i))
            .unwrap_or_else(|| panic!("table: unbalanced group in `{line}`"));
        groups.push((
            a,
            b,
            round,
            line[a + 1..b].split(',').map(str::to_string).collect(),
        ));
        i = b + 1;
    }
    if groups.is_empty() {
        out.push(line.to_string());
        return;
    }
    let n1 = groups.iter().find(|g| g.2).map_or(1, |g| g.3.len());
    let n2 = groups.iter().find(|g| !g.2).map_or(1, |g| g.3.len());
    for g in &groups {
        let want = if g.2 { n1 } else { n2 };
        assert!(g.3.len() == want, "table: group arity mismatch in `{line}`");
    }
    for j in 0..n2 {
        for k in 0..n1 {
            let mut s = String::new();
            let mut pos = 0;
            for (a, b, round, items) in &groups {
                s.push_str(&line[pos..*a]);
                s.push_str(&items[if *round { k } else { j }]);
                pos = b + 1;
            }
            s.push_str(&line[pos..]);
            out.push(s);
        }
    }
}

fn to_y(line: &str, avx2: bool) -> String {
    let mut s = line
        .replace("VX", "VY")
        .replace("HX", "HY")
        .replace("UX", "UY")
        .replace("LX", "LY")
        .replace("WX:128", "WY:256")
        .replace("M128", "M256")
        .replace("v128", "v256");
    if avx2 {
        s = s.replace("@avx", "@avx2");
    }
    s
}

fn to_q(line: &str) -> String {
    // The low-half unpacks read only 32 bits of an MMX memory operand.
    let mem = if line.starts_with("punpckl") {
        "WQ:32"
    } else {
        "WQ:64"
    };
    let mut s = line
        .replace("VX", "VQ")
        .replace("UX", "UQ")
        .replace("WX:128", mem)
        .replace(" p66", "");
    if let Some(a) = s.find('@') {
        s.truncate(a);
    }
    s.push_str(" @mmx");
    s
}

/// Expand tags and alternations of every line in `text` into plain DSL lines.
pub fn expand(text: &str) -> String {
    let mut out = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut templates = Vec::new();
        if let Some(base) = line.strip_suffix(" +y2") {
            templates.push(base.to_string());
            templates.push(to_y(base, true));
        } else if let Some(base) = line.strip_suffix(" +y") {
            templates.push(base.to_string());
            templates.push(to_y(base, false));
        } else if let Some(base) = line.strip_suffix(" +q") {
            templates.push(base.to_string());
            templates.push(to_q(base));
        } else {
            templates.push(line.to_string());
        }
        let mut lines = Vec::new();
        for tpl in &templates {
            expand_groups(tpl, &mut lines);
        }
        for l in lines {
            out.push_str(&l);
            out.push('\n');
        }
    }
    out
}

const SSE: &str = r#"
# ---- float arithmetic ----
[add,mul]{ps,pd,ss,sd} VX,WX:{128,128,32,64} : {,p66,pf3,pf2} 0F [58,59] @{sse,sse2,sse,sse2}
[sub,min,div,max]{ps,pd,ss,sd} VX,WX:{128,128,32,64} : {,p66,pf3,pf2} 0F [5C,5D,5E,5F] @{sse,sse2,sse,sse2}
v[add,mul]{ps,pd} VX,HX,WX:128 : v128 {,p66} 0F [58,59] comm @avx +y
v[add,mul]{ss,sd} VX,HX,WX:{32,64} : v128 {pf3,pf2} 0F [58,59] @avx
v[sub,min,div,max]{ps,pd} VX,HX,WX:128 : v128 {,p66} 0F [5C,5D,5E,5F] @avx +y
v[sub,min,div,max]{ss,sd} VX,HX,WX:{32,64} : v128 {pf3,pf2} 0F [5C,5D,5E,5F] @avx
[and,or,xor]{ps,pd} VX,WX:128 : {,p66} 0F [54,56,57] @{sse,sse2}
andn{ps,pd} VX,WX:128 : {,p66} 0F 55 @{sse,sse2}
v[and,or,xor]{ps,pd} VX,HX,WX:128 : v128 {,p66} 0F [54,56,57] comm @avx +y
vandn{ps,pd} VX,HX,WX:128 : v128 {,p66} 0F 55 @avx +y
unpck[l,h]{ps,pd} VX,WX:128 : {,p66} 0F [14,15] @{sse,sse2}
vunpck[l,h]{ps,pd} VX,HX,WX:128 : v128 {,p66} 0F [14,15] @avx +y
sqrt{ps,pd} VX,WX:128 : {,p66} 0F 51 @{sse,sse2}
vsqrt{ps,pd} VX,WX:128 : v128 {,p66} 0F 51 @avx +y
sqrtss VX,WX:32 : pf3 0F 51 @sse
sqrtsd VX,WX:64 : pf2 0F 51 @sse2
vsqrt{ss,sd} VX,HX,WX:{32,64} : v128 {pf3,pf2} 0F 51 @avx
[rcp,rsqrt]ps VX,WX:128 : 0F [53,52] @sse
v[rcp,rsqrt]ps VX,WX:128 : v128 0F [53,52] @avx +y
[rcp,rsqrt]ss VX,WX:32 : pf3 0F [53,52] @sse
v[rcp,rsqrt]ss VX,HX,WX:32 : v128 pf3 0F [53,52] @avx
cmp{ps,pd,ss,sd} VX,WX:{128,128,32,64},Ib : {,p66,pf3,pf2} 0F C2 @{sse,sse2,sse,sse2}
vcmp{ps,pd} VX,HX,WX:128,Ib : v128 {,p66} 0F C2 commcmp @avx +y
vcmp{ss,sd} VX,HX,WX:{32,64},Ib : v128 {pf3,pf2} 0F C2 @avx
cmp[eq,lt,le,unord,neq,nlt,nle,ord]{ps,pd,ss,sd} VX,WX:{128,128,32,64} : {,p66,pf3,pf2} 0F C2 imm=[00,01,02,03,04,05,06,07] @{sse,sse2,sse,sse2}
vcmp[eq,lt,le,unord,neq,nlt,nle,ord,eq_uq,nge,ngt,false,neq_oq,ge,gt,true,eq_os,lt_oq,le_oq,unord_s,neq_us,nlt_uq,nle_uq,ord_s,eq_us,nge_uq,ngt_uq,false_os,neq_os,ge_oq,gt_oq,true_us]{ps,pd} VX,HX,WX:128 : v128 {,p66} 0F C2 imm=[00,01,02,03,04,05,06,07,08,09,0A,0B,0C,0D,0E,0F,10,11,12,13,14,15,16,17,18,19,1A,1B,1C,1D,1E,1F] commcmp @avx +y
vcmp[eq,lt,le,unord,neq,nlt,nle,ord,eq_uq,nge,ngt,false,neq_oq,ge,gt,true,eq_os,lt_oq,le_oq,unord_s,neq_us,nlt_uq,nle_uq,ord_s,eq_us,nge_uq,ngt_uq,false_os,neq_os,ge_oq,gt_oq,true_us]{ss,sd} VX,HX,WX:{32,64} : v128 {pf3,pf2} 0F C2 imm=[00,01,02,03,04,05,06,07,08,09,0A,0B,0C,0D,0E,0F,10,11,12,13,14,15,16,17,18,19,1A,1B,1C,1D,1E,1F] @avx
[comis,ucomis]{s,d} VX,WX:{32,64} : {,p66} 0F [2F,2E] @{sse,sse2}
v[comis,ucomis]{s,d} VX,WX:{32,64} : v128 {,p66} 0F [2F,2E] @avx
shuf{ps,pd} VX,WX:128,Ib : {,p66} 0F C6 @{sse,sse2}
vshuf{ps,pd} VX,HX,WX:128,Ib : v128 {,p66} 0F C6 @avx +y
# ---- moves ----
mov{aps,apd,ups,upd} VX,WX:128 : {,p66,,p66} 0F {28,28,10,10} @{sse,sse2,sse,sse2}
mov{aps,apd,ups,upd} WX:128,VX : {,p66,,p66} 0F {29,29,11,11} @{sse,sse2,sse,sse2}
vmov{aps,apd,ups,upd} VX,WX:128 : v128 {,p66,,p66} 0F {28,28,10,10} rev={29,29,11,11} @avx +y
vmov{aps,apd,ups,upd} WX:128,VX : v128 {,p66,,p66} 0F {29,29,11,11} @avx +y
movdqa VX,WX:128 : p66 0F 6F @sse2
movdqa WX:128,VX : p66 0F 7F @sse2
movdqu VX,WX:128 : pf3 0F 6F @sse2
movdqu WX:128,VX : pf3 0F 7F @sse2
vmovdqa VX,WX:128 : v128 p66 0F 6F rev=7F @avx +y
vmovdqa WX:128,VX : v128 p66 0F 7F @avx +y
vmovdqu VX,WX:128 : v128 pf3 0F 6F rev=7F @avx +y
vmovdqu WX:128,VX : v128 pf3 0F 7F @avx +y
movss VX,WX:32 : pf3 0F 10 @sse
movss WX:32,VX : pf3 0F 11 @sse
movsd VX,WX:64 : pf2 0F 10 @sse2
movsd WX:64,VX : pf2 0F 11 @sse2
vmov{ss,sd} VX,HX,UX : v128 {pf3,pf2} 0F 10 rev=11 @avx
vmov{ss,sd} VX,M{32,64} : v128 {pf3,pf2} 0F 10 @avx
vmov{ss,sd} M{32,64},VX : v128 {pf3,pf2} 0F 11 @avx
mov[l,h]{ps,pd} VX,M64 : {,p66} 0F [12,16] @{sse,sse2}
mov[l,h]{ps,pd} M64,VX : {,p66} 0F [13,17] @{sse,sse2}
vmov[l,h]{ps,pd} VX,HX,M64 : v128 {,p66} 0F [12,16] @avx
vmov[l,h]{ps,pd} M64,VX : v128 {,p66} 0F [13,17] @avx
movlhps VX,UX : 0F 16 @sse
movhlps VX,UX : 0F 12 @sse
vmovlhps VX,HX,UX : v128 0F 16 @avx
vmovhlps VX,HX,UX : v128 0F 12 @avx
movmsk{ps,pd} Gd,UX : {,p66} 0F 50 @{sse,sse2}
movmsk{ps,pd} Gq,UX : o64 {,p66} 0F 50 @{sse,sse2}
vmovmsk{ps,pd} Gd,UX : v128 {,p66} 0F 50 @avx +y
vmovmsk{ps,pd} Gq,UX : v128 {,p66} 0F 50 @avx +y
movnt{ps,pd} M128,VX : {,p66} 0F 2B @{sse,sse2}
vmovnt{ps,pd} M128,VX : v128 {,p66} 0F 2B @avx +y
movntdq M128,VX : p66 0F E7 @sse2
movntq M64,VQ : 0F E7 @mmx
vmovntdq M128,VX : v128 p66 0F E7 @avx +y
movntdqa VX,M128 : p66 0F 38 2A @sse41
vmovntdqa VX,M128 : v128 p66 0F 38 2A @avx +y2
lddqu VX,M128 : pf2 0F F0 @sse3
vlddqu VX,M128 : v128 pf2 0F F0 @avx +y
movddup VX,WX:64 : pf2 0F 12 @sse3
vmovddup VX,WX:64 : v128 pf2 0F 12 @avx
vmovddup VY,WY:256 : v256 pf2 0F 12 @avx
movshdup VX,WX:128 : pf3 0F 16 @sse3
movsldup VX,WX:128 : pf3 0F 12 @sse3
vmovshdup VX,WX:128 : v128 pf3 0F 16 @avx +y
vmovsldup VX,WX:128 : v128 pf3 0F 12 @avx +y
movd VX,Rd : p66 0F 6E @sse2
movd VX,M32 : p66 0F 6E @sse2
movd VX,Rq : p66 w 0F 6E @sse2
movq VX,Rq : p66 w 0F 6E @sse2
movd Rd,VX : p66 0F 7E @sse2
movd M32,VX : p66 0F 7E @sse2
movd Rq,VX : p66 w 0F 7E @sse2
movq Rq,VX : p66 w 0F 7E @sse2
movq VX,WX:64 : pf3 0F 7E @sse2
movq WX:64,VX : p66 0F D6 @sse2
vmovd VX,Rd : v128 p66 0F 6E @avx
vmovd VX,M32 : v128 p66 0F 6E @avx
vmovd VX,Rq : v128 p66 vw1 0F 6E @avx
vmovq VX,Rq : v128 p66 vw1 0F 6E @avx
vmovd Rd,VX : v128 p66 0F 7E @avx
vmovd M32,VX : v128 p66 0F 7E @avx
vmovd Rq,VX : v128 p66 vw1 0F 7E @avx
vmovq Rq,VX : v128 p66 vw1 0F 7E @avx
vmovq VX,WX:64 : v128 pf3 0F 7E rev=D6:66 @avx
vmovq WX:64,VX : v128 p66 0F D6 @avx
movd VQ,Rd : 0F 6E @mmx
movd VQ,M32 : 0F 6E @mmx
movd VQ,Rq : w 0F 6E @mmx
movq VQ,Rq : w 0F 6E @mmx
movd Rd,VQ : 0F 7E @mmx
movd M32,VQ : 0F 7E @mmx
movd Rq,VQ : w 0F 7E @mmx
movq Rq,VQ : w 0F 7E @mmx
movq VQ,WQ:64 : 0F 6F @mmx
movq WQ:64,VQ : 0F 7F @mmx
movq2dq VX,UQ : pf3 0F D6 @sse2
movdq2q VQ,UX : pf2 0F D6 @sse2
# ---- conversions ----
cvtps2pd VX,WX:64 : 0F 5A @sse2
vcvtps2pd VX,WX:64 : v128 0F 5A @avx
vcvtps2pd VY,WX:128 : v256 0F 5A @avx
cvtpd2ps VX,WX:128 : p66 0F 5A @sse2
vcvtpd2ps VX,WX:128 : v128 p66 0F 5A @avx
vcvtpd2ps VX,WY:256 : v256 p66 0F 5A @avx
vcvtpd2psx VX,M128 : v128 p66 0F 5A @avx
vcvtpd2psx VX,UX : v128 p66 0F 5A @avx
vcvtpd2psy VX,M256 : v256 p66 0F 5A @avx
vcvtpd2psy VX,UY : v256 p66 0F 5A @avx
cvtdq2ps VX,WX:128 : 0F 5B @sse2
cvtps2dq VX,WX:128 : p66 0F 5B @sse2
cvttps2dq VX,WX:128 : pf3 0F 5B @sse2
vcvtdq2ps VX,WX:128 : v128 0F 5B @avx +y
vcvtps2dq VX,WX:128 : v128 p66 0F 5B @avx +y
vcvttps2dq VX,WX:128 : v128 pf3 0F 5B @avx +y
cvtdq2pd VX,WX:64 : pf3 0F E6 @sse2
vcvtdq2pd VX,WX:64 : v128 pf3 0F E6 @avx
vcvtdq2pd VY,WX:128 : v256 pf3 0F E6 @avx
cvtpd2dq VX,WX:128 : pf2 0F E6 @sse2
cvttpd2dq VX,WX:128 : p66 0F E6 @sse2
vcvtpd2dq VX,WX:128 : v128 pf2 0F E6 @avx
vcvtpd2dq VX,WY:256 : v256 pf2 0F E6 @avx
vcvtpd2dqx VX,M128 : v128 pf2 0F E6 @avx
vcvtpd2dqx VX,UX : v128 pf2 0F E6 @avx
vcvtpd2dqy VX,M256 : v256 pf2 0F E6 @avx
vcvtpd2dqy VX,UY : v256 pf2 0F E6 @avx
vcvttpd2dq VX,WX:128 : v128 p66 0F E6 @avx
vcvttpd2dq VX,WY:256 : v256 p66 0F E6 @avx
vcvttpd2dqx VX,M128 : v128 p66 0F E6 @avx
vcvttpd2dqx VX,UX : v128 p66 0F E6 @avx
vcvttpd2dqy VX,M256 : v256 p66 0F E6 @avx
vcvttpd2dqy VX,UY : v256 p66 0F E6 @avx
cvtss2sd VX,WX:32 : pf3 0F 5A @sse2
cvtsd2ss VX,WX:64 : pf2 0F 5A @sse2
vcvtss2sd VX,HX,WX:32 : v128 pf3 0F 5A @avx
vcvtsd2ss VX,HX,WX:64 : v128 pf2 0F 5A @avx
cvtsi2{ss,sd} VX,Ed : dflt32 {pf3,pf2} 0F 2A @{sse,sse2}
cvtsi2{ss,sd} VX,Eq : dflt32 {pf3,pf2} w 0F 2A @{sse,sse2}
cvtsi2{ss,sd}l VX,Ed : {pf3,pf2} 0F 2A @{sse,sse2}
cvtsi2{ss,sd}q VX,Eq : {pf3,pf2} w 0F 2A @{sse,sse2}
vcvtsi2{ss,sd} VX,HX,Ed : dflt32 v128 {pf3,pf2} 0F 2A @avx
vcvtsi2{ss,sd} VX,HX,Eq : dflt32 v128 {pf3,pf2} vw1 0F 2A @avx
vcvtsi2{ss,sd}l VX,HX,Ed : v128 {pf3,pf2} 0F 2A @avx
vcvtsi2{ss,sd}q VX,HX,Eq : v128 {pf3,pf2} vw1 0F 2A @avx
cvt[t,]{ss,sd}2si Gy,WX:{32,64} : {pf3,pf2} 0F [2C,2D] @{sse,sse2}
vcvt[t,]{ss,sd}2si Gy,WX:{32,64} : v128 {pf3,pf2} 0F [2C,2D] @avx
cvtpi2ps VX,WQ:64 : 0F 2A @sse
cvtpi2pd VX,WQ:64 : p66 0F 2A @sse2
cvtps2pi VQ,WX:64 : 0F 2D @sse
cvttps2pi VQ,WX:64 : 0F 2C @sse
cvtpd2pi VQ,WX:128 : p66 0F 2D @sse2
cvttpd2pi VQ,WX:128 : p66 0F 2C @sse2
# ---- packed integer (SSE2 / MMX / AVX / AVX2) ----
padd{b,w,d,q} VX,WX:128 : p66 0F {FC,FD,FE,D4} @sse2 +q
psub{b,w,d,q} VX,WX:128 : p66 0F {F8,F9,FA,FB} @sse2 +q
vpadd{b,w,d,q} VX,HX,WX:128 : v128 p66 0F {FC,FD,FE,D4} comm @avx +y2
vpsub{b,w,d,q} VX,HX,WX:128 : v128 p66 0F {F8,F9,FA,FB} @avx +y2
padds{b,w} VX,WX:128 : p66 0F {EC,ED} @sse2 +q
paddus{b,w} VX,WX:128 : p66 0F {DC,DD} @sse2 +q
psubs{b,w} VX,WX:128 : p66 0F {E8,E9} @sse2 +q
psubus{b,w} VX,WX:128 : p66 0F {D8,D9} @sse2 +q
vpadds{b,w} VX,HX,WX:128 : v128 p66 0F {EC,ED} comm @avx +y2
vpaddus{b,w} VX,HX,WX:128 : v128 p66 0F {DC,DD} comm @avx +y2
vpsubs{b,w} VX,HX,WX:128 : v128 p66 0F {E8,E9} @avx +y2
vpsubus{b,w} VX,HX,WX:128 : v128 p66 0F {D8,D9} @avx +y2
p{mullw,mulhw,mulhuw,muludq,maddwd,sadbw} VX,WX:128 : p66 0F {D5,E5,E4,F4,F5,F6} @sse2 +q
vp{mullw,mulhw,mulhuw,muludq,maddwd} VX,HX,WX:128 : v128 p66 0F {D5,E5,E4,F4,F5} comm @avx +y2
vpsadbw VX,HX,WX:128 : v128 p66 0F F6 comm @avx +y2
pavg{b,w} VX,WX:128 : p66 0F {E0,E3} @sse2 +q
vpavg{b,w} VX,HX,WX:128 : v128 p66 0F {E0,E3} comm @avx +y2
pmax{sw,ub} VX,WX:128 : p66 0F {EE,DE} @sse2 +q
pmin{sw,ub} VX,WX:128 : p66 0F {EA,DA} @sse2 +q
vpmax{sw,ub} VX,HX,WX:128 : v128 p66 0F {EE,DE} comm @avx +y2
vpmin{sw,ub} VX,HX,WX:128 : v128 p66 0F {EA,DA} comm @avx +y2
p{and,or,xor} VX,WX:128 : p66 0F {DB,EB,EF} @sse2 +q
pandn VX,WX:128 : p66 0F DF @sse2 +q
vp{and,or,xor} VX,HX,WX:128 : v128 p66 0F {DB,EB,EF} comm @avx +y2
vpandn VX,HX,WX:128 : v128 p66 0F DF @avx +y2
pcmpeq{b,w,d} VX,WX:128 : p66 0F {74,75,76} @sse2 +q
pcmpgt{b,w,d} VX,WX:128 : p66 0F {64,65,66} @sse2 +q
vpcmpeq{b,w,d} VX,HX,WX:128 : v128 p66 0F {74,75,76} comm @avx +y2
vpcmpgt{b,w,d} VX,HX,WX:128 : v128 p66 0F {64,65,66} @avx +y2
pack{sswb,ssdw,uswb} VX,WX:128 : p66 0F {63,6B,67} @sse2 +q
vpack{sswb,ssdw,uswb} VX,HX,WX:128 : v128 p66 0F {63,6B,67} @avx +y2
punpckl{bw,wd,dq} VX,WX:128 : p66 0F {60,61,62} @sse2 +q
punpckh{bw,wd,dq} VX,WX:128 : p66 0F {68,69,6A} @sse2 +q
punpck{lqdq,hqdq} VX,WX:128 : p66 0F {6C,6D} @sse2
vpunpckl{bw,wd,dq} VX,HX,WX:128 : v128 p66 0F {60,61,62} @avx +y2
vpunpckh{bw,wd,dq} VX,HX,WX:128 : v128 p66 0F {68,69,6A} @avx +y2
vpunpck{lqdq,hqdq} VX,HX,WX:128 : v128 p66 0F {6C,6D} @avx +y2
psll{w,d,q} VX,WX:128 : p66 0F {F1,F2,F3} @sse2 +q
psrl{w,d,q} VX,WX:128 : p66 0F {D1,D2,D3} @sse2 +q
psra{w,d} VX,WX:128 : p66 0F {E1,E2} @sse2 +q
vpsll{w,d,q} VX,HX,WX:128 : v128 p66 0F {F1,F2,F3} @avx
vpsrl{w,d,q} VX,HX,WX:128 : v128 p66 0F {D1,D2,D3} @avx
vpsra{w,d} VX,HX,WX:128 : v128 p66 0F {E1,E2} @avx
vpsll{w,d,q} VY,HY,WX:128 : v256 p66 0F {F1,F2,F3} @avx2
vpsrl{w,d,q} VY,HY,WX:128 : v256 p66 0F {D1,D2,D3} @avx2
vpsra{w,d} VY,HY,WX:128 : v256 p66 0F {E1,E2} @avx2
psll{w,d,q} UX,Ib : p66 0F {71,72,73} /6 @sse2 +q
psrl{w,d,q} UX,Ib : p66 0F {71,72,73} /2 @sse2 +q
psra{w,d} UX,Ib : p66 0F {71,72} /4 @sse2 +q
pslldq UX,Ib : p66 0F 73 /7 @sse2
psrldq UX,Ib : p66 0F 73 /3 @sse2
vpsll{w,d,q} HX,UX,Ib : v128 p66 0F {71,72,73} /6 @avx +y2
vpsrl{w,d,q} HX,UX,Ib : v128 p66 0F {71,72,73} /2 @avx +y2
vpsra{w,d} HX,UX,Ib : v128 p66 0F {71,72} /4 @avx +y2
vpslldq HX,UX,Ib : v128 p66 0F 73 /7 @avx +y2
vpsrldq HX,UX,Ib : v128 p66 0F 73 /3 @avx +y2
pshuf{d,hw,lw} VX,WX:128,Ib : {p66,pf3,pf2} 0F 70 @sse2
pshufw VQ,WQ:64,Ib : 0F 70 @mmx
vpshuf{d,hw,lw} VX,WX:128,Ib : v128 {p66,pf3,pf2} 0F 70 @avx +y2
pmovmskb Gd,UX : p66 0F D7 @sse2 +q
pmovmskb Gq,UX : o64 p66 0F D7 @sse2
pmovmskb Gq,UQ : o64 0F D7 @mmx
vpmovmskb Gd,UX : v128 p66 0F D7 @avx +y2
vpmovmskb Gq,UX : v128 p66 0F D7 @avx +y2
maskmovdqu VX,UX : p66 0F F7 @sse2
vmaskmovdqu VX,UX : v128 p66 0F F7 @avx
maskmovq VQ,UQ : 0F F7 @mmx
pextrw Gd,UX,Ib : p66 0F C5 @sse2
pextrw Gq,UX,Ib : p66 0F C5 @sse2
vpextrw Gd,UX,Ib : v128 p66 0F C5 @avx
vpextrw Gq,UX,Ib : v128 p66 0F C5 @avx
pextrw Gd,UQ,Ib : 0F C5 @mmx
pinsrw VX,Rd,Ib : p66 0F C4 @sse2
pinsrw VX,Rq,Ib : p66 0F C4 @sse2
pinsrw VX,M16,Ib : p66 0F C4 @sse2
vpinsrw VX,HX,Rd,Ib : v128 p66 0F C4 @avx
vpinsrw VX,HX,Rq,Ib : v128 p66 0F C4 @avx
vpinsrw VX,HX,M16,Ib : v128 p66 0F C4 @avx
pinsrw VQ,Rd,Ib : 0F C4 @mmx
pinsrw VQ,Rq,Ib : 0F C4 @mmx
pinsrw VQ,M16,Ib : 0F C4 @mmx
# ---- SSSE3 ----
p{shufb,haddw,haddd,haddsw,maddubsw,hsubw,hsubd,hsubsw,signb,signw,signd,mulhrsw} VX,WX:128 : p66 0F 38 {00,01,02,03,04,05,06,07,08,09,0A,0B} @ssse3 +q
vp{shufb,haddw,haddd,haddsw,maddubsw,hsubw,hsubd,hsubsw,signb,signw,signd} VX,HX,WX:128 : v128 p66 0F 38 {00,01,02,03,04,05,06,07,08,09,0A} @avx +y2
vpmulhrsw VX,HX,WX:128 : v128 p66 0F 38 0B comm @avx +y2
pabs{b,w,d} VX,WX:128 : p66 0F 38 {1C,1D,1E} @ssse3 +q
vpabs{b,w,d} VX,WX:128 : v128 p66 0F 38 {1C,1D,1E} @avx +y2
palignr VX,WX:128,Ib : p66 0F 3A 0F @ssse3 +q
vpalignr VX,HX,WX:128,Ib : v128 p66 0F 3A 0F @avx +y2
# ---- SSE4 ----
pmin{sb,sd,uw,ud} VX,WX:128 : p66 0F 38 {38,39,3A,3B} @sse4.1
pmax{sb,sd,uw,ud} VX,WX:128 : p66 0F 38 {3C,3D,3E,3F} @sse4.1
vpmin{sb,sd,uw,ud} VX,HX,WX:128 : v128 p66 0F 38 {38,39,3A,3B} comm @avx +y2
vpmax{sb,sd,uw,ud} VX,HX,WX:128 : v128 p66 0F 38 {3C,3D,3E,3F} comm @avx +y2
{pmuldq,pcmpeqq,packusdw,pmulld} VX,WX:128 : p66 0F 38 {28,29,2B,40} @sse4.1
vp{muldq,cmpeqq,mulld} VX,HX,WX:128 : v128 p66 0F 38 {28,29,40} comm @avx +y2
vpackusdw VX,HX,WX:128 : v128 p66 0F 38 2B @avx +y2
pcmpgtq VX,WX:128 : p66 0F 38 37 @sse4.2
vpcmpgtq VX,HX,WX:128 : v128 p66 0F 38 37 @avx +y2
pmovsx{bw,bd,bq,wd,wq,dq} VX,WX:{64,32,16,64,32,64} : p66 0F 38 {20,21,22,23,24,25} @sse4.1
pmovzx{bw,bd,bq,wd,wq,dq} VX,WX:{64,32,16,64,32,64} : p66 0F 38 {30,31,32,33,34,35} @sse4.1
vpmovsx{bw,bd,bq,wd,wq,dq} VX,WX:{64,32,16,64,32,64} : v128 p66 0F 38 {20,21,22,23,24,25} @avx
vpmovzx{bw,bd,bq,wd,wq,dq} VX,WX:{64,32,16,64,32,64} : v128 p66 0F 38 {30,31,32,33,34,35} @avx
vpmovsx{bw,bd,bq,wd,wq,dq} VY,WX:{128,64,32,128,64,128} : v256 p66 0F 38 {20,21,22,23,24,25} @avx2
vpmovzx{bw,bd,bq,wd,wq,dq} VY,WX:{128,64,32,128,64,128} : v256 p66 0F 38 {30,31,32,33,34,35} @avx2
ptest VX,WX:128 : p66 0F 38 17 @sse4.1
vptest VX,WX:128 : v128 p66 0F 38 17 @avx +y
phminposuw VX,WX:128 : p66 0F 38 41 @sse4.1
vphminposuw VX,WX:128 : v128 p66 0F 38 41 @avx
pcmp{estrm,estri,istrm,istri} VX,WX:128,Ib : p66 0F 3A {60,61,62,63} @sse4.2
vpcmp{estrm,estri,istrm,istri} VX,WX:128,Ib : v128 p66 0F 3A {60,61,62,63} @avx
pcmp{estrm,estri}l VX,WX:128,Ib : p66 0F 3A {60,61} @sse4.2
pcmp{estrm,estri}q VX,WX:128,Ib : w p66 0F 3A {60,61} @sse4.2
vpcmp{estrm,estri}l VX,WX:128,Ib : v128 p66 0F 3A {60,61} @avx
vpcmp{estrm,estri}q VX,WX:128,Ib : v128 vw1 p66 0F 3A {60,61} @avx
round{ps,pd} VX,WX:128,Ib : p66 0F 3A {08,09} @sse4.1
round{ss,sd} VX,WX:{32,64},Ib : p66 0F 3A {0A,0B} @sse4.1
vround{ps,pd} VX,WX:128,Ib : v128 p66 0F 3A {08,09} @avx +y
vround{ss,sd} VX,HX,WX:{32,64},Ib : v128 p66 0F 3A {0A,0B} @avx
{blendps,blendpd,pblendw,dpps,dppd,mpsadbw} VX,WX:128,Ib : p66 0F 3A {0C,0D,0E,40,41,42} @sse4.1
v{blendps,blendpd,dpps} VX,HX,WX:128,Ib : v128 p66 0F 3A {0C,0D,40} @avx +y
vdppd VX,HX,WX:128,Ib : v128 p66 0F 3A 41 @avx
v{pblendw,mpsadbw} VX,HX,WX:128,Ib : v128 p66 0F 3A {0E,42} @avx +y2
insertps VX,WX:32,Ib : p66 0F 3A 21 @sse4.1
vinsertps VX,HX,WX:32,Ib : v128 p66 0F 3A 21 @avx
blendv{ps,pd} VX,WX:128,X0 : p66 0F 38 {14,15} @sse4.1
blendv{ps,pd} VX,WX:128 : p66 0F 38 {14,15} @sse4.1
pblendvb VX,WX:128,X0 : p66 0F 38 10 @sse4.1
pblendvb VX,WX:128 : p66 0F 38 10 @sse4.1
vblendv{ps,pd} VX,HX,WX:128,LX : v128 p66 0F 3A {4A,4B} @avx +y
vpblendvb VX,HX,WX:128,LX : v128 p66 0F 3A 4C @avx +y2
pextrb Rd,VX,Ib : p66 0F 3A 14 @sse4.1
pextrb Rq,VX,Ib : o64 p66 0F 3A 14 @sse4.1
pextrb M8,VX,Ib : p66 0F 3A 14 @sse4.1
pextrw Rd,VX,Ib : p66 0F 3A 15 @sse4.1
pextrw Rq,VX,Ib : o64 p66 0F 3A 15 @sse4.1
pextrw M16,VX,Ib : p66 0F 3A 15 @sse4.1
pextrd Ed,VX,Ib : p66 0F 3A 16 @sse4.1
pextrq Eq,VX,Ib : p66 w 0F 3A 16 @sse4.1
extractps Rd,VX,Ib : p66 0F 3A 17 @sse4.1
extractps Rq,VX,Ib : o64 p66 0F 3A 17 @sse4.1
extractps M32,VX,Ib : p66 0F 3A 17 @sse4.1
vpextrb Rd,VX,Ib : v128 p66 0F 3A 14 @avx
vpextrb Rq,VX,Ib : v128 p66 0F 3A 14 @avx
vpextrb M8,VX,Ib : v128 p66 0F 3A 14 @avx
vpextrw Rd,VX,Ib : v128 p66 0F 3A 15 @avx
vpextrw Rq,VX,Ib : v128 p66 0F 3A 15 @avx
vpextrw M16,VX,Ib : v128 p66 0F 3A 15 @avx
vpextrd Ed,VX,Ib : v128 p66 0F 3A 16 @avx
vpextrq Eq,VX,Ib : v128 p66 vw1 0F 3A 16 @avx
vextractps Rd,VX,Ib : v128 p66 0F 3A 17 @avx
vextractps Rq,VX,Ib : v128 p66 0F 3A 17 @avx
vextractps M32,VX,Ib : v128 p66 0F 3A 17 @avx
pinsrb VX,Rd,Ib : p66 0F 3A 20 @sse4.1
pinsrb VX,Rq,Ib : p66 0F 3A 20 @sse4.1
pinsrb VX,M8,Ib : p66 0F 3A 20 @sse4.1
pinsrd VX,Ed,Ib : p66 0F 3A 22 @sse4.1
pinsrq VX,Eq,Ib : p66 w 0F 3A 22 @sse4.1
vpinsrb VX,HX,Rd,Ib : v128 p66 0F 3A 20 @avx
vpinsrb VX,HX,Rq,Ib : v128 p66 0F 3A 20 @avx
vpinsrb VX,HX,M8,Ib : v128 p66 0F 3A 20 @avx
vpinsrd VX,HX,Ed,Ib : v128 p66 0F 3A 22 @avx
vpinsrq VX,HX,Eq,Ib : v128 p66 vw1 0F 3A 22 @avx
# ---- SSE3 ----
addsub{ps,pd} VX,WX:128 : {pf2,p66} 0F D0 @sse3
hadd{ps,pd} VX,WX:128 : {pf2,p66} 0F 7C @sse3
hsub{ps,pd} VX,WX:128 : {pf2,p66} 0F 7D @sse3
vaddsub{ps,pd} VX,HX,WX:128 : v128 {pf2,p66} 0F D0 @avx +y
vhadd{ps,pd} VX,HX,WX:128 : v128 {pf2,p66} 0F 7C @avx +y
vhsub{ps,pd} VX,HX,WX:128 : v128 {pf2,p66} 0F 7D @avx +y
# ---- AES, PCLMUL, SHA ----
aes{enc,enclast,dec,declast} VX,WX:128 : p66 0F 38 {DC,DD,DE,DF} @aes
vaes{enc,enclast,dec,declast} VX,HX,WX:128 : v128 p66 0F 38 {DC,DD,DE,DF} @avx+aes
aesimc VX,WX:128 : p66 0F 38 DB @aes
vaesimc VX,WX:128 : v128 p66 0F 38 DB @avx+aes
aeskeygenassist VX,WX:128,Ib : p66 0F 3A DF @aes
vaeskeygenassist VX,WX:128,Ib : v128 p66 0F 3A DF @avx+aes
pclmulqdq VX,WX:128,Ib : p66 0F 3A 44 @pclmul
vpclmulqdq VX,HX,WX:128,Ib : v128 p66 0F 3A 44 @avx+pclmul
pclmul{lql,hql,lqh,hqh}qdq VX,WX:128 : p66 0F 3A 44 imm={00,01,10,11} @pclmul
vpclmul{lql,hql,lqh,hqh}qdq VX,HX,WX:128 : v128 p66 0F 3A 44 imm={00,01,10,11} @avx+pclmul
sha1rnds4 VX,WX:128,Ib : 0F 3A CC @sha
sha{1nexte,1msg1,1msg2,256msg1,256msg2} VX,WX:128 : 0F 38 {C8,C9,CA,CC,CD} @sha
sha256rnds2 VX,WX:128,X0 : 0F 38 CB @sha
sha256rnds2 VX,WX:128 : 0F 38 CB @sha
vldmxcsr M32 : v128 0F AE /2 @avx
vstmxcsr M32 : v128 0F AE /3 @avx
vzeroupper - : v128 0F 77 @avx
vzeroall - : v256 0F 77 @avx
"#;
const X87: &str = r#"
fld{,s} M32 : D9 /0
fld{,l} M64 : DD /0
fld{,t} M80 : DB /5
fld STi : D9 C0 +r
fst{,s} M32 : D9 /2
fst{,l} M64 : DD /2
fst STi : DD D0 +r
fstp{,s} M32 : D9 /3
fstp{,l} M64 : DD /3
fstp{,t} M80 : DB /7
fstp STi : DD D8 +r
fild{,s} M16 : DF /0
fild{,l} M32 : DB /0
fild{,ll,q} M64 : DF /5
fist{,s} M16 : DF /2
fist{,l} M32 : DB /2
fistp{,s} M16 : DF /3
fistp{,l} M32 : DB /3
fistp{,ll,q} M64 : DF /7
fisttp{,s} M16 : DF /1 @sse3
fisttp{,l} M32 : DB /1 @sse3
fisttp{,ll,q} M64 : DD /1 @sse3
fbld M80 : DF /4
fbstp M80 : DF /6
[fadd,fmul,fcom,fcomp,fsub,fsubr,fdiv,fdivr] M32 : D8 /[0,1,2,3,4,5,6,7]
[fadd,fmul,fcom,fcomp,fsub,fsubr,fdiv,fdivr]s M32 : D8 /[0,1,2,3,4,5,6,7]
[fadd,fmul,fcom,fcomp,fsub,fsubr,fdiv,fdivr] M64 : DC /[0,1,2,3,4,5,6,7]
[fadd,fmul,fcom,fcomp,fsub,fsubr,fdiv,fdivr]l M64 : DC /[0,1,2,3,4,5,6,7]
[fiadd,fimul,ficom,ficomp,fisub,fisubr,fidiv,fidivr] M16 : DE /[0,1,2,3,4,5,6,7]
[fiadd,fimul,ficom,ficomp,fisub,fisubr,fidiv,fidivr]s M16 : DE /[0,1,2,3,4,5,6,7]
[fiadd,fimul,ficom,ficomp,fisub,fisubr,fidiv,fidivr] M32 : DA /[0,1,2,3,4,5,6,7]
[fiadd,fimul,ficom,ficomp,fisub,fisubr,fidiv,fidivr]l M32 : DA /[0,1,2,3,4,5,6,7]
[fadd,fmul,fsub,fsubr,fdiv,fdivr] ST0,STi : D8 [C0,C8,E0,E8,F0,F8] +r
[fadd,fmul,fsub,fsubr,fdiv,fdivr] STi,ST0 : DC [C0,C8,E8,E0,F8,F0] +r
[faddp,fmulp,fsubp,fsubrp,fdivp,fdivrp] STi,ST0 : DE [C0,C8,E8,E0,F8,F0] +r
fucomi - : DB E9
fucomip - : DF E9
fcomi - : DB F1
fcomip - : DF F1
[faddp,fmulp,fsubp,fsubrp,fdivp,fdivrp] - : DE [C1,C9,E9,E1,F9,F1]
fcom STi : D8 D0 +r
fcom - : D8 D1
fcomp STi : D8 D8 +r
fcomp - : D8 D9
fcompp - : DE D9
fucom STi : DD E0 +r
fucom - : DD E1
fucomp STi : DD E8 +r
fucomp - : DD E9
fucompp - : DA E9
fxch STi : D9 C8 +r
fxch - : D9 C9
fcomi{,p} ST0,STi : {DB,DF} F0 +r @x87
fucomi{,p} ST0,STi : {DB,DF} E8 +r @x87
fcomi{,p} STi : {DB,DF} F0 +r @x87
fucomi{,p} STi : {DB,DF} E8 +r @x87
fcmov[b,e,be,u] ST0,STi : DA [C0,C8,D0,D8] +r
fcmovn[b,e,be,u] ST0,STi : DB [C0,C8,D0,D8] +r
ffree STi : DD C0 +r
ffreep STi : DF C0 +r
[fchs,fabs,ftst,fxam,fld1,fldl2t,fldl2e,fldpi,fldlg2,fldln2,fldz] - : D9 [E0,E1,E4,E5,E8,E9,EA,EB,EC,ED,EE]
[f2xm1,fyl2x,fptan,fpatan,fxtract,fprem1,fdecstp,fincstp,fprem,fyl2xp1,fsqrt,fsincos,frndint,fscale,fsin,fcos] - : D9 [F0,F1,F2,F3,F4,F5,F6,F7,F8,F9,FA,FB,FC,FD,FE,FF]
fnop - : D9 D0
fninit - : DB E3
finit - : 9B DB E3
fnclex - : DB E2
fclex - : 9B DB E2
fnstsw AX : DF E0
fstsw AX : 9B DF E0
fnstsw M16 : DD /7
fstsw M16 : 9B DD /7
fnstcw M16 : D9 /7
fstcw M16 : 9B D9 /7
fldcw M16 : D9 /5
fnstenv M : D9 /6
fstenv M : 9B D9 /6
fldenv M : D9 /4
fnsave M : DD /6
fsave M : 9B DD /6
frstor M : DD /4
"#;
