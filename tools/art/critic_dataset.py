# NOTE: labels.jsonl is now the source of truth (hand-edited after #987); rebuilding from this script would undo that, and its scratchpad S= is gone.
# Builds design/art/critic/dataset from the 2026-12-11 session scratchpad (one-off; kept as the record of how labels were derived). Images were then converted to JPEG.
"""Build design/art/critic/dataset from the pick lists + Molly's verdicts. Run with python3 build.py"""
import json, os, re, subprocess, glob
S='/tmp/claude-1000/-home-pixieofhugs-Projects-match3/a3eba969-a3e3-4034-af7a-ec3b490b4018/scratchpad'
W='/home/pixieofhugs/Projects/match3/.claude/worktrees/design-assets'
OUT=W+'/design/art/critic/dataset'; IMG=OUT+'/images'
os.makedirs(IMG, exist_ok=True)
Q={'TL':'+0+0','TR':'+512+0','BL':'+0+512','BR':'+512+512'}
def txt(name): return [l.split() for l in open(f'{S}/{name}') if l.strip()]
def q(path, quad, lab): return [f'{S}/{path}.png', '512x512'+Q[quad], lab]

sheets = []  # (sheet, [[src, geom, label]], item_fn, from_jpg)
# round1
r1 = [q(*x.split()) for x in """a3/a3-d74-s802_00003_ TL H1;a3/a3-d82-s802_00003_ TL H2;a3/a3-d74-s802_00004_ TL H3;a2/a2-d68-s701_00001_ TL H4;a2/a2-d68-s701_00001_ TR C1;a2/a2-d76-s702_00002_ TR C2;a3/a3-d74-s802_00003_ TR C3;a3/a3-d82-s802_00003_ TR C4;a2/a2-d68-s701_00001_ BL B1;a3/a3-d82-s802_00003_ BL B2;a3/a3-d74-s802_00004_ BL B3;a3/a3-d74-s802_00003_ BL B4;a2/a2-d68-s701_00001_ BR S1;a3/a3-d74-s802_00004_ BR S2;a3/a3-d74-s801_00002_ BR S3;a2/a2-d76-s702_00002_ BR S4""".split(';')]
sheets.append(('round1-picks', r1, {'H':'hen','C':'cow','B':'hive','S':'sheep'}))
pr = [q(*x.split()) for x in """p1/p1-d70-s901_00004_ TL E1;p1/p1-d70-s902_00004_ TL E2;p1/p1-d78-s902_00002_ TL E3;p1/p1-d70-s901_00004_ TR M1;p1/p1-d70-s902_00004_ TR M2;p1/p1-d78-s901_00003_ TR M3;p1/p1-d70-s901_00004_ BL Y1;p1/p1-d70-s902_00004_ BL Y2;p1/p1-d70-s901_00001_ BL Y3;p2/p2-d85-s911_00001_ BR W1;p2/p2-d85-s911_00004_ BR W2;p2/p2-d75-s911_00002_ BR W3;p2/p2-d75-s911_00004_ BR W4""".split(';')]
sheets.append(('produce-picks', pr, {'E':'egg','M':'milk','Y':'honey','W':'wool'}))
ho = [[f'{S}/p3/{f}.png','512x544+0+480',f'H{i+1}'] for i,f in enumerate('p3a-d75_00002_ p3a-d75_00003_ p3a-d75_00004_ p3a-d85_00003_ p3b-d75_00001_ p3b-d75_00003_ p3b-d75_00004_ p3b-d85_00001_'.split())]
sheets.append(('honey-picks', ho, {'H':'honey'}))
go = [q(*x.split()) for x in """g1/g1-d55-s931_00001_ TL GE1;g1/g1-d65-s932_00001_ TL GE2;g1/g1-d65-s931_00004_ TL GE3;g1/g1-d55-s931_00003_ TR SC1;g1/g1-d55-s931_00001_ TR SC2;g1/g1-d65-s932_00004_ TR SC3;g2/g2-d70_00002_ BL MH1;g2/g2-d70_00004_ BL MH2;g2/g2-d80_00002_ BL MH3;g2/g2-d80_00004_ BL MH4;g2/g2-d70_00001_ BR SW1;g2/g2-d70_00004_ BR SW2""".split(';')]
GOLD={'GE':'golden-egg','SC':'star-cream','MH':'moon-honey','SW':'starwool'}
sheets.append(('golden-picks', go, GOLD))
gr = [q('g3/'+a,b,c) for a,b,c in (x.split() for x in """g3x-d45_00001_ BL SC4;g3x-d45_00002_ BL SC5;g3x-d55_00002_ BL SC6;g3x-d55_00003_ BL SC7;g3x-d65_00002_ BL SC8;g3x-d65_00003_ BL SC9;g3x-d45_00001_ BR SW3;g3x-d45_00003_ BR SW4;g3x-d55_00002_ TR SW5;g3x-d55_00003_ BR SW6;g3x-d65_00002_ BR SW7;g3x-d65_00003_ TR SW8""".split(';'))]
sheets.append(('golden-redo-picks', gr, GOLD))
DISH={1:'pumpkin-soup',2:'shortcake',3:'peach-tart',4:'corn-chowder',5:'omelette',6:'mushroom-stew',7:'noodle-bowl',8:'kale-salad',9:'pancakes',10:'punch',11:'dragonfruit-bowl',12:'glowcap-jelly'}
dA = """dsA1-d83-s951_00002_ 0 0 01a;dsA1-d83-s952_00004_ 0 0 01b;dsA1-d83-s951_00001_ 0 0 01c;dsA1-d83-s951_00001_ 1 0 02a;dsA1-d83-s951_00002_ 1 0 02b;dsA1-d75-s951_00001_ 1 0 02c;dsA1-d83-s951_00002_ 2 0 03a;dsA1-d83-s951_00001_ 2 0 03b;dsA1-d83-s952_00002_ 2 0 03c;dsA1-d83-s952_00001_ 0 1 04a;dsA1-d83-s951_00002_ 0 1 04b;dsA1-d83-s952_00003_ 0 1 04c;dsA1-d83-s952_00004_ 1 1 05a;dsA1-d83-s951_00004_ 1 1 05b;dsA1-d75-s951_00004_ 1 1 05c;dsA1-d83-s952_00004_ 2 1 06a;dsA1-d83-s951_00001_ 2 1 06b;dsA1-d75-s951_00001_ 2 1 06c;dsB1-d83-s952_00001_ 2 0 07a;dsB1-d83-s951_00003_ 0 0 07b;dsB1-d83-s951_00004_ 0 0 07c;dsB1-d83-s952_00001_ 0 0 08a;dsB1-d83-s951_00004_ 1 0 08b;dsB1-d83-s952_00004_ 0 0 08c;dsB1-d83-s951_00001_ 2 0 09a;dsB1-d75-s951_00003_ 2 0 09b;dsB1-d75-s951_00002_ 2 0 09c;dsB1-d83-s951_00001_ 0 1 10a;dsB1-d75-s952_00001_ 0 1 10b;dsB1-d83-s951_00002_ 0 1 10c;dsB1-d83-s951_00001_ 1 1 11a;dsB1-d83-s951_00003_ 1 1 11b;dsB1-d83-s952_00004_ 1 1 11c;dsB1-d75-s952_00002_ 2 1 12a;dsB1-d75-s951_00003_ 2 1 12b;dsB1-d75-s952_00004_ 2 1 12c"""
dp = [[f'{S}/ds/{f}.png', f'405x416+{int(x)*405}+{int(y)*416}', n] for f,x,y,n in (s.split() for s in dA.split(';'))]
dp += [[f'{S}/ds/{f}.png','512x512'+g,n] for f,g,n in (s.split() for s in "dsC1-d75-s961_00002_ +0+0 05d;dsC1-d75-s961_00003_ +0+0 05e;dsC1-d75-s962_00002_ +0+0 05f;dsC1-d83-s962_00004_ +0+512 11d;dsC1-d75-s962_00004_ +0+512 11e;dsC1-d75-s961_00001_ +512+512 12d;dsC1-d83-s961_00001_ +512+512 12e;dsC1-d83-s962_00003_ +512+512 12f".split(';'))]
sheets.append(('dish-picks', sorted(dp, key=lambda e: e[2]), 'dish'))
def dr(spec): return [[f'{S}/dr/{f}.png','512x512'+g,n] for f,g,n in (s.split() for s in spec.split(';'))]
sheets.append(('dish-redo-picks', dr("dr2-d65-s981_00002_ +0+0 05g;dr2-d65-s981_00003_ +0+0 05h;dr3-d60-s991_00003_ +0+0 05i;dr3-d60-s992_00001_ +0+0 05j;dr3-d70-s991_00001_ +0+0 05k;dr3-d70-s992_00003_ +0+0 05l;dr3-d60-s991_00003_ +512+0 07d;dr3-d60-s992_00001_ +512+0 07e;dr3-d60-s992_00003_ +512+0 07f;dr3-d70-s991_00003_ +512+0 07g;dr3-d70-s991_00004_ +512+0 07h;dr1-d72-s971_00001_ +512+0 07i;dr1-d72-s971_00003_ +0+512 08d;dr1-d72-s972_00002_ +0+512 08e;dr1-d82-s972_00002_ +0+512 08f;dr1-d72-s972_00003_ +0+512 08g;dr1-d82-s972_00003_ +0+512 08h;dr1-d82-s971_00002_ +0+512 08i;dr2-d55-s981_00002_ +512+512 11f;dr2-d65-s981_00002_ +512+512 11g;dr2-d65-s982_00002_ +512+512 11h;dr2-d65-s982_00001_ +512+512 11i;dr2-d65-s981_00004_ +512+512 11j;dr2-d55-s982_00002_ +512+512 11k"), 'dish'))
sheets.append(('dish-redo2-picks', dr("dr4-d55-s1001_00001_ +512+0 05m;dr4-d55-s1002_00001_ +512+0 05n;dr4-d62-s1001_00003_ +512+0 05o;dr4-d62-s1002_00001_ +512+0 05p;dr4-d70-s1001_00001_ +512+0 05q;dr4-d70-s1002_00003_ +512+0 05r;dr5-d50-s1011_00001_ +0+512 11l;dr5-d50-s1012_00001_ +0+512 11m;dr5-d50-s1012_00002_ +0+512 11n;dr5-d50-s1012_00003_ +0+512 11o;dr5-d60-s1011_00001_ +0+512 11p;dr5-d60-s1012_00001_ +0+512 11q"), 'dish'))
sheets.append(('omelette-picks', dr("dr6-d55-s1021_00001_ +512+0 05s;dr6-d55-s1022_00001_ +512+0 05t;dr6-d55-s1022_00002_ +512+0 05u;dr6-d65-s1021_00001_ +512+0 05v;dr6-d65-s1021_00003_ +512+0 05w;dr6-d65-s1022_00003_ +512+0 05x;dr6-d65-s1021_00001_ +0+0 05y;dr6-d55-s1022_00001_ +0+0 05z"), 'dish'))
def gq(d, spec): return [[f'{S}/{d}/{f}.png','512x512'+g,n] for f,g,n in (s.split() for s in spec.split(';'))]
ANIM={'D':'duck','G':'goat','R':'star-bunny','K':'chick','SK':'shimmer-chick','MM':'moon-moth'}
sheets.append(('later-animals-picks', gq('b12',"b12s1-d72_00004_ +512+0 D1;b12s1-d72_00001_ +512+0 D2;b12s1-d80_00004_ +512+0 D3;b12s1-d72_00004_ +0+512 G1;b12s1-d80_00004_ +0+512 G2;b12s1-d72_00002_ +0+512 G3;b12s1-d72_00002_ +512+512 R1;b12s1-d72_00004_ +512+512 R2;b12s1-d80_00002_ +512+512 R3;b12s2-d72_00002_ +512+0 K1;b12s2-d80_00002_ +512+0 K2;b12s2-d72_00001_ +512+0 K3;b12s2-d72_00002_ +0+512 SK1;b12s2-d80_00002_ +0+512 SK2;b12s2-d80_00001_ +0+512 SK3;b12s2-d72_00002_ +512+512 MM1;b12s2-d80_00002_ +512+512 MM2;b12s2-d72_00004_ +512+512 MM3"), ANIM))
sheets.append(('duck-moth-picks', gq('dm',"dm1-d65-s1031_00002_ +512+0 D4;dm1-d75-s1031_00001_ +512+0 D5;dm1-d75-s1032_00002_ +512+0 D6;dm1-d65-s1031_00003_ +512+512 D7;dm1-d75-s1031_00001_ +512+512 D8;dm1-d75-s1032_00002_ +512+512 D9;dm1-d65-s1031_00002_ +0+512 MM4;dm1-d65-s1032_00001_ +0+512 MM5;dm1-d65-s1032_00003_ +0+512 MM6;dm1-d75-s1031_00002_ +0+512 MM7;dm1-d75-s1032_00001_ +0+512 MM8;dm1-d75-s1032_00002_ +0+512 MM9"), ANIM))
sheets.append(('moth-picks', gq('mo',"mo1-d60-s1041_00003_ +512+0 MM10;mo1-d70-s1041_00002_ +512+0 MM11;mo1-d70-s1042_00002_ +512+0 MM12;mo1-d70-s1041_00001_ +0+512 MM13;mo1-d70-s1041_00002_ +0+512 MM14;mo1-d70-s1042_00003_ +0+512 MM15;mo1-d70-s1041_00002_ +512+512 MM16;mo1-d70-s1042_00002_ +512+512 MM17;mo1-d60-s1042_00003_ +512+512 MM18"), ANIM))
dec=[]
for name,g in [('vane','+0+0'),('curtain','+512+0'),('paperlantern','+0+512'),('starlantern','+512+512')]:
    for i,f in enumerate('dc1-d65_00001_ dc1-d65_00002_ dc1-d65_00003_ dc1-d75_00001_ dc1-d75_00002_ dc1-d75_00003_'.split()):
        dec.append([f'{S}/dc/{f}.png','512x512'+g,f'{name}{i+1}'])
