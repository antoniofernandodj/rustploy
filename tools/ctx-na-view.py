import re, glob, os, collections
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'rustploy-gui'))
tot_vm = tot_ctx = 0
rows = []
allctx = collections.Counter()
for gv in sorted(glob.glob('views/**/*.gv', recursive=True)):
    t = open(gv).read()
    refs = re.findall(r'@([A-Za-z_]\w*)', t)
    if not refs:
        continue
    m = re.search(r'viewmodel\(\s*src\s*=\s*"([^"]+)"', t)
    vmstate = set()
    if m:
        vp = os.path.normpath(os.path.join(os.path.dirname(gv), m.group(1)))
        if os.path.exists(vp):
            v = open(vp).read()
            sm = re.search(r'state\s*=\s*\{(.*?)\n\s*\},?\n', v, re.S) or re.search(r'state\s*=\s*\{(.*?)\}', v, re.S)
            if sm:
                vmstate = set(re.findall(r'(\w+)\s*=', sm.group(1)))
    props = set(re.findall(r'prop\(\s*name\s*=\s*(\w+)', t))
    own = vmstate | props
    ctxr = [r for r in refs if r not in own]
    vmr = [r for r in refs if r in own]
    tot_vm += len(vmr); tot_ctx += len(ctxr)
    for r in set(ctxr): allctx[r] += 1
    rows.append((len(ctxr), len(vmr), gv, bool(m), sorted(set(ctxr))[:6]))
print('refs totais: vm/props', tot_vm, ' ctx global', tot_ctx)
print('campos ctx distintos lidos por .gv:', len(allctx))
mixed = [r for r in rows if r[0] and r[1]]
print('arquivos misturando vm+ctx:', len(mixed), 'de', len(rows))
for r in sorted(rows, reverse=True)[:25]:
    print(r[0], r[1], r[2], 'VM' if r[3] else 'sem-VM', r[4])
