Plan: fix capi/tests/soname.rs (skip when musl or cross-target and no shared lib), wasm/src/lib.rs FUNCTION_NAMES to static, build C lib in workflows before tests. Then focused tests only.
- edited soname.rs (musl/cross skip, search order) and wasm static; next: workflows, focused tests
- workflows edited (musl build before test; emulated cross build+CARGO_BUILD_TARGET). next: focused tests
- wasm FUNCTION_NAMES was already static at base; changed test to compare text then address. next: run focused tests
- focused tests pass (wasm names test, soname 2 tests). committing.
