step "assistant catalogue: function coverage, examples, word search and package resource"
PYTHONPATH=python python3 tools/check_assistant.py pyrmathextreme --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathextreme
node --test tests/assistant.mjs
step "assistant catalogue: installed wheel resource and pyo3 examples"
ASSISTANT_PYTHON="$PWD/target/wheel-venv/bin/python" node --test tests/assistant.mjs
