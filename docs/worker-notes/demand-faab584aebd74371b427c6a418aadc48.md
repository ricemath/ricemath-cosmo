I will inspect the existing batch API and the reported function-count overage.
I will reduce the function count within the authorized batch files while preserving scalar parity.
I will run the batch tests in both feature modes and tools/gate.sh.
The batch code already exists; the packet requires four public APIs and six callable kernels, exceeding the reported eight-function budget. The reuse digest points to a forbidden lint-tool path. Focused tests are running before reporting the scope conflict.
Both focused batch test modes passed (six tests each). The gate has passed lint checks and is running the remaining tests; NEEDS_OWNER.json records the conflict between the eight-function finding, ten mandated entry points, and forbidden lint-tool path.
Stopped for the owner decision recorded in NEEDS_OWNER.json; no implementation or protected files changed. Both batch feature modes passed, and tools/gate.sh exited 0 with its last line GATE GREEN.
