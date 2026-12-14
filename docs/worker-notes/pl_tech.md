The module binds the shared C library with FFI::Platypus 2.00 or later. It contains no formulas. The loader opens the library at the first computing call. A missing file throws `Math::RiceMath::Cosmo::Error::LibraryNotFound`. An incompatible library can also give an FFI loader error or a missing-symbol error. The maintainer document of the C library is [docs/c-api.md](@@U@@docs/c-api.md).

Run `nice -n 10 tools/gate.sh` from the checkout. Its Perl steps check:

- Syntax with `perl -c` and POD with `podchecker -warnings -warnings`.
- Perl::Critic at severity 3 with `perl/.perlcriticrc`.
- Perl::Tidy with `perl/.perltidyrc`, with no formatting difference.
- Every test in `perl/t/` with Test2::V0, under `prove -I perl/lib -r perl/t`.

A lint exception names exactly one policy and a reason: `## no critic (Policy::Name) -- reason`. The gate reports a skipped check when an optional tool is missing.

The gate builds the C library and makes the Rust transcript before it runs `prove`. `10-replay.t` checks every transcript row for equal result bits and error details in both precisions. `20-docs.t` compares the first Perl block of this page and its output with `perl/examples/example.pl`, and checks every export name. `22-pages.t` runs every other example of this page and compares its output with the block after it. `21-dist.t` runs `perl Makefile.PL`, `make distcheck` and `make dist` in a temporary copy, then removes it. The tarball does not hold this page.
