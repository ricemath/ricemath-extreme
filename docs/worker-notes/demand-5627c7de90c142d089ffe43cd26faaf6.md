I will add the missing release metadata and CI workflow within the owner-authorized paths.
I will preserve blank owner fields and add gate validation with mutation tests for filled DOI values.
I will inspect the declared gate prerequisites, run focused Node tests, and run the complete gate.
Added failing release/CI regression tests first; both failed on the missing files. Added metadata, pinned workflow, runner setup and the isolated standard-library release check; now running focused tests.
