# COSMO-EXCEL-4 functions.json, manifest, runtime, build

Intent: finish the Excel add-in metadata, manifest, shared runtime page, and build so gate steps (a), (d), and (f) pass. Owner R6(i): register every @customfunction a user can call, including MODEL; leave out Reserved ABI members. Count follows that rule, not the packet's 36.

Plan: read excel/ sources, gate steps, and existing tests first; then fix addin.mjs, register.ts, functions.html, manifest.xml, functions.json, and addin.test.ts only if they fail the criteria. Run the Node tests and tools/gate.sh.
- Prior attempt left the add-in in place and stopped on 36 vs 37. R6(i) count is 37: every @customfunction in excel/src/functions.ts, including MODEL, and no Reserved ABI member block. Generator now skips those blocks. Next: focused add-in tests, then tools/gate.sh.
- Add-in tests 5/5 passed. tsc, eslint, and prettier on excel/ passed. functions-json --check and check-manifest passed. R6(i) count is 37. Starting tools/gate.sh.
- First gate run was killed at the 22 minute tool limit during aarch64 SIMD clippy, after cargo test and host SIMD tests passed. Rerunning tools/gate.sh; compiled artifacts should make the second pass faster.
- Second gate reached Go staticcheck and failed: ~/.cache/staticcheck is not writable (permission denied). staticcheck ./... passes with XDG_CACHE_HOME=/tmp/excel4-xdg. Rerunning the full gate with that cache.
- Third gate passed staticcheck (0 issues) and Go race tests, then the tool limit hit at Go cross builds. A later run passed Python (190) and Perl (544) and was killed while compiling the pyo3 package. All 14 excel Node tests passed in 9.7s, including functions-json --check, manifest failures, and the build. R6(i) count is 37. Starting one more full gate.
- 2026-12-04T14:36:11Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md.
- 2026-12-04T14:37:12Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md.
- 2026-12-04T14:38:13Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md.
- 2026-12-04T14:39:14Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md.
- 2026-12-04T14:40:16Z launcher: no commit for 60 s; 335 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md.
- 2026-12-04T14:41:16Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md.
- 2026-12-04T14:43:19Z launcher: no commit for 60 s; 518 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:44:49Z launcher: no commit for 60 s; 608 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:46:52Z launcher: no commit for 60 s; 730 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:47:53Z launcher: no commit for 60 s; 792 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:48:57Z launcher: no commit for 62 s; 856 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:50:01Z launcher: no commit for 61 s; 920 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:51:02Z launcher: no commit for 60 s; 981 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:53:38Z launcher: no commit for 61 s; 1137 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:54:40Z launcher: no commit for 60 s; 1199 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:55:42Z launcher: no commit for 61 s; 1261 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:56:44Z launcher: no commit for 60 s; 1323 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:57:44Z launcher: no commit for 60 s; 1383 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T14:59:53Z launcher: no commit for 61 s; 1512 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:00:55Z launcher: no commit for 61 s; 1574 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:01:57Z launcher: no commit for 61 s; 1636 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:02:58Z launcher: no commit for 60 s; 1696 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:05:02Z launcher: no commit for 61 s; 1821 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:06:03Z launcher: no commit for 60 s; 1882 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:07:05Z launcher: no commit for 60 s; 1944 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:08:07Z launcher: no commit for 61 s; 2005 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:09:07Z launcher: no commit for 60 s; 2066 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:11:10Z launcher: no commit for 62 s; 2189 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:12:12Z launcher: no commit for 61 s; 2251 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:13:12Z launcher: no commit for 60 s; 2311 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:13:44Z launcher: about 60 s to the time limit of 40 minutes; 2343 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
- 2026-12-04T15:14:46Z launcher: no commit for 61 s; 2405 s elapsed. Files changed so far: docs/worker-notes/demand-f2cadac1380c4affa789b2d86e1c40b7.md, excel/tests/addin.test.ts, excel/tools/addin.mjs.
