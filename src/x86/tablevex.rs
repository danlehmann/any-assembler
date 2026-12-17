//! VEX-only instructions: AVX/AVX2 specials, FMA and BMI.

use std::fmt::Write;

pub fn all(t: &mut String) {
    t.push_str(VEX);
    t.push_str(GATHER);
    // CMPccXADD: `cmp<cc>xadd` with the condition in the low opcode nibble.
    const CC: [&[&str]; 16] = [
        &["o"],
        &["no"],
        &["b", "c", "nae"],
        &["ae", "nb", "nc"],
        &["e", "z"],
        &["ne", "nz"],
        &["be", "na"],
        &["a", "nbe"],
        &["s"],
        &["ns"],
        &["p", "pe"],
        &["np", "po"],
        &["l", "nge"],
        &["ge", "nl"],
        &["le", "ng"],
        &["g", "nle"],
    ];
    for (i, names) in CC.iter().enumerate() {
        let list: Vec<String> = names.iter().map(|n| format!("cmp{n}xadd")).collect();
        for (mem, g, b, w) in [(32, "Gd", "Bd", ""), (64, "Gq", "Bq", " vw1")] {
            let _ = writeln!(
                t,
                "{} M{mem},{g},{b} : v0 p66{w} 0F 38 {:02X} @cmpccxadd",
                list.join("/"),
                0xE0 + i
            );
        }
    }
    // FMA: opcode = base + 0x10 * (order index); scalar forms are one higher.
    for (name, base) in [
        ("fmadd", 0x98u8),
        ("fmsub", 0x9a),
        ("fnmadd", 0x9c),
        ("fnmsub", 0x9e),
    ] {
        for (i, order) in ["132", "213", "231"].iter().enumerate() {
            let code = base + 0x10 * i as u8;
            for (sfx, w) in [("ps", ""), ("pd", " vw1")] {
                let _ = writeln!(
                    t,
                    "v{name}{order}{sfx} VX,HX,WX:128 : v128 p66{w} 0F 38 {code:02X} @fma +y"
                );
            }
            for (sfx, w, mem) in [("ss", "", 32), ("sd", " vw1", 64)] {
                let _ = writeln!(
                    t,
                    "v{name}{order}{sfx} VX,HX,WX:{mem} : v128 p66{w} 0F 38 {:02X} @fma",
                    code + 1
                );
            }
        }
    }
    for (name, base) in [("fmaddsub", 0x96u8), ("fmsubadd", 0x97)] {
        for (i, order) in ["132", "213", "231"].iter().enumerate() {
            let code = base + 0x10 * i as u8;
            for (sfx, w) in [("ps", ""), ("pd", " vw1")] {
                let _ = writeln!(
                    t,
                    "v{name}{order}{sfx} VX,HX,WX:128 : v128 p66{w} 0F 38 {code:02X} @fma +y"
                );
            }
        }
    }
}

