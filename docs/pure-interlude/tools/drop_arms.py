"""Remove match arms / or-pattern alternatives naming opcode constants that no longer exist.
usage: drop_arms.py FILE NAME [NAME...]   (names are bare constant names; any `xxx::NAME` matches)"""
import re, sys
path, names = sys.argv[1], set(sys.argv[2:])
src = open(path).read().split('\n')
out = []; i = 0; removed = []
name_re = re.compile(r'\b(?:\w+::)+([A-Z][A-Z0-9_]*)\b')
def pat_names(p): return [m.group(1) for m in name_re.finditer(p)]
while i < len(src):
    line = src[i]
    m = re.match(r'^(\s*)((?:\w+::)+[A-Z][A-Z0-9_]*(?:\s*\|\s*(?:\w+::)+[A-Z][A-Z0-9_]*)*)(\s+if\s.*?)?\s*=>(.*)$', line)
    if m and any(n in names for n in pat_names(m.group(2))):
        alts = [a.strip() for a in m.group(2).split('|')]
        keep = [a for a in alts if a.split('::')[-1] not in names]
        if keep:
            out.append(m.group(1) + ' | '.join(keep) + (m.group(3) or '') + ' =>' + m.group(4))
            removed.append(f'{i+1}: alt {set(alts)-set(keep)}'); i += 1; continue
        # remove whole arm: find its end
        rest = m.group(4); depth = rest.count('{') - rest.count('}') + rest.count('(') - rest.count(')')
        j = i
        while depth > 0 or not (src[j].rstrip().endswith(',') or src[j].rstrip().endswith('}')):
            j += 1; depth += src[j].count('{') - src[j].count('}') + src[j].count('(') - src[j].count(')')
            if depth <= 0 and (src[j].rstrip().endswith(',') or src[j].rstrip().endswith('}')): break
        # drop directly preceding comment lines
        while out and out[-1].strip().startswith('//'): out.pop()
        removed.append(f'{i+1}-{j+1}: arm {pat_names(m.group(2))}')
        i = j + 1; continue
    out.append(line); i += 1
open(path, 'w').write('\n'.join(out))
print('\n'.join(removed))
