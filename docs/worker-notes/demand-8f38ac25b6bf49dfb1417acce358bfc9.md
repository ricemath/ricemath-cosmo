Plan: fix capi/tests/soname.rs (skip when musl or cross-target and no shared lib), wasm/src/lib.rs FUNCTION_NAMES to static, build C lib in workflows before tests. Then focused tests only.
- edited soname.rs (musl/cross skip, search order) and wasm static; next: workflows, focused tests