sheets.append(('decor-picks', dec, {'vane':'weathervane','curtain':'curtains','paperlantern':'paper-lantern','starlantern':'star-lantern'}))
sheets.append(('lantern-picks', txt('ln-picks.txt'), {'paper':'paper-lantern','star':'star-lantern'}))
props=[]
K="pr1ki-d65_00001_ pr1ki-d65_00002_ pr1ki-d75_00001_ pr1ki-d75_00002_".split(); B="pr1ba-d65_00001_ pr1ba-d65_00002_ pr1ba-d75_00001_ pr1ba-d75_00002_".split()
Sb="pr1ba-d65_00003_ pr1ba-d65_00004_ pr1ba-d75_00003_ pr1ba-d75_00004_".split(); C="pr1ca-d65_00001_ pr1ca-d65_00002_ pr1ca-d75_00001_ pr1ca-d75_00002_".split()
for name,g,fs in [('potlid','+0+0',K),('potbubble','+512+0',K),('stove','+0+512',K),('apron','+512+512',K),('stall','+0+0',B),('lanternoff','+512+0',B),('lanternon','+0+512',B),('basket0','+0+0',Sb),('basket3','+512+0',Sb),('basketfull','+0+512',Sb),('forge','+0+0',C),('forgelit','+512+0',C),('bench','+0+512',C),('benchcharms','+512+512',C)]:
    for i,f in enumerate(fs): props.append([f'{S}/pr/{f}.png','512x512'+g,f'{name}{i+1}'])
