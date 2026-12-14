Implement the assigned Perl loader and standalone CPAN packaging scope.
Read repository rules and existing Perl tests before changing behavior.
Add failing loader and metadata checks, then implement discovery and distribution files.
Run focused Perl checks and the declared project gate without network access.
The new smoke test failed on the old version and missing discovery helpers. Implemented discovery tiers, strict version, metadata, license/readme, and standalone replay skips; focused tests now run.
