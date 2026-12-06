This attempt addresses the four reported redundant conversions in the SVERIF generator.
Read the repository plan, source rules and existing verification artifacts before editing.
Preserve the generator's numerical behavior and keep protected implementation paths unchanged.
Run the focused SVERIF tests and the declared gate, and record the results here.
Consolidated oracle/mirror float conversions once per row with SupportsFloat input types; all four SVERIF tests pass. Linters, byte-identity regeneration and the declared gate are running.
Refurb, Pyright and Ruff pass. The literal gate command hit the known symlink-sensitive lint self-test; rerunning the same gate with canonical run-local temporary/cache paths. Regeneration remains in progress.
