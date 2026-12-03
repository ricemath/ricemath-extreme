I will inspect the repository plan and the existing mutation-test additions before editing.
I will add focused tests only within the task paths and document equivalent mutations.
I will validate representative mutations, run the focused Rust tests, and finish with the repository gate.
Existing merged tests cover many listed boundaries; the required mutant report is absent. Started cargo-mutants with two workers per repository CPU limit after creating its missing output parent.
Focused library and integration tests pass (42 tests, integration time 0.01 s). Added exact regular-gap and constant-tail cases while the 609-mutant run proceeds.
Twelve integration tests pass in 0.03 s; the mutation baseline passes. Inspecting structured outcomes rather than compiler logfiles, and checking remaining guard equivalence arguments.
