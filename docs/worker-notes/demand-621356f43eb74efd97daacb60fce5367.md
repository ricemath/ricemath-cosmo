I will check the repository plan, README guide links, specs, and validation report.
I will write the first common-task guide pages with units, errors, and measured accuracy.
Each Rust example will have a matching public-API integration test.
I will run the examples and the project gate, and record any limits here.
Selected the first four README guide links; the example-sync test fails as expected because the guide pages do not exist yet. Next I will write the pages and copied example bodies.
- 2026-12-01T21:58:43Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-621356f43eb74efd97daacb60fce5367.md, tests/doc_examples.rs.
Wrote four guides and ran all four examples successfully. The sync check caught rustfmt changing import order and commas; copied the formatted bodies back into the guides before rerunning.
Focused examples and synchronization now pass; focused clippy passes after using core::error::Error. Tightened example formatting and page lengths, and will run the complete gate next.
