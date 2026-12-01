Implement the JavaScript wrapper, declarations, package metadata, and wrapper guide.
Read the module ABI first; keep all calculations in WebAssembly.
Verify the requested Node behavior, then run the declared project gate.
Checked the ABI and error layout; the initial Node import fails because the wrapper does not exist yet.
- 2026-12-01T06:01:20Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-ededf2048a9946d9a6f329c984ffc9d8.md.
Wrote the wrapper, all 33 declarations, package metadata, and the API guide; next run Node acceptance checks.
Release wasm build passed. Node outputs: 33 32; true 0 0; CosmoError 1 h0; CosmoError 100 darkEnergy.
All 192 named/raw ABI comparisons passed across both precisions and three model variants; source forms, copy lifetime, memory growth, and declarations passed. The full gate is running.
The full tools/gate.sh run exited 0 with final line GATE GREEN, including workspace/no_std tests and the microcontroller build.
Finished: wrapper, types, metadata, and docs are complete; acceptance outputs are recorded above for the launcher commit. No git writes or publishing performed.
