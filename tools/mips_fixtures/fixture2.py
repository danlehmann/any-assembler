#!/usr/bin/env python3
"""fixture2.py VARIANT CPU OUTDIR INPUT... -- classify every candidate line.

Writes OUTDIR/insns_CPU.s (LLVM accepts, we match), OUTDIR/rejects_CPU.s (LLVM rejects
and so do we; a deterministic sample) and OUTDIR/allow_CPU.txt (kind<TAB>reason<TAB>line)
for lines where we deliberately differ.  Unclassified differences are printed and cause
a non-zero exit.
"""
import subprocess, sys, re, os, tempfile, shutil, atexit
HERE=os.path.dirname(os.path.abspath(__file__))
REPO=os.path.abspath(os.path.join(HERE,'..','..'))
# Assembler under test; override with MIPS_FIXTURE_BIN.
BIN=os.environ.get('MIPS_FIXTURE_BIN',os.path.join(REPO,'target','debug','any-assembler'))
variant, cpucfg, outdir = sys.argv[1:4]
INPUTS = sys.argv[4:]
# `cpu` or `cpu:ext,ext` (extensions as in --extensions; llc gets them as -mattr=+ext,...);
# HEADER_LINES (env, `;;`-separated) are placed before the candidate lines; TAG_SUFFIX (env)
# is appended to the output file names.
cpu, _, ext = cpucfg.partition(':')
tag = cpu + ('_' + ext.replace(',', '_') if ext else '') + os.environ.get('TAG_SUFFIX', '')
attr = ','.join('+' + e for e in ext.split(',')) if ext else ''
HEADER = [l for l in os.environ.get('HEADER_LINES', '').split(';;') if l]
T={'be32':'mips','le32':'mipsel','be64':'mips64','le64':'mips64el'}[variant]
FOOT=["foo:", ".word 0x7f7f7f7f", "bar:", ".word 0x7e7e7e7e"]
tmp=tempfile.mkdtemp(prefix='mips_fx_')
atexit.register(shutil.rmtree,tmp,True)
def ref(ls):
    p=os.path.join(tmp,'r.s'); open(p,'w').write('\n'.join(HEADER+ls+FOOT)+'\n')
    env=dict(os.environ)
    if attr: env['MIPS_FIXTURE_ATTR']=attr
    else: env.pop('MIPS_FIXTURE_ATTR',None)
    return subprocess.run([os.path.join(HERE,'llc_link.sh'),variant,cpu,p],capture_output=True,text=True,env=env)
def mine(ls):
    p=os.path.join(tmp,'m.s'); open(p,'w').write('\n'.join(HEADER+ls+FOOT)+'\n')
    r=subprocess.run([BIN,p,'-o',tmp+'/m.bin','--target',T,'--cpu',cpu,'--base','0x1000']+(['--extensions',ext] if ext else []),capture_output=True,text=True)
    if r.returncode!=0:
        if os.environ.get('FXDEBUG') and len(ls)>1: print('OURS FAILED:',r.stderr[:300])
        return None
    return open(tmp+'/m.bin','rb').read().hex()
def find_bad(ls):
    if ref(ls).returncode==0: return []
    if len(ls)==1: return list(ls)
    h=len(ls)//2
    return find_bad(ls[:h])+find_bad(ls[h:])
def refhex(ls):
    r=ref(ls)
    return r.stdout.strip().split('\n')[-1] if r.returncode==0 else None
lines=[]; seen=set()
for f in sys.argv[4:]:
    for l in open(f).read().split('\n'):
        l=l.strip()
        if l and l not in seen and not l.startswith('.') and not l.startswith('#'):
            seen.add(l); lines.append(l)
def split_segments(h,mark_hex):
    # The marker can sit at any halfword boundary in microMIPS code.
    segs=[[]]; start=0; i=0
    while i+8<=len(h):
        if h[i:i+8]==mark_hex:
            segs[-1]=h[start:i]; segs.append([]); i+=8; start=i
        else: i+=2
    segs[-1]=h[start:]
    return segs
def classify(lines):
    cur=lines; rejected=[]
    while True:
        r=ref(cur)
        if r.returncode==0: break
        errs=sorted({int(m) for m in re.findall(r'<inline asm>:(\d+):\d+: error',r.stderr)})
        # module asm line numbers are relative to the asm blob (1-based)
        bad_idx={e-2-len(HEADER) for e in errs}
        if not errs or not any(0<=i<len(cur) for i in bad_idx):
            bad=find_bad(cur)
            if not bad: print('ref failed and no culprit found'); sys.exit(2)
            rejected+=bad
            bs=set(bad)
            cur=[l for l in cur if l not in bs]
            continue
        rejected+=[cur[i] for i in sorted(bad_idx) if 0<=i<len(cur)]
        cur=[l for i,l in enumerate(cur) if i not in bad_idx]
    we_accept=[l for l in rejected if mine([l]) is not None]
    rejected_ok=[l for l in rejected if l not in we_accept]
    keep=[]; we_reject=[]
    for l in cur:
        (we_reject if mine([l]) is None else keep).append(l)
    diff=[]
    MARK=0xdeadbeef
    le=variant.startswith('le')
    mark_hex=(MARK.to_bytes(4,'little' if le else 'big')).hex()
    segments=lambda h,n: split_segments(h,mark_hex)
    while keep:
        inter=[]
        for l in keep: inter+= [l,'.word 0xdeadbeef']
        rh=refhex(inter); mh=mine(inter)
        if rh is None or mh is None:
            if rh is None: print(ref(inter).stderr[:3000])
            print('interleaved compile failed',rh is None,mh is None); sys.exit(2)
        rs=segments(rh,len(keep)); ms=segments(mh,len(keep))
        if len(rs)!=len(ms) or len(rs)!=len(keep)+1:
            print('marker mismatch',len(rs),len(ms),len(keep)); sys.exit(2)
        new=[l for i,l in enumerate(keep) if rs[i]!=ms[i]]
        # A branch to a label only differs when something before it changed
        # the layout; remove the layout-changing lines first.
        firm=[l for i,l in enumerate(keep) if rs[i]!=ms[i] and (len(rs[i])!=len(ms[i]) or ('foo' not in l and 'bar' not in l))]
        if firm: new=firm
        if os.environ.get('FXDEBUG'):
            for l in new[:3]: print('DBG',l)
        if not new: break
        diff+=new
        ns=set(new)
        keep=[l for l in keep if l not in ns]
    return keep,rejected,we_accept,we_reject,diff,rejected_ok

