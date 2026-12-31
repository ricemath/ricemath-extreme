# Assistant catalogue

`functions.json` describes the 51 plain functions exported by `pyrmathextreme`.
The entries are sorted by name. Precision and uncertainty forms, when exported
by this package, belong in `forms`. Spreadsheet aliases use the `EXTREME`
namespace and the identifiers registered in `excel/src/register.ts`.

The quantities and contracts come from `docs/pages/functions.md`,
`docs/python.md`, `spec/` and the method pages linked by
`docs/bibliography/functions.toml`. No external source was read for this
catalogue. `source` is `definition` for a mathematical definition supplied in
those documents, and `derivation` for a derived formula. A method whose
bibliography still lacks a checked publication key keeps that gap; this
catalogue does not supply an unverified citation.

`data` denotes the caller's measurement unit, such as metres; `1` denotes a
pure number. `data^2` and `1 / data` denote squared and reciprocal units.
Covariance and information matrices specify their coordinate order and
coordinate units in `meaning`; their cells have the product or reciprocal
product of those units. A vector's output fields follow tuple order. A record
result is an object of its named fields. GEV return periods count blocks and
GPD return periods count observations. A yearly example assumes yearly blocks.

The inputs to the examples are illustrations, not reference fixtures. Results
are written by executing the package, using:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathextreme --write
```

Review each generated result against its function's documented meaning before
accepting a change. The command also writes the byte-identical installed
resource `python/pyrmathextreme/assistant.json`. Both maturin and the offline
wheel builder include that resource.

`questions.tsv` contains 40 user questions across all groups. The checker
requires each intended function in the first three results of the supplied
word search. Improve descriptions or aliases when a question fails.

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathextreme --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathextreme
node --test tests/assistant.mjs
```

The self-test removes a function, corrupts an example and supplies an unmatched
question. The Node tests run those checks and open the package resource through
`importlib.resources.files("pyrmathextreme")`. Set `ASSISTANT_PYTHON` to an
installed wheel's interpreter to run the same tests against that installation;
the tests then clear the source package path and verify the import is installed.
The separate gate part runs both source and installed-wheel checks.
