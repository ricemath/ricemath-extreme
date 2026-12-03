p = "capi/src/lib.rs"
s = open(p).read()
i = s.index('data_count! { "The GEV r-largest')
j = s.index('l_moments! { "The GEV L-moments')
block = s[i:j]
s = s[:i] + s[j:]
k = s.index("/// Extracts the kind from a full result code.")
s = s[:k] + block + s[k:]
open(p, "w").write(s)
