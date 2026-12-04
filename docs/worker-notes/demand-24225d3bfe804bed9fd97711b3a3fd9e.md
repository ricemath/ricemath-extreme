Inspect the planned Go lint sites and their current baseline entries.
Remove only the identified lint causes while preserving arithmetic and public signatures.
Run focused Go checks and the declared project gate, recording results here.
Inspection: the named Go files have no suppressions, and the Rust baseline contains only src/float.rs; checking whether the reported Go sites remain reproducible.
Go vet passes on the base; golangci-lint is running to identify whether either task site still needs a code change. Existing Newton and return-level tests cover the affected callers.
