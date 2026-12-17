"""Feature classification of EVEX mnemonics (LLVM's disassembler and assembler do not gate on
-mattr, so the ISA extension of each instruction comes from the Intel SDM)."""
import os
import re

# Out of scope: APX (EVEX-promoted legacy / BMI / kmov), AMX, Xeon Phi, AVX-512 BMM.
APX = {"andn", "bextr", "blsr", "bzhi", "mulx", "pdep", "pext", "rorx", "sarx", "shlx", "shrx",
       "kmovb", "kmovd", "kmovq", "kmovw", "tilemovrow", "blsi", "blsmsk", "ldtilecfg", "sttilecfg", "vbitrevb", "vbmacor16x16x16",
       "vbmacxor16x16x16"}
PHI = {"v4fmaddps", "v4fmaddss", "v4fnmaddps", "v4fnmaddss", "vp4dpwssd", "vp4dpwssds",
       "vexp2pd", "vexp2ps", "vrcp28pd", "vrcp28ps", "vrcp28sd", "vrcp28ss", "vrsqrt28pd",
       "vrsqrt28ps", "vrsqrt28sd", "vrsqrt28ss"}
# AVX10.2 additions (not AVX-512 nor AVX10.1)
AVX102 = set("""vaddbf16 vcmpbf16 vcomisbf16 vcomxsd vcomxsh vcomxss vucomxsd vucomxsh vucomxss
vcvt2ph2bf8 vcvt2ph2bf8s vcvt2ph2hf8 vcvt2ph2hf8s vcvt2ps2phx vcvtbf162ibs vcvtbf162iubs
vcvtbiasph2bf8 vcvtbiasph2bf8s vcvtbiasph2hf8 vcvtbiasph2hf8s vcvthf82ph vcvtph2bf8 vcvtph2bf8s
vcvtph2hf8 vcvtph2hf8s vcvtph2ibs vcvtph2iubs vcvtps2ibs vcvtps2iubs vcvttbf162ibs
vcvttbf162iubs vcvttpd2dqs vcvttpd2qqs vcvttpd2udqs vcvttpd2uqqs vcvttph2ibs vcvttph2iubs
vcvttps2dqs vcvttps2ibs vcvttps2iubs vcvttps2qqs vcvttps2udqs vcvttps2uqqs vcvttsd2sis
vcvttsd2usis vcvttss2sis vcvttss2usis vdivbf16 vdpphps vfpclassbf16 vgetexpbf16 vgetmantbf16
vmaxbf16 vminbf16 vminmaxbf16 vminmaxpd vminmaxph vminmaxps vminmaxsd vminmaxsh vminmaxss
vmovrsb vmovrsd vmovrsq vmovrsw vmulbf16 vrcpbf16 vreducebf16 vrndscalebf16 vrsqrtbf16
vscalefbf16 vsqrtbf16 vsubbf16 vpdpbssd vpdpbssds vpdpbsud vpdpbsuds vpdpbuud vpdpbuuds
vpdpwsud vpdpwsuds vpdpwusd vpdpwusds vpdpwuud vpdpwuuds vmpsadbw vsm4key4 vsm4rnds4
vcvttpd2dqs""".split())


# With EVEX_AVX102=1 the classification is inverted: only the AVX10.2 additions are in scope
# (see avx102.py), the rest of the EVEX table is generated without them.
AVX102_RUN = bool(os.environ.get("EVEX_AVX102"))


def is_form_out(f):
    """Forms of otherwise in-scope mnemonics that only exist in AVX10.2: the zero-extending
    register-to-register `vmovd`/`vmovw` (opcode 0F 7E / map5 6E with the F3 prefix)."""
    new = f["mnem"] in ("vmovd", "vmovw") and f["ops"] == ["VX", "UX"]
    return not new if AVX102_RUN and f["mnem"] in ("vmovd", "vmovw") else new


def is_out(m):
    if AVX102_RUN:
        return m not in AVX102 and m != "vmovd" and m != "vmovw"
    if m.startswith("cmp") and m.endswith("xadd"):
        return True
    return m in APX or m in PHI or m in AVX102 or m.endswith("bf16") and m not in (
        "vcvtneps2bf16", "vcvtne2ps2bf16") or m.startswith(("tcvt", "t"))


def words(s):
    return set(s.split())


