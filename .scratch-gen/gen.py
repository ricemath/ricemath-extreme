"""One-off: build the tested copies of the README Rust examples inside tests/doc_examples.rs."""
import re
import sys

root = sys.argv[1]
readme = open(root + "/README.md", encoding="utf-8").read()
path = root + "/tests/doc_examples.rs"
src = open(path, encoding="utf-8").read()

marker_start = "// README-EXAMPLES-BEGIN\n"
marker_end = "// README-EXAMPLES-END\n"

blocks = [b.split("```", 1)[0] for b in readme.split("```rust\n")[1:]]
out = [marker_start]
out.append(
    "// Each README Rust example has a copy here. `println!` writes to a buffer, so a test can compare\n"
    "// the printed text with the text block that follows the example in the README.\n"
    "use core::cell::RefCell;\n\n"
    "thread_local! {\n    static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };\n}\n\n"
    "macro_rules! println {\n    ($($arg:tt)*) => {{\n"
    "        PRINTED.with(|printed| {\n            let mut printed = printed.borrow_mut();\n"
    "            printed.push_str(&format!($($arg)*));\n            printed.push('\\n');\n        })\n    }};\n}\n\n"
)
table = []
for index, body in enumerate(blocks, start=1):
    if body.lstrip().startswith("pub fn"):
        continue
    indented = "".join("    " + line + "\n" for line in body.splitlines())
    only_use = all(line.startswith("use ") for line in body.splitlines())
    attribute = (
        '#[expect(unused_imports, reason = "the README import line has no body")]\n'
        if only_use
        else ""
    )
    if "?" not in body:
        attribute += (
            '#[expect(clippy::unnecessary_wraps, reason = "every README example has the same signature")]\n'
        )
    out.append(
        attribute
        + f"fn readme_block_{index}() -> Result<(), ricemath_extreme::Error> {{\n{indented}    Ok(())\n}}\n\n"
    )
    table.append(index)
out.append(
    "type Example = fn() -> Result<(), ricemath_extreme::Error>;\n\n"
    "const README_EXAMPLES: &[(usize, Example)] = &[\n"
    + "".join(f"    ({i}, readme_block_{i}),\n" for i in table)
    + "];\n\n"
)
out.append(marker_end)
generated = "".join(out)

if marker_start in src:
    head, rest = src.split(marker_start, 1)
    _, tail = rest.split(marker_end, 1)
    src = head + generated + tail
else:
    old_start = src.index("#[test]\nfn readme_block_1()")
    old_end = src.index("#[test]\nfn readme_sections_and_complete_root_function_index")
    src = src[:old_start] + generated + src[old_end:]
open(path, "w", encoding="utf-8").write(src)
print(len(table), "examples")
