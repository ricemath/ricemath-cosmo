I inspected the repository plan and the existing row-cap rule.
I changed only the cap from 400 to 800; search found no AGENTS cap check in tools or tests.
I will run the project gate and record its result here.
The gate passed fixture, spec, rustdoc, format, clippy, lint and reached cargo tests; tests still run.
- 2026-12-02T19:29:24Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: AGENTS.md, docs/worker-notes/demand-a7d280faea8d4ca0a4267ead96ff88fe.md.
The gate passed Rust, C and WebAssembly checks, then failed at staticcheck because its default cache under ~/.cache is read-only. I will retry with a writable temporary cache.
- 2026-12-02T19:31:24Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: AGENTS.md, docs/worker-notes/demand-a7d280faea8d4ca0a4267ead96ff88fe.md.
Retry cleared all prior checks, including staticcheck with the temporary cache. Go cross-build checks continue; then I will confirm final gate status and diff.
Gate finished with GATE GREEN. Final check: cap is 800, other AGENTS wording unchanged, and diff is limited to AGENTS plus this required run note.