PROPS={'potlid':'pot','potbubble':'pot-bubbling','stove':'stove','apron':'apron','stall':'stall','lanternoff':'barn-lantern','lanternon':'barn-lantern-lit','basket0':'basket','basket3':'basket-some','basketfull':'basket-full','forge':'moon-forge','forgelit':'moon-forge-lit','bench':'charm-bench','benchcharms':'charm-bench-charms'}
sheets.append(('props-picks', props, PROPS))
sheets.append(('shimmer-picks', txt('sh-picks2.txt'), {k:'shimmer-'+k for k in ['hen','cow','hive','sheep']}))
sheets.append(('made-picks', txt('mk-picks2.txt'), {k:k+'-made' for k in ['hen','cow','hive','sheep']}))
sheets.append(('apron-picks', [[f, g, l] for f,g,l in ((f'{S}/ap/'+os.path.basename(p), q_, f'apron{4*i+j+1}') for i,p in enumerate(sorted(glob.glob(f'{S}/ap/ap1-*.png'))) for j,q_ in enumerate(['512x512+0+0','512x512+512+0','512x512+0+512','512x512+512+512']))], {'apron':'apron'}))
sheets.append(('basket-picks-r2', txt('bk-picks.txt'), {'basket':'basket'}))
sheets.append(('basket-picks-r3', txt('bk2-picks.txt'), {'basket':'basket'}))
HV={n:'harvest-'+n for n in 'pumpkin strawberry peach corn tomato bokchoy kale edamame blueberry watermelon cherry dragonfruit button chanterelle enoki glowcap morel toadstool'.split()}
sheets.append(('harvest-picks', txt('hv-picks.txt'), HV))
sheets.append(('harvest-solo-picks-hs', txt('hs-picks.txt'), HV))
sheets.append(('harvest-solo-picks-hi', txt('hi-picks.txt'), HV))
sheets.append(('harvest-solo-picks-hu', [[f, '832x832+0+0', n+str(i+1)] for n in HV for i,f in enumerate(sorted(glob.glob(f'{S}/hu/hu-{n}_0000*.png')))], HV))
sheets.append(('harvest-solo-picks', txt('ht-picks.txt'), HV))
sheets.append(('basket-states', [[f'{S}/bf-basket.png','340x480+0+0','empty'],[f'{S}/bf-basket-some.png','340x480+0+0','some'],[f'{S}/bf-basket-full.png','340x480+0+0','full']], {'empty':'basket','some':'basket-some','full':'basket-full'}))
# shortcut: basket-full-picks sources (basket-full-a/b/c.png) are gone, so its three tiles are cropped from the sheet jpg
sheets.append(('basket-full-picks', [[W+'/design/art/barn/basket-full-picks.jpg',f'340x480+{340*i}+0',k] for i,k in enumerate('abc')], {k:'basket-full' for k in 'abc'}))
sheets.append(('perfect-test', [[f'{S}/pf-overlay-demo.png','2048x512+0+0','OV'],[f'{S}/pf/pf1-d55_00003_.png','0x0+0+0','GEN']], {'OV':'perfect-dish-overlay','GEN':'perfect-dish-generated'}))

