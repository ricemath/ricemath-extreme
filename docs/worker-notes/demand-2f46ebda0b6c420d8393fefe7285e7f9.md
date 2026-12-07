# Worker notes: EXTREME-PYTHON-PYO3-PYRMEXTREME-3 post-check fix 2

Task: fix author post-check findings. Vulture flags `ModuleType` as unused in
python/tests/test_import_switch.py (it is used only in a string cast). Refurb report errored
(ValueError) with no finding; rerun refurb and ruff on the file to check it is clean.
Plan: drop the string cast, use the runtime ModuleType name or remove the import; run ruff, pyright, vulture, refurb, pytest.
- Removed the ModuleType/cast imports (None entry via vars(sys)["modules"]), moved Callable into TYPE_CHECKING (ruff TC003), fixed `->list` spacing. ruff check with tools/lint/ruff.toml: clean.
- vulture, refurb and pytest with PYTHONPATH needed approval and were refused; not retried. Gate must confirm.
- Last line: done; docs/worker-notes/commit-msg.txt is a leftover commit-message file (launcher snapshot committed first); it can be deleted.
