Start: check state of capi exports for sets/halos vs base; continue work.
C exports: add export!/export_plain!/keyed fns after export_plain in capi/src/lib.rs, header lines, test capi/tests/halo_sets.rs replaying tests/data/halo.tsv
capi/src/lib.rs exports written; compiling
C exports + header + capi/tests/halo_sets.rs pass. Next: other capi tests, clippy, docs note; other languages remain
- 2026-12-26T00:54:44Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: capi/include/ricemath_cosmo.h, capi/src/lib.rs, capi/tests/halo_sets.rs, docs/worker-notes/demand-9fa59b74bdf24e33b3e219c326ed39df.md.
docs/c-api.md sections generated (19). Running page_examples, check_pages
C done+committed (clippy clean, check_pages ok). Next: CHANGELOG, expansion notes, then C#/Java/R/MATLAB as time allows
C# wrappers: writing via /tmp/gen_cs.py (Native.cs, Cosmology.Generated.cs, CosmologySets.cs, tests/HaloSets.cs, README)