DQ = words("""vandpd vandps vandnpd vandnps vorpd vorps vxorpd vxorps vbroadcastf32x2 vbroadcastf32x8
vbroadcastf64x2 vbroadcasti32x2 vbroadcasti32x8 vbroadcasti64x2 vcvtpd2qq vcvtpd2uqq vcvtps2qq
vcvtps2uqq vcvttpd2qq vcvttpd2uqq vcvttps2qq vcvttps2uqq vcvtqq2pd vcvtqq2ps vcvtuqq2pd
vcvtuqq2ps vextractf32x8 vextractf64x2 vextracti32x8 vextracti64x2 vinsertf32x8 vinsertf64x2
vinserti32x8 vinserti64x2 vfpclasspd vfpclassps vfpclasssd vfpclassss vpmovd2m vpmovq2m
vpmovm2d vpmovm2q vpmullq vrangepd vrangeps vrangesd vrangess vreducepd vreduceps vreducesd
vreducess vpextrd vpextrq vpinsrd vpinsrq""")
BW = words("""vpabsb vpabsw vpackssdw vpacksswb vpackusdw vpackuswb vpaddb vpaddw vpaddsb vpaddsw
vpaddusb vpaddusw vpalignr vpavgb vpavgw vpblendmb vpblendmw vpbroadcastb vpbroadcastw vpcmpb
vpcmpub vpcmpw vpcmpuw vpcmpeqb vpcmpeqw vpcmpgtb vpcmpgtw vpermw vpermi2w vpermt2w vpextrb
vpextrw vpinsrb vpinsrw vpmaddubsw vpmaddwd vpmaxsb vpmaxsw vpmaxub vpmaxuw vpminsb vpminsw
vpminub vpminuw vpmovb2m vpmovw2m vpmovm2b vpmovm2w vpmovwb vpmovswb vpmovuswb vpmovsxbw
vpmovzxbw vpmulhrsw vpmulhuw vpmulhw vpmullw vpsadbw vpshufb vpshufhw vpshuflw vpsllw vpsllvw
vpsraw vpsravw vpsrlw vpsrlvw vpslldq vpsrldq vpsubb vpsubw vpsubsb vpsubsw vpsubusb vpsubusw
vpunpckhbw vpunpckhwd vpunpcklbw vpunpcklwd vptestmb vptestmw vptestnmb vptestnmw vmovdqu8
vmovdqu16 vdbpsadbw""")
CD = words("vpconflictd vpconflictq vplzcntd vplzcntq vpbroadcastmb2q vpbroadcastmw2d")
IFMA = words("vpmadd52huq vpmadd52luq")
VBMI = words("vpermb vpermi2b vpermt2b vpmultishiftqb")
VBMI2 = words("""vpcompressb vpcompressw vpexpandb vpexpandw vpshldw vpshldd vpshldq vpshldvw
vpshldvd vpshldvq vpshrdw vpshrdd vpshrdq vpshrdvw vpshrdvd vpshrdvq""")
VNNI = words("vpdpbusd vpdpbusds vpdpwssd vpdpwssds")
BITALG = words("vpopcntb vpopcntw vpshufbitqmb")
VPOPCNTDQ = words("vpopcntd vpopcntq")
BF16 = words("vcvtne2ps2bf16 vcvtneps2bf16 vdpbf16ps")
VP2I = words("vp2intersectd vp2intersectq")


def features(m, mp):
    """Feature names (without the AVX-512VL requirement) of an EVEX mnemonic."""
    if AVX102_RUN:
        return ["movrs", "avx10.2"] if m.startswith("vmovrs") else ["avx10.2"]
    if mp in (5, 6):
        return ["avx512fp16"]
    if m in DQ:
        return ["avx512dq"]
    if m in BW:
        return ["avx512bw"]
    if m in CD:
        return ["avx512cd"]
    if m in IFMA:
        return ["avx512ifma"]
    if m in VBMI:
        return ["avx512vbmi"]
    if m in VBMI2:
        return ["avx512vbmi2"]
    if m in VNNI:
        return ["avx512vnni"]
    if m in BITALG:
        return ["avx512bitalg"]
    if m in VPOPCNTDQ:
        return ["avx512vpopcntdq"]
    if m in BF16:
        return ["avx512bf16"]
    if m in VP2I:
        return ["avx512vp2intersect"]
    if m.startswith("vgf2p8"):
        return ["gfni", "avx512bw"]
    if m.startswith("vaes"):
        return ["vaes", "avx512f"]
    if m == "vpclmulqdq":
        return ["vpclmulqdq", "avx512f"]
    return ["avx512f"]
