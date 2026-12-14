Plan: add the scoped CPAN Actions workflow and update Perl install guidance.
First I will inspect repository gate and existing Perl package/test conventions.
Then I will write the workflow, docs, and repository-only workflow assertions.
I will run focused Perl checks and the declared project gate without network use.
Implemented the workflow, CPAN install section, README entry, and repository-only workflow assertions.
Adjusted the duplicate check so an existing MetaCPAN release exits before the upload command.
Next I will run the Perl distribution/docs tests and Perl formatting/lint checks; then the project gate.
Focused Perl distribution and documentation tests pass after supplying the built library and perl/lib include path.
The full gate has passed workflow pin/policy checks, fixture/spec checks, page checks, and is running Rust lint/build steps.
Next I am waiting for the Perl gate and final gate result, then I will inspect the changed files for accidental artifacts.
- 2026-12-14T21:28:42Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-49afb5d97fd847a18c7dd2ec4ecd4e99.md, perl/t/00-dist.t.
- 2026-12-14T21:29:42Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-49afb5d97fd847a18c7dd2ec4ecd4e99.md, perl/t/00-dist.t.
The gate's full Rust test suite has passed through the root and C API crates; the longer C fixture replay is finishing.
The remaining gate stages include Perl syntax, critic, tidy, all Perl tests, and standalone tarball validation.
- 2026-12-14T21:31:14Z launcher: no commit for 60 s; 456 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-49afb5d97fd847a18c7dd2ec4ecd4e99.md, perl/t/00-dist.t.
- 2026-12-14T21:32:15Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-49afb5d97fd847a18c7dd2ec4ecd4e99.md, perl/t/00-dist.t.
Rust default and no_std tests, doctests, docs, microcontroller build, and Python tests have passed in the full gate.
The gate is building the Python extension from its offline toolchain before reaching the Perl checks.
- 2026-12-14T21:34:17Z launcher: no commit for 60 s; 639 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-49afb5d97fd847a18c7dd2ec4ecd4e99.md, perl/t/00-dist.t.
- 2026-12-14T21:35:18Z launcher: no commit for 60 s; 700 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-49afb5d97fd847a18c7dd2ec4ecd4e99.md, perl/t/00-dist.t.
- 2026-12-14T21:36:22Z launcher: no commit for 60 s; 763 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-49afb5d97fd847a18c7dd2ec4ecd4e99.md, perl/t/00-dist.t.
The offline Python wheel, Python parity tests, C library checks, and Go static checks have passed.
The gate is in the Go race tests and then continues through remaining language checks before Perl and GATE GREEN.
- 2026-12-14T21:37:55Z launcher: no commit for 61 s; 857 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-49afb5d97fd847a18c7dd2ec4ecd4e99.md, perl/t/00-dist.t.
- 2026-12-14T21:38:57Z launcher: no commit for 60 s; 919 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-49afb5d97fd847a18c7dd2ec4ecd4e99.md, perl/t/00-dist.t.
- 2026-12-14T21:41:00Z launcher: no commit for 61 s; 1041 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-49afb5d97fd847a18c7dd2ec4ecd4e99.md, perl/t/00-dist.t.
Perl gate-equivalent syntax, POD, critic, tidy, full tests, and standalone distribution tests pass locally.
The project gate stopped earlier at Go module-only extraction: `git archive HEAD go | tar -xf -` produced an invalid tar stream, so the gate never reached Perl or printed GATE GREEN.
I made no gate changes because that file is outside this row's file set; final status is partial pending a green gate run in an environment where that extraction works.
