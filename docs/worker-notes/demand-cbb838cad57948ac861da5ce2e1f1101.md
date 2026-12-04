Implement the four-function native Excel XLL, its ABI declarations, registration harness, and gate steps.
Read the project plan and provenance before implementation; preserve existing gate steps and library sources.
Write the harness first, then validate the failing base and the completed cross build where tools permit.
Record tool availability, validation results, and limitations here for the launcher commit.
Harness-first compile failed as expected on missing xll_abi.h; wrote own ABI, four scalar UDFs and registration. All cross tools are installed. Public reference reading is blocked by no-network and provenance/path rules; no SDK file was read.
Added the requested final AGENTS item and all four XLL gate steps; Windows Rust static library build passed. Full gate and focused cross-build/lint are running; shell syntax passes.
Cross build found the msvcrt printf checker rejects %zu; changed the small row-count summary to checked-width unsigned formatting. Cross build now passes with all requested warning flags; clang-tidy is running.
Clang-tidy required direct Windows subheaders, explicit memcpy pointer conversions, and uint64_t bit comparisons; corrected without disabling checks. Running Wine separately to expose runtime issues while lint and the full gate continue.
Wine is blocked before loading the harness: wineserver cannot create /run/user/1000/wine on the read-only filesystem; XDG_RUNTIME_DIR override did not help. One remaining clang-tidy declaration warning was fixed; testing the native wine64 launcher next.
Corrected xlfRegister to 14 arguments (function help followed by four argument helps). Wine remains blocked by the sandbox, before DLL loading; fresh/kept-prefix runtime seconds cannot be measured here. Existing Rust workspace tests and doctests passed.
Cppcheck exposed the bounded string scan pattern mentioned by the task; replaced it with strlen followed by a checked output bound and length-controlled copy. Removed its unused-field and const-pointer findings; rerunning both linters on final code.
Final gcc cross build and cppcheck pass. Verified the missing-compiler path prints SKIPPED for every XLL step and ends GATE GREEN. C API header is unchanged from dc99417357ef; no named signature change to report. Full gate has passed Rust, Python binding and C smoke checks so far.
Final clang-tidy passed without findings in excel-xll; focused XLL steps stop only at Wine runtime-directory permissions. Full gate is still progressing through existing Go checks. No SDK files, fixtures, core sources, Cargo files, or existing gate steps were changed.
Full gate stopped in existing staticcheck because its default cache is outside writable roots. Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/cache; this changes only process environment, not gate steps.
Gate retry remains running with workspace-local caches; no further source changes are needed while validation proceeds.
Gate retry remains running with workspace-local caches; no further source changes are needed while validation proceeds.
Gate retry remains running with workspace-local caches; no further source changes are needed while validation proceeds.
Gate retry remains running with workspace-local caches; no further source changes are needed while validation proceeds.
Full gate exposed an integration regression: existing Excel tests execute the gate tail with a mocked have helper. Changed xll_ready to reuse have for the compiler check, preserving that missing-tools contract; focused Node tests now pass. No existing step or test was edited.
Final full-gate retry continues after the gate-tail compatibility fix; XLL compilation and lint are already verified, with Wine blocked by host permissions.
Final full-gate retry continues after the gate-tail compatibility fix; XLL compilation and lint are already verified, with Wine blocked by host permissions.
FINAL: Full gate passed all existing checks (including MATLAB and six Excel Node tests), Windows static library, -Werror cross build, clang-tidy and cppcheck; stopped only at wineserver creating /run/user/1000/wine on the read-only filesystem. GATE GREEN was not reached in the normal run. Harness runtime and fresh/kept Wine prefix timings remain unverified on this host; all requested implementation and tests are written. No git writes or publishing were performed.
