/** Executable assistant catalogue and installed package resource checks. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const root = fileURLToPath(new URL("../", import.meta.url));
const python = process.env.ASSISTANT_PYTHON || "python3";
const env = { ...process.env };
if (process.env.ASSISTANT_PYTHON) {
  delete env.PYTHONPATH;
  delete env.RICEMATH_EXTREME_LIB;
} else {
  env.PYTHONPATH = `${root}/python`;
}
const run = (args) =>
  execFileSync(python, args, { cwd: root, env, encoding: "utf8", timeout: 10000 });

test("missing functions, wrong examples and unanswered questions are rejected", () => {
  assert.match(
    run(["tools/check_assistant.py", "pyrmathextreme", "--self-test"]),
    /assistant: good/,
  );
});

test("every question ranks in the first three and every example matches", () => {
  assert.match(
    run(["tools/check_assistant.py", "pyrmathextreme"]),
    /assistant: good, 51 functions, 40 questions/,
  );
});

test("package resource equals the documented catalogue", () => {
  const code = [
    "import importlib.resources, pathlib, sys, pyrmathextreme",
    "resource = importlib.resources.files('pyrmathextreme').joinpath('assistant.json')",
    "sys.stdout.buffer.write(resource.read_bytes())",
  ];
  assert.equal(
    run(["-c", code.join("; ")]),
    readFileSync(new URL("../docs/assistant/functions.json", import.meta.url), "utf8"),
  );
  if (process.env.ASSISTANT_PYTHON) {
    const location = run(["-c", "import pyrmathextreme; print(pyrmathextreme.__file__)"]);
    assert.ok(!location.startsWith(`${root}/python/`), location);
  }
});
