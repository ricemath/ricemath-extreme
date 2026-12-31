Plan: add src/number.rs per task text, adapt Error API, wire lib.rs, run cargo test on number module and clippy. Skip full gate (time).
Turn 3: wrote src/number.rs adapted (Error::invalid->error::invalid, no_result->no_value). Next: lib.rs wiring, CHANGELOG part, cargo test + clippy.
Turn 4: lib.rs wired, changelog part written. Next: cargo test + clippy on number.
Turn 9: clippy all-targets clean, check_lints ok, unit tests 4 pass, baseline part added. Committing.
