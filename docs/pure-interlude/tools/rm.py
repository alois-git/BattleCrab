"""Rust surgical removal helper.
rm.py FILE cmd:arg [cmd:arg ...]
  fn:NAME        remove `fn NAME` item (with doc comments / attributes above)
  item:REGEX     remove the item whose header line matches REGEX (struct/enum/impl/const/mod/use…)
  variant:NAME   remove enum variant / struct-literal field `NAME {..}` / `NAME,` / `NAME(..),` with docs
  field:NAME     remove struct field `pub NAME:` or `NAME:` line(s) with docs (multi-line until `,`)
  arm:REGEX      remove match arm whose first line matches REGEX (balanced) with preceding comments
  stmt:REGEX     remove statement starting at a line matching REGEX until balanced and ending with ';' (with preceding comments)
  line:REGEX     remove single lines matching REGEX
"""
import re, sys
def bal(s): 
    # crude: ignore strings/chars/comments
    s = re.sub(r'//.*', '', s); s = re.sub(r'"(\\.|[^"\\])*"', '""', s); s = re.sub(r"'(\\.|[^'\\])'", "''", s)
    return s.count('{')+s.count('(')+s.count('[') - s.count('}')-s.count(')')-s.count(']')
def back_docs(L, i):
    while i>0 and (L[i-1].strip().startswith('///') or L[i-1].strip().startswith('#[') or L[i-1].strip().startswith('//')):
        i-=1
    return i
def end_of_block(L, i, terminators=(',',';','}')):
    d = 0; j = i
    while True:
        d += bal(L[j])
        t = re.sub(r'//.*','',L[j]).rstrip()
        if d <= 0 and (t.endswith(terminators) or (d==0 and t.endswith('}'))):
            return j
        j += 1
def remove_range(L, a, b):
    del L[a:b+1]
    # collapse double blank lines
    if a < len(L) and a>0 and L[a].strip()=='' and L[a-1].strip()=='': del L[a]
path = sys.argv[1]; L = open(path).read().split('\n'); log=[]
for spec in sys.argv[2:]:
    cmd, arg = spec.split(':',1); found = False
    for i, line in enumerate(L):
        if cmd=='fn': ok = re.match(r'\s*(pub(\([^)]*\))?\s+)?(async\s+)?(const\s+)?fn\s+'+re.escape(arg)+r'\b', line)
        elif cmd=='item': ok = re.match(arg, line)
        elif cmd=='variant': ok = re.match(r'\s*'+re.escape(arg)+r'\s*(\{|\(|,|$|=)', line)
        elif cmd=='field': ok = re.match(r'\s*(pub(\([^)]*\))?\s+)?'+re.escape(arg)+r'\s*:', line)
        elif cmd in ('arm','stmt','line'): ok = re.search(arg, line)
        else: raise SystemExit('bad cmd '+cmd)
        if not ok: continue
        found = True
        if cmd=='line': del L[i]; log.append(f'{spec}: line {i+1}'); break
        a = back_docs(L, i) if cmd!='arm' and cmd!='stmt' else i
        if cmd in('arm','stmt'):
            while a>0 and L[a-1].strip().startswith('//'): a-=1
        if cmd in ('fn','item') and not re.search(r'[{(]', re.sub(r'//.*','',line)) and line.rstrip().endswith(';'):
            b = i
        elif cmd in ('fn','item'):
            # find opening brace line then balance
            j=i; d=0
            while True:
                d += bal(L[j]); t=re.sub(r'//.*','',L[j]).rstrip()
                if d<=0 and ('{' in ''.join(L[i:j+1]) or t.endswith(';')) and (t.endswith('}') or t.endswith(';') or t.endswith('},')): break
                j+=1
            b=j
        elif cmd=='variant' or cmd=='field':
            b = end_of_block(L, i, (',',))  if not L[i].rstrip().endswith(',') or bal(L[i])>0 else i
        else:
            b = end_of_block(L, i, (',','}') if cmd=='arm' else (';',))
        log.append(f'{spec}: {a+1}-{b+1}')
        remove_range(L, a, b); break
    if not found: log.append(f'{spec}: NOT FOUND')
open(path,'w').write('\n'.join(L)); print(path.split('/')[-1], '|', '; '.join(log))