def item(m, lab):
    if m=='dish': return DISH[int(lab[:2])]
    for k in sorted(m, key=len, reverse=True):
        if re.fullmatch(re.escape(k)+r'\d*[a-z]?', lab) or lab==k: return m[k]
    raise SystemExit(f'no item for {lab}')

# --- verdicts (decisions.md + her messages) ---
def V(v, reason=None, rule=None): return (v, reason, rule)
NC=V('not_chosen')
def verdict(sheet, it, lab):
    n = lambda s: lab in s.split()
    if sheet=='round1-picks': return V('picked','ADORABLE',None) if n('H1 C4 B1 S2') else NC
    if sheet=='produce-picks':
        if n('E1 M3 W1'): return V('picked')
        if it=='honey': return V('rejected','redo honey',None)
        return NC
    if sheet=='honey-picks': return V('picked') if lab=='H6' else NC
    if sheet=='golden-picks':
        if n('GE3 MH4'): return V('picked')
        if it in ('star-cream','starwool'): return V('rejected','not golden enough',[4])
        return NC
    if sheet=='golden-redo-picks': return V('picked') if n('SC4 SW8') else NC
    if sheet=='dish-picks':
        if n('01c 02b 03a 04a 06b 09a 10b 12c'): return V('picked')
        if it=='omelette': return V('rejected','none of the omelettes work',[1])
        if it=='noodle-bowl': return V('rejected','They made a cherry on top of the only one with noodles. Think of common noodle bowl ingredients',[2])
        if it=='kale-salad': return V('rejected','kale salads all look like bowls of peas/edamame',[1])
        if it=='dragonfruit-bowl': return V('rejected','regenerate dragonfruit bowl using the bowls I\'ve already approved as examples for what bowls should look like',[9])
        return NC
    if sheet=='dish-redo-picks':
        if n('07h 08i'): return V('picked')
        if it=='omelette': return V('rejected','omelettes are still all off',[1])
        if it=='dragonfruit-bowl': return V('rejected','looking much better but the things are not stacked or put together in a realistic way',[3])
        return NC
    if sheet=='dish-redo2-picks':
        if lab=='11l': return V('picked')
        if it=='omelette': return V('rejected','omelette is heading in the right direction. Try again with the omelette filling which matches the recipe',[2])
        return NC
    if sheet=='omelette-picks': return V('picked') if lab=='05x' else NC
    if sheet=='later-animals-picks':
        if lab=='R3': return V('picked','but with a smile',[5])
        if n('G2 K3 SK2'): return V('picked')
        if it=='duck': return V('rejected','looks almost like a lemon',[1])
        if it=='moon-moth': return V('rejected','try moon moth again',[6] if lab=='MM3' else None)
        return NC
    if sheet=='duck-moth-picks':
        if lab=='D6': return V('picked')
        if it=='moon-moth': return V('rejected','moth should be cuter',[5,7] if n('MM7 MM8 MM9') else [5])
        return NC
    if sheet=='moth-picks': return V('picked') if lab=='MM15' else NC
    if sheet=='decor-picks':
        if n('vane6 curtain5'): return V('picked')
        if it=='paper-lantern': return V('rejected','regenerate cuter paper, more round paper lanterns',None)
        if it=='star-lantern': return V('rejected','star lanterns could also use a pass on being cuter',[6] if lab=='starlantern4' else None)
        return NC
    if sheet=='lantern-picks': return V('picked') if n('paper16 star20') else NC
    if sheet=='props-picks':
        if n('potlid1 potbubble1'): return V('picked','Pot lid and pot bubble 1, because they do look so close',[10])
        if n('stall2 lanternoff2 forge4 bench3 benchcharms1'): return V('picked')
        if it.startswith('basket'): return V('rejected','all of the baskets are not correct',None)
        if it=='apron': return V('rejected','make the aprons cuter',None)
        if it in ('barn-lantern-lit','moon-forge-lit'): return V('not_chosen','made by editing the unlit pick instead: for assets in more than one condition this will often be the answer',[10])
        if it=='stove': return V('picked') if lab=='stove3' else NC
        return NC
    if sheet=='shimmer-picks': return V('picked') if n('hen2 cow2 sheep2 hive2') else NC
    if sheet=='made-picks': return V('picked') if n('hen5 cow2 hive1 sheep6') else NC
    if sheet=='apron-picks': return V('picked') if lab=='apron22' else NC
    if sheet=='basket-picks-r2': return V('rejected','none of those baskets have a black line on top outlining them. Make the handle longer, like an Easter basket (this will help the veggies fit inside)',None)
    if sheet=='basket-picks-r3': return V('picked') if lab=='basket24' else NC
    if sheet=='harvest-picks': return V('rejected','redo as the veggie on its own, no basket',None)
    if sheet=='basket-states':
        if lab=='empty': return V('picked')
        if lab=='some': return V('picked','some eggs works',[10])
        return V('rejected',"full doesn't work",None)
    if sheet=='basket-full-picks': return V('picked') if lab=='b' else NC
    if sheet in ('harvest-solo-picks','harvest-solo-picks-hi','harvest-solo-picks-hu'): return V('rejected','a lot of art styles that are not correct; use the garden blooms we already have',None)
    if sheet=='perfect-test': return V('picked') if lab=='OV' else NC
    return V('pending')

