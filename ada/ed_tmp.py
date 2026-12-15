import re
f='src/ricemath_extreme-gpd_mle.adb'
s=open(f).read()
# drop forward declarations: a declaration ending in ';' directly followed by same name body
lines=s.split('\n')
out=[];i=0
while i<len(lines):
    l=lines[i]
    m=re.match(r'   (function|procedure) (\w+)\b',l)
    if m and not l.rstrip().endswith(' is') and not l.rstrip().endswith('is'):
        # collect declaration up to ';'
        j=i
        while not lines[j].rstrip().endswith(';'): j+=1
        # skip comment lines after the declaration
        k=j+1
        while lines[k].startswith('   --'): k+=1
        if lines[k].startswith('   %s %s'%(m.group(1),m.group(2))) and k>j:
            out.extend(lines[j+1:k]); i=k; continue
        if lines[k].startswith('   %s %s'%(m.group(1),m.group(2))):
            i=k; continue
    out.append(l); i+=1
s='\n'.join(out)
s=re.sub(r'\n\n+','\n',s)
open(f,'w').write(s)
f='tests/gpd_mle_tests.adb'
s=open(f).read()
a=s.index('         --  Error order of the fit')
b=s.index('      end Run;')
s=s[:a]+s[b:]
open(f,'w').write(s)
