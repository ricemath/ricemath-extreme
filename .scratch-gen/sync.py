"""One-off: copy the rustfmt-formatted example bodies from tests/doc_examples.rs to README.md."""
import re
import sys
from pathlib import Path

root = sys.argv[1]
readme_path = root + "/README.md"
readme = Path(readme_path).read_text(encoding="utf-8")
tests = Path(root + "/tests/doc_examples.rs").read_text(encoding="utf-8")

parts = readme.split("```rust\n")
changed = 0
for index in range(1, len(parts)):
    match = re.search(
        rf"fn readme_block_{index}\(\) -> Result<\(\), ricemath_extreme::Error> "
        rf"\{{\n(.*?)    Ok\(\(\)\)\n\}}\n",
        tests,
        re.DOTALL,
    )
    if not match:
        continue
    body = "".join(line[4:] + "\n" for line in match.group(1).splitlines())
    old_body, rest = parts[index].split("```", 1)
    if old_body != body:
        changed += 1
    parts[index] = body + "```" + rest
Path(readme_path).write_text("```rust\n".join(parts), encoding="utf-8")
print(changed, "blocks changed")