keep=[];rejected=[];we_accept=[];we_reject=[];diff=[];rejected_ok=[]
CH=350
for i in range(0,len(lines),CH):
    r=classify(lines[i:i+CH])
    for acc,x in zip((keep,rejected,we_accept,we_reject,diff,rejected_ok),r): acc+=x
sys.path.insert(0,HERE)
from reasons import reason, Facts
import mdis
def micro_state():
    micro='micromips' in ext.split(',')
    for h in HEADER:
        if h.strip()=='.set micromips': micro=True
        elif h.strip()=='.set nomicromips': micro=False
    return micro
MICRO=micro_state()
HDR_EXT=[h.split()[1] for h in HEADER if h.startswith('.set ') and h.split()[1] in
         ('dsp','dspr2','dspr3','mt','msa','virt','eva','crc','ginv','fp64')]
DEXT=','.join([e for e in ext.split(',') if e]+HDR_EXT+(['micromips'] if MICRO and 'micromips' not in ext.split(',') else []))
def facts_for(lines,want_llc,want_ours):
    """llc/our bytes and their disassembly for each line, from chunks with marker words."""
    mark_hex=(0xdeadbeef.to_bytes(4,'little' if variant.startswith('le') else 'big')).hex()
    res={}
    for i in range(0,len(lines),CH):
        chunk=lines[i:i+CH]
        inter=[]
        for l in chunk: inter+=[l,'.word 0xdeadbeef']
        rs=split_segments(refhex(inter),mark_hex) if want_llc else None
        ms=split_segments(mine(inter),mark_hex) if want_ours else None
        for k,l in enumerate(chunk):
            res[l]=[rs[k] if rs else None, ms[k] if ms else None]
    dis={}
    for hx in {h for v in res.values() for h in v if h}:
        pass
    items=sorted({h for v in res.values() for h in v if h})
    for i in range(0,len(items),CH):
        part=items[i:i+CH]
        for h,d in zip(part,mdis.disassemble(variant,cpu,DEXT,MICRO,part)): dis[h]=d
    # A segment that decodes to nothing (an odd-sized neighbour shifted the alignment) is
    # decoded on its own.
    for h in [h for h in items if h and not dis.get(h)]:
        dis[h]=mdis.disassemble(variant,cpu,DEXT,MICRO,[h])[0]
    return {l:Facts(l,v[0],v[1],dis.get(v[0]) if v[0] else None,dis.get(v[1]) if v[1] else None,
                    cpu,ext,MICRO,variant,bool(HEADER)) for l,v in res.items()}
allow=[]; unclassified=[]
for kind,ls,wl,wo in (('reject',we_reject,True,False),('differ',diff,True,True),('accept',we_accept,False,True)):
    F=facts_for(ls,wl,wo) if ls else {}
    for l in ls:
        r=reason(kind,F[l])
        if r is None: unclassified.append((kind,l))
        else: allow.append((kind,r,l))
# Self-disassembly: our own bytes for every kept line must decode as that line.
import selfdis, collections
sd=collections.Counter(); sd_quirks=[]
FK=facts_for(keep,False,True) if keep else {}
for l in keep:
    F=FK[l]
    r=selfdis.check(l,F.odis,F.ours,variant.startswith('le'),MICRO,variant.endswith('64'))
    if r is None: sd['ok']+=1
    elif r=='macro': sd['macro']+=1
    elif r.startswith('quirk:'): sd['quirk']+=1; sd_quirks.append((r[6:],l))
    else:
        why=reason('selfdis',F)
        if why is None: unclassified.append(('selfdis: '+r,l))
        else: sd['reasoned']+=1; sd_quirks.append((why,l))
os.makedirs(outdir,exist_ok=True)
if sd_quirks: open(f'{outdir}/selfdis_{tag}.txt','w').write(''.join(f'{r}\t{l}\n' for r,l in sd_quirks))
open(f'{outdir}/inputs_{tag}.txt','w').write(''.join(os.path.basename(i)+'\n' for i in INPUTS))
open(f'{outdir}/insns_{tag}.s','w').write('\n'.join(keep)+'\n')
step=max(1,len(rejected_ok)//150)
open(f'{outdir}/rejects_{tag}.s','w').write('\n'.join(rejected_ok[::step])+'\n')
open(f'{outdir}/allow_{tag}.txt','w').write(''.join(f'{k}\t{r}\t{l}\n' for k,r,l in allow))
print(f'{variant} {tag}: kept={len(keep)} llvm-rejected={len(rejected)} (sampled {len(rejected_ok[::step])}) allow={len(allow)} selfdis={dict(sd)} unclassified={len(unclassified)}')
for k,l in unclassified: print('  UNCLASSIFIED',k,l)
shutil.rmtree(tmp,ignore_errors=True)
sys.exit(1 if unclassified else 0)
