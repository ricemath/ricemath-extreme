"""One-off: copy the rustfmt-formatted example bodies from tests/doc_examples.rs back into README.md."""
import re
import sys

root = sys.argv[1]
readme_path = root + "/README.md"
readme = open(readme_path, encoding="utf-8").read()
tests = open(root + "/tests/doc_examples.rs", encoding="utf-8").read()

parts = readme.split("```rust\n")
changed = 0
for index in range(1, len(parts)):
    match = re.search(
        rf"fn readme_block_{index}\(\) -> Result<\(\), ricemath_extreme::Error> \{{\n(.*?)    Ok\(\(\)\)\n\}}\n",
        tests,
        re.S,
    )
    if not match:
        continue
    body = "".join(line[4:] + "\n" for line in match.group(1).splitlines())
    old_body, rest = parts[index].split("```", 1)
    if old_body != body:
        changed += 1
    parts[index] = body + "```" + rest
open(readme_path, "w", encoding="utf-8").write("```rust\n".join(parts))
print(changed, "blocks changed")