const VEX: &str = r#"
vbroadcastss VX,M32 : v128 p66 0F 38 18 @avx
vbroadcastss VY,M32 : v256 p66 0F 38 18 @avx
vbroadcastss VX,UX : v128 p66 0F 38 18 @avx2
vbroadcastss VY,UX : v256 p66 0F 38 18 @avx2
vbroadcastsd VY,M64 : v256 p66 0F 38 19 @avx
vbroadcastsd VY,UX : v256 p66 0F 38 19 @avx2
vbroadcastf128 VY,M128 : v256 p66 0F 38 1A @avx
vbroadcasti128 VY,M128 : v256 p66 0F 38 5A @avx2
vpbroadcast{b,w,d,q} VX,WX:{8,16,32,64} : v128 p66 0F 38 {78,79,58,59} @avx2 +y
vextractf128 WX:128,VY,Ib : v256 p66 0F 3A 19 @avx
vextracti128 WX:128,VY,Ib : v256 p66 0F 3A 39 @avx2
vinsertf128 VY,HY,WX:128,Ib : v256 p66 0F 3A 18 @avx
vinserti128 VY,HY,WX:128,Ib : v256 p66 0F 3A 38 @avx2
vperm2f128 VY,HY,WY:256,Ib : v256 p66 0F 3A 06 @avx
vperm2i128 VY,HY,WY:256,Ib : v256 p66 0F 3A 46 @avx2
vpermil{ps,pd} VX,HX,WX:128 : v128 p66 0F 38 {0C,0D} @avx +y
vpermil{ps,pd} VX,WX:128,Ib : v128 p66 0F 3A {04,05} @avx +y
vperm{q,pd} VY,WY:256,Ib : v256 p66 vw1 0F 3A {00,01} @avx2
vperm{d,ps} VY,HY,WY:256 : v256 p66 0F 38 {36,16} @avx2
vpblendd VX,HX,WX:128,Ib : v128 p66 0F 3A 02 @avx2 +y
vtest{ps,pd} VX,WX:128 : v128 p66 0F 38 {0E,0F} @avx +y
vmaskmov{ps,pd} VX,HX,M128 : v128 p66 0F 38 {2C,2D} @avx
vmaskmov{ps,pd} VY,HY,M256 : v256 p66 0F 38 {2C,2D} @avx
vmaskmov{ps,pd} M128,HX,VX : v128 p66 0F 38 {2E,2F} @avx
vmaskmov{ps,pd} M256,HY,VY : v256 p66 0F 38 {2E,2F} @avx
vpmaskmovd VX,HX,M128 : v128 p66 0F 38 8C @avx2
vpmaskmovd VY,HY,M256 : v256 p66 0F 38 8C @avx2
vpmaskmovd M128,HX,VX : v128 p66 0F 38 8E @avx2
vpmaskmovd M256,HY,VY : v256 p66 0F 38 8E @avx2
vpmaskmovq VX,HX,M128 : v128 p66 vw1 0F 38 8C @avx2
vpmaskmovq VY,HY,M256 : v256 p66 vw1 0F 38 8C @avx2
vpmaskmovq M128,HX,VX : v128 p66 vw1 0F 38 8E @avx2
vpmaskmovq M256,HY,VY : v256 p66 vw1 0F 38 8E @avx2
vpsllvd VX,HX,WX:128 : v128 p66 0F 38 47 @avx2 +y
vpsllvq VX,HX,WX:128 : v128 p66 vw1 0F 38 47 @avx2 +y
vpsrlvd VX,HX,WX:128 : v128 p66 0F 38 45 @avx2 +y
vpsrlvq VX,HX,WX:128 : v128 p66 vw1 0F 38 45 @avx2 +y
vpsravd VX,HX,WX:128 : v128 p66 0F 38 46 @avx2 +y
vcvtph2ps VX,WX:64 : v128 p66 0F 38 13 @f16c
vcvtph2ps VY,WX:128 : v256 p66 0F 38 13 @f16c
vcvtps2ph WX:64,VX,Ib : v128 p66 0F 3A 1D @f16c
vcvtps2ph WX:128,VY,Ib : v256 p66 0F 3A 1D @f16c
andn Gy,By,Ey : v0 0F 38 F2 @bmi
blsi By,Ey : v0 0F 38 F3 /3 @bmi
blsmsk By,Ey : v0 0F 38 F3 /2 @bmi
blsr By,Ey : v0 0F 38 F3 /1 @bmi
bextr Gy,Ey,By : v0 0F 38 F7 @bmi
bzhi Gy,Ey,By : v0 0F 38 F5 @bmi2
mulx Gy,By,Ey : v0 pf2 0F 38 F6 @bmi2
pdep Gy,By,Ey : v0 pf2 0F 38 F5 @bmi2
pext Gy,By,Ey : v0 pf3 0F 38 F5 @bmi2
rorx Gy,Ey,Ib : v0 pf2 0F 3A F0 @bmi2
sarx Gy,Ey,By : v0 pf3 0F 38 F7 @bmi2
shlx Gy,Ey,By : v0 p66 0F 38 F7 @bmi2
shrx Gy,Ey,By : v0 pf2 0F 38 F7 @bmi2
"#;

pub const GATHER: &str = r#"
vgatherdps VX,VSX,HX : v128 p66 0F 38 92 @avx2
vgatherdps VY,VSY,HY : v256 p66 0F 38 92 @avx2
vgatherdpd VX,VSX,HX : v128 p66 vw1 0F 38 92 @avx2
vgatherdpd VY,VSX,HY : v256 p66 vw1 0F 38 92 @avx2
vgatherqps VX,VSX,HX : v128 p66 0F 38 93 @avx2
vgatherqps VX,VSY,HX : v256 p66 0F 38 93 @avx2
vgatherqpd VX,VSX,HX : v128 p66 vw1 0F 38 93 @avx2
vgatherqpd VY,VSY,HY : v256 p66 vw1 0F 38 93 @avx2
vpgatherdd VX,VSX,HX : v128 p66 0F 38 90 @avx2
vpgatherdd VY,VSY,HY : v256 p66 0F 38 90 @avx2
vpgatherdq VX,VSX,HX : v128 p66 vw1 0F 38 90 @avx2
vpgatherdq VY,VSX,HY : v256 p66 vw1 0F 38 90 @avx2
vpgatherqd VX,VSX,HX : v128 p66 0F 38 91 @avx2
vpgatherqd VX,VSY,HX : v256 p66 0F 38 91 @avx2
vpgatherqq VX,VSX,HX : v128 p66 vw1 0F 38 91 @avx2
vpgatherqq VY,VSY,HY : v256 p66 vw1 0F 38 91 @avx2
"#;
