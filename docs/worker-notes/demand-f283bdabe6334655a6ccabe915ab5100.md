Start: check MATLAB measured-struct state on branch; AGENTS.md first.
Gen: gen_mex.py now emits prop thunks/labels/names in table. Next: mex_core.c measured path, .m wrapper, tests, docs.
mex_core.c measured path + .m wrapper written, gcc strict ok. Next: build mex, octave test file, rust test, docs.
Octave tests 5/5 pass (matlab/tests/test_measured.m). Next: docs/matlab.md section, tests/matlab_measured.rs, lint, gate.
docs + tests/matlab_measured.rs done; next lint (mh, clang-tidy, cppcheck), tests importing code, gate