rows=[]; rounds={}; gone=[]
for sheet, ents, m in sheets:
    seen=set()
    for src, g, lab in ents:
        it=item(m, lab)
        if it not in seen: rounds[it]=rounds.get(it,0)+1; seen.add(it)
        img=f'images/{sheet}__{lab}.png'
        if not os.path.exists(src): gone.append(src); continue
        crop = [] if g.startswith('0x0') else ['-crop', g, '+repage']
        subprocess.run(['magick', src, *crop, '-background','white','-alpha','remove','-alpha','off','-resize','384x384','-gravity','center','-extent','384x384', f'{OUT}/{img}'], check=True)
        v,r,ru=verdict(sheet,it,lab)
        rows.append(dict(image=img, sheet=sheet, item=it, option=lab, verdict=v, reason=r, rule=ru, round=rounds[it]))
for p in ['barn','barn/props','kitchen','kitchen/props','decor','caves']:
    for f in sorted(glob.glob(f'{W}/app/art/{p}/*.png')):
        it=os.path.basename(f)[:-4]; img=f'images/final__{p.replace("/","-")}-{it}.png'
        subprocess.run(['magick', f, '-background','white','-alpha','remove','-alpha','off','-resize','384x384','-gravity','center','-extent','384x384', f'{OUT}/{img}'], check=True)
        rows.append(dict(image=img, sheet='final', item=it, option='final', verdict='picked', reason='approved and cut into the game', rule=None, round=None))
assert len({r['image'] for r in rows})==len(rows), 'duplicate image names'
with open(OUT+'/labels.jsonl','w') as fh:
    for r in rows: fh.write(json.dumps(r)+'\n')
Qs='<image>\nWould Molly accept this {} for her cozy anime match-3 game? Answer accept or reject with the reason.'
ll=[dict(id=r['image'][7:-4], image=r['image'], conversations=[{'from':'human','value':Qs.format(r['item'].replace('-',' '))},{'from':'gpt','value':'accept' if r['verdict']=='picked' else 'reject: '+r['reason']}]) for r in rows if r['verdict'] in ('picked','rejected')]
json.dump(ll, open(OUT+'/llava.json','w'), indent=1)
from collections import Counter
print(Counter(r['verdict'] for r in rows), len(ll)); print('missing sources:', gone)
for s in sorted({r['sheet'] for r in rows}): print(s, dict(Counter(r['verdict'] for r in rows if r['sheet']==s)))
