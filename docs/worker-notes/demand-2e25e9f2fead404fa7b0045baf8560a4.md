Repair the GPD profile generator post-check findings within the assigned file scope.
Read the plan and provenance rules, reuse existing oracle helpers, and reduce unnecessary functions.
Validate the generator and focused Rust tests, then run the declared project gate.
Focused Rust profile replay started; identified shared row reader and optional-import conventions for the generator repair.
Reused read_rows and gpd_ll_terms, removed five generator helper definitions, and cleared optional-import/type/dead-code findings; regenerating references next.
Regenerated both reference files successfully; Pyright, Vulture and Refurb pass, with four generator function definitions remaining. Checking fixture hashes and the full gate.
Finished: focused f64/f32 profile tests pass; optional-import, unused-code and style checks pass; regenerated references are byte-identical; full tools/gate.sh ended GATE GREEN.
